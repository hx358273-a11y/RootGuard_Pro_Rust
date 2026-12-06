use crate::util::{valid_package, ROOT};
use serde::{Deserialize, Serialize};
use std::fs;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub enabled: u8,
    pub mode: String,
    pub scan_interval: u64,
    pub grace_ms: u64,
    pub extra_exempt: Vec<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            enabled: 1,
            mode: "monitor".into(),
            scan_interval: 3,
            grace_ms: 1500,
            extra_exempt: vec![],
        }
    }
}

impl Config {
    pub fn path() -> String {
        format!("{ROOT}/config.json")
    }

    pub fn load() -> Self {
        let mut c = fs::read_to_string(Self::path())
            .ok()
            .and_then(|s| serde_json::from_str::<Config>(&s).ok())
            .unwrap_or_default();
        if c.enabled > 1 {
            c.enabled = 1;
        }
        c.scan_interval = c.scan_interval.clamp(1, 60);
        c.grace_ms = c.grace_ms.clamp(500, 10000);
        c.extra_exempt.retain(|p| valid_package(p));
        // This build contains no enforcement code. Whatever "mode" the file
        // says, the effective mode is always monitor-only.
        c.mode = "monitor".into();
        c
    }
}
