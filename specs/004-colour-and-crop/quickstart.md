# Kiểm tra phần chỉnh màu và bố cục

```sh
export PATH="$HOME/.cargo/bin:$PATH"
scripts/tdd gate
cargo test --release -p mau-phim-service --test speed -- --ignored --nocapture
cargo run --release -p mau-phim-core --example tools_sheet -- <ảnh> <thư mục>   # xem bằng mắt từng phần
```

## Số đo 2026-12-28

Máy Mac của người dùng, bản release, ảnh 24 MP (`samples/m3.CR2`). Thời gian dựng ảnh, chưa tính một khung hình của màn hình.

| Việc | Giữa | Chậm nhất | Mục tiêu |
|---|---|---|---|
| Kéo thanh màu, mọi phần mới đang bật (EC10, SC-001) | 41 ms | 56 ms | 100 ms |
| Kéo khử nhiễu | 54 ms | 78 ms | 100 ms |
| Kéo góc nghiêng | 36 ms | 37 ms | 100 ms |
| Bản chính xác sau khi thả tay | 247 ms | 570 ms | – |
| Xuất, mọi phần mới đang bật (SC-002) | 1,5 s | 1,7 s | 8 s |

Bộ nhớ khi mở một ảnh 24 MP có khử nhiễu và các phần khác (SC-003): khoảng 1,25 GB, mục tiêu 1,5 GB. Chưa đo lúc phóng 100%.

## Chưa kiểm tra

- **SC-004** (cắt và làm thẳng dưới 20 giây) và **SC-005** (chỉnh trời mà cỏ và da không đổi) cần người dùng thử trên ảnh của mình.
