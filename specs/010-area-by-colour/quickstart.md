# Kiểm tra vùng theo màu

```sh
export PATH="$HOME/.cargo/bin:$PATH"
scripts/tdd gate
cargo test --release -p mau-phim-service --test speed -- --ignored --nocapture
# Gốc, cả vùng, chỉ màu ở chỗ bấm; chỗ bấm tính theo cạnh dài:
cargo run --release -p mau-phim-core --example area -- bang.jpg anh.jpg 0.3,0.15
```

## Số đo 2026-12-28

Kéo thanh khi có ba vùng theo màu, ảnh RAW mẫu 24 MP: giữa 24 ms, chậm nhất 28 ms (SC-001: khoảng 100 ms).

Đã xem bảng so sánh của 5 ảnh có trời thật: trời xanh đậm lên, còn mây trắng, tường và cây giữ nguyên. Đã xem app thật ở 1440×900 và 960×640.

## Giới hạn đã biết

- Trời trắng xoá thì không có màu để chọn riêng, nên gần như không khác tường trắng.
- Vật cùng màu nằm trong vùng cũng đổi theo, ví dụ áo xanh dưới trời xanh. Thu nhỏ vùng để tránh.
