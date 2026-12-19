//! Config (JSON) cho ResHotkey.

use serde::{Deserialize, Serialize};
use std::fs;
use std::io::ErrorKind;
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
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        if !local.is_empty() {
            return PathBuf::from(local).join("ResHotkey").join("config.json");
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            if !parent.as_os_str().is_empty() {
                return parent.join("config.json");
            }
        }
    }
    PathBuf::from("config.json")
}

pub fn load(path: &Path) -> Result<Option<Config>, String> {
    match fs::read_to_string(path) {
        Ok(text) => {
            let cfg: Config = serde_json::from_str(&text)
                .map_err(|e| format!("Đọc cấu hình hỏng ({}): {}", path.display(), e))?;
            Ok(Some(cfg))
        }
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("Đọc cấu hình lỗi ({}): {}", path.display(), e)),
    }
}

pub fn save(path: &Path, cfg: &Config) -> Result<(), String> {
    validate(cfg)?;
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Tạo thư mục cấu hình lỗi ({}): {}", path.display(), e))?;
        }
    }
    let mut text = serde_json::to_string_pretty(cfg)
        .map_err(|e| format!("Ghi cấu hình lỗi ({}): {}", path.display(), e))?;
    text.push('\n');
    let file_name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "config.json".to_string());
    let temp_name = format!("{}.tmp", file_name);
    let temp = match path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent.join(&temp_name),
        _ => PathBuf::from(&temp_name),
    };
    fs::write(&temp, &text)
        .map_err(|e| format!("Ghi cấu hình lỗi ({}): {}", path.display(), e))?;
    match fs::rename(&temp, path) {
        Ok(()) => Ok(()),
        Err(e) => {
            let _ = fs::remove_file(&temp);
            Err(format!("Ghi cấu hình lỗi ({}): {}", path.display(), e))
        }
    }
}

pub fn validate(cfg: &Config) -> Result<(), String> {
    if cfg.presets.is_empty() {
        return Err("Cần ít nhất một preset.".to_string());
    }
    let mut seen_names: Vec<(String, String)> = Vec::new();
    let mut seen_hotkeys: Vec<(String, String)> = Vec::new();
    for (i, preset) in cfg.presets.iter().enumerate() {
        let trimmed_name = preset.name.trim();
        if trimmed_name.is_empty() {
            return Err(format!("Preset thứ {}: tên không được rỗng.", i + 1));
        }
        let lower_name = trimmed_name.to_lowercase();
        if let Some((_, other_name)) = seen_names.iter().find(|(lower, _)| *lower == lower_name) {
            return Err(format!(
                "Tên preset \"{}\" bị trùng với preset \"{}\" (không phân biệt hoa thường).",
                preset.name, other_name
            ));
        }
        seen_names.push((lower_name, preset.name.clone()));

        if !(320..=16384).contains(&preset.width) {
            return Err(format!(
                "Preset \"{}\": chiều rộng {} không hợp lệ (phải từ 320 đến 16384).",
                preset.name, preset.width
            ));
        }
        if !(320..=16384).contains(&preset.height) {
            return Err(format!(
                "Preset \"{}\": chiều cao {} không hợp lệ (phải từ 320 đến 16384).",
                preset.name, preset.height
            ));
        }
        if !(preset.refresh == 0 || (24..=360).contains(&preset.refresh)) {
            return Err(format!(
                "Preset \"{}\": tần số quét {} không hợp lệ (phải là 0 hoặc từ 24 đến 360).",
                preset.name, preset.refresh
            ));
        }
        if !preset.hotkey.trim().is_empty() {
            let parsed = crate::hotkey::Hotkey::parse(&preset.hotkey).map_err(|e| {
                format!("Preset \"{}\": phím tắt không hợp lệ: {}", preset.name, e)
            })?;
            let normalized = parsed.format();
            if let Some((_, other_name)) = seen_hotkeys.iter().find(|(hk, _)| *hk == normalized) {
                return Err(format!(
                    "Phím tắt \"{}\" của preset \"{}\" bị trùng với preset \"{}\".",
                    normalized, preset.name, other_name
                ));
            }
            seen_hotkeys.push((normalized, preset.name.clone()));
        }
    }
    Ok(())
}

pub fn fallback_presets() -> Vec<Preset> {
    vec![
        Preset { name: "Full HD 60Hz".into(), width: 1920, height: 1080, refresh: 60, hotkey: "Ctrl+Alt+1".into() },
        Preset { name: "720p tiết kiệm".into(), width: 1280, height: 720, refresh: 60, hotkey: "Ctrl+Alt+2".into() },
    ]
}

pub fn seed_from_modes(
    monitor: &str,
    modes: &[crate::display::Mode],
    current: Option<crate::display::Mode>,
) -> Config {
    let _ = current;
    if modes.is_empty() {
        return Config {
            presets: fallback_presets(),
            monitor: monitor.to_string(),
            restore_on_exit: true,
            start_with_windows: false,
        };
    }

    let mut candidates: Vec<crate::display::Mode> = Vec::new();
    let push_unique = |candidates: &mut Vec<crate::display::Mode>, mode: crate::display::Mode| {
        if !candidates.contains(&mode) {
            candidates.push(mode);
        }
    };

    if let Some(native) = modes.iter().max_by_key(|m| (m.width, m.height)) {
        let native_res = (native.width, native.height);
        if let Some(best) = modes
            .iter()
            .filter(|m| (m.width, m.height) == native_res)
            .max_by_key(|m| m.refresh)
        {
            let best = *best;
            push_unique(&mut candidates, best);
        }
        if let Some(at60) = modes
            .iter()
            .find(|m| (m.width, m.height) == native_res && m.refresh == 60)
        {
            let at60 = *at60;
            push_unique(&mut candidates, at60);
        }
    }
    if let Some(best720) = modes
        .iter()
        .filter(|m| m.width == 1280 && m.height == 720)
        .max_by_key(|m| m.refresh)
    {
        let best720 = *best720;
        push_unique(&mut candidates, best720);
    }

    candidates.truncate(3);
    let presets: Vec<Preset> = candidates
        .iter()
        .enumerate()
        .map(|(i, mode)| {
            let label = match i {
                0 => "Đầy đủ",
                1 => "Tiêu chuẩn",
                _ => "Tiết kiệm",
            };
            Preset {
                name: format!("{} {}x{}@{}", label, mode.width, mode.height, mode.refresh),
                width: mode.width,
                height: mode.height,
                refresh: mode.refresh,
                hotkey: format!("Ctrl+Alt+{}", i + 1),
            }
        })
        .collect();

    Config {
        presets,
        monitor: monitor.to_string(),
        restore_on_exit: true,
        start_with_windows: false,
    }
}
