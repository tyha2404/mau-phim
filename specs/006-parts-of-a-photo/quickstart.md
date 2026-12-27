# Kiểm tra phần chỉnh từng vùng

```sh
export PATH="$HOME/.cargo/bin:$PATH"
scripts/tdd gate
cargo test --release -p mau-phim-service --test speed -- --ignored --nocapture
```

## Số đo 2026-12-28

Bản release, ảnh RAW 24 MP, ba vùng, và mọi phần của spec 004 cùng bật.

| Việc | Giữa | Chậm nhất | Mục tiêu |
|---|---|---|---|
| Kéo vùng (SC-001) | 86 ms | 113 ms | 100 ms |
| Bản chính xác sau khi thả tay | 602 ms | 956 ms | – |
| Xuất (SC-002) | 1,9 s | 2,2 s | 8 s |

Lần chậm nhất khi kéo vượt mục tiêu 13 ms. Chưa đo riêng ảnh chỉ có vùng.

Đã xem app thật bằng ảnh mẫu ở 1440×900 và 960×640, tiếng Việt.

## Chưa kiểm tra

- **SC-003** (làm trời đậm trong 10 giây) cần người dùng thử trên ảnh của mình.
