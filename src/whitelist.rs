use crate::{
    config::Config,
    util::{self, valid_package, ROOT},
};
use serde::Serialize;
use serde_json::{json, Value};
use std::{
    collections::{HashMap, HashSet},
    fs,
    io::ErrorKind,
    path::Path,
};

pub const PACKAGES_LIST: &str = "/data/system/packages.list";

/// Known root-manager apps as (type, package). Managers legitimately hold root
/// (their WebUI spawns root shells under the manager's own UID), so they are
/// exempt - but ONLY when that manager type is actually installed
/// (ksu -> /data/adb/ksu, apatch -> /data/adb/ap, magisk -> /data/adb/magisk*).
/// This stops a look-alike app from getting a free pass by copying a package name.
/// More entries can be added in /data/adb/rootguard/known_managers.txt.
/// "com.sukisu.ultra" is an unverified guess; absent packages are ignored.
const BUILTIN_MANAGERS: [(&str, &str); 6] = [
    ("ksu", "me.weishu.kernelsu"),
    ("ksu", "com.sukisu.ultra"),
    ("ksu", "com.sukisu.nova"), // default manager package found inside the user's ksud
    ("apatch", "me.bmax.apatch"),
    ("apatch", "me.yuki.folk"), // FolkPatch, seen on a real device
    ("magisk", "com.topjohnwu.magisk"),
];

/// Multi-user UIDs are userId * 100000 + appId. Everything is keyed by appId.
pub fn appid(uid: u32) -> u32 {
    uid % 100000
}

#[derive(Serialize, Clone)]
pub struct ManagerStatus {
    pub name: &'static str,
    pub status: String,
}

#[derive(Default)]
pub struct Whitelist {
    /// appId -> installed packages (shared UID => several packages)
    pub installed: HashMap<u32, Vec<String>>,
    /// appId -> sources that authorise it ("magisk" / "apatch" / "custom")
    pub allowed: HashMap<u32, Vec<&'static str>>,
    /// appIds that are always exempt (root-manager apps, user extras)
    pub exempt_uids: HashSet<u32>,
    pub managers: Vec<ManagerStatus>,
    /// true only when every detected manager list was read successfully.
    /// When false, findings are reported as "unverified_root".
    pub complete: bool,
    pub errors: Vec<String>,
}

impl Whitelist {
    pub fn summary(&self) -> Value {
        json!({
            "complete": self.complete,
            "allowed_uids": self.allowed.len(),
            "installed_uids": self.installed.len(),
            "managers": self.managers,
            "errors": self.errors,
        })
    }
}

fn add(map: &mut HashMap<u32, Vec<&'static str>>, uid: u32, src: &'static str) {
    let v = map.entry(appid(uid)).or_default();
    if !v.contains(&src) {
        v.push(src);
    }
}

