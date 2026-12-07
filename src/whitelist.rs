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

/// Magisk's manager package is fixed by the official app, and Magisk is the
/// only supported manager that ships no daemon binary we could inspect.
const MAGISK_MANAGER: &str = "com.topjohnwu.magisk";

/// A root-manager app detected from the manager's own daemon binary instead
/// of a hard-coded package list. Detection only succeeds when the manager
/// family is really installed (/data/adb/ksu or /data/adb/ap) AND the package
/// name is embedded in that daemon, so a look-alike app cannot become the
/// manager by simply copying a package name.
#[derive(Clone, Debug)]
pub struct DetectedManager {
    pub kind: &'static str,
    pub package: String,
    pub brand: String,
}

/// Multi-user UIDs are userId * 100000 + appId. Everything is keyed by appId.
pub fn appid(uid: u32) -> u32 {
    uid % 100000
}

fn find_from(hay: &[u8], needle: &[u8], from: usize) -> Option<usize> {
    if from >= hay.len() || needle.is_empty() {
        return None;
    }
    hay[from..].windows(needle.len()).position(|w| w == needle).map(|p| p + from)
}

fn contains(hay: &[u8], needle: &[u8]) -> bool {
    find_from(hay, needle, 0).is_some()
}

/// Package part before a ".ui.MainActivity" component string.
fn package_before(data: &[u8], end: usize) -> Option<String> {
    let mut start = end;
    while start > 0 {
        let b = data[start - 1];
        if b.is_ascii_alphanumeric() || b == b'.' || b == b'_' {
            start -= 1;
        } else {
            break;
        }
    }
    if end - start < 5 || end - start > 128 {
        return None;
    }
    let s = std::str::from_utf8(&data[start..end]).ok()?;
    if valid_package(s) {
        Some(s.to_string())
    } else {
        None
    }
}

/// Package part before a JNI class descriptor "Lcom/foo/Bar/ui/MainActivity;".
fn package_before_descriptor(data: &[u8], end: usize) -> Option<String> {
    let mut start = end;
    while start > 0 {
        let b = data[start - 1];
        if b.is_ascii_alphanumeric() || b == b'_' || b == b'/' {
            start -= 1;
        } else {
            break;
        }
    }
    let raw = std::str::from_utf8(&data[start..end]).ok()?.trim_start_matches('L');
    if raw.is_empty() || raw.len() > 180 {
        return None;
    }
    let pkg = raw.replace('/', ".");
    if valid_package(&pkg) {
        Some(pkg)
    } else {
        None
    }
}

/// All package names embedded as a manager activity in a daemon binary.
fn manager_components(data: &[u8]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut at = 0;
    while let Some(pos) = find_from(data, b".ui.MainActivity", at) {
        if let Some(pkg) = package_before(data, pos) {
            if !out.contains(&pkg) {
                out.push(pkg);
            }
        }
        at = pos + 1;
    }
    let mut at = 0;
    while let Some(pos) = find_from(data, b"/ui/MainActivity;", at) {
        if let Some(pkg) = package_before_descriptor(data, pos) {
            if !out.contains(&pkg) {
                out.push(pkg);
            }
        }
        at = pos + 1;
    }
    out
}

/// Installed package names found in a small metadata file (e.g. KernelSU's
/// .dynamic_managers, which records the packages allowed to act as managers).
fn installed_packages_in(data: &[u8], pkg_uid: &HashMap<String, u32>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut i = 0usize;
    while i < data.len() {
        let b = data[i];
        if b.is_ascii_alphanumeric() || b == b'.' || b == b'_' {
            let start = i;
            while i < data.len() {
                let c = data[i];
                if c.is_ascii_alphanumeric() || c == b'.' || c == b'_' {
                    i += 1;
                } else {
                    break;
                }
            }
            if i - start >= 5 {
                if let Ok(s) = std::str::from_utf8(&data[start..i]) {
                    if s.contains('.') && valid_package(s) && pkg_uid.contains_key(s) {
                        let owned = s.to_string();
                        if !out.contains(&owned) {
                            out.push(owned);
                        }
                    }
                }
            }
        } else {
            i += 1;
        }
    }
    out
}

