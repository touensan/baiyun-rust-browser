// Download only the release fixed at build time. The web API cannot set a URL or a path.
use serde_json::{json, Value};
use std::{
    env, fs, io,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::Mutex,
    thread,
};

const VERSION: &str = "159.0.8154.112";
const EXPECTED: &str = "698e182d4e1144476a76e1453057a7cd8b4a5532270ff8813942df620b02a802";
const SIZE: u64 = 131970436;
const BIN: &str = "chrome-headless-shell-linux64/chrome-headless-shell";
type Result<T> = std::result::Result<T, String>;
enum State {
    Idle,
    Installing,
    Ready(PathBuf),
    Failed(String),
}
static STATE: Mutex<State> = Mutex::new(State::Idle);

fn executable(p: &Path) -> bool {
    p.is_absolute()
        && p.metadata()
            .is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}
fn local() -> Result<Option<PathBuf>> {
    if let Some(value) = env::var_os("BROWSER_EXECUTABLE") {
        let p = PathBuf::from(value);
        if !executable(&p) {
            return Err("BROWSER_EXECUTABLE 必须指向可执行的绝对路径".into());
        }
        return Ok(Some(p));
    }
    Ok([
        "/usr/bin/chromium",
        "/usr/bin/chromium-browser",
        "/usr/bin/google-chrome-stable",
        "/usr/bin/google-chrome",
        "/opt/google/chrome/chrome",
    ]
    .into_iter()
    .map(PathBuf::from)
    .find(|p| executable(p)))
}
fn utility(name: &str) -> Result<Command> {
    let p = ["/usr/bin", "/bin"]
        .into_iter()
        .map(|dir| Path::new(dir).join(name))
        .find(|p| executable(p))
        .ok_or_else(|| format!("自动安装需要 {name}，请安装后重试"))?;
    let mut c = Command::new(p);
    c.env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("LC_ALL", "C")
        .stdin(Stdio::null())
        .stderr(Stdio::null());
    Ok(c)
}
fn files(e: io::Error) -> String {
    format!(
        "无法写入内核目录，请检查 DATA_DIR 权限和磁盘空间（{}）",
        e.kind()
    )
}
pub fn space(dir: &Path, flag: &str, needed: u64) -> Result<()> {
    let out = utility("df")?.arg(flag).arg(dir).output().map_err(files)?;
    let line = String::from_utf8_lossy(&out.stdout);
    let mut fields = line.lines().last().unwrap_or("").split_whitespace();
    let total = fields
        .nth(1)
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or_default();
    let free = fields
        .nth(1)
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or_default();
    if !out.status.success()
        || free.saturating_sub(needed) <= total / 10
        || (flag == "-Pk" && free.saturating_sub(needed) < 20 * 1024 * 1024)
    {
        return Err(
            "磁盘或 inode 余量不足。安装后需保留 20 GiB 且超过 10% 可用空间和 inode".into(),
        );
    }
    Ok(())
}
fn verified(archive: &Path) -> Result<bool> {
    if fs::metadata(archive).map_err(files)?.len() != SIZE {
        return Ok(false);
    }
    let out = utility("sha256sum")?
        .stdin(fs::File::open(archive).map_err(files)?)
        .output()
        .map_err(files)?;
    Ok(out.status.success()
        && String::from_utf8_lossy(&out.stdout)
            .split_whitespace()
            .next()
            == Some(EXPECTED))
}
fn install() -> Result<PathBuf> {
    if let Some(path) = local()? {
        return Ok(path);
    }
    if !cfg!(all(target_os = "linux", target_arch = "x86_64")) {
        return Err("仅 Linux x86_64 支持自动安装内核".into());
    }
    let dir = PathBuf::from(env::var_os("DATA_DIR").ok_or("请配置 DATA_DIR")?)
        .canonicalize()
        .map_err(files)?;
    let live = dir.join(format!("chrome-{VERSION}"));
    let exe = live.join(BIN);
    if executable(&exe) {
        return Ok(exe);
    }
    if live.exists() {
        return Err("内核目录不完整，请检查后将该版本目录移出 DATA_DIR 并重试".into());
    }
    let _lock = fs::OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(false)
        .open(dir.join(".engine.lock"))
        .map_err(files)?;
    _lock
        .try_lock()
        .map_err(|_| "另一实例正在安装内核，请稍后重试")?;
    if executable(&exe) {
        return Ok(exe);
    }
    let stage = dir.join(format!(".chrome-{VERSION}.partial"));
    if stage.exists() {
        fs::remove_dir_all(&stage).map_err(files)?
    }
    space(&dir, "-Pk", 512 * 1024)?;
    space(&dir, "-Pi", 350)?;
    let mut unzip = utility("unzip")?;
    let mut curl = utility("curl")?;
    let _ = utility("sha256sum")?;
    fs::create_dir(&stage).map_err(files)?;
    let result = (|| -> Result<PathBuf> {
        let archive = stage.join("engine.zip");
        let url=format!("https://storage.googleapis.com/chrome-for-testing-public/{VERSION}/linux64/chrome-headless-shell-linux64.zip");
        let ok = curl
            .args([
                "-q",
                "--proto",
                "=https",
                "--fail",
                "--silent",
                "--connect-timeout",
                "12",
                "--max-time",
                "300",
                "--retry",
                "1",
                "--max-filesize",
                &SIZE.to_string(),
                "--output",
            ])
            .arg(&archive)
            .arg(url)
            .status()
            .map_err(files)?;
        if !ok.success() {
            return Err(
                "内核下载失败，请检查 Google 官方下载源连接和 CA 证书，或安装系统 Chromium".into(),
            );
        }
        if !verified(&archive)? {
            return Err("内核 SHA-256 或文件大小不符，已停止安装".into());
        }
        space(&dir, "-Pk", 320 * 1024)?;
        if !unzip
            .args(["-qq", "-o"])
            .arg(&archive)
            .arg("-d")
            .arg(&stage)
            .status()
            .map_err(files)?
            .success()
        {
            return Err("内核解压失败".into());
        }
        fs::remove_file(archive).map_err(files)?;
        let file = stage.join(BIN);
        fs::set_permissions(&file, fs::Permissions::from_mode(0o700)).map_err(files)?;
        let run = Command::new(file)
            .env_clear()
            .env("HOME", &stage)
            .arg("--version")
            .output()
            .map_err(files)?;
        if !run.status.success() || !String::from_utf8_lossy(&run.stdout).contains(VERSION) {
            return Err("内核未通过版本检查，请检查系统动态库或安装系统 Chromium".into());
        }
        fs::rename(&stage, &live).map_err(files)?;
        Ok(exe)
    })();
    if result.is_err() {
        let _ = fs::remove_dir_all(&stage);
    }
    result
}
pub fn start() {
    let mut state = STATE.lock().unwrap();
    if matches!(*state, State::Ready(_) | State::Installing) {
        return;
    }
    *state = State::Installing;
    thread::spawn(|| {
        let result = install();
        *STATE.lock().unwrap() = match result {
            Ok(p) => State::Ready(p),
            Err(e) => {
                eprintln!("自动安装：{e}");
                State::Failed(e)
            }
        };
    });
}
pub fn path() -> Result<PathBuf> {
    match &*STATE.lock().unwrap() {
        State::Ready(p) => Ok(p.clone()),
        State::Failed(e) => Err(e.clone()),
        _ => Err("正在安装浏览器内核，请稍后重试".into()),
    }
}
pub fn status() -> Value {
    match &*STATE.lock().unwrap() {
        State::Ready(_) => json!({"state":"ready"}),
        State::Failed(e) => json!({"state":"failed","error":e}),
        _ => json!({"state":"installing"}),
    }
}
