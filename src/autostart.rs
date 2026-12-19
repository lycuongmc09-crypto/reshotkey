//! Tự khởi động cùng Windows qua HKCU Run. STUB v0.

pub fn set_enabled(_enabled: bool) -> Result<(), String> {
    Err("autostart::set_enabled: stub chua cai dat".to_string())
}

pub fn is_enabled() -> bool {
    false
}
