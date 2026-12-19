//! egui App: cửa sổ cấu hình + điều phối tray/hotkey/display. STUB v0.

use reshotkey::config::Config;
use reshotkey::display::Mode;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

pub struct AppShared {
    pub cfg: Config,
    pub cfg_path: PathBuf,
    pub original: Option<(String, Mode)>,
}

pub struct App {
    #[allow(dead_code)]
    shared: Arc<Mutex<AppShared>>,
}

impl App {
    pub fn new(_cc: &eframe::CreationContext<'_>, shared: Arc<Mutex<AppShared>>) -> Self {
        Self { shared }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &eframe::egui::Context, _frame: &mut eframe::Frame) {
        eframe::egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("ResHotkey 2.0");
            ui.label("Đang khởi tạo... (giao diện đầy đủ ở bản tiếp theo)");
        });
    }
}
