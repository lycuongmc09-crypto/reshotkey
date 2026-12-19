//! Tray icon + menu (tray-icon crate). STUB v0.

use reshotkey::config::Config;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TrayAction {
    ApplyPreset(usize),
    OpenConfig,
    ToggleAutoStart,
    Exit,
}

pub struct TrayManager {}

impl TrayManager {
    pub fn new(_cfg: &Config, _active: Option<usize>) -> Result<Self, String> {
        Err("tray::new: stub chua cai dat".to_string())
    }

    pub fn refresh(&mut self, _cfg: &Config, _active: Option<usize>) -> Result<(), String> {
        Ok(())
    }

    pub fn poll_actions(&mut self) -> Vec<TrayAction> {
        Vec::new()
    }
}
