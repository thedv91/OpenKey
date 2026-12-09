# OpenKeyNext Change Log

##### Version 1.1.0: (09/12/2026)

- Tự chuyển Anh/Việt khi gõ, tắt sẵn, bật trong tab *Bộ gõ*. Đang ở chế độ tiếng Anh mà gõ `truowngf` rồi bấm Space thì ra `trường` và chuyển sang tiếng Việt, các từ tiếng Việt liền trước cũng được sửa theo. Đang ở chế độ tiếng Việt thì gõ ba từ tiếng Anh liền nhau mới chuyển sang tiếng Anh. Bấm Backspace hai lần để lấy lại những gì đã gõ.
- Tự khôi phục từ tiếng Anh nhận thêm 63 từ như `is`, `test`, vì chữ Việt cùng phím hiếm gặp hơn hẳn. Bấm Backspace hai lần để lấy lại chữ Việt.
- Tự khôi phục từ tiếng Anh nhận thêm từ hay gặp trong lệnh và code như `chown`, `usr`, `var`, và cả từ đứng trước dấu `!` như `origin!`.
- Gõ `w` sau dấu thanh không còn xóa dấu cách trước từ.

##### Version 1.0.0: (08/12/2026)

Bản đầu tiên của OpenKeyNext, dựa trên [OpenKey của Mai Vũ Tuyên](https://github.com/tuyenvm/OpenKey). Lịch sử các phiên bản OpenKey nằm ở kho mã nguồn đó.

- Chỉ dành cho macOS 13 trở lên.
- Phần xử lý chữ viết bằng Rust, với từng phím cho ra đúng kết quả của bộ gõ C++ mà nó thay thế.
- Tự khôi phục từ tiếng Anh: gõ `data` rồi bấm Space ra `data`, không ra `dât`.
- Bấm Esc để lấy lại các phím đã gõ.
- Khóa tiếng Anh cho từng ứng dụng.
- Gõ đúng dấu trong Spotlight của macOS 27.
- Gõ tắt có `{date}`, `{time}` và `{clipboard}`.
- Lần mở đầu tiên tự lấy cài đặt và bảng gõ tắt của OpenKey gốc.
