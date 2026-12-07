use crate::util::{self, valid_package, ROOT};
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
    /// UI / installer language: "auto" | "en" | "zh-TW" | "zh-CN".
    pub lang: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            enabled: 1,
            mode: "monitor".into(),
            scan_interval: 3,
            grace_ms: 1500,
            extra_exempt: vec![],
            lang: "auto".into(),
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
        // Fail-open: only the exact value "uninstall" enables enforcement.
        // Anything else (missing, typo, future value) stays monitor-only.
        c.mode = match c.mode.as_str() {
            "uninstall" => "uninstall".into(),
            _ => "monitor".into(),
        };
        // Unknown / missing language falls back to "auto" (the WebUI then
        // follows navigator.language; the installer normally writes an
        // explicit en / zh-TW / zh-CN value).
        c.lang = match c.lang.as_str() {
            "en" => "en".into(),
            "zh-TW" | "zh_TW" | "zh-Hant" | "zh-Hant-TW" => "zh-TW".into(),
            "zh-CN" | "zh_CN" | "zh-Hans" | "zh-Hans-CN" => "zh-CN".into(),
            _ => "auto".into(),
        };
        c
    }

    pub fn save(&self) -> std::io::Result<()> {
        util::ensure_dir()?;
        let text = serde_json::to_string_pretty(self).unwrap_or_default();
        util::atomic_write(&Self::path(), &(text + "\n"))
    }
}
