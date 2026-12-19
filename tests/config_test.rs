use reshotkey::config::{
    fallback_presets, load, save, seed_from_modes, validate, Config, Preset,
};
use reshotkey::display::Mode;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

static COUNTER: AtomicU32 = AtomicU32::new(0);

fn valid_preset() -> Preset {
    Preset {
        name: "PC 1".to_string(),
        width: 1920,
        height: 1080,
        refresh: 60,
        hotkey: "Ctrl+Alt+1".to_string(),
    }
}

fn config_with(presets: Vec<Preset>) -> Config {
    Config {
        presets,
        monitor: "DISPLAY1".to_string(),
        restore_on_exit: true,
        start_with_windows: false,
    }
}

fn mode(width: u32, height: u32, refresh: u32) -> Mode {
    Mode {
        width,
        height,
        refresh,
    }
}

fn temp_config_path(tag: &str) -> PathBuf {
    let n = COUNTER.fetch_add(1, Ordering::SeqCst);
    std::env::temp_dir()
        .join(format!("reshotkey-test-{}-{}-{}", std::process::id(), n, tag))
        .join("config.json")
}

fn cleanup(path: &PathBuf) {
    // path la <temp-root>/config.json (hoac thu muc goc cua no); xoa ca thu muc goc.
    if let Some(root) = path.parent() {
        let _ = std::fs::remove_dir_all(root);
    }
}

#[test]
fn fallback_presets_exact() {
    let expected = vec![
        Preset {
            name: "Full HD 60Hz".to_string(),
            width: 1920,
            height: 1080,
            refresh: 60,
            hotkey: "Ctrl+Alt+1".to_string(),
        },
        Preset {
            name: "720p tiết kiệm".to_string(),
            width: 1280,
            height: 720,
            refresh: 60,
            hotkey: "Ctrl+Alt+2".to_string(),
        },
    ];
    assert_eq!(
        fallback_presets(),
        expected,
        "fallback_presets phai dung ten/truong/thu tu theo contract"
    );
}

#[test]
fn seed_from_modes_empty_uses_fallback() {
    let cfg = seed_from_modes("DISPLAY2", &[], None);
    assert_eq!(cfg.presets, fallback_presets(), "modes rong phai dung fallback_presets");
    assert!(cfg.restore_on_exit, "seed mac dinh restore_on_exit = true");
    assert!(!cfg.start_with_windows, "seed mac dinh start_with_windows = false");
    assert_eq!(cfg.monitor, "DISPLAY2", "monitor phai duoc giu nguyen");
}

#[test]
fn seed_from_modes_three_candidates() {
    let modes = vec![
        mode(1920, 1080, 60),
        mode(1920, 1080, 144),
        mode(2560, 1440, 60),
        mode(2560, 1440, 165),
        mode(1280, 720, 60),
        mode(1280, 720, 30),
        mode(1024, 768, 75),
    ];
    let cfg = seed_from_modes("DISPLAY2", &modes, None);

    assert_eq!(cfg.monitor, "DISPLAY2", "monitor phai la DISPLAY2");
    assert!(cfg.restore_on_exit, "seed restore_on_exit = true");
    assert!(!cfg.start_with_windows, "seed start_with_windows = false");
    assert_eq!(cfg.presets.len(), 3, "seed phai co dung 3 preset");

    let p1 = &cfg.presets[0];
    assert_eq!(
        (p1.width, p1.height, p1.refresh),
        (2560, 1440, 165),
        "preset 1 phai la native Hz cao nhat"
    );
    assert!(
        p1.name.starts_with("Đầy đủ"),
        "preset 1 ten phai bat dau bang Đầy đủ, nhan duoc {:?}",
        p1.name
    );
    assert_eq!(p1.hotkey, "Ctrl+Alt+1", "preset 1 hotkey");

    let p2 = &cfg.presets[1];
    assert_eq!(
        (p2.width, p2.height, p2.refresh),
        (2560, 1440, 60),
        "preset 2 phai la native @60"
    );
    assert!(
        p2.name.starts_with("Tiêu chuẩn"),
        "preset 2 ten phai bat dau bang Tiêu chuẩn, nhan duoc {:?}",
        p2.name
    );
    assert_eq!(p2.hotkey, "Ctrl+Alt+2", "preset 2 hotkey");

    let p3 = &cfg.presets[2];
    assert_eq!(
        (p3.width, p3.height, p3.refresh),
        (1280, 720, 60),
        "preset 3 phai la 1280x720 Hz cao nhat"
    );
    assert!(
        p3.name.starts_with("Tiết kiệm"),
        "preset 3 ten phai bat dau bang Tiết kiệm, nhan duoc {:?}",
        p3.name
    );
    assert_eq!(p3.hotkey, "Ctrl+Alt+3", "preset 3 hotkey");
}