const KSU_BINS: [&str; 3] = ["/data/adb/ksud", "/data/adb/ksu/bin/ksud", "/data/adb/ksu/ksud"];
const KSU_DYNAMIC: &str = "/data/adb/ksu/.dynamic_managers";
const APATCH_BINS: [&str; 4] =
    ["/data/adb/apd", "/data/adb/ap/bin/apd", "/data/adb/fp/bin/fpd", "/data/adb/ap/bin/fpd"];

fn brand_of(data: &[u8], fallback: &'static str, marker: &[u8]) -> String {
    if contains(data, marker) {
        String::from_utf8_lossy(marker).into_owned()
    } else {
        fallback.to_string()
    }
}

/// KernelSU / SukiSU manager packages.
///
/// Priority:
///   1. /data/adb/ksu/.dynamic_managers — the authoritative list of packages
///      allowed to act as a (possibly renamed / hidden) manager;
///   2. the "com.example.manager.ui.MainActivity" component embedded in ksud.
/// Only packages that are actually installed are returned.
fn detect_ksu(pkg_uid: &HashMap<String, u32>) -> Vec<DetectedManager> {
    let mut brand = "KernelSU".to_string();
    for path in KSU_BINS {
        if let Ok(data) = fs::read(path) {
            // SukiSU Ultra builds embed "sukisu" (lowercase) in their paths.
            brand = if contains(&data, b"SukiSU") || contains(&data, b"sukisu") {
                "SukiSU".to_string()
            } else {
                "KernelSU".to_string()
            };
            break;
        }
    }

    let mut out: Vec<DetectedManager> = Vec::new();
    if let Ok(data) = fs::read(KSU_DYNAMIC) {
        for pkg in installed_packages_in(&data, pkg_uid) {
            out.push(DetectedManager { kind: "ksu", package: pkg, brand: brand.clone() });
        }
    }
    if out.is_empty() {
        for path in KSU_BINS {
            if !Path::new(path).is_file() {
                continue;
            }
            let Ok(data) = fs::read(path) else {
                continue;
            };
            for pkg in manager_components(&data) {
                if pkg_uid.contains_key(&pkg) {
                    out.push(DetectedManager { kind: "ksu", package: pkg, brand: brand.clone() });
                    break;
                }
            }
            if !out.is_empty() {
                break;
            }
        }
    }
    out
}

/// APatch / FolkPatch: /data/adb/ap/manager_package is authoritative; fall
/// back to the same component scan inside apd / fpd.
fn detect_apatch(pkg_uid: &HashMap<String, u32>) -> Option<DetectedManager> {
    // 1. Explicit manager package file. FolkPatch builds may keep it under
    //    /data/adb/fp instead of /data/adb/ap.
    for path in ["/data/adb/ap/manager_package", "/data/adb/fp/manager_package"] {
        if let Ok(s) = fs::read_to_string(path) {
            let n = s.trim();
            if valid_package(n) && pkg_uid.contains_key(n) {
                let brand = if path.starts_with("/data/adb/fp") || Path::new("/data/adb/fp").is_dir() {
                    "FolkPatch"
                } else {
                    "APatch"
                };
                return Some(DetectedManager {
                    kind: "apatch",
                    package: n.to_string(),
                    brand: brand.to_string(),
                });
            }
        }
    }
    // 2. The classic "<package>.ui.MainActivity" component in apd / fpd.
    for path in APATCH_BINS {
        if !Path::new(path).is_file() {
            continue;
        }
        let Ok(data) = fs::read(path) else {
            continue;
        };
        let brand = brand_of(&data, "APatch", b"FolkPatch");
        for pkg in manager_components(&data) {
            if pkg_uid.contains_key(&pkg) {
                return Some(DetectedManager { kind: "apatch", package: pkg, brand });
            }
        }
    }
    // 3. FolkPatch only references its manager as a plain package string (in
    //    an APK-path helper), not as a MainActivity component. Accept any
    //    installed package name embedded in apd / fpd. The binaries contain no
    //    other installed-looking names, so this stays precise.
    for path in APATCH_BINS {
        if !Path::new(path).is_file() {
            continue;
        }
        let Ok(data) = fs::read(path) else {
            continue;
        };
        let brand = brand_of(&data, "APatch", b"FolkPatch");
        if let Some(pkg) = installed_packages_in(&data, pkg_uid).into_iter().next() {
            return Some(DetectedManager { kind: "apatch", package: pkg, brand });
        }
    }
    None
}

