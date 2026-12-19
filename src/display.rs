//! Display modes qua Win32 (EnumDisplaySettingsW / ChangeDisplaySettingsExW). STUB v0.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Mode {
    pub width: u32,
    pub height: u32,
    pub refresh: u32,
}

#[derive(Debug, Clone)]
pub struct MonitorInfo {
    pub device: String,
    pub label: String,
    pub current: Option<Mode>,
}

pub fn win32_device_name(device: &str) -> String {
    if device.starts_with("\\\\.\\") {
        device.to_string()
    } else {
        format!(r"\\.\{}", device)
    }
}

pub fn list_monitors() -> Vec<MonitorInfo> {
    Vec::new()
}

pub fn list_modes(_device: &str) -> Vec<Mode> {
    Vec::new()
}

pub fn current_mode(_device: &str) -> Option<Mode> {
    None
}

pub fn apply_mode(_device: &str, _mode: &Mode) -> Result<(), String> {
    Err("display::apply_mode: stub chua cai dat".to_string())
}

pub fn apply_preset(device: &str, preset: &crate::config::Preset) -> Result<(), String> {
    apply_mode(device, &Mode { width: preset.width, height: preset.height, refresh: preset.refresh })
}

pub fn dedupe_sort_modes(mut modes: Vec<Mode>) -> Vec<Mode> {
    modes.sort_by(|a, b| {
        b.width.cmp(&a.width).then_with(|| b.height.cmp(&a.height)).then_with(|| b.refresh.cmp(&a.refresh))
    });
    modes.dedup();
    modes
}
