//! Display modes qua Win32 (EnumDisplaySettingsW / ChangeDisplaySettingsExW).

use serde::{Deserialize, Serialize};

use windows::core::{HSTRING, PCWSTR};
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Gdi::{
    ChangeDisplaySettingsExW, EnumDisplaySettingsW, CDS_TEST, CDS_TYPE, DEVMODEW,
    DISP_CHANGE_SUCCESSFUL, DM_DISPLAYFREQUENCY, DM_PELSHEIGHT, DM_PELSWIDTH,
    ENUM_DISPLAY_SETTINGS_MODE,
};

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

fn device_pcwstr(device: &str) -> (HSTRING, PCWSTR) {
    let wide = HSTRING::from(win32_device_name(device));
    let pc = PCWSTR(wide.as_ptr());
    (wide, pc)
}

fn devmode() -> DEVMODEW {
    let mut dm = DEVMODEW::default();
    dm.dmSize = std::mem::size_of::<DEVMODEW>() as u16;
    dm
}

pub fn list_monitors() -> Vec<MonitorInfo> {
    let mut monitors = Vec::new();
    for i in 1..=8 {
        let device = format!("DISPLAY{}", i);
        let current = current_mode(&device);
        let modes = list_modes(&device);
        if current.is_some() || !modes.is_empty() {
            let label = match current {
                Some(c) => format!("{} \u{2014} hiện tại {}x{}@{}", device, c.width, c.height, c.refresh),
                None => device.clone(),
            };
            monitors.push(MonitorInfo { device, label, current });
        }
    }
    monitors
}

pub fn list_modes(device: &str) -> Vec<Mode> {
    let (_wide, pc) = device_pcwstr(device);
    let mut modes = Vec::new();
    for i in 0u32..512 {
        let mut dm = devmode();
        // SAFETY: pc hợp lệ khi _wide còn sống; dm là vùng ghi hợp lệ cho số mode này.
        let ok = unsafe { EnumDisplaySettingsW(pc, ENUM_DISPLAY_SETTINGS_MODE(i), &mut dm) };
        if !ok.as_bool() {
            break;
        }
        modes.push(Mode {
            width: dm.dmPelsWidth,
            height: dm.dmPelsHeight,
            refresh: dm.dmDisplayFrequency,
        });
    }
    dedupe_sort_modes(modes)
}

pub fn current_mode(device: &str) -> Option<Mode> {
    let (_wide, pc) = device_pcwstr(device);
    let mut dm = devmode();
    // SAFETY: pc hợp lệ khi _wide còn sống; dm là vùng ghi hợp lệ; u32::MAX = ENUM_CURRENT_SETTINGS.
    let ok = unsafe { EnumDisplaySettingsW(pc, ENUM_DISPLAY_SETTINGS_MODE(u32::MAX), &mut dm) };
    if !ok.as_bool() {
        return None;
    }
    Some(Mode {
        width: dm.dmPelsWidth,
        height: dm.dmPelsHeight,
        refresh: dm.dmDisplayFrequency,
    })
}

pub fn apply_mode(device: &str, mode: &Mode) -> Result<(), String> {
    let mut dm = devmode();
    dm.dmFields = DM_PELSWIDTH | DM_PELSHEIGHT;
    if mode.refresh > 0 {
        dm.dmFields |= DM_DISPLAYFREQUENCY;
        dm.dmDisplayFrequency = mode.refresh;
    }
    dm.dmPelsWidth = mode.width;
    dm.dmPelsHeight = mode.height;
    let (_wide, pc) = device_pcwstr(device);
    // SAFETY: pc hợp lệ khi _wide còn sống; dm chỉ đọc trong lúc gọi, không bị giữ sau đó.
    let test = unsafe {
        ChangeDisplaySettingsExW(
            pc,
            Some(&dm as *const DEVMODEW),
            HWND::default(),
            CDS_TEST,
            None,
        )
    };
    if test != DISP_CHANGE_SUCCESSFUL {
        return Err(format!(
            "Màn hình không hỗ trợ {}x{}@{} (mã {})",
            mode.width, mode.height, mode.refresh, test.0
        ));
    }
    // SAFETY: cùng điều kiện như lần gọi CDS_TEST ở trên.
    let applied = unsafe {
        ChangeDisplaySettingsExW(
            pc,
            Some(&dm as *const DEVMODEW),
            HWND::default(),
            CDS_TYPE::default(),
            None,
        )
    };
    if applied != DISP_CHANGE_SUCCESSFUL {
        return Err(format!(
            "Không áp dụng được {}x{}@{} (mã {})",
            mode.width, mode.height, mode.refresh, applied.0
        ));
    }
    let actual = current_mode(device)
        .ok_or_else(|| "Đã áp dụng nhưng không đọc lại được mode hiện tại".to_string())?;
    if actual.width != mode.width
        || actual.height != mode.height
        || (mode.refresh > 0 && actual.refresh != mode.refresh)
    {
        return Err(format!(
            "Đã áp dụng nhưng màn hình báo {}x{}@{}, không khớp yêu cầu {}x{}@{}",
            actual.width, actual.height, actual.refresh, mode.width, mode.height, mode.refresh
        ));
    }
    Ok(())
}

pub fn apply_preset(device: &str, preset: &crate::config::Preset) -> Result<(), String> {
    let refresh = if preset.refresh == 0 {
        current_mode(device).map(|c| c.refresh).unwrap_or(0)
    } else {
        preset.refresh
    };
    apply_mode(device, &Mode { width: preset.width, height: preset.height, refresh })
}

pub fn dedupe_sort_modes(mut modes: Vec<Mode>) -> Vec<Mode> {
    modes.sort_by(|a, b| {
        b.width.cmp(&a.width).then_with(|| b.height.cmp(&a.height)).then_with(|| b.refresh.cmp(&a.refresh))
    });
    modes.dedup();
    modes
}
