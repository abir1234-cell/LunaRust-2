use std::fmt::Write;
use crate::horizon_api;

/// Config file format (text, tiny):
///   MODULE_NAME=enabled:0/1
///   MODULE_NAME.pos=x,y
///   MODULE_NAME.set.KEY=value
pub const CONFIG_NAME: &str = "lunarust.cfg";

pub fn save(mgr: &mut crate::core::module_manager::ModuleManager) {
    let mut out = String::new();
    out.push_str("# LunaRust config v1\n");
    let modules = mgr.all_modules();
    for m in modules {
        let name = m.name().to_string();
        let _ = writeln!(out, "{}.enabled={}", name, if m.enabled() { 1 } else { 0 });
        if let Some((x, y)) = m.hud_pos() {
            let _ = writeln!(out, "{}.pos={},{}", name, x, y);
        }
        for (k, v) in m.settings() {
            let _ = writeln!(out, "{}.set.{}={}", name, k, v);
        }
    }
    horizon_api::write_config(CONFIG_NAME, &out);
}

pub fn load(mgr: &mut crate::core::module_manager::ModuleManager) {
    let Some(content) = horizon_api::read_config(CONFIG_NAME) else { return; };
    for line in content.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') { continue; }
        let Some((lhs, rhs)) = line.split_once('=') else { continue; };
        let Some((modname, key)) = lhs.rsplit_once('.') else { continue; };
        if let Some(m) = mgr.get_mut_by_name(modname) {
            match key {
                "enabled" => m.set_enabled(rhs.trim() == "1"),
                "pos" => {
                    if let Some((xs, ys)) = rhs.split_once(',') {
                        if let (Ok(x), Ok(y)) = (xs.parse(), ys.parse()) {
                            m.set_hud_pos(x, y);
                        }
                    }
                }
                _ => {
                    if let Some(setkey) = key.strip_prefix("set.") {
                        m.set_setting(setkey, rhs);
                    }
                }
            }
        }
    }
}