pub fn load(cfg: &Config) -> Whitelist {
    let mut w = Whitelist::default();
    let mut complete = true;
    let mut pkg_uid: HashMap<String, u32> = HashMap::new();

    // 1. installed packages: "<pkg> <uid> <debuggable> <dataDir> <seinfo> <gids>"
    match fs::read_to_string(PACKAGES_LIST) {
        Ok(content) => {
            for line in content.lines() {
                let mut it = line.split_whitespace();
                let (Some(name), Some(uid_s)) = (it.next(), it.next()) else {
                    continue;
                };
                let Ok(uid) = uid_s.parse::<u32>() else {
                    continue;
                };
                if !valid_package(name) {
                    continue;
                }
                let aid = appid(uid);
                w.installed.entry(aid).or_default().push(name.to_string());
                pkg_uid.insert(name.to_string(), aid);
            }
        }
        Err(e) => {
            w.errors.push(format!("packages.list: {e}"));
            complete = false;
        }
    }

    // Which root-manager families are installed on this device?
    let ksu_dir = Path::new("/data/adb/ksu").is_dir();
    let ap_dir = Path::new("/data/adb/ap").is_dir();
    let magisk_dir =
        Path::new("/data/adb/magisk.db").exists() || Path::new("/data/adb/magisk").is_dir();
    let present = |kind: &str| match kind {
        "ksu" => ksu_dir,
        "apatch" => ap_dir,
        "magisk" => magisk_dir,
        _ => false,
    };

    // 2. exempt root-manager apps: built-in list + known_managers.txt
    let mut managers: Vec<(String, String)> = BUILTIN_MANAGERS
        .iter()
        .map(|(k, p)| (k.to_string(), p.to_string()))
        .collect();
    managers.extend(read_known_managers(&mut w.errors));
    for (kind, pkg) in &managers {
        if present(kind) {
            if let Some(uid) = pkg_uid.get(pkg) {
                w.exempt_uids.insert(*uid);
            }
        }
    }
    // user-chosen extra exemptions apply unconditionally
    for n in &cfg.extra_exempt {
        if let Some(uid) = pkg_uid.get(n) {
            w.exempt_uids.insert(*uid);
        }
    }

    // 2b. APatch (and forks) record their manager package in a file, so the
    // manager is recognised even when its package name is not known above.
    if ap_dir {
        if let Ok(s) = fs::read_to_string("/data/adb/ap/manager_package") {
            let n = s.trim();
            if valid_package(n) {
                if let Some(uid) = pkg_uid.get(n) {
                    w.exempt_uids.insert(*uid);
                }
            }
        }
    }

    // 3. module custom whitelist (one package name per line, '#' comments)
    if let Ok(s) = fs::read_to_string(format!("{ROOT}/custom_whitelist.txt")) {
        for line in s.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
            if !valid_package(line) {
                w.errors.push(format!("custom whitelist: invalid name {line}"));
                continue;
            }
            if let Some(uid) = pkg_uid.get(line) {
                add(&mut w.allowed, *uid, "custom");
            }
        }
    }

    // 4. root-manager grant lists
    let mut detected = 0;

    if ap_dir {
        detected += 1;
        match read_apatch(&mut w.allowed, &pkg_uid) {
            Ok(n) => w.managers.push(ManagerStatus {
                name: "apatch",
                status: format!("ok ({n} grants)"),
            }),
            Err(e) => {
                complete = false;
                w.managers.push(ManagerStatus { name: "apatch", status: format!("error: {e}") });
            }
        }
    }

    if magisk_dir {
        detected += 1;
        match read_magisk(&mut w.allowed) {
            Ok(n) => w.managers.push(ManagerStatus {
                name: "magisk",
                status: format!("ok ({n} grants)"),
            }),
            Err(e) => {
                complete = false;
                w.managers.push(ManagerStatus { name: "magisk", status: format!("error: {e}") });
            }
        }
    }

    if ksu_dir {
        detected += 1;
        match read_ksu(&mut w.allowed) {
            Ok(n) => w.managers.push(ManagerStatus {
                name: "ksu",
                status: format!("ok ({n} grants)"),
            }),
            Err(e) => {
                // Unknown layout/version: do not guess. Use custom_whitelist.txt.
                complete = false;
                w.managers.push(ManagerStatus { name: "ksu", status: format!("error: {e}") });
            }
        }
    }

    if detected == 0 {
        complete = false;
        w.managers.push(ManagerStatus {
            name: "none",
            status: "no root manager directory found".into(),
        });
    }

    w.complete = complete;
    w
}

/// /data/adb/ap/package_config is CSV with header `pkg,exclude,allow,uid`.
fn read_apatch(
    allowed: &mut HashMap<u32, Vec<&'static str>>,
    pkg_uid: &HashMap<String, u32>,
) -> Result<usize, String> {
    let s = fs::read_to_string("/data/adb/ap/package_config").map_err(|e| e.to_string())?;
    let mut n = 0;
    for line in s.lines() {
        let f: Vec<&str> = line.trim().split(',').map(str::trim).collect();
        if f.len() < 4 || f[0] == "pkg" {
            continue;
        }
        if f[2] != "1" {
            continue;
        }
        let uid = f[3]
            .parse::<u32>()
            .ok()
            .or_else(|| pkg_uid.get(f[0]).copied());
        if let Some(u) = uid {
            add(allowed, u, "apatch");
            n += 1;
        }
    }
    Ok(n)
}

