use super::*;
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use std::{
    fs::{self, File, OpenOptions},
    io::{Seek, SeekFrom},
    os::unix::fs::{DirBuilderExt, OpenOptionsExt},
    sync::mpsc::{sync_channel, SyncSender, TrySendError},
};

fn dir(kind: &str) -> R<PathBuf> {
    let root = PathBuf::from(env::var("DATA_DIR").map_err(|_| "缺少数据目录")?)
        .canonicalize()
        .map_err(io)?;
    let p = root.join(kind);
    if !p.exists() {
        fs::DirBuilder::new().mode(0o700).create(&p).map_err(io)?;
    }
    if !p.symlink_metadata().map_err(io)?.is_dir() {
        return Err("无效的隔离目录".into());
    }
    Ok(p)
}
fn safe(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 180
        && !name.starts_with('.')
        && !name.chars().any(|c| c.is_control() || "/\\".contains(c))
}
fn path(v: &V) -> R<PathBuf> {
    let name = field(v, "name")?;
    let kind = field(v, "kind")?;
    if !safe(name) || !matches!(kind, "uploads" | "downloads" | "recordings") {
        return Err("无效文件名或目录".into());
    }
    Ok(dir(kind)?.join(name))
}
fn offset(v: &V) -> R<u64> {
    v["offset"].as_u64().ok_or("缺少文件偏移".into())
}
fn ready(p: &std::path::Path) -> R<File> {
    let f = OpenOptions::new()
        .read(true)
        .custom_flags(0x20000 | 0x800)
        .open(p)
        .map_err(|_| "文件不存在")?;
    if !f.metadata().map_err(io)?.is_file() {
        return Err("仅支持普通文件".into());
    }
    Ok(f)
}
pub(super) fn files(v: &V) -> R<V> {
    match field(v, "op")? {
        "files" => {
            let mut list = vec![];
            for kind in ["uploads", "downloads", "recordings"] {
                for item in fs::read_dir(dir(kind)?).map_err(io)?.flatten() {
                    let name = item.file_name().to_string_lossy().to_string();
                    if safe(&name) && item.file_type().is_ok_and(|t| t.is_file()) {
                        list.push(json!({"name":name,"kind":kind,"size":item.metadata().map_err(io)?.len(),"partial":name.ends_with(".crdownload")}));
                    }
                }
            }
            Ok(json!({"files":list}))
        }
        "reuse" => {
            let name = field(v, "name")?;
            if !safe(name)
                || name.to_ascii_lowercase().ends_with(".crdownload")
                || v["confirmed"] != true
            {
                return Err("请核实已完成的下载文件并明确确认".into());
            }
            let mut src = ready(&dir("downloads")?.join(name))?;
            let before = src.metadata().map_err(io)?;
            let len = before.len();
            if len == 0 || len > 4u64 << 30 {
                return Err("仅支持非空且不超过 4 GiB 的文件".into());
            }
            let dest = dir("uploads")?;
            if dest.join(name).exists() {
                return Err("上传区已有同名文件".into());
            }
            crate::engine::space(&dest, "-Pk", len.div_ceil(1024) + 1024)?;
            let tmp = dest.join(format!(".reuse-{}", crate::token().map_err(io)?));
            let mut f = OpenOptions::new()
                .write(true)
                .create_new(true)
                .mode(0o600)
                .open(&tmp)
                .map_err(io)?;
            let result = (|| -> R<V> {
                let n =
                    std::io::copy(&mut Read::by_ref(&mut src).take(len + 1), &mut f).map_err(io)?;
                let after = src.metadata().map_err(io)?;
                if n != len
                    || after.len() != len
                    || before.modified().map_err(io)? != after.modified().map_err(io)?
                {
                    return Err("下载文件发生变化，请重试".into());
                }
                fs::hard_link(&tmp, dest.join(name)).map_err(io)?;
                Ok(json!({"name":name,"size":len,"kind":"uploads"}))
            })();
            let _ = fs::remove_file(tmp);
            result
        }
        "upload" => {
            let p = path(v)?;
            if field(v, "kind")? != "uploads" {
                return Err("只能写入上传区".into());
            }
            let bytes = B64.decode(field(v, "data")?).map_err(|_| "无效 Base64")?;
            let at = offset(v)?;
            if bytes.is_empty() || at > 4 * 1024 * 1024 * 1024u64 - bytes.len() as u64 {
                return Err("分片为空或超过 4 GiB".into());
            }
            let tmp = p.with_file_name(format!(".{}", field(v, "name")?));
            if p.exists() {
                return Err("文件已存在，请先移除或换名".into());
            }
            if at % (16 << 20) < 196608 {
                crate::engine::space(p.parent().unwrap(), "-Pk", 32768)?;
            }
            let mut f = OpenOptions::new()
                .append(true)
                .create(at == 0)
                .truncate(false)
                .mode(0o600)
                .custom_flags(0x20000 | 0x800)
                .open(&tmp)
                .map_err(io)?;
            if at == 0 {
                f.set_len(0).map_err(io)?;
            }
            if f.metadata().map_err(io)?.len() != at {
                return Err("分片偏移不匹配".into());
            }
            f.write_all(&bytes).map_err(io)?;
            if v["final"] == true {
                fs::rename(tmp, p).map_err(io)?;
            }
            Ok(json!({"offset":at+bytes.len() as u64}))
        }
        "readFile" => {
            let mut f = ready(&path(v)?)?;
            f.seek(SeekFrom::Start(offset(v)?)).map_err(io)?;
            let mut buf = vec![];
            f.take(131072).read_to_end(&mut buf).map_err(io)?;
            Ok(json!({"data":B64.encode(buf)}))
        }
        "removeFile" => {
            fs::remove_file(path(v)?).map_err(io)?;
            Ok(json!({}))
        }
        _ => Err("未知文件操作".into()),
    }
}

