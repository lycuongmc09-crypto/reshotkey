//! ResHotkey: đổi độ phân giải bằng phím tắt toàn hệ thống. Entry point + CLI.

#![windows_subsystem = "windows"]

mod app;
mod autostart;
mod tray;

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use reshotkey::{config, display};

const VERSION: &str = "2.0.0";

struct Cli {
    list: bool,
    apply: Option<String>,
    config: Option<PathBuf>,
    monitor: Option<String>,
    version: bool,
    help: bool,
}

fn parse_args() -> Cli {
    let mut cli = Cli { list: false, apply: None, config: None, monitor: None, version: false, help: false };
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--list" => cli.list = true,
            "--version" | "-V" => cli.version = true,
            "--help" | "-h" => cli.help = true,
            "--apply" => {
                i += 1;
                cli.apply = args.get(i).cloned();
                if cli.apply.is_none() {
                    eprintln!("Lỗi: --apply cần giá trị, ví dụ --apply 1 hoặc --apply 1920x1080@60");
                    std::process::exit(2);
                }
            }
            "--config" => {
                i += 1;
                cli.config = args.get(i).map(PathBuf::from);
                if cli.config.is_none() {
                    eprintln!("Lỗi: --config cần đường dẫn");
                    std::process::exit(2);
                }
            }
            "--monitor" => {
                i += 1;
                cli.monitor = args.get(i).cloned();
                if cli.monitor.is_none() {
                    eprintln!("Lỗi: --monitor cần tên thiết bị, ví dụ DISPLAY1");
                    std::process::exit(2);
                }
            }
            other => {
                eprintln!("Lỗi: tham số không rõ: {}", other);
                print_help();
                std::process::exit(2);
            }
        }
        i += 1;
    }
    cli
}

fn print_help() {
    println!("ResHotkey {} - đổi độ phân giải bằng phím tắt", VERSION);
    println!();
    println!("Không có tham số: mở cửa sổ cấu hình + chạy nền ở khay hệ thống.");
    println!("  --list                  Liệt kê màn hình và độ phân giải khả dụng (chỉ đọc)");
    println!("  --apply <1|WxH@Hz>      Áp dụng preset theo số thứ tự hoặc mode cụ thể rồi thoát");
    println!("  --config <đường dẫn>    File cấu hình (mặc định: %LOCALAPPDATA%\\ResHotkey\\config.json)");
    println!("  --monitor <DISPLAY1>    Màn hình đích cho --apply");
    println!("  --version               In phiên bản");
    println!("  --help                  Hiển thị trợ giúp này");
}

fn load_or_seed(path: &Path) -> Result<config::Config, String> {
    match config::load(path)? {
        Some(cfg) => {
            config::validate(&cfg)?;
            Ok(cfg)
        }
        None => {
            let monitors = display::list_monitors();
            let (device, modes, current) = match monitors.first() {
                Some(m) => (m.device.clone(), display::list_modes(&m.device), m.current),
                None => ("DISPLAY1".to_string(), Vec::new(), None),
            };
            let cfg = config::seed_from_modes(&device, &modes, current);
            config::save(path, &cfg)?;
            eprintln!("Đã tạo cấu hình mặc định: {}", path.display());
            Ok(cfg)
        }
    }
}

fn parse_mode_spec(spec: &str) -> Result<display::Mode, String> {
    let (wh, hz) = match spec.split_once('@') {
        Some((w, h)) => (w, h.parse::<u32>().map_err(|_| format!("Tần số không hợp lệ: {}", h))?),
        None => (spec, 0),
    };
    let (w, h) = wh
        .split_once('x')
        .ok_or_else(|| format!("Định dạng sai, dùng WxH@Hz, ví dụ 1920x1080@60 (nhận được: {})", spec))?;
    let width: u32 = w.trim().parse().map_err(|_| format!("Chiều rộng không hợp lệ: {}", w))?;
    let height: u32 = h.trim().parse().map_err(|_| format!("Chiều cao không hợp lệ: {}", h))?;
    Ok(display::Mode { width, height, refresh: hz })
}

fn fail(msg: String) -> ! {
    eprintln!("Lỗi: {}", msg);
    std::process::exit(1);
}