#[derive(Serialize, Clone)]
pub struct ManagerStatus {
    pub name: &'static str,
    pub status: String,
    /// Manager package detected from ksud / apd (None when detection failed).
    pub package: Option<String>,
    /// KernelSU, SukiSU, APatch, FolkPatch, Magisk, ...
    pub brand: Option<String>,
}

#[derive(Default)]
pub struct Whitelist {
    /// appId -> installed packages (shared UID => several packages)
    pub installed: HashMap<u32, Vec<String>>,
    /// appId -> sources that authorise it ("magisk" / "apatch" / "custom")
    pub allowed: HashMap<u32, Vec<&'static str>>,
    /// appIds that are always exempt (root-manager apps, user extras)
    pub exempt_uids: HashSet<u32>,
    /// Packages of the managers actually present on this device
    /// (detected from ksud / apd, plus known_managers.txt and Magisk).
    pub manager_packages: Vec<String>,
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
            "manager_packages": self.manager_packages,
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

    // 2. Manager apps are detected from the manager's own daemon binary
    // (ksud / apd), never from a hard-coded KernelSU package name. APatch also
    // records /data/adb/ap/manager_package, which is authoritative. Additional
    // forks can be listed in /data/adb/rootguard/known_managers.txt.
    let ksu_managers = if ksu_dir { detect_ksu(&pkg_uid) } else { Vec::new() };
    let ap_manager = if ap_dir { detect_apatch(&pkg_uid) } else { None };

    let mut managers: Vec<(String, String)> = Vec::new();
    if magisk_dir {
        managers.push(("magisk".to_string(), MAGISK_MANAGER.to_string()));
    }
    for d in &ksu_managers {
        managers.push((d.kind.to_string(), d.package.clone()));
    }
    if let Some(d) = &ap_manager {
        managers.push((d.kind.to_string(), d.package.clone()));
    }
    managers.extend(read_known_managers(&mut w.errors));

    for (kind, pkg) in &managers {
        if present(kind) {
            if let Some(uid) = pkg_uid.get(pkg) {
                w.exempt_uids.insert(*uid);
            }
        }
    }
    w.manager_packages = managers
        .iter()
        .filter(|(kind, _)| present(kind))
        .map(|(_, pkg)| pkg.clone())
        .collect();
    w.manager_packages.sort();
    w.manager_packages.dedup();

