use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

static START: OnceLock<Instant> = OnceLock::new();

pub fn now_ns() -> u64 {
    let start = START.get_or_init(Instant::now);
    start.elapsed().as_nanos().min(u64::MAX as u128) as u64
}

pub fn sleep_ms(ms: u64) {
    std::thread::sleep(Duration::from_millis(ms));
}

pub fn pid() -> u32 {
    std::process::id()
}

pub fn env_var(name: &str) -> Option<String> {
    std::env::var(name).ok()
}

pub fn out(data: &str) {
    let _ = std::io::stdout().write_all(data.as_bytes());
}

pub fn err(data: &str) {
    let _ = std::io::stderr().write_all(data.as_bytes());
}

pub fn trace(msg: &str) {
    out("[crimson] ");
    out(msg);
    out("\n");
}

pub fn trace_fmt(args: std::fmt::Arguments) {
    trace(&args.to_string());
}

pub fn err_fmt(args: std::fmt::Arguments) {
    err(&args.to_string());
}

pub fn read_file(path: &Path) -> Option<Vec<u8>> {
    fs::read(path).ok()
}

pub fn read_text(path: &Path) -> Option<String> {
    fs::read_to_string(path).ok()
}

pub fn write_file(path: &Path, data: &[u8]) -> bool {
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    fs::write(path, data).is_ok()
}

pub fn path_exists(path: &Path) -> bool {
    path.exists()
}

pub fn join(a: &str, b: &str) -> PathBuf {
    PathBuf::from(a).join(b)
}

pub fn remove_file(path: &Path) {
    let _ = fs::remove_file(path);
}

pub fn open_uri(uri: &str) -> bool {
    if uri.is_empty() {
        return false;
    }
    let program = if cfg!(target_os = "macos") {
        "open"
    } else if cfg!(target_os = "windows") {
        "cmd"
    } else {
        "xdg-open"
    };
    let mut cmd = std::process::Command::new(program);
    if cfg!(target_os = "windows") {
        cmd.arg("/C").arg("start").arg("").arg(uri);
    } else {
        cmd.arg(uri);
    }
    cmd.stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    cmd.spawn().is_ok()
}
