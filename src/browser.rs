#[path = "studio.rs"]
mod studio;
use serde_json::{json, Value as V};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::{
    collections::HashMap,
    env,
    io::{BufRead, BufReader, Read, Write},
    os::{
        fd::AsRawFd,
        unix::{net::UnixStream, process::CommandExt},
    },
    path::PathBuf,
    process::{Child, Command, Stdio},
    thread,
    time::{Duration, Instant},
};
pub type R<T> = Result<T, String>;
unsafe extern "C" {
    fn dup2(fd: i32, to: i32) -> i32;
}
fn io(e: std::io::Error) -> String {
    format!(
        "浏览器连接中断 ({})，请核对内核路径、运行依赖和沙箱权限",
        e.kind()
    )
}
fn field<'a>(v: &'a V, k: &str) -> R<&'a str> {
    v[k].as_str().ok_or_else(|| format!("缺少 {k}"))
}
fn number(v: &V, k: &str) -> R<i64> {
    v[k].as_f64()
        .filter(|x| x.abs() < 100000.)
        .map(|x| x.round() as i64)
        .ok_or_else(|| format!("参数 {k} 无效"))
}
fn url(v: &V) -> R<&str> {
    let u = field(v, "url")?;
    if u.len() <= 16384
        && (u == "about:blank" || u.starts_with("https://") || u.starts_with("http://"))
        && !u.chars().any(|c| c.is_control())
    {
        Ok(u)
    } else {
        Err("只接受 HTTP(S) 网址".into())
    }
}
struct Pipe {
    child: Child,
    write: UnixStream,
    read: BufReader<UnixStream>,
    seq: u64,
    dead: bool,
    cast: Option<studio::Cast>,
}
impl Drop for Pipe {
    fn drop(&mut self) {
        if !self.dead {
            let _ = self
                .write
                .write_all(b"{\"id\":0,\"method\":\"Browser.close\"}\0");
        }
        for _ in 0..50 {
            if let Ok(Some(_)) = self.child.try_wait() {
                return;
            }
            thread::sleep(Duration::from_millis(50))
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
impl Pipe {
    fn launch() -> R<Self> {
        let exe = crate::engine::path()?;
        let dir = PathBuf::from(env::var("DATA_DIR").map_err(|_| "请指定独立 DATA_DIR")?)
            .canonicalize()
            .map_err(io)?;
        let (tx, cin) = UnixStream::pair().map_err(io)?;
        let (rx, cout) = UnixStream::pair().map_err(io)?;
        // Both descriptors are duplicated before fork to avoid overwriting fd 3 or 4.
        let a = cin.try_clone().map_err(io)?;
        let b = cout.try_clone().map_err(io)?;
        let (inf, outf) = (a.as_raw_fd(), b.as_raw_fd());
        if inf <= 4 || outf <= 4 {
            return Err("文件描述符不可用".into());
        }
        let mut cmd = Command::new(exe);
        cmd.env_clear()
            .env("PATH", "/usr/local/bin:/usr/bin:/bin")
            .env("LANG", "C.UTF-8")
            .env("HOME", &dir)
            .arg(format!("--user-data-dir={}", dir.join("profile").display()))
            .args([
                "--headless",
                "--no-first-run",
                "--no-default-browser-check",
                "--remote-debugging-pipe",
                "--disable-dev-shm-usage",
                "--disable-background-networking",
                "--disable-sync",
                "--disable-extensions",
                "--disk-cache-size=67108864",
                "--window-size=1280,800",
                "about:blank",
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        unsafe {
            cmd.pre_exec(move || {
                if dup2(inf, 3) < 0 || dup2(outf, 4) < 0 {
                    return Err(std::io::Error::last_os_error());
                }
                Ok(())
            });
        }
        tx.set_write_timeout(Some(Duration::from_secs(5)))
            .map_err(io)?;
        rx.set_read_timeout(Some(Duration::from_secs(12)))
            .map_err(io)?;
        let child = cmd.spawn().map_err(io)?;
        Ok(Self {
            child,
            write: tx,
            read: BufReader::new(rx),
            seq: 0,
            dead: false,
            cast: None,
        })
    }
    fn call(&mut self, s: &str, method: &str, params: V) -> R<V> {
        self.seq += 1;
        let mut msg = json!({"id":self.seq,"method":method,"params":params});
        if !s.is_empty() {
            msg["sessionId"] = json!(s)
        }
        let mut buf = msg.to_string().into_bytes();
        buf.push(0);
        self.dead = true;
        self.write.write_all(&buf).map_err(io)?;
        let start = Instant::now();
        loop {
            buf.clear();
            if start.elapsed().as_secs() > 18
                || self
                    .read
                    .by_ref()
                    .take(24 << 20)
                    .read_until(0, &mut buf)
                    .map_err(io)?
                    == 0
                || buf.pop() != Some(0)
            {
                return Err("内核无响应，请检查 Chrome 沙箱权限及运行库".into());
            }
            let reply: V = serde_json::from_slice(&buf).map_err(|_| "内核响应异常")?;
            if reply["method"] == "Page.screencastFrame" {
                let mut ack=json!({"id":0,"sessionId":reply["sessionId"],"method":"Page.screencastFrameAck","params":{"sessionId":reply["params"]["sessionId"]}}).to_string().into_bytes();
                ack.push(0);
                self.write.write_all(&ack).map_err(io)?;
                if let Some(c) = self.cast.as_mut() {
                    if reply["sessionId"] == c.session {
                        c.frame(field(&reply["params"], "data")?);
                    }
                }
            }
            if reply["id"] == self.seq {
                self.dead = false;
                if reply.get("error").is_some() {
                    return Err(format!("内核暂时无法执行 {method}"));
                }
                return Ok(reply["result"].clone());
            }
        }
    }
}
pub struct Browser {
    pipe: Option<Pipe>,
    active: String,
    sessions: HashMap<String, String>,
    private: String,
    width: i64,
    height: i64,
    mobile: bool,
    last: Instant,
    downloads: bool,
}
impl Browser {
    pub fn new() -> Self {
        Self {
            pipe: None,
            active: String::new(),
            sessions: HashMap::new(),
            private: String::new(),
            width: 1280,
            height: 800,
            mobile: false,
            last: Instant::now(),
            downloads: false,
        }
    }
    pub fn tick(&mut self) {
        if let Some(c) = self.pipe.as_mut().and_then(|p| p.cast.as_mut()) {
            if !c.maintenance() {
                let _ = self.end_cast();
                return;
            }
            if self.root("Browser.getVersion", json!({})).is_err() {
                *self = Self::new();
            }
        }
    }
    pub fn expire(&mut self, secs: u64) {
        if (secs == 0 || self.pipe.as_ref().is_some_and(|p| p.cast.is_none()))
            && self.last.elapsed().as_secs() >= secs
        {
            *self = Self::new()
        }
    }
    fn call(&mut self, s: &str, m: &str, p: V) -> R<V> {
        self.pipe.as_mut().ok_or("浏览器未启动")?.call(s, m, p)
    }
    fn root(&mut self, m: &str, p: V) -> R<V> {
        self.call("", m, p)
    }
    fn tabs(&mut self) -> R<Vec<V>> {
        let result = self.root("Target.getTargets", json!({}))?;
        let tabs:Vec<_>=result["targetInfos"].as_array().ok_or("标签不可用")?.iter().filter(|x|x["type"]=="page"&&!x["url"].as_str().unwrap_or("").starts_with("devtools:")).map(|x|json!({"id":x["targetId"],"url":x["url"],"title":x["title"],"private":!self.private.is_empty()&&x["browserContextId"]==self.private})).collect();
        self.sessions
            .retain(|id, _| tabs.iter().any(|t| t["id"] == *id));
        if !tabs.iter().any(|t| t["id"] == self.active) {
            if self.pipe.as_ref().is_some_and(|p| p.cast.is_some()) {
                let _ = self.end_cast();
            }
            self.active = tabs
                .first()
                .and_then(|x| x["id"].as_str())
                .unwrap_or("")
                .to_string()
        }
        if !self.private.is_empty() && !tabs.iter().any(|t| t["private"] == true) {
            let id = std::mem::take(&mut self.private);
            let _ = self.root(
                "Target.disposeBrowserContext",
                json!({"browserContextId":id}),
            );
        }
        Ok(tabs)
    }
    fn metrics(&mut self, s: &str) -> R<V> {
        self.call(s,"Emulation.setDeviceMetricsOverride",json!({"width":self.width,"height":self.height,"mobile":self.mobile,"deviceScaleFactor":1}))
    }
    fn session(&mut self) -> R<String> {
        if self.active.is_empty() {
            return Err("请先打开网页".into());
        }
        if let Some(s) = self.sessions.get(&self.active) {
            return Ok(s.clone());
        }
        let reply = self.root(
            "Target.attachToTarget",
            json!({"targetId":self.active,"flatten":true}),
        )?;
        let s = field(&reply, "sessionId")?.to_owned();
        self.metrics(&s)?;
        self.sessions.insert(self.active.clone(), s.clone());
        Ok(s)
    }
    pub fn run(&mut self, v: &V) -> R<V> {
        let op = field(v, "op")?;
        if self
            .pipe
            .as_mut()
            .is_some_and(|p| p.dead || p.child.try_wait().ok().flatten().is_some())
        {
            *self = Self::new()
        }
        if matches!(op, "files" | "reuse" | "upload" | "readFile" | "removeFile") {
            return studio::files(v);
        }
        if op == "stop" {
            return self.end_cast();
        }
        if let Some(c) = self.pipe.as_mut().and_then(|p| p.cast.as_mut()) {
            if matches!(
                op,
                "new" | "switch" | "close" | "sleep" | "viewport" | "incognito" | "record"
            ) {
                return Err("请先结束当前标签的录制".into());
            }
            if matches!(
                op,
                "navigate"
                    | "back"
                    | "forward"
                    | "reload"
                    | "move"
                    | "click"
                    | "type"
                    | "key"
                    | "scroll"
                    | "activate"
                    | "attach"
                    | "drop"
            ) {
                c.event(op, v)
            }
        }
        if op == "retryEngine" {
            crate::engine::start();
            return Ok(crate::engine::status());
        }
        if op == "sleep" {
            *self = Self::new();
            return Ok(json!({}));
        }
        if op == "state" || op == "tabs" {
            let tabs = if self.pipe.is_some() {
                self.tabs()?
            } else {
                vec![]
            };
            return Ok(
                json!({"recording":self.status(),"downloads":self.downloads,"engine":crate::engine::status(),"tabs":tabs,"active":self.active,"width":self.width,"height":self.height,"mobile":self.mobile}),
            );
        }
        if op == "viewport" {
            self.width = number(v, "width")?.clamp(240, 2560);
            self.height = number(v, "height")?.clamp(240, 2048);
            self.mobile = v["mobile"] == true;
            for s in self.sessions.values().cloned().collect::<Vec<_>>() {
                self.metrics(&s)?;
            }
            return Ok(json!({}));
        }
        if op == "new" || op == "navigate" {
            url(v)?;
        }
        if self.pipe.is_none() {
            if !matches!(op, "new" | "navigate" | "incognito") {
                return Err("请先打开网页".into());
            }
            self.pipe = Some(Pipe::launch()?);
            self.root("Browser.setDownloadBehavior", json!({"behavior":"deny"}))?;
            self.tabs()?;
            if op == "new" && !self.active.is_empty() {
                let s = self.session()?;
                self.call(&s, "Page.navigate", json!({"url":url(v)?}))?;
                self.last = Instant::now();
                return Ok(json!({}));
            }
        }
        if op != "frame" {
            self.last = Instant::now()
        }
        let tabs = self.tabs()?;
        if matches!(op, "new" | "incognito") || (op == "navigate" && self.active.is_empty()) {
            if tabs.len() >= 32 {
                return Err("请先关闭部分标签".into());
            }
            let mut p =
                json!({"url":if op=="incognito"&&v["url"].is_null(){"about:blank"}else{url(v)?}});
            if op == "incognito" {
                if self.private.is_empty() {
                    self.private = field(
                        &self.root(
                            "Target.createBrowserContext",
                            json!({"disposeOnDetach":true}),
                        )?,
                        "browserContextId",
                    )?
                    .to_string()
                }
                p["browserContextId"] = json!(self.private);
            }
            self.active = field(&self.root("Target.createTarget", p)?, "targetId")?.to_string();
            self.session()?;
            return Ok(json!({}));
        }
        if op == "switch" || op == "close" {
            let id = field(v, "id")?;
            if !tabs.iter().any(|x| x["id"] == id) {
                return Err("标签已关闭".into());
            }
            if op == "close" {
                self.root("Target.closeTarget", json!({"targetId":id}))?;
                self.tabs()?;
            } else {
                self.root("Target.activateTarget", json!({"targetId":id}))?;
                self.active = id.to_owned();
                self.session()?;
            }
            return Ok(json!({}));
        }
        let s = self.session()?;
        if matches!(op, "record" | "downloads")
            && tabs
                .iter()
                .any(|t| t["id"] == self.active && t["private"] == true)
        {
            return Err("请在普通标签中操作".into());
        }
        match op {
            "record" | "pause" | "resume" | "downloads" | "attach" | "drop" | "png" => {
                return self.studio(&s, op, v)
            }
            "frame" => {
                let frame = self.call(
                    &s,
                    "Page.captureScreenshot",
                    json!({"format":"jpeg","quality":75,"captureBeyondViewport":false}),
                )?;
                let t = tabs
                    .iter()
                    .find(|t| t["id"] == self.active)
                    .ok_or("标签已关闭")?;
                // Do not transmit a duplicate JPEG while the page is static.
                let mut hash = DefaultHasher::new();
                self.active.hash(&mut hash);
                frame["data"].as_str().ok_or("缺少画面")?.hash(&mut hash);
                let stamp = format!("{:016x}", hash.finish());
                let image = if v["stamp"] == stamp {
                    V::Null
                } else {
                    frame["data"].clone()
                };
                return Ok(
                    json!({"stamp":stamp,"image":image,"width":self.width,"height":self.height,"url":t["url"],"title":t["title"],"id":self.active,"private":t["private"]}),
                );
            }
            "navigate" => {
                self.call(&s, "Page.navigate", json!({"url":url(v)?}))?;
            }
            "reload" => {
                self.call(&s, "Page.reload", json!({}))?;
            }
            "back" | "forward" => {
                let h = self.call(&s, "Page.getNavigationHistory", json!({}))?;
                let index = number(&h, "currentIndex")? + if op == "back" { -1 } else { 1 };
                if index >= 0 {
                    if let Some(id) = h["entries"][index as usize]["id"].as_i64() {
                        self.call(&s, "Page.navigateToHistoryEntry", json!({"entryId":id}))?;
                    }
                }
            }
            "move" | "scroll" | "click" => {
                let mut p = json!({"x":number(v,"x")?,"y":number(v,"y")?,"type":"mouseMoved"});
                if op == "scroll" {
                    p["type"] = json!("mouseWheel");
                    p["deltaX"] = json!(number(v, "dx")?);
                    p["deltaY"] = json!(number(v, "dy")?);
                }
                if op == "click" {
                    if self
                        .pipe
                        .as_ref()
                        .is_some_and(|p| p.cast.as_ref().is_some_and(|c| !c.paused))
                    {
                        self.call(&s, "Input.dispatchMouseEvent", p.clone())?;
                        thread::sleep(Duration::from_millis(95));
                    }
                    p["type"] = json!("mousePressed");
                    p["button"] = json!("left");
                    p["clickCount"] = json!(1);
                    self.call(&s, "Input.dispatchMouseEvent", p.clone())?;
                    p["type"] = json!("mouseReleased");
                }
                self.call(&s, "Input.dispatchMouseEvent", p)?;
            }
            "type" => {
                let text = field(v, "text")?;
                if self
                    .pipe
                    .as_ref()
                    .is_some_and(|p| p.cast.as_ref().is_some_and(|c| !c.paused && c.typing))
                    && text.len() <= 80
                {
                    for ch in text.chars() {
                        self.call(&s, "Input.insertText", json!({"text":ch.to_string()}))?;
                        thread::sleep(Duration::from_millis(32));
                    }
                } else {
                    self.call(&s, "Input.insertText", json!({"text":text}))?;
                }
            }
            "key" => {
                let k = field(v, "key")?;
                let code = match k {
                    "Enter" => 13,
                    "Tab" => 9,
                    "Escape" => 27,
                    "Backspace" => 8,
                    "Delete" => 46,
                    "ArrowUp" => 38,
                    "ArrowDown" => 40,
                    "ArrowLeft" => 37,
                    "ArrowRight" => 39,
                    "Home" => 36,
                    "End" => 35,
                    "PageUp" => 33,
                    "PageDown" => 34,
                    " " => 32,
                    _ => 0,
                };
                for ty in ["keyDown", "keyUp"] {
                    self.call(&s,"Input.dispatchKeyEvent",json!({"type":ty,"key":k,"windowsVirtualKeyCode":code,"text":if k=="Enter"&&ty=="keyDown"{"\r"}else{""}}))?;
                }
            }
            "text" | "find" => {
                let expr = if op == "text" {
                    "(document.body?.innerText || '').slice(0,100000)".to_string()
                } else {
                    format!(
                        "String(window.find({},false,false,true))",
                        json!(field(v, "text")?)
                    )
                };
                let out = self.call(
                    &s,
                    "Runtime.evaluate",
                    json!({"expression":expr,"returnByValue":true,"timeout":2000}),
                )?;
                return Ok(json!({"text":out["result"]["value"]}));
            }
            "snapshot" => {
                let ax = self.call(&s, "Accessibility.getFullAXTree", json!({}))?;
                let nodes:Vec<_>=ax["nodes"].as_array().ok_or("读取失败")?.iter().filter(|n|n["ignored"]==false&&n["name"]["value"].as_str().is_some_and(|n|!n.is_empty())).take(500).map(|n|json!({"role":n["role"]["value"],"name":n["name"]["value"].as_str().unwrap_or("").chars().take(256).collect::<String>(),"ref":n["backendDOMNodeId"]})).collect();
                return Ok(json!({"nodes":nodes}));
            }
            "activate" => {
                let id = v["ref"].as_u64().ok_or("缺少元素编号")?;
                self.call(
                    &s,
                    "DOM.scrollIntoViewIfNeeded",
                    json!({"backendNodeId":id}),
                )?;
                let model = self.call(&s, "DOM.getBoxModel", json!({"backendNodeId":id}))?;
                let q = &model["model"]["border"];
                let center =
                    |i: usize| (q[i].as_f64().unwrap_or(0.) + q[i + 4].as_f64().unwrap_or(0.)) / 2.;
                return self.run(&json!({"op":"click","x":center(0),"y":center(1)}));
            }
            _ => return Err("未知操作".into()),
        }
        Ok(json!({}))
    }
}
