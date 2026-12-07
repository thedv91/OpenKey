## Cách build cho macOS:

Vì một số lý do mà OpenKeyNext không thể đưa lêp Mac App Store được, nếu các bạn không yên tâm về file build chính thức từ tác giả, các bạn có thể tải mã nguồn về tự build lấy OpenKeyNext cho mình.

Yêu cầu:

- macOS Ventura (13) trở lên.
- XCode 14 trở lên.
- Rust, cài bằng [rustup](https://rustup.rs). Bộ gõ viết bằng Rust và Xcode tự gọi `cargo` khi build. OpenKeyNext chạy trên cả máy Apple Silicon lẫn Intel nên cần cả hai target:

```bash
rustup target add aarch64-apple-darwin x86_64-apple-darwin
```

Tải mã nguồn từ dự án OpenKey trên GitHub về, mở dự án OpenKey bằng cách vào:
<img width="808" alt="Screen Shot 2022-06-01 at 13 34 39" src="https://user-images.githubusercontent.com/7700801/171342552-46c391a7-9160-4677-bb8a-9d8cececcfe6.png">

Dự án OpenKey sẽ hiện ra:
<img width="1522" alt="Screen Shot 2022-06-01 at 13 37 36" src="https://user-images.githubusercontent.com/7700801/171343050-aa2f9629-4670-4c1e-a3c0-0c25acefa42d.png">

Giờ bạn vào menu Product -> Archive để Xcode tiến hành build OpenKeyNext ở dạng Production (có thể dùng được), sau khi build xong hộp thoại sẽ xuất hiện, bấm vào Distribute App
<img width="1112" alt="Screen Shot 2022-06-01 at 13 45 50" src="https://user-images.githubusercontent.com/7700801/171344111-540b66cb-556f-48cf-ad3b-0f44ab208d1a.png">

Nó sẽ ra:
<img width="1112" alt="Screen Shot 2022-06-01 at 13 48 53" src="https://user-images.githubusercontent.com/7700801/171344529-12eed723-4e66-4818-8502-fa693b269dba.png">

Bấm Next để chọn nơi lưu trữ file Build. Vậy là xong, bạn đã có ứng dụng OpenKeyNext.app của riêng bạn.

Lưu ý: trong quá trình build, nếu XCode bão lỗi `invalid in C99`, khả năng cao là ở trong file `MJAccessibilityUtils.m`, dòng 26 `isEnabled = AXAPIEnabled();`, bạn lên đầu file thêm khai báo `extern BOOL AXAPIEnabled();` là sẽ build được.

Chúc các bạn Build OpenKeyNext cho macOS thành công!

## Kiểm thử bộ gõ:

Mã nguồn bộ gõ nằm ở `Sources/OpenKey/engine`. Sau khi sửa bộ gõ, chạy:

```bash
scripts/test-engine.sh
```

Script chạy `cargo test`, rồi gõ lại hơn năm triệu phím qua đúng giao diện C mà ứng dụng dùng và so kết quả với bộ gõ. Một mã băm thay đổi nghĩa là có phím gõ ra kết quả khác trước.

## Phát hành bản cài đặt (DMG):

Cần đăng nhập Xcode bằng tài khoản Apple Developer trả phí, có quyền dùng chứng chỉ Developer ID trên cloud của team. Không cần chứng chỉ trên máy hay mật khẩu notarize.

Mỗi lần phát hành:

1. Tăng `MARKETING_VERSION` và `CURRENT_PROJECT_VERSION` trong project, rồi commit.
2. Chạy `TEAM_ID=<mã team Apple> scripts/release-macos.sh`. File cài đặt nằm ở `build/OpenKeyNext<phiên bản>.dmg`.
3. Tạo GitHub Release từ đúng commit đó và tải file DMG lên.
4. Sau khi release đã công khai, cập nhật `latestVersion` trong `version.json` trên nhánh `master`. OpenKeyNext đọc file này để báo có bản mới.
