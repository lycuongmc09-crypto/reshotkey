# CONTRACT v2 - ResHotkey Rust (đóng băng, main-only sửa)

Viết lại từ bản Go: cửa sổ egui native + tray + hotkey toàn cục. QoL là ưu tiên số 1.
Build/test/packaging chạy trên GitHub Actions (windows-latest). Local chỉ targeted: --version, --list (đọc).
Package: crate reshotkey (lib: config/hotkey/display; bin: main/app/tray/autostart).

## Checklist QoL (bắt buộc, từ phàn nàn bản Go)
- Q1 Không web/port: app mở cửa sổ cấu hình native. Đóng cửa sổ = ẩn xuống tray (app vẫn chạy, hotkey còn sống); Thoát thật qua menu tray hoặc nút Thoát trong cửa sổ. Lần đóng đầu nhắc trong tooltip/status lần mở sau.
- Q2 Preset chọn Mode bằng dropdown từ danh sách mode THẬT của màn hình đã chọn (không nhập tay W/H/Hz). Mode của preset không có trên màn đó -> cảnh báo inline màu cam, vẫn lưu được.
- Q3 Chọn màn hình bằng dropdown (nhãn: DISPLAY1 — hiện tại 1920x1080@60).
- Q4 Hotkey: nút "Nhấn phím tắt…" bắt phím trực tiếp (kèm Esc hủy, nút X xóa) + vẫn sửa text được.
- Q5 Lỗi validate hiện inline dưới dòng preset; lưu xong đăng ký lại phím tắt ngay và báo rõ theo TÊN preset nếu phím bị app khác chiếm.
- Q6 Menu tray: preset có tick khi đang áp dụng; click trái/nháy đúp icon mở cửa sổ; tooltip hướng dẫn "Nhấp chuột phải: menu - Nhấp đúp: cấu hình".
- Q7 Chạy 2 bản -> hộp thoại "đang chạy rồi", không lỗi khó hiểu.
- Q8 Tự khởi động cùng Windows: đúng đường dẫn exe, KHÔNG tham số lạ (bản Go lỗi cờ -tray không tồn tại). Bật/tắt ăn ngay.
- Q9 Cấu hình lần đầu tự seed từ mode thật của màn hình (mode native Hz max, mode native @60, tiết kiệm 1280x720) - không mặc định 144Hz mù quáng.
- Q10 Preset đang áp dụng được highlight + nhãn "Đang áp dụng" trong cửa sổ và tray.
- Q11 Nút "Khôi phục độ phân giải gốc" áp dụng ngay mode gốc lúc mở app (không cần thoát).
- Q12 Nút "Mở thư mục cấu hình" (explorer).

## config.rs (lib, T1)
- Preset { name: String, width: u32, height: u32, refresh: u32, hotkey: String } derive Debug Clone PartialEq Serialize Deserialize. hotkey rỗng = không phím tắt.
- Config { presets: Vec<Preset>, monitor: String, restore_on_exit: bool, start_with_windows: bool } (cùng derive, monitor = device ngắn kiểu DISPLAY1, rỗng coi như DISPLAY1).
- config_path() -> PathBuf: %LOCALAPPDATA%\ResHotkey\config.json; thiếu biến -> <exe_dir>\config.json.
- load(path) -> Result<Option<Config>, String>: chưa có file -> Ok(None); JSON hỏng -> Err tiếng Việt kèm path.
- save(path, cfg) -> Result<(),String>: validate trước; tạo thư mục; ghi temp cùng thư mục rồi rename; JSON indent 2 + newline.
- validate(cfg): >=1 preset; tên không rỗng/trùng (không phân biệt hoa thường); width/height [320,16384]; refresh 0 hoặc [24,360]; hotkey parse được; hotkey chuẩn hóa trùng -> lỗi. (Dùng crate::hotkey.)
- seed_from_modes(monitor: &str, modes: &[Mode], current: Option<Mode>) -> Config: thuần, chọn tối đa 3 ứng viên theo thứ tự: (native = mode rộng nhất/cao nhất, Hz cao nhất trong nhóm đó), (native @60Hz nếu có), (1280x720 Hz cao nhất nếu có); bỏ trùng; đặt tên "Đầy đủ {}x{}@{}", "Tiêu chuẩn {}x{}@{}", "Tiết kiệm {}x{}@{}"; hotkey Ctrl+Alt+1/2/3 theo thứ tự; restore_on_exit=true, start_with_windows=false. modes rỗng -> fallback_presets().
- fallback_presets() -> Vec<Preset>: [("Full HD 60Hz",1920,1080,60,"Ctrl+Alt+1"), ("720p tiết kiệm",1280,720,60,"Ctrl+Alt+2")].

