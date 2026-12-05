use std::{collections::{HashMap, HashSet}, fs};
use crate::util::{ROOT, valid_package, log_line};

#[derive(Default)]
pub struct Whitelist {
    pub uid_packages: HashMap<u32, Vec<String>>,
    pub packages: HashSet<String>,
    pub errors: Vec<String>,
}
pub fn load() -> Whitelist {
    let mut w = Whitelist::default();
    let content = match fs::read_to_string("/data/system/packages.list") {
        Ok(v) => v, Err(e) => { w.errors.push(format!("packages.list: {e}")); return w; }
    };
    for line in content.lines() {
        let p: Vec<&str> = line.split_whitespace().collect();
        if p.len() < 2 { continue; }
        if let Ok(uid) = p[1].parse::<u32>() {
            if valid_package(p[0]) {
                w.uid_packages.entry(uid).or_default().push(p[0].to_string());
            }
        }
    }
    let custom = format!("{ROOT}/custom_whitelist.txt");
    match fs::read_to_string(custom) {
        Ok(v) => for line in v.lines().map(str::trim).filter(|x| !x.is_empty()) {
            if valid_package(line) { w.packages.insert(line.to_string()); }
            else { log_line("invalid_package", line); }
        },
        Err(e) => w.errors.push(format!("custom whitelist: {e}")),
    }
    // Manager-native formats vary by version. This preview deliberately does not
    // infer authorization from undocumented/binary formats.
    w
}
