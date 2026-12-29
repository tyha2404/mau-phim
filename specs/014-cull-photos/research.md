# Research: Lọc ảnh nhanh và dọn ảnh hỏng

## Chuyển vào Thùng rác

- **Decision**: gọi `NSFileManager.trashItemAtURL` qua `objc2-foundation` 0.3, đã có trong `Cargo.lock`.
- **Rationale**: đây là cách của macOS. File được đổi tên khi trùng, và ổ không có Thùng rác thì báo lỗi chứ không xoá hẳn. Không cần quyền điều khiển Finder.
- **Alternatives considered**: crate `trash` (thêm thư viện mới, mặc định điều khiển Finder nên macOS hỏi quyền); tự chuyển vào `~/.Trash` (sai với ổ ngoài).

## Ảnh hiện nhanh

- **Decision**: khi mở RAW, dựng bản JPEG trong file bằng `Service::glance` trước, xong mới đọc cả RAW.
- **Rationale**: `glance` mất khoảng 90 ms (spec 005), còn đọc RAW khoảng 0,7 giây. Chạy lần lượt thì ảnh lướt qua chỉ tốn phần nhẹ: đã sang ảnh khác thì không đọc RAW nữa, nên các lần đọc không xếp hàng.
- **Alternatives considered**: chạy song song (tranh CPU, lướt 5 ảnh là 5 lần đọc RAW); đọc trước ảnh kế (thêm khoảng 300 MB cho mỗi ảnh).

## Ảnh không nhảy chỗ

- **Decision**: `glance` trả thêm cỡ của ảnh thật sau khi cắt, và bản xem nhanh được đặt theo cỡ đó.
- **Rationale**: đặt theo cỡ bản thu nhỏ thì trên màn hình Retina ảnh sẽ nhỏ rồi phồng ra. JPEG trong file CR2 của M3 đủ 6000×4000 như ảnh RAW.
