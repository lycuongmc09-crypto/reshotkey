//! egui App: cửa sổ cấu hình + điều phối tray/hotkey/display (T5).

use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use eframe::egui;
use global_hotkey::hotkey::HotKey;
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};
use reshotkey::config::{self, Config, Preset};
use reshotkey::display::{self, Mode, MonitorInfo};
use reshotkey::hotkey;

use crate::tray::{TrayAction, TrayManager};

fn accent_color() -> egui::Color32 {
    egui::Color32::from_rgb(0x9A, 0x3D, 0x16)
}

fn error_color() -> egui::Color32 {
    egui::Color32::from_rgb(0xB0, 0x00, 0x20)
}

fn success_color() -> egui::Color32 {
    egui::Color32::from_rgb(0x2E, 0x7D, 0x32)
}

fn warn_color() -> egui::Color32 {
    egui::Color32::from_rgb(0xD3, 0x54, 0x00)
}

fn compute_active(presets: &[Preset], current: Option<Mode>) -> Option<usize> {
    let cur = current?;
    presets.iter().position(|p| {
        p.width == cur.width
            && p.height == cur.height
            && (p.refresh == 0 || p.refresh == cur.refresh)
    })
}

fn egui_key_name(key: &egui::Key) -> Option<&'static str> {
    Some(match key {
        egui::Key::A => "A",
        egui::Key::B => "B",
        egui::Key::C => "C",
        egui::Key::D => "D",
        egui::Key::E => "E",
        egui::Key::F => "F",
        egui::Key::G => "G",
        egui::Key::H => "H",
        egui::Key::I => "I",
        egui::Key::J => "J",
        egui::Key::K => "K",
        egui::Key::L => "L",
        egui::Key::M => "M",
        egui::Key::N => "N",
        egui::Key::O => "O",
        egui::Key::P => "P",
        egui::Key::Q => "Q",
        egui::Key::R => "R",
        egui::Key::S => "S",
        egui::Key::T => "T",
        egui::Key::U => "U",
        egui::Key::V => "V",
        egui::Key::W => "W",
        egui::Key::X => "X",
        egui::Key::Y => "Y",
        egui::Key::Z => "Z",
        egui::Key::Num0 => "0",
        egui::Key::Num1 => "1",
        egui::Key::Num2 => "2",
        egui::Key::Num3 => "3",
        egui::Key::Num4 => "4",
        egui::Key::Num5 => "5",
        egui::Key::Num6 => "6",
        egui::Key::Num7 => "7",
        egui::Key::Num8 => "8",
        egui::Key::Num9 => "9",
        egui::Key::F1 => "F1",
        egui::Key::F2 => "F2",
        egui::Key::F3 => "F3",
        egui::Key::F4 => "F4",
        egui::Key::F5 => "F5",
        egui::Key::F6 => "F6",
        egui::Key::F7 => "F7",
        egui::Key::F8 => "F8",
        egui::Key::F9 => "F9",
        egui::Key::F10 => "F10",
        egui::Key::F11 => "F11",
        egui::Key::F12 => "F12",
        egui::Key::Space => "Space",
        egui::Key::Tab => "Tab",
        egui::Key::Enter => "Enter",
        egui::Key::Backspace => "Backspace",
        egui::Key::Delete => "Delete",
        egui::Key::Home => "Home",
        egui::Key::End => "End",
        egui::Key::PageUp => "PageUp",
        egui::Key::PageDown => "PageDown",
        egui::Key::ArrowUp => "ArrowUp",
        egui::Key::ArrowDown => "ArrowDown",
        egui::Key::ArrowLeft => "ArrowLeft",
        egui::Key::ArrowRight => "ArrowRight",
        egui::Key::Escape => "Escape",
        _ => return None,
    })
}

fn egui_key_to_hotkey(key: &egui::Key, modifiers: &egui::Modifiers) -> Option<hotkey::Hotkey> {
    if !modifiers.ctrl && !modifiers.alt && !modifiers.shift && !modifiers.command {
        return None;
    }
    let key_name = egui_key_name(key)?;
    Some(hotkey::Hotkey {
        ctrl: modifiers.ctrl,
        alt: modifiers.alt,
        shift: modifiers.shift,
        super_: modifiers.command && !modifiers.ctrl,
        key: key_name.to_string(),
    })
}