pub(super) struct Cast {
    pub session: String,
    script: String,
    pub paused: bool,
    pub typing: bool,
    start: Instant,
    elapsed: Duration,
    log: File,
    prefix: String,
    fps: u64,
    tx: Option<SyncSender<(u64, Vec<u8>)>>,
    worker: Option<thread::JoinHandle<bool>>,
    pub captured: u64,
    heartbeat: Instant,
    check: Instant,
    pub failed: bool,
}
impl Cast {
    fn time(&self) -> Duration {
        self.elapsed
            + if self.paused {
                Duration::ZERO
            } else {
                self.start.elapsed()
            }
    }
    pub fn maintenance(&mut self) -> bool {
        if self.failed || self.time().as_secs() >= 1800 {
            return false;
        }
        if self.check.elapsed().as_secs() >= 5 {
            self.check = Instant::now();
            if dir("recordings")
                .and_then(|d| crate::engine::space(&d, "-Pk", 65536))
                .is_err()
            {
                return false;
            }
        }
        if self.captured > 0 && !self.paused && self.heartbeat.elapsed().as_millis() > 500 {
            self.heartbeat = Instant::now();
            let at = (self.time().as_micros() * self.fps as u128 / 1000000) as u64;
            if let Err(TrySendError::Disconnected(_)) =
                self.tx.as_ref().unwrap().try_send((at, vec![]))
            {
                return false;
            }
        }
        true
    }
    pub fn status(&self) -> V {
        json!({"paused":self.paused,"ms":self.time().as_millis(),"frames":self.captured,"fps":self.fps,"name":self.prefix,"failed":self.failed})
    }
    pub fn event(&mut self, op: &str, v: &V) {
        if self.paused {
            return;
        }
        let mut item = json!({"ms":self.time().as_millis(),"op":op});
        for k in ["x", "y", "dx", "dy", "ref"] {
            if v[k].is_number() {
                item[k] = v[k].clone()
            }
        }
        if writeln!(self.log, "{item}").is_err() {
            self.failed = true;
        }
    }
    pub fn frame(&mut self, data: &str) {
        if self.paused {
            return;
        }
        if let Ok(bytes) = B64.decode(data) {
            let i = (self.time().as_micros() * self.fps as u128 / 1000000) as u64;
            match self.tx.as_ref().unwrap().try_send((i, bytes)) {
                Ok(()) => self.captured += 1,
                Err(TrySendError::Disconnected(_)) => self.failed = true,
                _ => (),
            }
        }
    }
    fn finish(&mut self) -> bool {
        if let Some(tx) = self.tx.take() {
            let end = (self.time().as_micros() * self.fps as u128 / 1000000) as u64;
            let _ = tx.send((end, vec![0]));
            drop(tx);
            return self.worker.take().unwrap().join().unwrap_or(false) && !self.failed;
        }
        false
    }
}
impl Drop for Cast {
    fn drop(&mut self) {
        self.finish();
    }
}