#[test]
fn seed_from_modes_dedupes_when_native_max_is_60_variant_present() {
    let modes = vec![
        mode(1920, 1080, 144),
        mode(1920, 1080, 60),
        mode(1280, 720, 60),
    ];
    let cfg = seed_from_modes("DISPLAY1", &modes, None);
    assert_eq!(cfg.presets.len(), 3, "seed phai co 3 preset");

    let dims: Vec<(u32, u32, u32)> = cfg
        .presets
        .iter()
        .map(|p| (p.width, p.height, p.refresh))
        .collect();
    assert_eq!(
        dims,
        vec![(1920, 1080, 144), (1920, 1080, 60), (1280, 720, 60)],
        "thu tu seed: native max Hz, native @60, 720p"
    );
    let hotkeys: Vec<&str> = cfg.presets.iter().map(|p| p.hotkey.as_str()).collect();
    assert_eq!(
        hotkeys,
        vec!["Ctrl+Alt+1", "Ctrl+Alt+2", "Ctrl+Alt+3"],
        "hotkey seed theo thu tu 1/2/3"
    );
}

#[test]
fn seed_from_modes_without_native_60_has_no_dupes() {
    let modes = vec![mode(1920, 1080, 144), mode(1280, 720, 60)];
    let cfg = seed_from_modes("DISPLAY1", &modes, None);
    assert_eq!(cfg.presets.len(), 2, "thieu native@60 thi chi co 2 preset, khong chep");

    let dims: Vec<(u32, u32, u32)> = cfg
        .presets
        .iter()
        .map(|p| (p.width, p.height, p.refresh))
        .collect();
    assert_eq!(dims[0], (1920, 1080, 144), "preset 1 la native Hz cao nhat");
    assert_eq!(dims[1], (1280, 720, 60), "preset 2 la 720p");
    assert_ne!(dims[0], dims[1], "khong duoc trung mode giua cac preset");
    assert_eq!(cfg.presets[0].hotkey, "Ctrl+Alt+1", "preset 1 hotkey");
    assert_eq!(cfg.presets[1].hotkey, "Ctrl+Alt+2", "preset 2 hotkey");
}

#[test]
fn load_missing_file_is_none() {
    let path = temp_config_path("missing");
    let result = load(&path);
    assert_eq!(result, Ok(None), "file chua ton tai phai tra Ok(None)");
    cleanup(&path);
}

#[test]
fn save_load_roundtrip_nested_dir() {
    let base = temp_config_path("roundtrip");
    let root = base
        .parent()
        .expect("temp path phai co thu muc cha")
        .to_path_buf();
    let path = root.join("nested").join("deeper").join("config.json");

    let cfg = Config {
        presets: vec![
            Preset {
                name: "PC 1".to_string(),
                width: 1920,
                height: 1080,
                refresh: 144,
                hotkey: "Ctrl+Alt+1".to_string(),
            },
            Preset {
                name: "Tiet kiem".to_string(),
                width: 1280,
                height: 720,
                refresh: 60,
                hotkey: String::new(),
            },
        ],
        monitor: "DISPLAY3".to_string(),
        restore_on_exit: false,
        start_with_windows: false,
    };

    let saved = save(&path, &cfg);
    assert!(saved.is_ok(), "save vao thu muc chua ton tai phai OK, nhan duoc {saved:?}");

    let raw = std::fs::read_to_string(&path).expect("sau save phai doc duoc file config");
    assert!(
        raw.contains("\"restore_on_exit\""),
        "JSON ghi ra phai chua khoa restore_on_exit, noi dung: {raw}"
    );
    assert!(
        raw.contains("\"hotkey\""),
        "JSON ghi ra phai chua khoa hotkey, noi dung: {raw}"
    );

    let loaded = load(&path).expect("load sau save phai OK");
    assert_eq!(loaded, Some(cfg), "load phai tra ve config giong het config da luu");

    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn load_corrupt_file_is_err() {
    let path = temp_config_path("corrupt");
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).expect("tao thu muc temp cho corrupt test");
    }
    std::fs::write(&path, "{").expect("ghi file hong cho corrupt test");
    let result = load(&path);
    assert!(result.is_err(), "JSON hong phai tra Err, nhan duoc {result:?}");
    cleanup(&path);
}

