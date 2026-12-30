# Quickstart

1. `scripts/tdd gate`
2. `cargo test --release -p mau-phim-service --test speed survey_speed -- --ignored --nocapture`
3. Mở một buổi chụp trong app, bấm "Tìm ảnh nét nhất", rồi thử "Nên xem" và "Xem lại".

## Kết quả đo

Đo ngày 2026-12-29, bản release: 192 ảnh trong `samples/` xem xong trong 11,9 giây (SC-001: 200 ảnh dưới 30 giây), thấy 17 loạt, 20 ảnh tương tự, 3 ảnh kém nét, không ảnh nào có thể mờ (SC-003). SC-002: xem research.md.

## Đã xem

Trong app thật với ảnh tự tạo, 1440×900 và 960×640, tiếng Việt: nút tìm, hai bộ lọc và nhãn hiện đủ.
