//! Config (JSON) cho ResHotkey. STUB foundation v0 - thay bang ban day du theo CONTRACT.md.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Preset {
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub refresh: u32,
    pub hotkey: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Config {
    pub presets: Vec<Preset>,
    pub monitor: String,
    pub restore_on_exit: bool,
    pub start_with_windows: bool,
}

pub fn config_path() -> PathBuf {
    PathBuf::from("config.json")
}

pub fn load(_path: &Path) -> Result<Option<Config>, String> {
    Ok(None)
}

pub fn save(_path: &Path, _cfg: &Config) -> Result<(), String> {
    Err("config::save: stub chua cai dat".to_string())
}

pub fn validate(_cfg: &Config) -> Result<(), String> {
    Ok(())
}

pub fn fallback_presets() -> Vec<Preset> {
    vec![
        Preset { name: "Full HD 60Hz".into(), width: 1920, height: 1080, refresh: 60, hotkey: "Ctrl+Alt+1".into() },
        Preset { name: "720p tiet kiem".into(), width: 1280, height: 720, refresh: 60, hotkey: "Ctrl+Alt+2".into() },
    ]
}

pub fn seed_from_modes(monitor: &str, _modes: &[crate::display::Mode], _current: Option<crate::display::Mode>) -> Config {
    Config {
        presets: fallback_presets(),
        monitor: monitor.to_string(),
        restore_on_exit: true,
        start_with_windows: false,
    }
}
