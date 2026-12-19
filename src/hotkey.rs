//! Hotkey spec: parse/format "Ctrl+Alt+1" va map sang global-hotkey. STUB v0.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hotkey {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub super_: bool,
    pub key: String,
}

impl Hotkey {
    pub fn parse(_s: &str) -> Result<Self, String> {
        Err("hotkey::parse: stub chua cai dat".to_string())
    }

    pub fn format(&self) -> String {
        String::new()
    }

    pub fn to_global_hotkey(&self) -> Result<global_hotkey::hotkey::HotKey, String> {
        Err("hotkey::to_global_hotkey: stub chua cai dat".to_string())
    }
}

pub fn normalize(_s: &str) -> Result<String, String> {
    Err("hotkey::normalize: stub chua cai dat".to_string())
}
