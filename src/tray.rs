//! Icon khay hệ thống + menu (tray-icon 0.28 / muda 0.22 qua tray_icon::menu).

use reshotkey::config::Config;
use tray_icon::menu::{CheckMenuItem, Menu, MenuEvent, MenuId, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder, TrayIconEvent};

const TOOLTIP: &str = "ResHotkey — nhấp đúp để cấu hình, nhấp chuột phải để chọn độ phân giải";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TrayAction {
    ApplyPreset(usize),
    OpenConfig,
    ToggleAutoStart,
    Exit,
}

fn set_px(rgba: &mut [u8], x: usize, y: usize, color: [u8; 4]) {
    if x >= 32 || y >= 32 {
        return;
    }
    let idx = (y * 32 + x) * 4;
    if idx + 3 >= rgba.len() {
        return;
    }
    rgba[idx] = color[0];
    rgba[idx + 1] = color[1];
    rgba[idx + 2] = color[2];
    rgba[idx + 3] = color[3];
}

fn fill_rect(rgba: &mut [u8], x0: usize, x1: usize, y0: usize, y1: usize, color: [u8; 4]) {
    for y in y0..y1 {
        for x in x0..x1 {
            set_px(rgba, x, y, color);
        }
    }
}

fn make_icon() -> Result<Icon, String> {
    let mut rgba = vec![0u8; 32 * 32 * 4];
    // Màn hình cam #9A3D16 (154,61,22), lòng trong sáng màu, chân đế xám đậm.
    fill_rect(&mut rgba, 3, 29, 5, 23, [154, 61, 22, 255]);
    fill_rect(&mut rgba, 5, 27, 7, 21, [240, 240, 235, 255]);
    fill_rect(&mut rgba, 14, 18, 23, 27, [60, 60, 60, 255]);
    fill_rect(&mut rgba, 9, 23, 27, 29, [60, 60, 60, 255]);
    Icon::from_rgba(rgba, 32, 32).map_err(|e| format!("Không tạo được icon tray: {:?}", e))
}

fn build_menu(cfg: &Config, active: Option<usize>) -> Result<Menu, String> {
    let menu = Menu::new();
    for (i, p) in cfg.presets.iter().enumerate() {
        let label = format!("{} ({}x{}@{})", p.name, p.width, p.height, p.refresh);
        let item = CheckMenuItem::with_id(
            MenuId::new(format!("preset-{}", i)),
            label,
            true,
            active == Some(i),
            None,
        );
        menu.append(&item)
            .map_err(|e| format!("Không thêm được preset vào menu tray: {}", e))?;
    }

    menu.append(&PredefinedMenuItem::separator())
        .map_err(|e| format!("Không thêm được đường phân cách vào menu tray: {}", e))?;

    let open_item = MenuItem::with_id(MenuId::new("open-config"), "Mở cửa sổ cấu hình", true, None);
    menu.append(&open_item)
        .map_err(|e| format!("Không thêm được mục mở cấu hình vào menu tray: {}", e))?;

    let autostart_item = CheckMenuItem::with_id(
        MenuId::new("toggle-autostart"),
        "Tự khởi động cùng Windows",
        true,
        cfg.start_with_windows,
        None,
    );
    menu.append(&autostart_item)
        .map_err(|e| format!("Không thêm được mục tự khởi động vào menu tray: {}", e))?;

    menu.append(&PredefinedMenuItem::separator())
        .map_err(|e| format!("Không thêm được đường phân cách vào menu tray: {}", e))?;

    let exit_item = MenuItem::with_id(MenuId::new("exit"), "Thoát ResHotkey", true, None);
    menu.append(&exit_item)
        .map_err(|e| format!("Không thêm được mục thoát vào menu tray: {}", e))?;

    Ok(menu)
}

pub struct TrayManager {
    icon: TrayIcon,
}

impl TrayManager {
    pub fn new(cfg: &Config, active: Option<usize>) -> Result<Self, String> {
        let menu = build_menu(cfg, active)?;
        let icon = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_tooltip(TOOLTIP)
            .with_icon(make_icon()?)
            .build()
            .map_err(|e| format!("Không tạo được icon tray: {}", e))?;
        Ok(Self { icon })
    }

    pub fn refresh(&mut self, cfg: &Config, active: Option<usize>) -> Result<(), String> {
        let menu = build_menu(cfg, active)?;
        self.icon.set_menu(Some(Box::new(menu)));
        Ok(())
    }

    pub fn poll_actions(&mut self) -> Vec<TrayAction> {
        let mut out: Vec<TrayAction> = Vec::new();

        while let Ok(event) = TrayIconEvent::receiver().try_recv() {
            if matches!(event, TrayIconEvent::Click { .. } | TrayIconEvent::DoubleClick { .. }) {
                out.push(TrayAction::OpenConfig);
            }
        }

        while let Ok(event) = MenuEvent::receiver().try_recv() {
            // MenuId là tuple struct pub String trong muda 0.22; id() trả &MenuId.
            let key = event.id().0.as_str();
            let action = match key {
                "open-config" => Some(TrayAction::OpenConfig),
                "toggle-autostart" => Some(TrayAction::ToggleAutoStart),
                "exit" => Some(TrayAction::Exit),
                other => other
                    .strip_prefix("preset-")
                    .and_then(|s| s.parse::<usize>().ok())
                    .map(TrayAction::ApplyPreset),
            };
            if let Some(action) = action {
                out.push(action);
            }
        }

        out
    }
}
