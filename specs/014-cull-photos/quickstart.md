# Quickstart: Lọc ảnh nhanh và dọn ảnh hỏng

Cần `samples/m3.CR2` (`scripts/fetch-sample.sh`).

1. `scripts/tdd gate`: mọi test và linter đạt.
2. Tốc độ (SC-001, SC-002): `cargo test --release -p mau-phim-service --test speed -- --ignored --nocapture`.
3. Xem tay, trên một thư mục **bản sao**: loại hai ảnh, mở "Đã loại", bấm nút dọn, xác nhận. Trong Thùng rác của Finder chọn "Put Back", mở lại thư mục: ảnh về, bản chỉnh còn.

Đã xem trong app thật (2026-12-29, 1440×900 tiếng Anh và 960×640 tiếng Việt): nút dọn, hộp thoại, dải ảnh. Chưa bấm tay cả vòng dọn rồi "Put Back" trong Finder; phần này do test làm.

## Kết quả đo

Đo ngày 2026-12-29, bản release, ảnh RAW 24 MP:

- **SC-001**: bản xem nhanh có sau 85 ms, chậm nhất 91 ms (mục tiêu 200 ms, chưa tính lúc vẽ lên màn hình). Đọc cả ảnh mất 639 ms, chậm nhất 780 ms.
- **SC-002**: dọn 100 ảnh vào Thùng rác thật mất 117 ms (mục tiêu 5 giây), chạy ở nền.
- **SC-003**: test `marks_and_moves_on`.
