# swarm_prefix.md - ResHotkey Rust v2
REPO: C:\Users\Admin\Downloads\ResHotkeyRust  STACK: Rust 2021, eframe 0.29 (egui), tray-icon 0.28, global-hotkey 0.11, windows 0.58, winreg 0.52, serde. Windows-only.
REPO MAP: src/lib.rs | src/config.rs T1 | src/hotkey.rs T2 | src/display.rs T3 | src/tray.rs+src/autostart.rs T4 | src/app.rs T5 | src/main.rs MAIN-ONLY frozen | tests T6 | README T7
CONTRACT: CONTRACT.md v2 (dong bang - doc ky, giu nguyen signature). QoL Q1-Q12 la bat buoc.
BUILD/TEST: GitHub Actions windows-latest (cargo test --release + cargo build --release). May local KHONG co Rust -> khong tu build; CI log la bang chung, main push sau moi burst.
RULES
- Chi sua file thuoc card. Khong sua main.rs/Cargo.toml/workflow/CONTRACT.md.
- Khong them dependency. Khong git commit/push (main la committer duy nhat).
- Khong goi apply_mode voi mode khac hien tai trong code test; test chi ham thuan.
- Loi hien thi tieng Viet co dau. Ten ham/bien tieng Anh.
OUTPUT: JSON theo role, <=10 dong + notes.