/// Magisk: `magisk --sqlite "SELECT uid FROM policies WHERE policy=2"`.
/// Output rows look like `uid=10123` (columns separated by '|'); unverified
/// across versions, so unparsable non-empty output is reported as an error.
fn read_magisk(allowed: &mut HashMap<u32, Vec<&'static str>>) -> Result<usize, String> {
    const Q1: &str =
        "SELECT uid FROM policies WHERE policy=2 AND (until=0 OR until>strftime('%s','now'))";
    const Q2: &str = "SELECT uid FROM policies WHERE policy=2";
    let bins = ["magisk", "/data/adb/magisk/magisk64", "/data/adb/magisk/magisk"];
    let mut last_err = String::from("magisk binary not found");
    for bin in bins {
        for q in [Q1, Q2] {
            match util::run_cmd(bin, &["--sqlite", q], 5000) {
                Ok(out) => {
                    let mut n = 0;
                    for tok in out.split(|c: char| c.is_whitespace() || c == '|') {
                        if let Some(v) = tok.strip_prefix("uid=") {
                            if let Ok(u) = v.parse::<u32>() {
                                add(allowed, u, "magisk");
                                n += 1;
                            }
                        }
                    }
                    if n == 0 && !out.trim().is_empty() {
                        return Err("unparsable --sqlite output".into());
                    }
                    return Ok(n);
                }
                Err(e) => {
                    last_err = format!("{bin}: {e}");
                    if e.kind() == ErrorKind::NotFound {
                        break;
                    }
                }
            }
        }
    }
    Err(last_err)
}

/// KernelSU / SukiSU `/data/adb/ksu/.allowlist`, binary little-endian.
/// Layout verified against a real v4 file (27448 bytes = 8 + 35 * 784):
///   header : u32 magic 0x7f4b5355, u32 file version (4)
///   entry  : 784 bytes each, starting at offset 8
///            +0   u32      entry version (4)
///            +4   char[256] package name (NUL padded)
///            +260 i32      current uid
///            +264 u8       allow_su (1 = root granted, 0 = excluded/denied)
/// Any other version or size is rejected instead of guessed.
fn read_ksu(allowed: &mut HashMap<u32, Vec<&'static str>>) -> Result<usize, String> {
    const MAGIC: u32 = 0x7f4b5355;
    const VERSION: u32 = 4;
    const ENTRY: usize = 784;
    let d = fs::read("/data/adb/ksu/.allowlist").map_err(|e| e.to_string())?;
    if d.len() < 8 {
        return Err("allowlist too short".into());
    }
    let rd = |o: usize| u32::from_le_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]]);
    if rd(0) != MAGIC {
        return Err("bad allowlist magic".into());
    }
    if rd(4) != VERSION {
        return Err(format!("unsupported allowlist version {} (parser knows {VERSION})", rd(4)));
    }
    let body = d.len() - 8;
    if body % ENTRY != 0 {
        return Err(format!("unexpected allowlist size {} (entry size {ENTRY})", d.len()));
    }
    let mut n = 0;
    for i in 0..body / ENTRY {
        let o = 8 + i * ENTRY;
        if rd(o) != VERSION {
            return Err(format!("entry {i}: unexpected entry version {}", rd(o)));
        }
        let uid = i32::from_le_bytes([d[o + 260], d[o + 261], d[o + 262], d[o + 263]]);
        let allow = d[o + 264];
        if allow > 1 {
            return Err(format!("entry {i}: invalid allow flag {allow}"));
        }
        if allow == 1 && uid >= 0 {
            add(allowed, uid as u32, "ksu");
            n += 1;
        }
    }
    Ok(n)
}

pub const MANAGER_KINDS: [&str; 3] = ["ksu", "apatch", "magisk"];

/// `/data/adb/rootguard/known_managers.txt`: one "<type> <package>" per line,
/// type = ksu | apatch | magisk, '#' starts a comment. Bad lines are reported
/// in `errors` and skipped.
pub fn read_known_managers(errors: &mut Vec<String>) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let Ok(s) = fs::read_to_string(format!("{ROOT}/known_managers.txt")) else {
        return out;
    };
    for line in s.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
        let mut it = line.split_whitespace();
        match (it.next(), it.next(), it.next()) {
            (Some(k), Some(p), None) if MANAGER_KINDS.contains(&k) && valid_package(p) => {
                out.push((k.to_string(), p.to_string()));
            }
            _ => errors.push(format!(
                "known_managers.txt: bad line: {}",
                line.chars().take(60).collect::<String>()
            )),
        }
    }
    out
}
