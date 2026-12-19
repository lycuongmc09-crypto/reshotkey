//! Tự khởi động cùng Windows qua khóa Run của HKCU, value "ResHotkey" = đường dẫn exe đã trích dẫn, không tham số phụ.

use winreg::enums::{HKEY_CURRENT_USER, KEY_WRITE};
use winreg::RegKey;

const RUN_PATH: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const VALUE_NAME: &str = "ResHotkey";

pub fn set_enabled(enabled: bool) -> Result<(), String> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    if enabled {
        let exe = std::env::current_exe()
            .map_err(|e| format!("Không lấy được đường dẫn file chạy hiện tại: {}", e))?;
        let value = format!("\"{}\"", exe.display());
        let (key, _disposition) = hkcu
            .create_subkey_with_flags(RUN_PATH, KEY_WRITE)
            .map_err(|e| format!("Không mở được khóa Run trong Registry: {}", e))?;
        key.set_value(VALUE_NAME, &value)
            .map_err(|e| format!("Không ghi được giá trị tự khởi động vào Registry: {}", e))?;
        Ok(())
    } else {
        // Chưa bật (hoặc khóa/value chưa tồn tại) thì tắt là no-op, không lỗi.
        if !is_enabled() {
            return Ok(());
        }
        let key = hkcu
            .open_subkey_with_flags(RUN_PATH, KEY_WRITE)
            .map_err(|e| format!("Không mở được khóa Run trong Registry: {}", e))?;
        key.delete_value(VALUE_NAME)
            .map_err(|e| format!("Không xóa được giá trị tự khởi động khỏi Registry: {}", e))?;
        Ok(())
    }
}

pub fn is_enabled() -> bool {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    match hkcu.open_subkey(RUN_PATH) {
        Ok(key) => key.get_value::<String, _>(VALUE_NAME).is_ok(),
        Err(_) => false,
    }
}
