use reshotkey::display::{dedupe_sort_modes, win32_device_name, Mode};

fn mode(width: u32, height: u32, refresh: u32) -> Mode {
    Mode {
        width,
        height,
        refresh,
    }
}

#[test]
fn dedupe_sort_modes_sorts_desc_and_dedupes() {
    let input = vec![
        mode(800, 600, 60),
        mode(1920, 1080, 60),
        mode(1920, 1080, 144),
        mode(800, 600, 60),
        mode(1280, 720, 60),
    ];
    let expected = vec![
        mode(1920, 1080, 144),
        mode(1920, 1080, 60),
        mode(1280, 720, 60),
        mode(800, 600, 60),
    ];
    assert_eq!(
        dedupe_sort_modes(input),
        expected,
        "sort giam dan width,height,refresh roi dedup"
    );
}

#[test]
fn dedupe_sort_modes_empty_and_single() {
    assert_eq!(
        dedupe_sort_modes(vec![]),
        Vec::<Mode>::new(),
        "danh sach rong phai tra rong"
    );

    let single = vec![mode(1024, 768, 75)];
    assert_eq!(
        dedupe_sort_modes(single.clone()),
        single,
        "mot mode phai giu nguyen"
    );
}

#[test]
fn win32_device_name_prefixes_short_name() {
    assert_eq!(
        win32_device_name("DISPLAY1"),
        r"\\.\DISPLAY1",
        "ten ngan DISPLAY1 phai them prefix win32"
    );
}

#[test]
fn win32_device_name_is_idempotent() {
    let once = win32_device_name("DISPLAY2");
    assert_eq!(
        win32_device_name(&once),
        once,
        "goi lai len chuoi da co prefix khong duoc them prefix nua"
    );
    assert_eq!(
        win32_device_name(r"\\.\DISPLAY2"),
        r"\\.\DISPLAY2",
        "chuoi da co prefix phai giu nguyen"
    );
}