// Only the encoder owns the video pipe. Timestamp gaps preserve static intervals.
fn encoder(
    prefix: &str,
    w: i64,
    h: i64,
    fps: u64,
    mask: &str,
) -> R<(SyncSender<(u64, Vec<u8>)>, thread::JoinHandle<bool>)> {
    let out = dir("recordings")?;
    crate::engine::space(&out, "-Pk", 262144)?;
    let mut filter = format!("scale={w}:{h}:flags=fast_bilinear,setsar=1");
    if !mask.is_empty() {
        for rect in mask.split(';').take(9) {
            let a = rect
                .split(',')
                .map(|x| x.trim().parse::<u32>())
                .collect::<Result<Vec<_>, _>>()
                .map_err(|_| "遮挡格式为 x,y,宽,高")?;
            if a.len() != 4
                || a[2] == 0
                || a[3] == 0
                || a.iter().any(|&x| x > 4096)
                || a[0] + a[2] > w as u32
                || a[1] + a[3] > h as u32
                || mask.split(';').count() > 8
            {
                return Err("遮挡区域越界或超过 8 个".into());
            }
            filter += &format!(",drawbox={}:{}:{}:{}:black:fill", a[0], a[1], a[2], a[3]);
        }
    }
    let tmp = out.join(format!(".{prefix}.mp4"));
    let dest = out.join(format!("{prefix}.mp4"));
    let mut child = Command::new("/usr/bin/ffmpeg")
        .env_clear()
        .args([
            "-nostdin",
            "-loglevel",
            "error",
            "-f",
            "image2pipe",
            "-framerate",
            &fps.to_string(),
            "-vcodec",
            "mjpeg",
            "-threads",
            "2",
            "-i",
            "pipe:0",
            "-an",
            "-filter_threads",
            "2",
            "-vf",
            &filter,
            "-c:v",
            "libx264",
            "-threads",
            "4",
            "-preset",
            "ultrafast",
            "-pix_fmt",
            "yuv420p",
            "-b:v",
            "15M",
            "-maxrate",
            "15M",
            "-bufsize",
            "30M",
            "-movflags",
            "+frag_keyframe+empty_moov",
            "-g",
            &(fps * 2).to_string(),
        ])
        .arg(&tmp)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| "录制需要 /usr/bin/ffmpeg 和 libx264")?;
    let mut stdin = child.stdin.take().unwrap();
    let (tx, rx) = sync_channel::<(u64, Vec<u8>)>(4);
    Ok((
        tx,
        thread::spawn(move || {
            let mut prev = Vec::new();
            let mut count = 0;
            let result = (|| -> std::io::Result<()> {
                for (at, data) in rx {
                    if prev.is_empty() && data.len() <= 1 {
                        break;
                    }
                    while count < at {
                        stdin.write_all(if prev.is_empty() { &data } else { &prev })?;
                        count += 1;
                    }
                    if data.is_empty() {
                        continue;
                    }
                    if data.len() == 1 {
                        if count == 0 {
                            stdin.write_all(&prev)?;
                            count += 1;
                        }
                        break;
                    }
                    prev = data;
                }
                Ok(())
            })();
            drop(stdin);
            let ok = child.wait().is_ok_and(|s| s.success()) && result.is_ok() && count > 0;
            if ok {
                fs::rename(&tmp, dest).is_ok()
            } else {
                let _ = fs::remove_file(tmp);
                false
            }
        }),
    ))
}
const GUIDE: &str = include_str!("../web/guide.js");
impl Browser {
    pub(super) fn studio(&mut self, s: &str, op: &str, v: &V) -> R<V> {
        match op {
            "png" => {
                let out = self.call(
                    s,
                    "Page.captureScreenshot",
                    json!({"format":"png","captureBeyondViewport":false}),
                )?;
                Ok(json!({"image":out["data"]}))
            }
            "downloads" => {
                let on = v["enabled"].as_bool().ok_or("缺少 enabled")?;
                let p = dir("downloads")?;
                if on {
                    crate::engine::space(&p, "-Pk", 262144)?;
                }
                self.root(
                    "Browser.setDownloadBehavior",
                    if on {
                        json!({"behavior":"allow","downloadPath":p})
                    } else {
                        json!({"behavior":"deny"})
                    },
                )?;
                self.downloads = on;
                Ok(json!({"enabled":on}))
            }
            "attach" | "drop" => {
                let name = field(v, "name")?;
                if !safe(name) {
                    return Err("无效文件名".into());
                }
                let p = dir("uploads")?.join(name);
                ready(&p)?;
                if op == "attach" {
                    let index = v["index"].as_u64().ok_or("缺少文件框序号")?;
                    let tree = self.call(s, "Page.getFrameTree", json!({}))?;
                    let world=self.call(s,"Page.createIsolatedWorld",json!({"frameId":tree["frameTree"]["frame"]["id"],"worldName":"BaiyunFilePicker"}))?;
                    // Preserve top-level numbering. Only traverse frames visible under same-origin policy.
                    let query = r#"(()=>{const docs=[document],inputs=[];for(const doc of docs){
                      inputs.push(...doc.querySelectorAll('input[type=file]'));
                      for(const frame of doc.querySelectorAll('iframe,frame')){
                        const child=frame.contentDocument;if(child&&docs.length<128)docs.push(child)
                      }
                    }return inputs[INDEX]})()"#
                        .replace("INDEX", &index.to_string());
                    let found=self.call(s,"Runtime.evaluate",json!({"contextId":world["executionContextId"],"expression":query,"timeout":2000}))?;
                    let id = found["result"]["objectId"]
                        .as_str()
                        .filter(|_| found["result"]["subtype"] == "node")
                        .ok_or("未找到文件框，先检查弹窗是否打开。仅支持同源页面，序号从 0 开始")?;
                    let sent = self.call(
                        s,
                        "DOM.setFileInputFiles",
                        json!({"objectId":id,"files":[p]}),
                    );
                    let _ = self.call(s, "Runtime.releaseObject", json!({"objectId":id}));
                    sent?;
                } else {
                    let x = number(v, "x")?;
                    let y = number(v, "y")?;
                    for ty in ["dragEnter", "dragOver", "drop"] {
                        self.call(s,"Input.dispatchDragEvent",json!({"type":ty,"x":x,"y":y,"data":{"items":[],"files":[p],"dragOperationsMask":1}}))?;
                    }
                }
                Ok(json!({}))
            }
            "record" => {
                let fps = v["fps"]
                    .as_u64()
                    .filter(|x| matches!(x, 30 | 60))
                    .ok_or("请选择 30 或 60 FPS")?;
                if self.width % 2 != 0 || self.height % 2 != 0 || self.mobile {
                    return Err("请先设置偶数宽高的桌面视口".into());
                }
                let flag = |name: &str| -> R<bool> {
                    match v.get(name) {
                        None => Ok(true),
                        Some(x) => x.as_bool().ok_or_else(|| format!("{name} 需要布尔值")),
                    }
                };
                let typing = flag("typing")?;
                let guide=GUIDE.replace("/*OPTIONS*/{}", &json!({"pointer":flag("pointer")?,"ripple":flag("ripple")?,"highlight":flag("highlight")?}).to_string());
                let prefix = format!("tutorial-{}", &crate::token().map_err(io)?[..12]);

                let (tx, worker) = encoder(
                    &prefix,
                    self.width,
                    self.height,
                    fps,
                    v["mask"].as_str().unwrap_or(""),
                )?;
                let log =
                    File::create(dir("recordings")?.join(format!("{prefix}.jsonl"))).map_err(io)?;
                let a = self.call(
                    s,
                    "Page.addScriptToEvaluateOnNewDocument",
                    json!({"source":guide,"worldName":"BaiyunGuide","runImmediately":true}),
                )?;
                let script = field(&a, "identifier")?.to_owned();
                let mut c = Cast {
                    session: s.into(),
                    script,
                    paused: false,
                    typing,
                    start: Instant::now(),
                    elapsed: Duration::ZERO,
                    log,
                    prefix,
                    fps,
                    tx: Some(tx),
                    worker: Some(worker),
                    failed: false,
                    captured: 0,
                    heartbeat: Instant::now(),
                    check: Instant::now(),
                };
                c.event("record", &V::Null);
                self.pipe.as_mut().unwrap().cast = Some(c);
                if let Err(e)=self.call(s,"Page.startScreencast",json!({"format":"jpeg","quality":95,"everyNthFrame":1,"maxWidth":self.width,"maxHeight":self.height})){
 let _=self.end_cast();return Err(e)
 }
                Ok(self.status())
            }
            "pause" | "resume" => {
                let c = self
                    .pipe
                    .as_mut()
                    .unwrap()
                    .cast
                    .as_mut()
                    .ok_or("没有录制任务")?;
                if op == "pause" && !c.paused {
                    c.event(op, v);
                    c.elapsed = c.time();
                    c.paused = true
                } else if op == "resume" && c.paused {
                    c.start = Instant::now();
                    c.paused = false;
                    c.event(op, v)
                } else {
                    return Err("录制状态不匹配".into());
                }
                if op == "resume" {
                    self.call(s, "Page.stopScreencast", json!({}))?;
                    self.call(s,"Page.startScreencast",json!({"format":"jpeg","quality":95,"everyNthFrame":1,"maxWidth":self.width,"maxHeight":self.height}))?;
                }
                Ok(self.status())
            }
            _ => Err("未知录制操作".into()),
        }
    }
    pub(crate) fn status(&self) -> V {
        self.pipe
            .as_ref()
            .and_then(|p| p.cast.as_ref())
            .map(Cast::status)
            .unwrap_or(V::Null)
    }
    pub(super) fn end_cast(&mut self) -> R<V> {
        let mut c = self
            .pipe
            .as_mut()
            .and_then(|p| p.cast.take())
            .ok_or("没有录制任务")?;
        let s = &c.session;
        let _ = self.call(s, "Page.stopScreencast", json!({}));
        let _ = self.call(
            s,
            "Page.removeScriptToEvaluateOnNewDocument",
            json!({"identifier":c.script}),
        );
        let _ = self.call(
            s,
            "Runtime.evaluate",
            json!({"expression":"window.dispatchEvent(new Event('baiyun-guide-off'))"}),
        );
        c.event("stop", &V::Null);
        let status = c.status();
        if !c.finish() {
            return Err("录制失败，请检查 FFmpeg、磁盘和页面状态".into());
        }
        Ok(status)
    }
}
