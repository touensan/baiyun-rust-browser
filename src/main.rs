mod browser;
mod engine;
use browser::Browser;
use serde_json::{json, Value as V};
use std::{
    collections::HashMap,
    env,
    fs::File,
    io::Read,
    sync::{Arc, Mutex},
    thread,
    time::{Duration, Instant},
};
use tiny_http::{Header, Method, Request, Response, Server};

fn secret(key: &str) -> String {
    let v = env::var(key).expect("请设置 BROWSER_PASSWORD 和 BROWSER_TOKEN");
    assert!(
        v.len() >= 12 && v.trim() == v,
        "密码及令牌至少 12 字节且不得在首尾留空"
    );
    v
}
fn equals(a: &str, b: &str) -> bool {
    if a.len() != b.len() {
        return false;
    }
    a.bytes()
        .zip(b.bytes())
        .fold(0u8, |acc, (a, b)| acc | (a ^ b))
        == 0
}
fn header<'a>(r: &'a Request, k: &'static str) -> &'a str {
    r.headers()
        .iter()
        .find(|h| h.field.equiv(k))
        .map(|h| h.value.as_str())
        .unwrap_or("")
}
fn respond(r: Request, status: u16, kind: &str, body: &str, cookie: Option<String>) {
    let mut res = Response::from_string(body).with_status_code(status);
    for (k,v) in [("Content-Type",kind),("X-Content-Type-Options","nosniff"),("Referrer-Policy","no-referrer"),("Cache-Control","no-store"),("Content-Security-Policy","default-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; frame-ancestors 'none'; base-uri 'none'; object-src 'none'")]{res.add_header(Header::from_bytes(k,v).unwrap())}
    if let Some(c) = cookie {
        res.add_header(Header::from_bytes("Set-Cookie", c).unwrap())
    }
    let _ = r.respond(res);
}
fn send(r: Request, status: u16, data: V) {
    respond(
        r,
        status,
        "application/json; charset=utf-8",
        &data.to_string(),
        None,
    )
}
fn error(r: Request, status: u16, text: &str) {
    send(r, status, json!({"error":text}))
}
fn token() -> std::io::Result<String> {
    let mut bytes = [0u8; 32];
    File::open("/dev/urandom")?.read_exact(&mut bytes)?;
    Ok(bytes.iter().map(|b| format!("{b:02x}")).collect())
}
struct Auth {
    password: String,
    bearer: String,
    origin: String,
    sessions: HashMap<String, Instant>,
    failures: Vec<Instant>,
}
fn mcp(v: &V, browser: &Mutex<Browser>) -> V {
    let id = &v["id"];
    let fail = |code: i32, message: &str| json!({"jsonrpc":"2.0","id":id,"error":{"code":code,"message":message}});
    let methods = [
        ("state", "List tabs, viewport and active tab", ""),
        ("navigate", "Open an HTTP(S) URL", "url"),
        ("new", "Open a new tab", "url"),
        ("switch", "Select a tab", "id"),
        ("close", "Close a tab", "id"),
        ("back", "Go back", ""),
        ("forward", "Go forward", ""),
        ("reload", "Reload", ""),
        ("snapshot", "List accessible elements and numeric refs", ""),
        ("activate", "Click element by snapshot ref", "ref"),
        ("viewport","Set desktop dimensions before capture","width height"),
 ("png","Lossless PNG screenshot",""),
 ("record","Record this tab at 30/60 fps. mask: x,y,w,h rectangles separated by semicolons or empty string","fps mask"),
 ("pause","Pause recording",""),("resume","Continue recording",""),("stop","Finalize MP4 and JSONL",""),
 ("files","List isolated uploads, downloads and recordings",""),
 ("upload","Stage Base64 chunk up to 128 KiB, kind uploads, byte offset, final boolean","kind name offset data final"),
 ("readFile","Read 128 KiB chunk from isolated storage","kind name offset"),
 ("removeFile","Remove one isolated file","kind name"),
 ("reuse","Copy a verified complete download into uploads. Requires explicit confirmation; does not send it to a site.","name confirmed"),
 ("attach","Send staged upload to file input, top document first then same-origin frames, zero-based index","name index"),
 ("drop","Drop staged upload on webpage","name x y"),
 ("downloads","Allow or deny downloads for normal tabs","enabled"),
 ("move","Move pointer","x y"),
        ("frame", "Capture the active tab as JPEG", ""),
        ("text", "Read page text", ""),
        ("click", "Click in viewport", "x y"),
        ("scroll", "Scroll at coordinates", "x y dx dy"),
        ("type", "Insert text at focus", "text"),
        ("key", "Press key", "key"),
        ("find", "Find in page", "text"),
        ("sleep", "Close all tabs and release the browser", ""),
    ];
    let result = match v["method"].as_str().unwrap_or("") {
        "initialize" => {
            json!({"protocolVersion":match v["params"]["protocolVersion"].as_str(){Some("2025-03-26")=>"2025-03-26",Some("2025-11-25")=>"2025-11-25",_=>"2025-06-18"},"capabilities":{"tools":{}},"serverInfo":{"name":"baiyun-browser","version":env!("CARGO_PKG_VERSION")}})
        }
        "ping" => json!({}),
        "tools/list" => json!({"tools":methods.iter().map(|(op,desc,args)|{
 let mut props=json!({});let keys:Vec<_>=args.split_whitespace().collect();
 for k in &keys{props[*k]=json!({"type":if matches!(*k,"x"|"y"|"dx"|"dy"|"ref"|"fps"|"width"|"height"|"offset"|"index"){"integer"}else if matches!(*k,"enabled"|"final"|"confirmed"){"boolean"}else{"string"}})}
 if *op=="record"{for k in ["pointer","ripple","highlight","typing"]{props[k]=json!({"type":"boolean","default":true})}}
 json!({"name":format!("browser_{op}"),"description":desc,"inputSchema":{"type":"object","properties":props,"required":keys,"additionalProperties":false}})
 }).collect::<Vec<_>>()}),
        "tools/call" => {
            let name = v["params"]["name"].as_str().unwrap_or("");
            let Some(op) = name
                .strip_prefix("browser_")
                .filter(|o| methods.iter().any(|m| m.0 == *o))
            else {
                return fail(-32602, "Unknown tool");
            };
            let mut args = v["params"]["arguments"].clone();
            if args.is_null() {
                args = json!({})
            }
            if !args.is_object() {
                return fail(-32602, "Expected object");
            }
            args["op"] = json!(op);
            match browser.lock().unwrap().run(&args) {
                Ok(x) if op == "frame" || op == "png" => {
                    json!({"content":[{"type":"image","mimeType":if op=="png"{"image/png"}else{"image/jpeg"},"data":x["image"]}]})
                }
                Ok(x) => json!({"content":[{"type":"text","text":x.to_string()}]}),
                Err(e) => json!({"isError":true,"content":[{"type":"text","text":e}]}),
            }
        }
        _ => return fail(-32601, "Unknown method"),
    };
    json!({"jsonrpc":"2.0","id":id,"result":result})
}
fn handle(mut r: Request, auth: &Mutex<Auth>, browser: &Mutex<Browser>) {
    let path = r.url().split('?').next().unwrap_or("").to_string();
    if r.method() == &Method::Get {
        let (kind, body) = match path.as_str() {
            "/health" => ("text/plain", "ok"),
            "/" => (
                "text/html; charset=utf-8",
                include_str!("../web/index.html"),
            ),
            "/app.css" => ("text/css", include_str!("../web/app.css")),
            "/app.js" => ("text/javascript", include_str!("../web/app.js")),
            "/mcp" => return error(r, 405, "POST only"),
            _ => return error(r, 404, "Not found"),
        };
        return respond(r, 200, kind, body, None);
    }
    if r.method() != &Method::Post {
        return error(r, 405, "POST only");
    }
    if header(&r, "Content-Type").split(';').next() != Some("application/json") {
        return error(r, 415, "需要 JSON");
    }
    let mut raw = Vec::new();
    if r.as_reader().take(262145).read_to_end(&mut raw).is_err() || raw.len() > 262144 {
        return error(r, 413, "请求过大");
    }
    let Ok(v) = serde_json::from_slice::<V>(&raw) else {
        return error(r, 400, "请求格式错误");
    };
    let mut a = auth.lock().unwrap();
    let origin = header(&r, "Origin");
    if !origin.is_empty() && origin != a.origin {
        return error(r, 403, "请求来源不匹配");
    }
    let bearer = header(&r, "Authorization")
        .strip_prefix("Bearer ")
        .is_some_and(|x| equals(x, &a.bearer));
    if path == "/mcp" {
        if !bearer {
            return error(r, 401, "需要 Agent 令牌");
        }
        drop(a);
        if v["jsonrpc"] != "2.0" || !v["method"].is_string() {
            return error(r, 400, "Invalid JSON-RPC");
        }
        if v.get("id").is_none() {
            return respond(r, 202, "application/json", "", None);
        }
        return send(r, 200, mcp(&v, browser));
    }
    let sid = header(&r, "Cookie")
        .split(';')
        .find_map(|x| x.trim().strip_prefix("by_browser="))
        .unwrap_or("");
    a.sessions.retain(|_, t| t.elapsed().as_secs() < 43200);
    let suffix = if a.origin.starts_with("https://") {
        "; Secure"
    } else {
        ""
    };
    if path == "/api/login" {
        a.failures.retain(|t| t.elapsed().as_secs() < 60);
        if a.failures.len() >= 10 {
            return error(r, 429, "请稍后再试");
        }
        if !equals(v["password"].as_str().unwrap_or(""), &a.password) {
            a.failures.push(Instant::now());
            return error(r, 401, "密码错误");
        }
        let Ok(key) = token() else {
            return error(r, 500, "登录失败");
        };
        if a.sessions.len() >= 32 {
            if let Some(old) = a.sessions.iter().min_by_key(|x| *x.1).map(|x| x.0.clone()) {
                a.sessions.remove(&old);
            }
        }
        a.sessions.insert(key.clone(), Instant::now());
        return respond(
            r,
            200,
            "application/json",
            "{}",
            Some(format!(
                "by_browser={key}; Path=/api; SameSite=Strict; HttpOnly; Max-Age=43200{suffix}"
            )),
        );
    }
    if !a.sessions.contains_key(sid) && !bearer {
        return error(r, 401, "请先登录");
    }
    if path == "/api/logout" {
        a.sessions.remove(sid);
        return respond(
            r,
            200,
            "application/json",
            "{}",
            Some(format!(
                "by_browser=; Path=/api; HttpOnly; SameSite=Strict; Max-Age=0{suffix}"
            )),
        );
    }
    drop(a);
    if path != "/api/call" {
        return error(r, 404, "Not found");
    }
    let result = browser.lock().unwrap().run(&v);
    match result {
        Ok(data) => send(r, 200, data),
        Err(e) => error(r, 400, &e),
    }
}
static STOP: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
extern "C" fn quit(_: i32) {
    STOP.store(true, std::sync::atomic::Ordering::Relaxed)
}
unsafe extern "C" {
    fn signal(sig: i32, handler: extern "C" fn(i32)) -> usize;
}
fn main() {
    let port = env::var("PORT")
        .unwrap_or("8787".into())
        .parse::<u16>()
        .expect("PORT");
    let origin = env::var("BROWSER_ORIGIN").unwrap_or(format!("http://127.0.0.1:{port}"));
    let auth = Arc::new(Mutex::new(Auth {
        password: secret("BROWSER_PASSWORD"),
        bearer: secret("BROWSER_TOKEN"),
        origin,
        sessions: HashMap::new(),
        failures: vec![],
    }));
    let secs = env::var("BROWSER_IDLE_SECONDS")
        .ok()
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(900)
        .clamp(10, 86400);
    let browser = Arc::new(Mutex::new(Browser::new()));
    let server = Arc::new(Server::http(("127.0.0.1", port)).expect("无法监听本机端口"));
    unsafe {
        signal(15, quit);
        signal(2, quit);
    }
    engine::start();
    for _ in 0..6 {
        let (srv, a, b) = (server.clone(), auth.clone(), browser.clone());
        thread::spawn(move || {
            for r in srv.incoming_requests() {
                handle(r, &a, &b)
            }
        });
    }
    let pump = browser.clone();
    thread::spawn(move || {
        while !STOP.load(std::sync::atomic::Ordering::Relaxed) {
            let active = {
                let mut b = pump.lock().unwrap();
                b.tick();
                !b.status().is_null()
            };
            thread::sleep(Duration::from_millis(if active { 6 } else { 200 }));
        }
    });
    while !STOP.load(std::sync::atomic::Ordering::Relaxed) {
        thread::sleep(Duration::from_secs(1));
        if let Ok(mut b) = browser.try_lock() {
            b.expire(secs)
        }
    }
    browser.lock().unwrap().expire(0);
}
