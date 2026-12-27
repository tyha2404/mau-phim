# Kiểm tra phần xuất để chia sẻ

```sh
export PATH="$HOME/.cargo/bin:$PATH"
scripts/tdd gate
cargo test --release -p mau-phim-service --test speed -- --ignored --nocapture
```

## Số đo 2026-12-28

Bản release, ảnh RAW mẫu 24 MP.

| Cỡ | Thường mất | Nặng |
|---|---|---|
| Đầy đủ | 1,32 s | – |
| Đăng mạng | 0,66 s | 2,5 MB |
| Gửi nhanh | 0,60 s | 0,3 MB (SC-001: dưới 1 MB) |

Đã xem app thật bằng ảnh mẫu: 1440×900 tiếng Việt, 960×640 tiếng Anh.

## Chưa kiểm tra

- Đăng thử lên một mạng xã hội thật.
