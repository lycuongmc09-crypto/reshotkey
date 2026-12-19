use reshotkey::hotkey::{normalize, Hotkey};

#[test]
fn parse_ctrl_alt_digit() {
    let hk = Hotkey::parse("Ctrl+Alt+1").expect("Ctrl+Alt+1 phai parse duoc");
    assert!(hk.ctrl, "Ctrl+Alt+1: ctrl phai true");
    assert!(hk.alt, "Ctrl+Alt+1: alt phai true");
    assert!(!hk.shift, "Ctrl+Alt+1: shift phai false");
    assert!(!hk.super_, "Ctrl+Alt+1: super_ phai false");
    assert_eq!(hk.key, "1", "Ctrl+Alt+1: key phai la 1");
}

#[test]
fn parse_alt_f5_lowercase() {
    let hk = Hotkey::parse("alt+f5").expect("alt+f5 phai parse duoc");
    assert!(!hk.ctrl, "alt+f5: ctrl phai false");
    assert!(hk.alt, "alt+f5: alt phai true");
    assert!(!hk.shift, "alt+f5: shift phai false");
    assert!(!hk.super_, "alt+f5: super_ phai false");
    assert_eq!(hk.key, "F5", "alt+f5: key canonical phai la F5");
}

#[test]
fn parse_ctrl_shift_letter() {
    let hk = Hotkey::parse("ctrl+shift+r").expect("ctrl+shift+r phai parse duoc");
    assert!(hk.ctrl, "ctrl+shift+r: ctrl phai true");
    assert!(!hk.alt, "ctrl+shift+r: alt phai false");
    assert!(hk.shift, "ctrl+shift+r: shift phai true");
    assert!(!hk.super_, "ctrl+shift+r: super_ phai false");
    assert_eq!(hk.key, "R", "ctrl+shift+r: key canonical phai la R");
}

#[test]
fn parse_win_space() {
    let hk = Hotkey::parse("Win+Space").expect("Win+Space phai parse duoc");
    assert!(!hk.ctrl, "Win+Space: ctrl phai false");
    assert!(!hk.alt, "Win+Space: alt phai false");
    assert!(!hk.shift, "Win+Space: shift phai false");
    assert!(hk.super_, "Win+Space: super_ phai true");
    assert_eq!(hk.key, "Space", "Win+Space: key phai la Space");
}

#[test]
fn parse_dash_separator_equals_plus() {
    let dashed = Hotkey::parse("Ctrl-Alt-2").expect("Ctrl-Alt-2 phai parse duoc");
    let plused = Hotkey::parse("Ctrl+Alt+2").expect("Ctrl+Alt+2 phai parse duoc");
    assert_eq!(dashed, plused, "dau - va dau + phai cho cung mot Hotkey");
}

#[test]
fn parse_aliases() {
    let escape = Hotkey::parse("Control+Escape").expect("Control+Escape phai parse duoc");
    assert!(escape.ctrl, "Control+Escape: Control la alias cua Ctrl");
    assert_eq!(escape.key, "Escape", "Control+Escape: key phai la Escape");

    let up = Hotkey::parse("WINDOWS+UP").expect("WINDOWS+UP phai parse duoc");
    assert!(up.super_, "WINDOWS+UP: WINDOWS la alias cua Win");
    assert_eq!(up.key, "ArrowUp", "WINDOWS+UP: key canonical phai la ArrowUp");

    let pgdn = Hotkey::parse("Ctrl+PgDn").expect("Ctrl+PgDn phai parse duoc");
    assert!(pgdn.ctrl, "Ctrl+PgDn: ctrl phai true");
    assert_eq!(pgdn.key, "PageDown", "Ctrl+PgDn: alias PgDn phai la PageDown");
}