    // user-chosen extra exemptions apply unconditionally
    for n in &cfg.extra_exempt {
        if let Some(uid) = pkg_uid.get(n) {
            w.exempt_uids.insert(*uid);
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
        let package = ap_manager.as_ref().map(|d| d.package.clone());
        let brand = ap_manager.as_ref().map(|d| d.brand.clone());
        let note = if package.is_none() { ", manager app not detected" } else { "" };
        match read_apatch(&mut w.allowed, &pkg_uid) {
            Ok(n) => w.managers.push(ManagerStatus {
                name: "apatch",
                status: format!("ok ({n} grants{note})"),
                package: package.clone(),
                brand,
            }),
            Err(e) => {
                complete = false;
                w.managers.push(ManagerStatus {
                    name: "apatch",
                    status: format!("error: {e}"),
                    package,
                    brand,
                });
            }
        }
    }

    if magisk_dir {
        detected += 1;
        match read_magisk(&mut w.allowed) {
            Ok(n) => w.managers.push(ManagerStatus {
                name: "magisk",
                status: format!("ok ({n} grants)"),
                package: Some(MAGISK_MANAGER.to_string()),
                brand: Some("Magisk".into()),
            }),
            Err(e) => {
                complete = false;
                w.managers.push(ManagerStatus {
                    name: "magisk",
                    status: format!("error: {e}"),
                    package: Some(MAGISK_MANAGER.to_string()),
                    brand: Some("Magisk".into()),
                });
            }
        }
    }

    if ksu_dir {
        detected += 1;
        let package = ksu_managers.first().map(|d| d.package.clone());
        let brand = ksu_managers.first().map(|d| d.brand.clone());
        let note = if package.is_none() { ", manager app not detected" } else { "" };
        match read_ksu(&mut w.allowed) {
            Ok(n) => w.managers.push(ManagerStatus {
                name: "ksu",
                status: format!("ok ({n} grants{note})"),
                package: package.clone(),
                brand,
            }),
            Err(e) => {
                // Unknown layout/version: do not guess. Use custom_whitelist.txt.
                complete = false;
                w.managers.push(ManagerStatus {
                    name: "ksu",
                    status: format!("error: {e}"),
                    package,
                    brand,
                });
            }
        }
    }

    if detected == 0 {
        complete = false;
        w.managers.push(ManagerStatus {
            name: "none",
            status: "no root manager directory found".into(),
            package: None,
            brand: None,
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

/// True when `pkg` is the manager app of an installed root framework.
/// KernelSU / SukiSU packages are taken from the ksud binary and APatch from
/// manager_package / apd, so no manager package is hard-coded here.
pub fn is_manager_package(pkg: &str) -> bool {
    if pkg == MAGISK_MANAGER {
        return true;
    }
    let mut errs = Vec::new();
    if read_known_managers(&mut errs).iter().any(|(_, p)| p == pkg) {
        return true;
    }
    let mut probe: HashMap<String, u32> = HashMap::new();
    probe.insert(pkg.to_string(), 0);
    if Path::new("/data/adb/ksu").is_dir() {
        if let Ok(data) = fs::read(KSU_DYNAMIC) {
            if installed_packages_in(&data, &probe).iter().any(|p| p == pkg) {
                return true;
            }
        }
        for path in KSU_BINS {
            if let Ok(data) = fs::read(path) {
                if manager_components(&data).iter().any(|p| p == pkg) {
                    return true;
                }
            }
        }
    }
    if Path::new("/data/adb/ap").is_dir() {
        for path in ["/data/adb/ap/manager_package", "/data/adb/fp/manager_package"] {
            if let Ok(s) = fs::read_to_string(path) {
                if s.trim() == pkg {
                    return true;
                }
            }
        }
        for path in APATCH_BINS {
            if let Ok(data) = fs::read(path) {
                if manager_components(&data).iter().any(|p| p == pkg) {
                    return true;
                }
                if installed_packages_in(&data, &probe).iter().any(|p| p == pkg) {
                    return true;
                }
            }
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_packages_from_daemon_strings() {
        let mut data = Vec::new();
        data.extend_from_slice(b"...\0/com.example.manager.ui.MainActivity\0");
        data.extend_from_slice(b"...\0Lcom/example/slash/ui/MainActivity;\0");
        let v = manager_components(&data);
        assert!(v.contains(&"com.example.manager".to_string()), "{v:?}");
        assert!(v.contains(&"com.example.slash".to_string()), "{v:?}");
    }

    #[test]
    fn dynamic_manager_metadata_yields_installed_packages() {
        let data = br#"[{"package":"com.example.mgr","cert_size":4096,"sha256":"deadbeef"},{"package":"com.other.app"}]"#;
        let mut installed = HashMap::new();
        installed.insert("com.example.mgr".to_string(), 1u32);
        installed.insert("com.other.app".to_string(), 2u32);
        let v = installed_packages_in(data, &installed);
        assert!(v.contains(&"com.example.mgr".to_string()), "{v:?}");
        assert!(v.contains(&"com.other.app".to_string()), "{v:?}");
    }

    #[test]
    fn folkpatch_apk_path_snippet_is_recognised() {
        // FolkPatch's apd only mentions its manager in this shell snippet;
        // there is no *.ui.MainActivity component for it.
        let data = br#"local apk_path=$(find /data/app -name "base.apk" -path "*/me.yuki.folk-*" 2>/dev/null | head -n 1)"#;
        let mut installed = HashMap::new();
        installed.insert("me.yuki.folk".to_string(), 10282u32);
        installed.insert("com.example.other".to_string(), 10300u32);
        let v = installed_packages_in(data, &installed);
        assert_eq!(v, vec!["me.yuki.folk".to_string()]);
    }

    #[test]
    fn rejects_non_package_prefixes() {
        let data = b"MainActivity\0abc.ui.MainActivity\0";
        assert!(manager_components(data).is_empty());
    }
}
