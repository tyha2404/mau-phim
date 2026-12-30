# Quickstart

1. `scripts/tdd gate`
2. `cargo test --release -p mau-phim-service --test speed colour_speed -- --ignored --nocapture`
3. Mở một file RAW trong app, mở mục Chi tiết, bấm "Màu như máy ảnh" tắt rồi bật.

## Kết quả đo

Đo ngày 2026-12-29, bản release, `samples/m3.CR2`, 24 MP.

| Việc | Kết quả | Mục tiêu |
|---|---|---|
| Học màu khi mở | 0,05 giây; cả lần mở 0,58 giây | thêm không quá 0,15 giây |
| Kéo thanh | 13 ms, chậm nhất 29 ms (nền dịu 4 ms) | 100 ms |
| Bản chính xác | 169 ms (nền dịu 54 ms) | – |

SC-001: test `raw_looks_like_the_camera`. SC-003 chờ ảnh RAW thật của người dùng.
