//! Đặc tả phím tắt: phân tích/định dạng "Ctrl+Alt+1" và ánh xạ sang global-hotkey.

use global_hotkey::hotkey::{Code, HotKey, Modifiers};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hotkey {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub super_: bool,
    pub key: String,
}

impl Hotkey {
    pub fn parse(s: &str) -> Result<Self, String> {
        let trimmed = s.trim();
        if trimmed.is_empty() {
            return Err("Phím tắt rỗng".to_string());
        }

        let replaced = trimmed.replace('-', "+");
        let mut ctrl = false;
        let mut alt = false;
        let mut shift = false;
        let mut super_ = false;
        let mut key: Option<String> = None;

        for raw in replaced.split('+') {
            let token = raw.trim();
            if token.is_empty() {
                return Err("Thiếu thành phần giữa dấu + (ví dụ Ctrl++1)".to_string());
            }
            let lower = token.to_lowercase();
            match lower.as_str() {
                "ctrl" | "control" => {
                    if ctrl {
                        return Err("Lặp modifier: Ctrl".to_string());
                    }
                    ctrl = true;
                }
                "alt" => {
                    if alt {
                        return Err("Lặp modifier: Alt".to_string());
                    }
                    alt = true;
                }
                "shift" => {
                    if shift {
                        return Err("Lặp modifier: Shift".to_string());
                    }
                    shift = true;
                }
                "win" | "windows" | "super" | "meta" => {
                    if super_ {
                        return Err("Lặp modifier: Win".to_string());
                    }
                    super_ = true;
                }
                _ => {
                    let canonical = canonical_key(&lower)
                        .ok_or_else(|| format!("Phím không rõ: {}", token))?;
                    if key.is_some() {
                        return Err(
                            "Chỉ được 1 phím chính, ví dụ Ctrl+Alt+1".to_string()
                        );
                    }
                    key = Some(canonical);
                }
            }
        }

        if !(ctrl || alt || shift || super_) {
            return Err(
                "Phím tắt cần ít nhất 1 phím phụ (Ctrl/Alt/Shift/Win), ví dụ Ctrl+Alt+1"
                    .to_string(),
            );
        }
        let key = key.ok_or_else(|| "Thiếu phím chính, ví dụ Ctrl+Alt+1".to_string())?;

        Ok(Hotkey {
            ctrl,
            alt,
            shift,
            super_,
            key,
        })
    }

    pub fn format(&self) -> String {
        let mut parts: Vec<&str> = Vec::new();
        if self.ctrl {
            parts.push("Ctrl");
        }
        if self.alt {
            parts.push("Alt");
        }
        if self.shift {
            parts.push("Shift");
        }
        if self.super_ {
            parts.push("Win");
        }
        parts.push(&self.key);
        parts.join("+")
    }

    pub fn to_global_hotkey(&self) -> Result<HotKey, String> {
        let code = key_to_code(&self.key)?;
        let mut mods = Modifiers::empty();
        if self.ctrl {
            mods |= Modifiers::CONTROL;
        }
        if self.alt {
            mods |= Modifiers::ALT;
        }
        if self.shift {
            mods |= Modifiers::SHIFT;
        }
        if self.super_ {
            mods |= Modifiers::SUPER;
        }
        if mods.is_empty() {
            Ok(HotKey::new(None, code))
        } else {
            Ok(HotKey::new(Some(mods), code))
        }
    }
}

pub fn normalize(s: &str) -> Result<String, String> {
    Hotkey::parse(s).map(|h| h.format())
}

fn canonical_key(token_lower: &str) -> Option<String> {
    let mut chars = token_lower.chars();
    if let Some(first) = chars.next() {
        if chars.next().is_none() {
            if first.is_ascii_alphabetic() {
                return Some(first.to_ascii_uppercase().to_string());
            }
            if first.is_ascii_digit() {
                return Some(first.to_string());
            }
            return None;
        }
    }

    if let Some(rest) = token_lower.strip_prefix('f') {
        if let Ok(n) = rest.parse::<u32>() {
            if (1..=12).contains(&n) {
                return Some(format!("F{}", n));
            }
            return None;
        }
    }

    let canonical = match token_lower {
        "space" => "Space",
        "tab" => "Tab",
        "esc" | "escape" => "Escape",
        "enter" | "return" => "Enter",
        "backspace" => "Backspace",
        "delete" | "del" => "Delete",
        "home" => "Home",
        "end" => "End",
        "pageup" | "pgup" => "PageUp",
        "pagedown" | "pgdn" => "PageDown",
        "up" | "arrowup" => "ArrowUp",
        "down" | "arrowdown" => "ArrowDown",
        "left" | "arrowleft" => "ArrowLeft",
        "right" | "arrowright" => "ArrowRight",
        _ => return None,
    };
    Some(canonical.to_string())
}

fn key_to_code(key: &str) -> Result<Code, String> {
    let code = match key {
        "A" => Code::KeyA,
        "B" => Code::KeyB,
        "C" => Code::KeyC,
        "D" => Code::KeyD,
        "E" => Code::KeyE,
        "F" => Code::KeyF,
        "G" => Code::KeyG,
        "H" => Code::KeyH,
        "I" => Code::KeyI,
        "J" => Code::KeyJ,
        "K" => Code::KeyK,
        "L" => Code::KeyL,
        "M" => Code::KeyM,
        "N" => Code::KeyN,
        "O" => Code::KeyO,
        "P" => Code::KeyP,
        "Q" => Code::KeyQ,
        "R" => Code::KeyR,
        "S" => Code::KeyS,
        "T" => Code::KeyT,
        "U" => Code::KeyU,
        "V" => Code::KeyV,
        "W" => Code::KeyW,
        "X" => Code::KeyX,
        "Y" => Code::KeyY,
        "Z" => Code::KeyZ,
        "0" => Code::Digit0,
        "1" => Code::Digit1,
        "2" => Code::Digit2,
        "3" => Code::Digit3,
        "4" => Code::Digit4,
        "5" => Code::Digit5,
        "6" => Code::Digit6,
        "7" => Code::Digit7,
        "8" => Code::Digit8,
        "9" => Code::Digit9,
        "F1" => Code::F1,
        "F2" => Code::F2,
        "F3" => Code::F3,
        "F4" => Code::F4,
        "F5" => Code::F5,
        "F6" => Code::F6,
        "F7" => Code::F7,
        "F8" => Code::F8,
        "F9" => Code::F9,
        "F10" => Code::F10,
        "F11" => Code::F11,
        "F12" => Code::F12,
        "Space" => Code::Space,
        "Tab" => Code::Tab,
        "Escape" => Code::Escape,
        "Enter" => Code::Enter,
        "Backspace" => Code::Backspace,
        "Delete" => Code::Delete,
        "Home" => Code::Home,
        "End" => Code::End,
        "PageUp" => Code::PageUp,
        "PageDown" => Code::PageDown,
        "ArrowUp" => Code::ArrowUp,
        "ArrowDown" => Code::ArrowDown,
        "ArrowLeft" => Code::ArrowLeft,
        "ArrowRight" => Code::ArrowRight,
        _ => return Err(format!("Phím không rõ: {}", key)),
    };
    Ok(code)
}
