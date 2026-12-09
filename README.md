
# OpenKeyNext
**Bộ gõ tiếng Việt cho macOS, gõ xen tiếng Anh mà không cần chuyển chế độ.** Miễn phí, mã nguồn mở, dành cho macOS 13 trở lên.

### [Tải bản mới nhất](https://github.com/thedv91/OpenKeyNext/releases/latest) hoặc [cài bằng Homebrew](#cài-đặt)
[![GitHub release](https://img.shields.io/github/v/release/thedv91/OpenKeyNext.svg)](https://github.com/thedv91/OpenKeyNext/releases/latest)

## Điểm nổi bật

### Gõ tiếng Anh ngay trong chế độ tiếng Việt
Gõ `data` rồi bấm Space, bạn nhận được `data` chứ không phải `dât`.

| Phím gõ (Telex) | Không bật | Bật *Tự khôi phục từ tiếng Anh* |
| --- | --- | --- |
| `data` | dât | **data** |
| `password` | pasword | **password** |
| `origin` | ỏigin | **origin** |
| `vieetj` | việt | **việt** |

Thử với 1.000 từ tiếng Anh thông dụng nhất bằng kiểu gõ Telex, số từ bị gõ sai giảm từ 334 xuống 21. Phần lớn từ còn lại ra một chữ Việt thông dụng, như `been` ra `bên`, nên OpenKeyNext giữ nguyên. Với các từ đó, dùng phím Esc.

Khi chữ Việt hiếm gặp hơn hẳn, OpenKeyNext chọn từ tiếng Anh: `is` ra `is`, không ra `í`. Nếu bạn cần chữ `í`, bấm Backspace hai lần ngay sau đó: lần đầu xóa dấu cách, lần sau trả lại `í`.

### Tự chuyển Anh/Việt khi gõ
Quên bật tiếng Việt? Gõ `truowngf` rồi bấm Space, OpenKeyNext sửa thành `trường` và chuyển sang tiếng Việt. Các từ tiếng Việt liền trước cũng được sửa theo: `ys kieens` ra `ý kiến`. Khi đang gõ tiếng Việt, OpenKeyNext chuyển sang tiếng Anh sau ba từ tiếng Anh liền nhau, nên câu có một hai từ tiếng Anh như "deploy lên server nhé" hay "pull request này" không làm đổi chế độ.

Nếu OpenKeyNext chuyển nhầm sang tiếng Việt, bấm Backspace hai lần để lấy lại những gì đã gõ và chế độ tiếng Anh. Từ đầu tiên sau khi bạn tự đổi chế độ được giữ nguyên, trừ khi từ sau đó là tiếng Việt. Lệnh và tên biến lạ vẫn có thể bị nhận nhầm, nên hãy [khóa tiếng Anh](#khóa-tiếng-anh-cho-từng-ứng-dụng) cho Terminal và trình soạn code.

### Bấm Esc để lấy lại phím đã gõ
Lỡ ra `ỏigin` khi muốn gõ `origin`? Bấm Esc trước khi gõ phím cách, OpenKeyNext trả lại đúng các phím bạn đã bấm.

Bật ba tính năng trên trong *Bảng điều khiển*, tab *Bộ gõ*. Cả ba đều tắt sẵn khi mới cài. *Tự chuyển Anh/Việt khi gõ* cần bật *Tự khôi phục từ tiếng Anh* và không dùng với kiểu gõ VNI.

![Tab Bộ gõ](docs/images/control-panel-typing.png "Bộ gõ")

### Khóa tiếng Anh cho từng ứng dụng
Chọn Terminal, Xcode hay ứng dụng bất kỳ trong tab *Ứng dụng*. OpenKeyNext luôn gõ tiếng Anh ở đó và trở lại chế độ cũ khi bạn sang ứng dụng khác.

![Tab Ứng dụng](docs/images/control-panel-apps.png "Ứng dụng")

### Gõ đúng dấu trong Spotlight của macOS 27
macOS 27 đổi ô tìm kiếm Spotlight, khiến các bản OpenKey trước ra chữ như `tieiếng`. Bản này nhận ra ô tìm kiếm mới và gõ đúng `tiếng`, kể cả khi dùng gõ tắt.

### Nhanh
Phần xử lý chữ mất khoảng 0,15 micro giây cho mỗi phím khi bật *Tự khôi phục từ tiếng Anh*, đo trên Mac M1 Pro.

### Gõ tắt có ngày, giờ và clipboard
Đặt `hn` thành `{date}`, gõ `hn` rồi Space để ra ngày hôm nay. `{time}` là giờ hiện tại, `{clipboard}` ở cuối nội dung sẽ dán clipboard.

![Bảng gõ tắt](docs/images/macro-table.png "Gõ tắt")

### Chuyển từ OpenKey gốc không phải cài đặt lại
Thoát OpenKey cũ, kéo `OpenKeyNext.app` vào Applications, rồi [cấp quyền](#note---lưu-ý). Lần mở đầu tiên, OpenKeyNext tự lấy cài đặt và bảng gõ tắt của bản gốc. Nếu đã dùng bản này từ trước, bấm *Nhập từ OpenKey gốc...* trong tab *Hệ thống*.

Nếu đang dùng bản mang tên OpenKey của dự án này (2.1.0 trở về trước), hãy thoát rồi xoá `OpenKey.app` đó khỏi Applications trước khi mở `OpenKeyNext.app`. Hai app dùng chung một mã định danh: cài đặt và bảng gõ tắt vẫn còn nguyên, nhưng OpenKeyNext sẽ tự thoát nếu bản cũ còn đang chạy.

> OpenKeyNext là bản chỉnh sửa từ [OpenKey của Mai Vũ Tuyên](https://github.com/tuyenvm/OpenKey), không phải bản phát hành chính thức của tác giả gốc. Lỗi của bản này xin báo tại [thedv91/OpenKeyNext](https://github.com/thedv91/OpenKeyNext/issues).

## Giới thiệu
OpenKeyNext dùng kỹ thuật `Backspace`, nên không có gạch chân dưới chữ đang gõ như bộ gõ mặc định của macOS.

Mã nguồn được mở công khai theo giấy phép GPL. Bạn có thể tải về tự build và cải tiến. Nếu tái phân phối bản cải tiến, bản đó cũng phải là mã nguồn mở và ghi rõ bản gốc là OpenKey.

**Hãy tắt hẳn bộ gõ khác khi dùng OpenKeyNext.** Hai bộ gõ chạy cùng lúc sẽ làm sai chữ.

![Tab Gõ tắt](docs/images/control-panel-macro.png "Gõ tắt")
![Tab Hệ thống](docs/images/control-panel-system.png "Hệ thống")
![Menu](docs/images/status-menu.png "Menu")
![Chuyển mã](docs/images/convert-tool.png "Chuyển mã")

## Hỗ trợ kiểu gõ
- Telex
- VNI
- Simple Telex

## Bảng mã thông dụng:
- Unicode (Unicode dựng sẵn).
- TCVN3 (ABC).
- VNI Windows.
- Unicode Compound (Unicode tổ hợp).
- Vietnamese Locale CP 1258.
- ...

## Tính năng:
- **Modern orthography** (On/Off) - Đặt dấu oà, uý thay vì òa, úy.
- **Quick Telex** (On/Off) - Gõ nhanh (cc=ch, gg=gi, kk=kh, nn=ng, qq=qu, pp=ph, tt=th).
- **Grammar check** (On/Off) - Kiểm tra ngữ pháp.
- **Spelling check** (On/Off) - Kiểm tra chính tả.
- **Restore key if invalid word** (on/off) - Phục hồi phím với từ sai.
- **Tự khôi phục từ tiếng Anh** (On/Off) - Gõ xong một từ tiếng Anh mà chữ hiện ra không phải tiếng Việt thì OpenKeyNext trả lại các phím đã gõ: `dât` → `data`, `ỏigin` → `origin`. Từ trùng với chữ Việt thông dụng như `bên` (`been`) được giữ nguyên. Từ trùng với chữ Việt hiếm gặp như `í` (`is`) ra tiếng Anh, bấm Backspace hai lần để lấy lại chữ Việt.
- **Tự chuyển Anh/Việt khi gõ** (On/Off) - Ở chế độ tiếng Anh, gõ xong một từ tiếng Việt thì OpenKeyNext sửa từ đó và chuyển sang tiếng Việt: `truowngf` → `trường`. Ở chế độ tiếng Việt, ba từ tiếng Anh liền nhau thì chuyển sang tiếng Anh. Từ chỉ có hai phím mà đứng một mình, từ dính với dấu `.` `-` `_` `/` hoặc chữ số, và từ kết thúc bằng Enter, được giữ nguyên.
- **Khôi phục phím đã gõ bằng phím Esc** (On/Off) - Đang gõ dở một từ, bấm Esc để lấy lại đúng các phím đã gõ: `ỏigin` → `origin`. Lần bấm này ứng dụng không nhận được phím Esc.
- **Run on startup** (On/Off) - Chạy cùng macOS.
- **Gray menu bar icon** (On/Off) - Biểu tượng xám trên thanh menu phù hợp với chế độ Dark mode.
- **Switch input mode by shortcut key** - Đổi chế độ gõ bằng phím tắt tùy chọn.
- **Autocorrect fixed** (On/Off) - Sửa lỗi autocorrect trên trình duyệt như Chrome, Safari, Firefox, Microsoft Excel.
- **Underline issue fixed on macOS** (On/Off) - Sửa lỗi gạch chân trên macOS.
- **Tạm tắt kiểm tra chính tả bằng phím Ctrl** (On/Off).
- **Tạm tắt OpenKeyNext bằng phím Cmd/Alt** (On/Off).
- **Cho phép dùng f z w j làm phụ âm đầu** (On/Off).
- **Gõ tắt phụ âm đầu: f->ph, j->gi, w->qu** (On/Off).
- **Gõ tắt phụ âm cuối: g->ng, h->nh, k->ch** (On/Off).
- **Hiện biểu tượng trên thanh Dock** (On/Off). Bấm vào icon trên thanh Dock sẽ mở nhanh Bảng điều khiển.
- **Macro** - Tính năng gõ tắt vô cùng tiện lợi. Gõ tắt của macOS chỉ hỗ trợ 20 ký tự, còn OpenKeyNext không giới hạn ký tự. Nội dung có thể chứa `{date}` (ngày), `{time}` (giờ), và kết thúc bằng `{clipboard}` để dán clipboard. Khi dán clipboard, phím bấm sau từ gõ tắt (Space, Enter,...) chỉ kích hoạt gõ tắt, không được gõ ra.
- **Chuyển chế độ thông minh:** (On/Off) - Bạn đang dùng chế độ gõ Tiếng Việt trên ứng dụng A, bạn chuyển qua ứng dụng B trước đó bạn dùng chế độ gõ Tiếng Anh, OpenKeyNext sẽ tự động chuyển qua chế độ gõ Tiếng Anh cho bạn, khi bạn quay lại ứng dụng A, OpenKeyNext tất nhiên sẽ chuyển lại chế độ gõ tiếng Việt, rất cơ động.
- **Thiết lập riêng cho từng ứng dụng** - Trong tab *Ứng dụng*, chọn ứng dụng luôn gõ tiếng Anh (Terminal, trình soạn code,...) hoặc cần *Gửi từng phím*.
- **Viết Hoa chữ cái đầu câu** (On/Off) - Khi gõ văn bản dài, đôi khi bạn quên ghi hoa chữ cái đầu câu khi kết thúc một câu hoặc khi xuống hàng, tính năng này sẽ tự ghi hoa chữ cái đầu câu cho bạn, thật tuyệt vời.
- **Chế độ “Gửi từng phím”:** (On/Off) mặc định dùng kỹ thuật mới gửi dữ liệu 1 lần thay vì gửi nhiều lần cho chuỗi ký tự, nên nếu có ứng dụng nào không tương thích, hãy bật tính năng này lên, mặc định thì nên tắt vì kỹ thuật mới sẽ chạy nhanh hơn.
- **Cập nhật tự động:** tính năng hỗ trợ cập nhật phiên bản OpenKeyNext mới nhất mỗi khi mở OpenKeyNext hoặc tự check trong phần mục Giới thiệu.
- **Công cụ chuyển mã:** hỗ trợ chuyển mã qua lại văn bản, thích hợp cho việc chuyển đổi văn bản cũ viết bằng VNI, TCVN3 qua Unicode,... Hỗ trợ cấu hình phím tắt chuyển mã nhanh, bảng cấu hình tùy chọn chuyển mã.
- **Tự ghi nhớ bảng mã theo ứng dụng:** Phù hợp cho các bạn dùng Photoshop, CAD,... với các bảng mã VNI, TCVN3. OpenKeyNext tự ghi nhớ ứng dụng nào dùng bảng mã nào để lần sau sử dụng Photoshop, CAD,... OpenKeyNext có thể tự chuyển sang bảng mã đó.
- ...

## Cài đặt
Tải bản OpenKeyNext mới nhất từ [đây](https://github.com/thedv91/OpenKeyNext/releases/latest), mở file `dmg` ra rồi kéo thả `OpenKeyNext.app` vào thư mục `Applications`.

Hoặc cài bằng Homebrew:
```bash
brew tap thedv91/openkeynext https://github.com/thedv91/OpenKeyNext
brew install --cask thedv91/openkeynext/openkeynext
```

## Note - Lưu ý:
OpenKeyNext cần cấp quyền, vào *System Settings -> Privacy & Security -> Accessibility*, kích hoạt `OpenKeyNext.app`. Trên macOS 27, mục này có tên *Device Control and Data Access* (*Điều khiển thiết bị và truy cập dữ liệu*). **Không tắt nó khi đang dùng OpenKeyNext**.

## Tác giả gốc
Mai Vũ Tuyên, [tuyenvm/OpenKey](https://github.com/tuyenvm/OpenKey).
