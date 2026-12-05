use std::{fs, io, path::Path, time::{SystemTime, UNIX_EPOCH}};
pub const ROOT: &str = "/data/adb/rootguard";
pub fn now_ms() -> u128 { SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis() }
pub fn valid_package(s: &str) -> bool {
    if s.len() > 255 || s.is_empty() { return false; }
    let mut parts = s.split('.');
    let first = match parts.next() { Some(x) => x, None => return false };
    let valid = |p: &str, first_char: bool| {
        let mut it = p.chars();
        match it.next() {
            Some(c) if if first_char { c.is_ascii_alphabetic() } else { c.is_ascii_alphanumeric() || c == '_' } => {},
            _ => return false
        }
        it.all(|c| c.is_ascii_alphanumeric() || c == '_')
    };
    valid(first, true) && parts.all(|p| !p.is_empty() && valid(p, false))
}
pub fn ensure_dir() -> io::Result<()> { fs::create_dir_all(ROOT) }
pub fn log_line(event: &str, detail: &str) {
    let _ = ensure_dir();
    let path = Path::new(ROOT).join("events.jsonl");
    let row = serde_json::json!({"ts_ms":now_ms(),"event":event,"detail":detail});
    use std::io::Write;
    if let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(f, "{}", row);
    }
}
