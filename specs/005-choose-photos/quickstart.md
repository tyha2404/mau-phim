# Kiểm tra phần chọn ảnh

```sh
export PATH="$HOME/.cargo/bin:$PATH"
scripts/tdd gate
cargo test --release -p mau-phim-service --test speed -- --ignored --nocapture
```

## Đã đo 2026-12-28

- **SC-002**: ảnh RAW 24 MP hiện ở bên phải sau 90 ms, chậm nhất 95 ms (mục tiêu 1 giây).
- Đã xem app thật ở 1440×900 và 960×640, tiếng Việt và tiếng Anh, bằng ảnh mẫu: màn hình chính và lúc so hai ảnh.

## Chưa kiểm tra

- **SC-001**: chưa đo riêng; dấu được vẽ ngay ở khung hình sau khi bấm, còn việc ghi file chạy ở nền.
- **SC-003**: cần người dùng tự lọc và xuất các ảnh đã giữ.
- Dòng thông tin chụp mới được kiểm tra trong test, chưa chụp màn hình với ảnh thật.