#[test]
fn validate_rejects_invalid_configs() {
    // Khong co preset nao.
    let result = validate(&config_with(vec![]));
    assert!(result.is_err(), "0 preset phai loi, nhan duoc {result:?}");

    // Ten trang (chi khoang trang).
    let mut p = valid_preset();
    p.name = "  ".to_string();
    let result = validate(&config_with(vec![p]));
    assert!(result.is_err(), "ten trang phai loi, nhan duoc {result:?}");

    // Ten trung khong phan biet hoa thuong.
    let mut a = valid_preset();
    a.name = "PC".to_string();
    let mut b = valid_preset();
    b.name = "pc".to_string();
    b.hotkey = "Ctrl+Alt+2".to_string();
    let result = validate(&config_with(vec![a, b]));
    assert!(result.is_err(), "ten trung khong phan biet hoa thuong phai loi, nhan duoc {result:?}");

    // Width duoi nguong.
    let mut p = valid_preset();
    p.width = 319;
    let result = validate(&config_with(vec![p]));
    assert!(result.is_err(), "width 319 phai loi, nhan duoc {result:?}");

    // Height vuot nguong.
    let mut p = valid_preset();
    p.height = 16385;
    let result = validate(&config_with(vec![p]));
    assert!(result.is_err(), "height 16385 phai loi, nhan duoc {result:?}");

    // Refresh qua thap (khac 0).
    let mut p = valid_preset();
    p.refresh = 10;
    let result = validate(&config_with(vec![p]));
    assert!(result.is_err(), "refresh 10 phai loi, nhan duoc {result:?}");

    // Refresh qua cao.
    let mut p = valid_preset();
    p.refresh = 361;
    let result = validate(&config_with(vec![p]));
    assert!(result.is_err(), "refresh 361 phai loi, nhan duoc {result:?}");

    // Hotkey khong co modifier.
    let mut p = valid_preset();
    p.hotkey = "1".to_string();
    let result = validate(&config_with(vec![p]));
    assert!(result.is_err(), "hotkey \"1\" (khong modifier) phai loi, nhan duoc {result:?}");

    // Hotkey trung sau chuan hoa.
    let mut a = valid_preset();
    a.hotkey = "Ctrl+Alt+1".to_string();
    let mut b = valid_preset();
    b.name = "PC 2".to_string();
    b.hotkey = "alt+ctrl+1".to_string();
    let result = validate(&config_with(vec![a, b]));
    assert!(result.is_err(), "hotkey trung sau chuan hoa phai loi, nhan duoc {result:?}");

    // Key khong biet.
    let mut p = valid_preset();
    p.hotkey = "Ctrl+FOO".to_string();
    let result = validate(&config_with(vec![p]));
    assert!(result.is_err(), "hotkey Ctrl+FOO phai loi, nhan duoc {result:?}");
}

#[test]
fn validate_accepts_boundary_configs() {
    // Refresh 0 = dung Hz hien tai.
    let mut p = valid_preset();
    p.refresh = 0;
    let result = validate(&config_with(vec![p]));
    assert!(result.is_ok(), "refresh 0 phai hop le, nhan duoc {result:?}");

    // Hotkey rong = khong phim tat.
    let mut p = valid_preset();
    p.hotkey = String::new();
    let result = validate(&config_with(vec![p]));
    assert!(result.is_ok(), "hotkey rong phai hop le, nhan duoc {result:?}");

    // Width o bien duoi 320.
    let mut p = valid_preset();
    p.width = 320;
    let result = validate(&config_with(vec![p]));
    assert!(result.is_ok(), "width 320 (bien) phai hop le, nhan duoc {result:?}");

    // Refresh o bien tren 360.
    let mut p = valid_preset();
    p.refresh = 360;
    let result = validate(&config_with(vec![p]));
    assert!(result.is_ok(), "refresh 360 (bien) phai hop le, nhan duoc {result:?}");
}