pub struct AppShared {
    pub cfg: Config,
    pub cfg_path: PathBuf,
    pub original: Option<(String, Mode)>,
}

pub struct App {
    shared: Arc<Mutex<AppShared>>,
    cfg: Config,
    cfg_path_f: PathBuf,
    monitors: Vec<MonitorInfo>,
    modes: Vec<Mode>,
    tray: Option<TrayManager>,
    hk_manager: Option<GlobalHotKeyManager>,
    registered: Vec<(HotKey, usize)>,
    status: String,
    status_error: bool,
    active: Option<usize>,
    original: Option<(String, Mode)>,
    capture_row: Option<usize>,
    force_exit: bool,
    warned_close: bool,
    current_now: Option<Mode>,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, shared: Arc<Mutex<AppShared>>) -> Self {
        // Font hệ thống có hỗ trợ tiếng Việt (egui mặc định thiếu Latin Extended Additional).
        for font_path in [
            r"C:\Windows\Fonts\segoeui.ttf",
            r"C:\Windows\Fonts\arial.ttf",
            r"C:\Windows\Fonts\NotoSans-Regular.ttf",
            r"C:\Windows\Fonts\tahoma.ttf",
        ] {
            if let Ok(bytes) = std::fs::read(font_path) {
                if !bytes.is_empty() {
                    let mut fonts = egui::FontDefinitions::default();
                    fonts.font_data.insert(
                        "segoe-viet".to_owned(),
                        std::sync::Arc::new(egui::FontData::from_owned(bytes)),
                    );
                    if let Some(families) =
                        fonts.families.get_mut(&egui::FontFamily::Proportional)
                    {
                        families.insert(0, "segoe-viet".to_owned());
                    }
                    cc.egui_ctx.set_fonts(fonts);
                    break;
                }
            }
        }
        {
            let mut visuals = egui::Visuals::light();
            visuals.panel_fill = egui::Color32::from_rgb(0xF6, 0xF6, 0xF4);
            visuals.selection.bg_fill = accent_color();
            visuals.selection.stroke = egui::Stroke::new(1.0_f32, egui::Color32::WHITE);
            visuals.hyperlink_color = accent_color();
            cc.egui_ctx.set_visuals(visuals);
        }

        let (mut cfg, cfg_path_f, original) = {
            // Poison-safe: lấy dữ liệu ra rồi nhả lock ngay, tránh giữ guard lâu.
            let guard = match shared.lock() {
                Ok(g) => g,
                Err(poisoned) => poisoned.into_inner(),
            };
            (guard.cfg.clone(), guard.cfg_path.clone(), guard.original.clone())
        };

        let monitors = display::list_monitors();
        if cfg.monitor.trim().is_empty() {
            cfg.monitor = monitors
                .first()
                .map(|m| m.device.clone())
                .unwrap_or_else(|| "DISPLAY1".to_string());
        }
        let modes = display::list_modes(&cfg.monitor);
        let current_now = display::current_mode(&cfg.monitor);
        let active = compute_active(&cfg.presets, current_now);

        let mut status = String::new();
        let mut status_error = false;
        let tray = match TrayManager::new(&cfg, active) {
            Ok(t) => Some(t),
            Err(e) => {
                status = format!("Không tạo được icon khay hệ thống: {}", e);
                status_error = true;
                None
            }
        };
        let hk_manager = GlobalHotKeyManager::new().ok();

        let mut app = Self {
            shared,
            cfg,
            cfg_path_f,
            monitors,
            modes,
            tray,
            hk_manager,
            registered: Vec::new(),
            status,
            status_error,
            active,
            original,
            capture_row: None,
            force_exit: false,
            warned_close: false,
            current_now,
        };

        let errs = app.register_hotkeys();
        if !errs.is_empty() {
            let msg = format!("Không đăng ký được phím tắt: {}", errs.join("; "));
            if app.status.is_empty() {
                app.status = msg;
            } else {
                app.status.push_str(&format!(" {}", msg));
            }
            app.status_error = true;
        }
        app
    }

    fn lock_shared(&self) -> MutexGuard<'_, AppShared> {
        // Poison-safe: nếu thread trước panic khi giữ lock, dùng dữ liệu hiện có
        // thay vì unwrap panic dây chuyền.
        match self.shared.lock() {
            Ok(g) => g,
            Err(poisoned) => poisoned.into_inner(),
        }
    }

    fn sync_shared_cfg(&self) {
        let cfg = self.cfg.clone();
        let mut guard = self.lock_shared();
        guard.cfg = cfg;
    }

    fn tray_refresh_result(&mut self) -> Option<String> {
        let cfg = self.cfg.clone();
        let active = self.active;
        match &mut self.tray {
            Some(t) => t.refresh(&cfg, active).err(),
            None => None,
        }
    }

    fn recompute_active(&mut self) {
        self.active = compute_active(&self.cfg.presets, self.current_now);
    }

    fn register_hotkeys(&mut self) -> Vec<String> {
        if self.hk_manager.is_none() {
            self.registered.clear();
            return vec!["Không tạo được bộ quản lý phím tắt".to_string()];
        }

        let plan: Vec<(usize, String, String)> = self
            .cfg
            .presets
            .iter()
            .enumerate()
            .filter(|(_, p)| !p.hotkey.trim().is_empty())
            .map(|(idx, p)| (idx, p.name.clone(), p.hotkey.clone()))
            .collect();

        let mut errors: Vec<String> = Vec::new();
        let mut new_registered: Vec<(HotKey, usize)> = Vec::new();

        if let Some(manager) = &mut self.hk_manager {
            for (hk, _) in self.registered.drain(..) {
                let _ = manager.unregister(hk);
            }
            for (idx, name, hk_str) in &plan {
                let parsed = match hotkey::Hotkey::parse(hk_str) {
                    Ok(p) => p,
                    Err(e) => {
                        errors.push(format!("Preset \"{}\": {} ({})", name, e, hk_str));
                        continue;
                    }
                };
                match parsed.to_global_hotkey() {
                    Ok(ghk) => match manager.register(ghk) {
                        Ok(()) => new_registered.push((ghk, *idx)),
                        Err(e) => {
                            errors.push(format!("Preset \"{}\": {} ({})", name, e, hk_str));
                        }
                    },
                    Err(e) => {
                        errors.push(format!("Preset \"{}\": {} ({})", name, e, hk_str));
                    }
                }
            }
        } else {
            return vec!["Không tạo được bộ quản lý phím tắt".to_string()];
        }

        self.registered = new_registered;
        errors
    }

    fn apply_preset(&mut self, idx: usize) {
        let Some(preset) = self.cfg.presets.get(idx).cloned() else {
            return;
        };
        let monitor = self.cfg.monitor.clone();
        match display::apply_preset(&monitor, &preset) {
            Ok(()) => {
                self.active = Some(idx);
                self.current_now = display::current_mode(&monitor);
                let tray_err = self.tray_refresh_result();
                let effective_refresh = if preset.refresh > 0 {
                    preset.refresh
                } else {
                    match self.current_now {
                        Some(m) => m.refresh,
                        None => 0,
                    }
                };
                self.status = format!(
                    "Đã áp dụng {} ({}x{}@{})",
                    preset.name, preset.width, preset.height, effective_refresh
                );
                self.status_error = false;
                if let Some(e) = tray_err {
                    self.status
                        .push_str(&format!(" (Không cập nhật được khay: {})", e));
                }
            }
            Err(e) => {
                self.status = e;
                self.status_error = true;
            }
        }
    }

    fn poll_hotkeys(&mut self) {
        loop {
            let ev = match GlobalHotKeyEvent::receiver().try_recv() {
                Ok(ev) => ev,
                Err(_) => break,
            };
            if ev.state == HotKeyState::Pressed {
                let found = self
                    .registered
                    .iter()
                    .find(|(hk, _)| hk.id() == ev.id)
                    .map(|(_, idx)| *idx);
                if let Some(idx) = found {
                    self.apply_preset(idx);
                }
            }
        }
    }

    fn poll_tray(&mut self, ctx: &egui::Context) {
        let actions = match &mut self.tray {
            Some(t) => t.poll_actions(),
            None => Vec::new(),
        };
        for action in actions {
            match action {
                TrayAction::ApplyPreset(i) => self.apply_preset(i),
                TrayAction::OpenConfig => {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                    self.refresh_monitors();
                }
                TrayAction::ToggleAutoStart => self.toggle_autostart(),
                TrayAction::Exit => self.request_exit(ctx),
            }
        }
    }

    fn toggle_autostart(&mut self) {
        let new_val = !self.cfg.start_with_windows;
        self.apply_autostart_setting(new_val);
    }

    fn apply_autostart_setting(&mut self, new_val: bool) {
        let prev = self.cfg.start_with_windows;
        match crate::autostart::set_enabled(new_val) {
            Ok(()) => {
                self.cfg.start_with_windows = new_val;
                self.sync_shared_cfg();
                let tray_err = self.tray_refresh_result();
                self.status = if new_val {
                    "Đã bật tự khởi động cùng Windows.".to_string()
                } else {
                    "Đã tắt tự khởi động cùng Windows.".to_string()
                };
                self.status_error = false;
                if let Some(e) = tray_err {
                    self.status
                        .push_str(&format!(" (Không cập nhật được khay: {})", e));
                }
            }
            Err(e) => {
                self.cfg.start_with_windows = prev;
                self.status = format!("Không đổi được tự khởi động cùng Windows: {}", e);
                self.status_error = true;
            }
        }
    }

    fn request_exit(&mut self, ctx: &egui::Context) {
        self.force_exit = true;
        self.sync_shared_cfg();
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }

    fn refresh_monitors(&mut self) {
        self.monitors = display::list_monitors();
        self.modes = display::list_modes(&self.cfg.monitor);
        self.current_now = display::current_mode(&self.cfg.monitor);
        self.recompute_active();
    }

    fn handle_restore_original(&mut self) {
        let Some((device, mode)) = self.original.clone() else {
            self.status = "Chưa có độ phân giải gốc để khôi phục.".to_string();
            self.status_error = true;
            return;
        };
        match display::apply_mode(&device, &mode) {
            Ok(()) => {
                self.current_now = display::current_mode(&self.cfg.monitor);
                self.recompute_active();
                let tray_err = self.tray_refresh_result();
                self.status = format!(
                    "Đã khôi phục độ phân giải gốc {}x{}@{}",
                    mode.width, mode.height, mode.refresh
                );
                self.status_error = false;
                if let Some(e) = tray_err {
                    self.status
                        .push_str(&format!(" (Không cập nhật được khay: {})", e));
                }
            }
            Err(e) => {
                self.status = e;
                self.status_error = true;
            }
        }
    }

    fn handle_save(&mut self) {
        if let Err(e) = config::validate(&self.cfg) {
            self.status = e;
            self.status_error = true;
            return;
        }
        match config::save(&self.cfg_path_f, &self.cfg) {
            Ok(()) => {
                self.sync_shared_cfg();
                let errs = self.register_hotkeys();
                let tray_err = self.tray_refresh_result();
                if errs.is_empty() {
                    self.status = "Đã lưu cấu hình.".to_string();
                    self.status_error = false;
                } else {
                    self.status = format!(
                        "Đã lưu. Không đăng ký được phím tắt: {}",
                        errs.join("; ")
                    );
                    self.status_error = true;
                }
                if let Some(e) = tray_err {
                    self.status
                        .push_str(&format!(" (Không cập nhật được khay: {})", e));
                }
            }
            Err(e) => {
                self.status = e;
                self.status_error = true;
            }
        }
    }

    fn open_config_dir(&mut self) {
        let dir = self
            .cfg_path_f
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .map(|p| p.to_path_buf())
            .unwrap_or_else(|| PathBuf::from("."));
        match std::process::Command::new("explorer").arg(&dir).spawn() {
            Ok(_) => {
                self.status = format!("Đã mở thư mục cấu hình: {}", dir.display());
                self.status_error = false;
            }
            Err(e) => {
                self.status = format!("Không mở được thư mục cấu hình: {}", e);
                self.status_error = true;
            }
        }
    }

    fn add_preset(&mut self) {
        let mode = self
            .current_now
            .or_else(|| self.modes.first().copied())
            .unwrap_or(Mode {
                width: 1280,
                height: 720,
                refresh: 60,
            });
        let mut name = "Preset mới".to_string();
        let mut suffix = 2u32;
        while self.cfg.presets.iter().any(|p| p.name == name) {
            name = format!("Preset mới {}", suffix);
            suffix += 1;
        }
        self.cfg.presets.push(Preset {
            name,
            width: mode.width,
            height: mode.height,
            refresh: mode.refresh,
            hotkey: String::new(),
        });
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_hotkeys();
        self.poll_tray(ctx);

        // (2) Capture phím tắt: xử lý trước panel để nhận Event::Key của frame này.
        if let Some(row) = self.capture_row {
            if row >= self.cfg.presets.len() {
                self.capture_row = None;
            } else {
                let events: Vec<egui::Event> = ctx.input(|i| i.events.clone());
                for ev in &events {
                    if let egui::Event::Key {
                        key,
                        pressed,
                        repeat,
                        modifiers,
                        ..
                    } = ev
                    {
                        if !*pressed || *repeat {
                            continue;
                        }
                        if *key == egui::Key::Escape
                            && !modifiers.ctrl
                            && !modifiers.alt
                            && !modifiers.shift
                        {
                            self.capture_row = None;
                            self.status = "Đã hủy đặt phím tắt.".to_string();
                            self.status_error = false;
                            break;
                        }
                        if let Some(hk) = egui_key_to_hotkey(key, modifiers) {
                            let formatted = hk.format();
                            if row < self.cfg.presets.len() {
                                self.cfg.presets[row].hotkey = formatted.clone();
                            }
                            self.capture_row = None;
                            let pname = self
                                .cfg
                                .presets
                                .get(row)
                                .map(|p| p.name.clone())
                                .unwrap_or_default();
                            self.status = format!(
                                "Đã đặt phím tắt {} cho preset \"{}\"",
                                formatted, pname
                            );
                            self.status_error = false;
                            break;
                        }
                        // Phím trần không modifier: bỏ qua, vẫn đang capture.
                    }
                }
                ctx.request_repaint();
            }
        }

        // (3) Đóng cửa sổ = ẩn xuống tray (Q1).
        if !self.force_exit && ctx.input(|i| i.viewport().close_requested()) {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
            if !self.warned_close {
                self.warned_close = true;
                self.status = "Đã ẩn xuống khay hệ thống. Nhấp đúp icon ResHotkey để mở lại cửa sổ; hotkey vẫn hoạt động. Muốn thoát hẳn: chuột phải icon → Thoát.".to_string();
                self.status_error = false;
            }
        }

        // Snapshot cho panel để giảm borrow xung đột.
        let monitors_snap = self.monitors.clone();
        let modes_snap = self.modes.clone();
        let active_snap = self.active;
        let capture_snap = self.capture_row;
        let current_snap = self.current_now;
        let has_original = self.original.is_some();
        let status_snap = self.status.clone();
        let status_error_snap = self.status_error;
        let monitor_snap = self.cfg.monitor.clone();
        let start_snap = self.cfg.start_with_windows;

        let mut apply_idx: Option<usize> = None;
        let mut delete_idx: Option<usize> = None;
        let mut capture_set: Option<usize> = None;
        let mut capture_clear = false;
        let mut clear_hk_idx: Option<usize> = None;
        let mut add_preset_clicked = false;
        let mut save_clicked = false;
        let mut exit_clicked = false;
        let mut open_dir_clicked = false;
        let mut restore_clicked = false;
        let mut monitor_pending: Option<String> = None;
        let mut autostart_pending: Option<(bool, bool)> = None;

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("ResHotkey — Đổi độ phân giải bằng phím tắt");

            if !status_snap.is_empty() {
                let color = if status_error_snap {
                    error_color()
                } else {
                    success_color()
                };
                ui.colored_label(color, status_snap.as_str());
            }

            let current_text = match current_snap {
                Some(m) => format!(
                    "Màn hình {} hiện tại: {}x{}@{}",
                    monitor_snap, m.width, m.height, m.refresh
                ),
                None => format!("Màn hình {} hiện tại: không rõ", monitor_snap),
            };
            ui.label(current_text);

            if ui
                .add_enabled(
                    has_original,
                    egui::Button::new("Khôi phục độ phân giải gốc"),
                )
                .clicked()
            {
                restore_clicked = true;
            }

            ui.separator();

            // Q3: chọn màn hình bằng dropdown.
            let selected_label = monitors_snap
                .iter()
                .find(|m| m.device == monitor_snap)
                .map(|m| m.label.clone())
                .unwrap_or_else(|| monitor_snap.clone());
            let mut chosen_device = monitor_snap.clone();
            egui::ComboBox::from_label("Màn hình")
                .selected_text(selected_label)
                .show_ui(ui, |ui| {
                    for m in &monitors_snap {
                        ui.selectable_value(
                            &mut chosen_device,
                            m.device.clone(),
                            m.label.clone(),
                        );
                    }
                });
            if chosen_device != monitor_snap {
                monitor_pending = Some(chosen_device);
            }

            ui.label(egui::RichText::new("Preset độ phân giải").strong());

            egui::ScrollArea::vertical()
                .max_height(270.0)
                .show(ui, |ui| {
                    for i in 0..self.cfg.presets.len() {
                        let is_active = active_snap == Some(i);
                        let is_capture = capture_snap == Some(i);
                        let hk_clone = self.cfg.presets[i].hotkey.clone();
                        let preset_mode_snap = Mode {
                            width: self.cfg.presets[i].width,
                            height: self.cfg.presets[i].height,
                            refresh: self.cfg.presets[i].refresh,
                        };

                        ui.horizontal(|ui| {
                            ui.add(
                                egui::TextEdit::singleline(&mut self.cfg.presets[i].name)
                                    .desired_width(110.0),
                            );

                            let selected_text = if preset_mode_snap.refresh > 0 {
                                format!(
                                    "{}x{}@{}",
                                    preset_mode_snap.width,
                                    preset_mode_snap.height,
                                    preset_mode_snap.refresh
                                )
                            } else {
                                format!(
                                    "{}x{} (theo màn hình)",
                                    preset_mode_snap.width, preset_mode_snap.height
                                )
                            };
                            let mut chosen_mode = preset_mode_snap;
                            egui::ComboBox::from_label(format!("Mode {}", i + 1))
                                .selected_text(selected_text)
                                .show_ui(ui, |ui| {
                                    for m in &modes_snap {
                                        let lbl =
                                            format!("{}x{}@{}", m.width, m.height, m.refresh);
                                        ui.selectable_value(&mut chosen_mode, *m, lbl);
                                    }
                                });
                            if chosen_mode.width != preset_mode_snap.width
                                || chosen_mode.height != preset_mode_snap.height
                                || chosen_mode.refresh != preset_mode_snap.refresh
                            {
                                self.cfg.presets[i].width = chosen_mode.width;
                                self.cfg.presets[i].height = chosen_mode.height;
                                self.cfg.presets[i].refresh = chosen_mode.refresh;
                            }

                            if is_active {
                                ui.colored_label(accent_color(), "Đang áp dụng ✓");
                            }
                        });

                        // Q2: cảnh báo cam khi mode không có trên màn đã chọn.
                        let cur_mode = Mode {
                            width: self.cfg.presets[i].width,
                            height: self.cfg.presets[i].height,
                            refresh: self.cfg.presets[i].refresh,
                        };
                        let mode_missing = !modes_snap.is_empty()
                            && !modes_snap.iter().any(|m| {
                                m.width == cur_mode.width
                                    && m.height == cur_mode.height
                                    && (cur_mode.refresh == 0 || m.refresh == cur_mode.refresh)
                            });
                        if mode_missing {
                            ui.colored_label(
                                warn_color(),
                                "Mode này không có trên màn hình đã chọn",
                            );
                        }

                        ui.horizontal(|ui| {
                            if is_capture {
                                if ui.button("Đang nhấn phím… (Esc để hủy)").clicked() {
                                    capture_clear = true;
                                }
                            } else {
                                ui.add(
                                    egui::TextEdit::singleline(
                                        &mut self.cfg.presets[i].hotkey,
                                    )
                                    .desired_width(125.0)
                                    .hint_text("Ctrl+Alt+1"),
                                );
                                if ui.button("Đặt phím").clicked() {
                                    capture_set = Some(i);
                                }
                                if !hk_clone.trim().is_empty() {
                                    if ui.button("X").on_hover_text("Xóa phím tắt").clicked() {
                                        clear_hk_idx = Some(i);
                                    }
                                }
                            }

                            let apply_label =
                                if is_active { "Đang áp dụng ✓" } else { "Áp dụng" };
                            if ui.button(apply_label).clicked() {
                                apply_idx = Some(i);
                            }
                            if ui.button("Xóa").clicked() {
                                delete_idx = Some(i);
                            }
                        });

                        // Q5: validate phím tắt inline.
                        if !hk_clone.trim().is_empty() {
                            match hotkey::Hotkey::parse(&hk_clone) {
                                Err(e) => {
                                    ui.colored_label(error_color(), e);
                                }
                                Ok(parsed) => {
                                    let norm = parsed.format();
                                    let dup = self.cfg.presets.iter().enumerate().any(|(j, p)| {
                                        j != i
                                            && !p.hotkey.trim().is_empty()
                                            && hotkey::normalize(&p.hotkey)
                                                .map(|n| n == norm)
                                                .unwrap_or(false)
                                    });
                                    if dup {
                                        ui.colored_label(
                                            error_color(),
                                            "Trùng phím tắt với preset khác",
                                        );
                                    }
                                }
                            }
                        }

                        ui.separator();
                    }

                    if self.cfg.presets.is_empty() {
                        ui.label("Chưa có preset nào. Nhấn \"+ Thêm preset\" để tạo.");
                    }
                });

            if ui.button("+ Thêm preset").clicked() {
                add_preset_clicked = true;
            }

            ui.checkbox(
                &mut self.cfg.restore_on_exit,
                "Khôi phục độ phân giải gốc khi thoát",
            );

            let prev_start = start_snap;
            if ui
                .checkbox(
                    &mut self.cfg.start_with_windows,
                    "Tự khởi động cùng Windows",
                )
                .changed()
            {
                autostart_pending = Some((prev_start, self.cfg.start_with_windows));
            }

            ui.horizontal(|ui| {
                let save_btn = egui::Button::new(
                    egui::RichText::new("Lưu cấu hình").color(egui::Color32::WHITE),
                )
                .fill(accent_color());
                if ui.add(save_btn).clicked() {
                    save_clicked = true;
                }
                if ui.button("Mở thư mục cấu hình").clicked() {
                    open_dir_clicked = true;
                }
                if ui.button("Thoát").clicked() {
                    exit_clicked = true;
                }
            });
        });

        // Áp dụng các action thu thập từ UI sau khi panel kết thúc.
        if let Some(dev) = monitor_pending {
            if dev != self.cfg.monitor {
                self.cfg.monitor = dev;
                self.refresh_monitors();
            }
        }

        if let Some((prev, new_val)) = autostart_pending {
            self.cfg.start_with_windows = prev;
            self.apply_autostart_setting(new_val);
        }

        if capture_clear {
            self.capture_row = None;
        }
        if let Some(i) = capture_set {
            if i < self.cfg.presets.len() {
                self.capture_row = Some(i);
            }
        }
        if let Some(i) = clear_hk_idx {
            if i < self.cfg.presets.len() {
                self.cfg.presets[i].hotkey.clear();
            }
        }

        if add_preset_clicked {
            self.add_preset();
        }

        let mut skip_apply = false;
        if let Some(d) = delete_idx {
            if d < self.cfg.presets.len() {
                self.cfg.presets.remove(d);
            }
            if self.capture_row == Some(d) {
                self.capture_row = None;
            } else if let Some(cr) = self.capture_row {
                if cr > d {
                    self.capture_row = Some(cr - 1);
                }
            }
            self.recompute_active();
            if apply_idx == Some(d) {
                skip_apply = true;
            }
        }
        if let Some(i) = apply_idx {
            if !skip_apply {
                self.apply_preset(i);
            }
        }

        if restore_clicked {
            self.handle_restore_original();
        }

        if save_clicked {
            self.handle_save();
        }

        if open_dir_clicked {
            self.open_config_dir();
        }

        if exit_clicked {
            self.request_exit(ctx);
        }

        ctx.request_repaint_after(Duration::from_millis(100));
    }
}