# Quickstart: Sửa ống kính

1. `scripts/tdd gate`: mọi test và linter đạt.
2. Tốc độ (SC-003): `cargo test --release -p mau-phim-service --test speed -- --ignored --nocapture`.
3. Xem tay, trên **bản sao** của năm ảnh 15mm có cạnh thẳng (SC-004): Chi tiết → bật "Sửa ống kính", giữ xem ảnh gốc để so, phóng 100% ở góc, xuất rồi so với bản xem.
4. Ở 960×640, cả hai ngôn ngữ: nút và câu giải thích hiện đủ.
5. Khi có file RAW chụp ở 15mm bằng lens này: làm lại bước 3, xem thêm bốn góc và viền màu.

## Kết quả đo

Đo ngày 2026-12-29, bản release, ảnh 24 MP (SC-003):

| Việc | RAW | JPEG | Mục tiêu |
|---|---|---|---|
| Bật nút tới lúc có ảnh chính xác, mỗi lần làm lại từ đầu | 357 ms, chậm nhất 406 ms | 206 ms, chậm nhất 210 ms | 500 ms |
| Kéo thanh khi đang bật | 4 ms, chậm nhất 24 ms | 4 ms, chậm nhất 32 ms | 100 ms |

SC-001 và SC-002: test `lines_come_out_straight` và `corners_and_fringes_go_away`.

## Đã xem

Trong app thật, 2026-12-29: ảnh RAW và ảnh lưới thử khi bật nút (1440×900), ảnh của lens khác với nút khoá (960×640), tiếng Việt. Thông tin của 190 ảnh JPEG thật đều được nhận đúng lens, và chỉ cần nắn. Chưa ai xem ảnh thật ở 15mm sau khi nắn (SC-004), và chưa có file RAW thật từ lens này.
