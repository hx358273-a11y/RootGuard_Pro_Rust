use serde::{Deserialize, Serialize};
use std::{fs, path::Path};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Config {
    pub enabled: u8,
    pub mode: String,
    pub scan_interval: u64,
    pub grace_ms: u64,
    #[serde(default)]
    pub extra_exempt: Vec<String>,
}
impl Default for Config {
    fn default() -> Self {
        Self { enabled: 1, mode: "monitor".into(), scan_interval: 3, grace_ms: 1500, extra_exempt: vec![] }
    }
}
impl Config {
    pub fn load(path: &Path) -> Self {
        let parsed = fs::read_to_string(path).ok().and_then(|s| serde_json::from_str::<Config>(&s).ok());
        let mut c = parsed.unwrap_or_default();
        if c.enabled > 1 { c.enabled = 1; }
        if !["monitor", "isolate", "uninstall"].contains(&c.mode.as_str()) { c.mode = "monitor".into(); }
        c.scan_interval = c.scan_interval.clamp(1, 60);
        c.grace_ms = c.grace_ms.clamp(500, 10000);
        c.extra_exempt.retain(|p| crate::util::valid_package(p));
        // Enforcement modes are intentionally downgraded in this preview.
        c.mode = "monitor".into();
        c
    }
}
