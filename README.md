# ResHotkey

![build](https://github.com/lycuongmc09-crypto/reshotkey/actions/workflows/build.yml/badge.svg)

**Đổi độ phân giải màn hình bằng phím tắt toàn hệ thống — phiên bản 2.0.0 cho Windows.**

## Mục lục

- [1. ResHotkey là gì](#1-reshotkey-là-gì)
- [2. Tải & chạy](#2-tải--chạy)
- [3. Cách dùng hằng ngày](#3-cách-dùng-hằng-ngày)
- [4. Đóng cửa sổ vs Thoát](#4-đóng-cửa-sổ-vs-thoát)
- [5. Tự khởi động cùng Windows](#5-tự-khởi-động-cùng-windows)
- [6. Dòng lệnh](#6-dòng-lệnh)
- [7. File cấu hình](#7-file-cấu-hình)
- [8. Xử lý lỗi thường gặp](#8-xử-lý-lỗi-thường-gặp)
- [9. Cho lập trình viên](#9-cho-lập-trình-viên)

## 1. ResHotkey là gì

ResHotkey đổi độ phân giải màn hình bằng phím tắt cấu hình sẵn (ví dụ `Ctrl+Alt+1`), và cấu hình hoàn toàn bằng cửa sổ native — không mở trình duyệt, không cần gõ config tay. App chạy nền ở khay hệ thống để phím tắt luôn sẵn sàng. Không cần cài đặt: chỉ một file `ResHotkey.exe` là chạy.

## 2. Tải & chạy

### Cách 1: tải exe có sẵn (khuyên dùng)

1. Mở tab **Actions** của repo trên GitHub.
2. Chọn lần chạy (run) gần nhất trạng thái xanh trên nhánh `main`.
3. Kéo xuống mục **Artifacts**, tải `reshotkey-windows` — bên trong là file `ResHotkey.exe`.
4. Giải nén và chạy trực tiếp `ResHotkey.exe`, không cần cài đặt gì thêm.

Lưu ý: artifact trên GitHub Actions chỉ lưu **14 ngày**; hết hạn thì tải lại từ lần chạy mới hơn.

### Cách 2: build từ mã nguồn

Cần Rust (cài từ <https://rustup.rs>), rồi chạy trong thư mục bạn muốn chứa mã nguồn:

```powershell
git clone https://github.com/lycuongmc09-crypto/reshotkey.git
cd reshotkey
cargo build --release
```

File exe sau khi build nằm tại `target\release\reshotkey.exe`.

### Chạy lần đầu

Nhấp đúp `ResHotkey.exe` → cửa sổ cấu hình mở ra. Lần chạy đầu tiên, app tự tạo file cấu hình mặc định từ các mode thật của màn hình bạn đang dùng (xem mục 3).

> **Lưu ý quan trọng — đóng cửa sổ KHÔNG phải tắt app.** Bấm nút X đóng cửa sổ chỉ là **ẩn cửa sổ xuống khay hệ thống**; app vẫn chạy nền và các phím tắt vẫn còn hiệu lực. Muốn mở lại cửa sổ, nhấp đúp icon ResHotkey ở khay. Muốn thoát hẳn thì xem mục 4. Đây là điểm hay bị nhầm nhất khi mới dùng.

Thử ngay trong phút đầu:

1. Bấm `Ctrl+Alt+1` (phím tắt mặc định của preset đầu tiên) — màn hình đổi độ phân giải ngay.
2. Bấm `Ctrl+Alt+2` để quay về preset thứ hai, và nút **Khôi phục độ phân giải gốc** ở đầu cửa sổ để về mode ban đầu.
3. Chuột phải icon ResHotkey ở khay hệ thống: menu hiện các preset kèm dấu tick ở preset đang áp dụng, mục **Mở cửa sổ cấu hình**, **Tự khởi động cùng Windows** và **Thoát ResHotkey**.

## 3. Cách dùng hằng ngày

### Đổi độ phân giải

Chỉ cần bấm phím tắt của preset là màn hình đổi ngay, không cần mở cửa sổ. Lần đầu chạy, các preset mặc định được tạo từ mode thật của màn hình (ví dụ `Ctrl+Alt+1`, `Ctrl+Alt+2`, `Ctrl+Alt+3`), gồm mode "đầy đủ" ở tần số cao nhất màn hình hỗ trợ, mode "tiêu chuẩn" cùng độ phân giải ở 60Hz (nếu có), và mode "tiết kiệm" 1280x720 (nếu có). Số preset thực tế có thể ít hơn 3 tùy màn hình của bạn.

| Preset mẫu | Mode | Phím tắt |
|---|---|---|
| Đầy đủ 1920x1080@144 | 1920x1080@144 | `Ctrl+Alt+1` |
| Tiêu chuẩn 1920x1080@60 | 1920x1080@60 | `Ctrl+Alt+2` |
| Tiết kiệm 1280x720@60 | 1280x720@60 | `Ctrl+Alt+3` |

Bảng trên chỉ là ví dụ từ một màn hình 1920x1080@144Hz — máy bạn sẽ có mode khác theo màn hình thật.

### Sửa preset trong cửa sổ

1. Mở cửa sổ cấu hình (nhấp đúp icon ở khay hệ thống).
2. **Chọn màn hình:** dùng dropdown **Màn hình** — nhãn hiển thị dạng `DISPLAY1 — hiện tại 1920x1080@60`, nên bạn biết mình đang sửa màn nào.
3. **Đặt mode cho từng preset:** sửa tên trong ô text, rồi chọn mode từ dropdown **Mode 1 / Mode 2 / ...**. Dropdown chỉ liệt kê các mode màn hình thật sự hỗ trợ, nên không phải tự nhập chiều rộng/chiều cao/tần số. Khi đổi màn hình ở bước 2, danh sách mode cũng nạp lại theo màn hình mới; bấm **Lưu cấu hình** để ghi nhớ màn hình đã chọn cho các lần sau.
4. **Đặt phím tắt:** bấm nút **Đặt phím** rồi nhấn tổ hợp phím muốn dùng (ví dụ `Ctrl+Alt+1` hay `Alt+F5`). Bấm `Esc` để hủy lần đặt này, bấm nút **X** để xóa phím tắt của preset đó. Bạn cũng sửa lại được chuỗi phím tắt dạng text.
5. Bấm **Áp dụng** trên từng dòng để thử preset ngay, bấm **+ Thêm preset** để tạo preset mới hoặc **Xóa** để bỏ preset.
6. Bấm **Lưu cấu hình**. Lưu xong app đăng ký lại toàn bộ phím tắt ngay lập tức; nếu phím bị app khác chiếm, dòng trạng thái trong cửa sổ sẽ báo rõ theo **tên preset** bị lỗi.

Các dấu hiệu trực quan:

- Preset đang áp dụng có nhãn **Đang áp dụng ✓** trong cửa sổ, và được đánh dấu tick trong menu tray (chuột phải icon khay).
- Nếu mode của một preset không có trên màn hình đã chọn, cửa sổ hiện cảnh báo màu cam "Mode này không có trên màn hình đã chọn" ngay dưới dòng preset đó — vẫn lưu được, nhưng nên chọn lại mode từ dropdown cho đúng màn hình.
- Dòng trên cùng luôn cho biết màn hình đang dùng hiện tại ở mode nào, kèm nút **Khôi phục độ phân giải gốc** để quay về mode lúc bạn mở app (xem thêm mục 4).

## 4. Đóng cửa sổ vs Thoát

| Hành động | Kết quả |
|---|---|
| Bấm nút X đóng cửa sổ | Ẩn xuống khay hệ thống — app **vẫn chạy**, phím tắt vẫn sống |
| Nhấp đúp icon ở khay / chuột phải icon → **Mở cửa sổ cấu hình** | Mở lại cửa sổ cấu hình |
| Nút **Thoát** trong cửa sổ | Thoát hẳn app |
| Chuột phải icon ở khay → **Thoát ResHotkey** | Thoát hẳn app |

Một tùy chọn liên quan: checkbox **Khôi phục độ phân giải gốc khi thoát** (mặc định bật ở cấu hình lần đầu). Khi bật, thoát hẳn app sẽ tự trả màn hình về độ phân giải lúc bạn mở app. Muốn quay về độ phân giải gốc **ngay mà không cần thoát**, dùng nút **Khôi phục độ phân giải gốc** ở đầu cửa sổ.

## 5. Tự khởi động cùng Windows

Bật mục **Tự khởi động cùng Windows** — có checkbox trong cửa sổ cấu hình, hoặc mục cùng tên trong menu tray (chuột phải icon khay). App ghi đường dẫn exe của chính nó vào registry `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` với tên giá trị `ResHotkey`, đúng đường dẫn file, không kèm tham số lạ — bật/tắt ăn ngay, không cần khởi động lại máy.

Muốn gỡ tự khởi động: bỏ tick checkbox (hoặc bỏ tick trong menu tray) là app xóa giá trị `ResHotkey` khỏi registry Run. Nếu bạn chuyển file exe sang thư mục khác, hãy tắt rồi bật lại mục này một lần để registry trỏ đúng đường dẫn mới.

## 6. Dòng lệnh

Chạy không có tham số sẽ mở cửa sổ cấu hình như bình thường. Các tham số khác:

| Tham số | Ý nghĩa |
|---|---|
| `--list` | Liệt kê màn hình và các độ phân giải khả dụng (chỉ đọc, không đổi gì) |
| `--apply <1\|WxH@Hz>` | Áp dụng preset theo số thứ tự (tính từ 1) hoặc mode cụ thể dạng `1920x1080@60`, rồi thoát ngay |
| `--config <đường dẫn>` | Chỉ định file cấu hình khác (mặc định: `%LOCALAPPDATA%\ResHotkey\config.json`) |
| `--monitor <DISPLAY1>` | Màn hình đích cho `--apply` (mặc định lấy theo cấu hình) |
| `--version` (hoặc `-V`) | In phiên bản |
| `--help` (hoặc `-h`) | In trợ giúp |

Ví dụ:

```powershell
.\ResHotkey.exe --list
.\ResHotkey.exe --apply 1
.\ResHotkey.exe --apply 1920x1080@60
.\ResHotkey.exe --apply 2 --monitor DISPLAY2
.\ResHotkey.exe --config "D:\Rieng\config.json" --apply 1
.\ResHotkey.exe --version
```

`--apply` không mở cửa sổ cấu hình và không chạy nền ở tray — áp dụng xong là thoát. Tham số không rõ hoặc thiếu giá trị sẽ báo lỗi kèm mã thoát 2.

Kết quả mẫu của `--list` (dòng đầu là mode hiện tại, các dòng dưới là mọi mode màn hình hỗ trợ):

```text
DISPLAY1: hiện tại 1920x1080@144
  1920x1080@144
  1920x1080@120
  1920x1080@60
  1280x720@60
```

## 7. File cấu hình

Mặc định app lưu cấu hình tại:

```text
%LOCALAPPDATA%\ResHotkey\config.json
```

(Nếu máy không có biến `%LOCALAPPDATA%`, app dùng file `config.json` đặt cạnh file exe.)

Mẫu file đầy đủ:

```json
{
  "presets": [
    {
      "name": "Đầy đủ 1920x1080@144",
      "width": 1920,
      "height": 1080,
      "refresh": 144,
      "hotkey": "Ctrl+Alt+1"
    },
    {
      "name": "Tiêu chuẩn 1920x1080@60",
      "width": 1920,
      "height": 1080,
      "refresh": 60,
      "hotkey": "Ctrl+Alt+2"
    },
    {
      "name": "Tiết kiệm 1280x720@60",
      "width": 1280,
      "height": 720,
      "refresh": 60,
      "hotkey": "Ctrl+Alt+3"
    }
  ],
  "monitor": "DISPLAY1",
  "restore_on_exit": true,
  "start_with_windows": false
}
```

Các trường:

| Trường | Ý nghĩa |
|---|---|
| `presets[].name` | Tên preset hiển thị trong cửa sổ và menu tray; không được rỗng hay trùng nhau |
| `presets[].width` / `height` | Độ phân giải của preset |
| `presets[].refresh` | Tần số quét (Hz); `0` là không ép tần số, dùng tần số hiện tại của màn hình |
| `presets[].hotkey` | Phím tắt toàn hệ thống, định dạng như `Ctrl+Alt+1`, `Alt+F5`. Chuỗi **rỗng** (`""`) nghĩa là preset đó không có phím tắt |
| `monitor` | Tên ngắn của màn hình đích, kiểu `DISPLAY1`; để trống coi như `DISPLAY1` |
| `restore_on_exit` | `true`: thoát hẳn app sẽ khôi phục độ phân giải gốc (mục 4) |
| `start_with_windows` | `true`: tự khởi động cùng Windows (mục 5) |

Phím tắt hợp lệ cần ít nhất một phím bổ trợ (`Ctrl`, `Alt`, `Shift` hoặc `Win`) cộng một phím chính (chữ, số, `F1`–`F12`, phím mũi tên, `Space`, ...). Hai preset dùng trùng phím tắt (sau khi chuẩn hóa) sẽ bị báo lỗi khi lưu/khởi động.

Khi lưu, cấu hình cũng được kiểm tra: phải có ít nhất một preset; chiều rộng/chiều cao trong khoảng 320–16384; tần số quét là `0` hoặc trong khoảng 24–360. Lỗi kiểm tra hiện ngay dưới dòng preset trong cửa sổ (mục 3), và file hỏng JSON sẽ báo lỗi kèm đường dẫn file khi khởi động.

**Khi nào app đọc file này?** App đọc cấu hình **lúc khởi động** và cập nhật lại khi bạn bấm **Lưu cấu hình** trong cửa sổ. Nếu bạn sửa `config.json` bằng tay trong lúc app đang chạy, thay đổi chưa có hiệu lực — cũng đừng bấm Lưu trong cửa sổ lúc này vì app sẽ ghi đè file bằng nội dung trong cửa sổ. Cách đúng: sửa file xong thì **thoát hẳn app** (chuột phải icon khay → **Thoát ResHotkey**) rồi mở lại `ResHotkey.exe`. Muốn mở nhanh thư mục chứa file, dùng nút **Mở thư mục cấu hình** trong cửa sổ.

## 8. Xử lý lỗi thường gặp

| Hiện tượng | Cách xử lý |
|---|---|
| Phím tắt không ăn, hoặc sau khi Lưu thấy báo lỗi phím tắt | Một app khác đang chiếm phím đó. Xem dòng trạng thái trong cửa sổ sau khi Lưu — app báo rõ **theo tên preset** bị lỗi → đổi sang phím tắt khác hoặc đóng app đang chiếm phím |
| Cảnh báo cam "Mode này không có trên màn hình đã chọn" | Preset đang trỏ tới mode màn hình hiện tại không hỗ trợ. Chọn lại mode từ dropdown của đúng màn hình đã chọn |
| Mở `ResHotkey.exe` lần hai báo "đang chạy rồi" | App chỉ chạy một bản duy nhất. Bản đang chạy nằm ở khay hệ thống — tìm icon của nó để mở cửa sổ |
| Không thấy icon ResHotkey ở khay | Windows thường ẩn icon chưa dùng: bấm mũi tên **^** ở góc phải thanh tác vụ để hiện icon ẩn, rồi kéo icon ResHotkey ra ngoài nếu muốn nó luôn hiện |
| Bấm X đóng cửa sổ mà phím tắt vẫn đổi độ phân giải | Bình thường: đóng cửa sổ chỉ ẩn xuống khay, app vẫn chạy. Muốn tắt hẳn: chuột phải icon khay → **Thoát ResHotkey** (mục 4) |
| Báo lỗi cấu hình/JSON hỏng kèm đường dẫn file | File `config.json` bị sửa sai cú pháp. Sửa lại cho đúng mẫu ở mục 7, hoặc đóng app rồi xóa file đó — lần mở lại app sẽ tạo cấu hình mặc định mới từ màn hình thật |
| `--list` báo không phát hiện màn hình nào | Thường gặp trên máy ảo không có màn hình thật; máy Windows bình thường với màn hình cắm sẵn sẽ liệt kê được `DISPLAY1` trở đi |
| Muốn gỡ cài đặt | Trước tiên tắt **Tự khởi động cùng Windows** nếu đã bật, rồi xóa file `ResHotkey.exe`. Muốn xóa sạch cấu hình thì xóa thêm thư mục `%LOCALAPPDATA%\ResHotkey` |

## 9. Cho lập trình viên

Cấu trúc thư mục:

```text
src/
  lib.rs        Thư viện dùng chung: config / hotkey / display
  main.rs       Điểm vào chương trình + giao diện dòng lệnh (CLI)
  app.rs        Cửa sổ cấu hình (egui) và điều phối tray/hotkey/màn hình
  tray.rs       Icon khay hệ thống và menu chuột phải
  autostart.rs  Tự khởi động cùng Windows qua registry HKCU Run
tests/          Kiểm thử: config_test.rs, hotkey_test.rs, mode_logic_test.rs
.github/workflows/build.yml   CI: build trên windows-latest, xuất artifact ResHotkey.exe
CONTRACT.md     Đặc tả phiên bản 2 (checklist QoL Q1–Q12) — đọc trước khi sửa code
```

Build và test (cần Windows và Rust stable):

```powershell
cargo test --release
cargo build --release
```

CI trên GitHub Actions (máy chạy `windows-latest`) tự chạy `cargo test --release`, build bản release, kiểm tra khói bằng `--version`, rồi đóng gói artifact `reshotkey-windows` chứa `ResHotkey.exe` — đây cũng chính là file tải ở mục 2. Stack: Rust 2021, cửa sổ `egui`/`eframe`, tray `tray-icon`, phím tắt toàn cục `global-hotkey`, Win32 qua crate `windows`.

Lịch sử ngắn: bản 2.0.0 này là bản viết lại bằng Rust từ bản Go trước đó, với trọng tâm là trải nghiệm dùng hằng ngày — cửa sổ cấu hình native thay cho cách cấu hình cũ, preset chọn từ mode thật của màn hình, và mọi lỗi được báo ngay trong cửa sổ theo đúng tên preset.