## hotkey.rs (lib, T2)
- Hotkey { ctrl, alt, shift, super_: bool, key: String } derive Debug Clone PartialEq Eq. key canonical: "A"-"Z","0"-"9","F1"-"F12","Space","Tab","Escape","ArrowUp","ArrowDown","ArrowLeft","ArrowRight","Home","End","PageUp","PageDown","Delete","Backspace","Enter".
- parse(s): tách bằng '+' hoặc '-', TrimSpace, không phân biệt hoa thường. Modifier: ctrl/control, alt, shift, win/windows/super/meta. Bắt buộc >=1 modifier; không trùng modifier; đúng 1 phím chính. Alias phím: esc->Escape, space->Space, up/down/left/right, pageup/pagedown, pgup/pgdn, del->Delete, enter/return->Enter.
- format(): canonical "Ctrl+Alt+Shift+Win+KEY" theo thứ tự Ctrl,Alt,Shift,Win.
- to_global_hotkey(): map sang global_hotkey::hotkey::{HotKey, Modifiers, Code} (Code::KeyA/Digit1/F1/Space/ArrowUp...; Modifiers CONTROL/ALT/SHIFT/SUPER). Không map được -> Err.
- normalize(s) = parse rồi format.
- Hàm thuần, không đụng Win32.

## display.rs (lib, T3)
- Mode { width: u32, height: u32, refresh: u32 } derive Debug Clone Copy PartialEq Eq Hash Serialize Deserialize, #[serde(rename_all="camelCase")].
- MonitorInfo { device: String, label: String, current: Option<Mode> }.
- win32_device_name(device): nếu chưa có prefix thì thêm \\.\ -> ví dụ \.\DISPLAY1 (dạng đầy đủ trong code là format!(r"\\.\{}", device)).
- list_monitors() -> Vec<MonitorInfo>: thử DISPLAY1..=DISPLAY8 (tên ngắn); giữ thiết bị có current hoặc modes; label = format!("{} — hiện tại {}x{}@{}", device, ...) hoặc không rõ thì chỉ device.
- list_modes(device) -> Vec<Mode>: EnumDisplaySettingsW lặp iModeNum, dedupe_sort_modes.
- current_mode(device) -> Option<Mode>: ENUM_CURRENT_SETTINGS.
- dedupe_sort_modes(Vec<Mode>) -> Vec<Mode>: thuần, sort giảm dần width,height,refresh rồi dedup (foundation đã cài đúng - giữ nguyên).
- apply_mode(device, mode) -> Result<(),String>: dựng DEVMODEW (dmSize, dmFields=DM_PELSWIDTH|DM_PELSHEIGHT|DM_DISPLAYFREQUENCY khi refresh>0, dmPelsWidth/Height/Frequency), ChangeDisplaySettingsExW với CDS_TEST trước (không hỗ trợ -> Err nói rõ WxH@Hz), áp thật flags=0, đọc lại current để xác nhận khớp (refresh>0 thì khớp cả Hz) không khớp -> Err. Dùng windows crate: windows::Win32::Graphics::Gdi::{EnumDisplaySettingsW, ChangeDisplaySettingsExW, DEVMODEW} + consts DM_* / CDS_TEST trong cùng module; device PCWSTR từ HSTRING qua win32_device_name.
- apply_preset(device, preset): mode từ preset (refresh=0 -> lấy Hz hiện tại nếu có).

## autostart.rs (bin, T4 cùng card)
- set_enabled(bool) -> Result<(),String>: winreg HKCU\Software\Microsoft\Windows\CurrentVersion\Run, value "ResHotkey" = quoted current_exe (chỉ đường dẫn, KHÔNG tham số); false -> xóa value (không lỗi nếu chưa có).
- is_enabled() -> bool: đọc value tồn tại.