fn run_list() -> ! {
    let monitors = display::list_monitors();
    if monitors.is_empty() {
        eprintln!("Không phát hiện màn hình nào (máy ảo không có màn hình thật?).");
        std::process::exit(1);
    }
    for m in &monitors {
        match m.current {
            Some(c) => println!("{}: hiện tại {}x{}@{}", m.device, c.width, c.height, c.refresh),
            None => println!("{}: không rõ mode hiện tại", m.device),
        }
        for mode in display::list_modes(&m.device) {
            println!("  {}x{}@{}", mode.width, mode.height, mode.refresh);
        }
    }
    std::process::exit(0);
}

fn run_apply(cli: &Cli, path: &Path) -> ! {
    let cfg = match load_or_seed(path) {
        Ok(c) => c,
        Err(e) => fail(e),
    };
    let device = cli.monitor.clone().unwrap_or_else(|| cfg.monitor.clone());
    let spec = cli.apply.clone().unwrap_or_default();
    let result = if let Ok(n) = spec.parse::<usize>() {
        if n == 0 || n > cfg.presets.len() {
            Err(format!("Số thứ tự preset không hợp lệ: {} (có {} preset)", n, cfg.presets.len()))
        } else {
            display::apply_preset(&device, &cfg.presets[n - 1])
        }
    } else {
        match parse_mode_spec(&spec) {
            Ok(mode) => display::apply_mode(&device, &mode),
            Err(e) => Err(e),
        }
    };
    match result {
        Ok(()) => {
            println!("Đã áp dụng: {}", spec);
            std::process::exit(0);
        }
        Err(e) => fail(e),
    }
}

enum SingleInstance {
    Owned(windows::Win32::Foundation::HANDLE),
    AlreadyRunning,
    Unknown,
}

fn acquire_single_instance() -> SingleInstance {
    use windows::core::w;
    use windows::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS};
    use windows::Win32::System::Threading::CreateMutexW;
    match unsafe { CreateMutexW(None, false, w!("ResHotkeySingleInstanceMutex")) } {
        Ok(handle) => {
            if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
                SingleInstance::AlreadyRunning
            } else {
                SingleInstance::Owned(handle)
            }
        }
        Err(_) => SingleInstance::Unknown,
    }
}

fn show_already_running() {
    use windows::core::w;
    use windows::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONINFORMATION, MB_OK};
    unsafe {
        let _ = MessageBoxW(
            windows::Win32::Foundation::HWND::default(),
            w!("ResHotkey đang chạy rồi. Nhìn icon ở khay hệ thống (góc phải thanh tác vụ) để mở cửa sổ cấu hình."),
            w!("ResHotkey"),
            MB_OK | MB_ICONINFORMATION,
        );
    }
}

fn run_gui(cli: &Cli, path: PathBuf) -> ! {
    let _instance = match acquire_single_instance() {
        SingleInstance::AlreadyRunning => {
            show_already_running();
            std::process::exit(1);
        }
        SingleInstance::Owned(h) => Some(h),
        SingleInstance::Unknown => None,
    };

    let cfg = match load_or_seed(&path) {
        Ok(c) => c,
        Err(e) => fail(e),
    };
    let original = display::current_mode(&cfg.monitor).map(|m| (cfg.monitor.clone(), m));
    let shared = Arc::new(Mutex::new(app::AppShared { cfg, cfg_path: path, original: original.clone() }));

    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([460.0, 620.0])
            .with_min_inner_size([400.0, 440.0])
            .with_title("ResHotkey - Đổi độ phân giải bằng phím tắt"),
        ..Default::default()
    };
    let shared_for_app = shared.clone();
    let result = eframe::run_native(
        "ResHotkey",
        options,
        Box::new(move |cc| Ok(Box::new(app::App::new(cc, shared_for_app)))),
    );
    if let Err(e) = result {
        fail(format!("Không mở được cửa sổ: {}", e));
    }

    if let Ok(guard) = shared.lock() {
        if guard.cfg.restore_on_exit {
            if let Some((device, mode)) = &guard.original {
                if let Err(e) = display::apply_mode(device, mode) {
                    eprintln!("Cảnh báo: không khôi phục được độ phân giải gốc: {}", e);
                }
            }
        }
    }
    let _ = cli;
    std::process::exit(0);
}

fn main() {
    let cli = parse_args();
    if cli.help {
        print_help();
        return;
    }
    if cli.version {
        println!("reshotkey {}", VERSION);
        return;
    }
    if cli.list {
        run_list();
    }
    let path = cli.config.clone().unwrap_or_else(config::config_path);
    if cli.apply.is_some() {
        run_apply(&cli, &path);
    }
    run_gui(&cli, path);
}