#[test]
fn parse_trims_spaces_around_tokens() {
    let hk = Hotkey::parse(" Ctrl + Alt + A ").expect("chuoi co khoang trang phai parse duoc");
    assert!(hk.ctrl, "spaces: ctrl phai true");
    assert!(hk.alt, "spaces: alt phai true");
    assert_eq!(hk.key, "A", "spaces: key phai la A");
}

#[test]
fn parse_errors() {
    let cases = [
        "",
        "A",
        "Ctrl+",
        "Ctrl+Alt",
        "Ctrl+Ctrl+1",
        "Ctrl+A+B",
        "Ctrl+Alt+FOO",
        "Ctrl++1",
        "F5",
    ];
    for case in cases {
        let result = Hotkey::parse(case);
        assert!(
            result.is_err(),
            "parse({case:?}) phai loi nhung nhan duoc {result:?}"
        );
    }
}

#[test]
fn format_canonical() {
    let hk = Hotkey {
        ctrl: true,
        alt: true,
        shift: false,
        super_: false,
        key: "1".to_string(),
    };
    assert_eq!(hk.format(), "Ctrl+Alt+1", "format Ctrl+Alt+1");

    let all = Hotkey {
        ctrl: true,
        alt: true,
        shift: true,
        super_: true,
        key: "F12".to_string(),
    };
    assert_eq!(
        all.format(),
        "Ctrl+Alt+Shift+Win+F12",
        "format day du modifier theo thu tu Ctrl,Alt,Shift,Win"
    );
}

#[test]
fn normalize_canonical_forms() {
    assert_eq!(
        normalize("alt+ctrl+1").expect("alt+ctrl+1 phai normalize duoc"),
        "Ctrl+Alt+1",
        "normalize phai sap thu tu Ctrl truoc Alt"
    );
    assert_eq!(
        normalize("ctrl-shift-f12").expect("ctrl-shift-f12 phai normalize duoc"),
        "Ctrl+Shift+F12",
        "normalize phai dung dau + va thu tu Ctrl,Shift"
    );
}

#[test]
fn normalize_idempotent_and_roundtrip() {
    for sample in ["Ctrl+Alt+1", "Shift+F5", "Win+Space", "Ctrl+Alt+Shift+Win+A"] {
        let once = normalize(sample).unwrap_or_else(|e| panic!("normalize({sample}) loi: {e}"));
        let twice = normalize(&once)
            .unwrap_or_else(|e| panic!("normalize(normalize({sample})) loi: {e}"));
        assert_eq!(twice, once, "normalize phai idempotent cho {sample}");

        let parsed = Hotkey::parse(sample)
            .unwrap_or_else(|e| panic!("parse({sample}) loi: {e}"));
        assert_eq!(
            parsed.format(),
            once,
            "format(parse({sample})) phai bang normalize({sample})"
        );
        let reparsed = Hotkey::parse(&parsed.format())
            .unwrap_or_else(|e| panic!("parse(format(parse({sample}))) loi: {e}"));
        assert_eq!(reparsed, parsed, "roundtrip parse/format phai giu nguyen {sample}");
    }
}

#[test]
fn to_global_hotkey_valid() {
    let hk = Hotkey::parse("Ctrl+Alt+1").expect("Ctrl+Alt+1 phai parse duoc");
    assert!(
        hk.to_global_hotkey().is_ok(),
        "Ctrl+Alt+1 phai map duoc sang global-hotkey"
    );

    let hk = Hotkey::parse("Shift+F5").expect("Shift+F5 phai parse duoc");
    assert!(
        hk.to_global_hotkey().is_ok(),
        "Shift+F5 phai map duoc sang global-hotkey"
    );
}

#[test]
fn to_global_hotkey_unknown_key() {
    let hk = Hotkey {
        ctrl: true,
        alt: true,
        shift: false,
        super_: false,
        key: "F13".to_string(),
    };
    let result = hk.to_global_hotkey();
    assert!(result.is_err(), "key la F13 phai loi khi map sang global-hotkey");
}