## tray.rs (bin, T4)
API đã kiểm chứng từ README tray-icon (windows cần event loop trên thread tạo icon - egui/winit thỏa):
- enum TrayAction { ApplyPreset(usize), OpenConfig, ToggleAutoStart, Exit }
- TrayManager::new(cfg: &Config, active: Option<usize>) -> Result<Self,String>
- refresh(&mut self, cfg: &Config, active: Option<usize>) -> Result<(),String>: dựng lại menu (preset dạng CheckMenuItem tick theo active; mục mở cấu hình; autostart CheckMenuItem theo cfg.start_with_windows; Thoát). Gọi TrayIcon::set_menu nếu có, không có thì tạo lại icon (chấp nhận được).
- poll_actions(&mut self) -> Vec<TrayAction>: rút cạn TrayIconEvent::receiver().try_recv() (Click/DoubleClick -> OpenConfig) và tray_icon::menu::MenuEvent::receiver().try_recv() (map theo MenuId: "preset-{i}", "open-config", "toggle-autostart", "exit").
- Pattern bắt buộc: TrayIconBuilder::new().with_menu(Box::new(menu)).with_tooltip("ResHotkey — nhấp đúp để cấu hình, nhấp chuột phải để chọn độ phân giải").with_icon(icon).build(); menu types từ tray_icon::menu::{Menu, MenuItem, CheckMenuItem, PredefinedMenuItem, MenuId, MenuEvent}.
- Icon: tạo RGBA 32x32 bằng code (hình chữ nhật màn hình màu cam #9A3D16 + chân đế) -> tray_icon::Icon::from_rgba(rgba, 32, 32).

## app.rs (bin, T5) + main.rs (MAIN-ONLY, đã viết)
- AppShared { cfg: Config, cfg_path: PathBuf, original: Option<(String, Mode)> } (foundation stub có sẵn - giữ nguyên signature).
- App::new(cc: &eframe::CreationContext, shared: Arc<Mutex<AppShared>>) -> Self.
- App giữ: cfg đang sửa (bản sao từ shared), managers, tray, status (String, is_error), active: Option<usize>, capture_row: Option<usize>, force_exit: bool, warned_close: bool.
- update(): (1) rút GlobalHotKeyEvent::receiver() -> apply preset + set active + tray.refresh + status; (2) tray.poll_actions(); (3) xử lý close_requested: nếu !force_exit -> CancelClose + Visible(false); (4) CentralPanel: header (mode hiện tại nút Khôi phục gốc Q11), monitor combo Q3, danh sách preset: TextEdit tên, ComboBox mode từ display::list_modes(monitor) Q2 (giá trị ngoài danh sách hiện nguyên văn kèm cảnh báo cam), nút phím tắt Q4 (capture: đọc egui Event::Key pressed đầu tiên, build Hotkey{ctrl: modifiers.ctrl, alt, shift, super_: modifiers.command && !modifiers.ctrl, key: egui Key -> canonical qua bảng map tự viết}; Esc hủy; X xóa), nút Áp dụng, nút Xóa, nhãn Đang áp dụng Q10; Thêm preset; checkbox restore_on_exit (lưu vào shared ngay khi Lưu) + start_with_windows (áp dụng ngay qua autostart + đồng bộ shared); Lưu cấu hình (validate -> save -> shared.cfg=cfg -> đăng ký lại hotkey, lỗi đăng ký theo tên preset hiện status Q5); Mở thư mục cấu hình Q12 (explorer.exe <dir>); Thoát (force_exit=true, shared.cfg=cfg hiện tại, ViewportCommand::Close).
- register_hotkeys(): GlobalHotKeyManager::new() tạo 1 lần; unregister tất cả cũ (giữ Vec<HotKey>); đăng ký từng preset có hotkey, gom lỗi theo tên preset.
- Mọi lỗi hiện tiếng Việt. Không panic: unwrap chỉ khi bất biến rõ ràng.
- main.rs đã đóng băng: CLI --list/--apply/--config/--monitor/--version/--help, single-instance mutex + MessageBox, seed lúc tạo config đầu, khôi phục mode gốc sau khi cửa sổ đóng nếu restore_on_exit. KHÔNG sửa main.rs.

## CI (đã có .github/workflows/build.yml - main-only)
windows-latest, checkout@v4, dtolnay/rust-toolchain@stable, Swatinem/rust-cache@v2, cargo test --release, cargo build --release, smoke --version, upload ResHotkey.exe (retention 14d). Job timeout 30m, concurrency cancel-in-progress, permissions contents:read.
Acceptance toàn cục: CI run xanh + artifact ResHotkey.exe tải về chạy --version/--list được.

## Quy tắc chung
- Không thêm dependency. Không sửa file card khác/main.rs/Cargo.toml/workflow.
- CI là vòng lặp compile: agent không tự build local (máy không có Rust). Viết đúng API theo contract; lỗi compile do CI sẽ do fixer sửa có log.
- Tên biến/hàm tiếng Anh; chuỗi hiển thị tiếng Việt có dấu.
