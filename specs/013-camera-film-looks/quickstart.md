# Quickstart: Kiểm chứng giả lập màu phim của nhiều hãng máy ảnh

## Điều kiện trước khi chạy

- Đã cài Rust toolchain theo `rust-toolchain.toml` và Xcode Command Line Tools trên macOS.
- Đã có ảnh mẫu thử nghiệm trong `samples/`:

```sh
scripts/fetch-sample.sh
```

## 1. Chạy kiểm thử tự động theo từng tầng

```sh
# Unit test cho 34 màu phim, 6 hãng, đặc tính màu/đen trắng, bảng lệnh & song ngữ
cargo test -p mau-phim-core film
cargo test -p mau-phim-app commands
cargo test -p mau-phim-app texts

# Integration test cho dựng/xuất ảnh, tương thích golden và gợi ý AI đa hãng
cargo test -p mau-phim-service --test pixels
cargo test -p mau-phim-service --test compat
cargo test -p mau-phim-service --test ai

# E2E UI test trên cửa sổ GPUI cho khay 6 hãng, phím 1…9/0, bố cục 960×640, AI và kiểu đã lưu
cargo test -p mau-phim-app film_ui_tests
cargo test -p mau-phim-app layout_ui_tests
```

## 2. Chạy cổng kiểm tra toàn diện SDD + TDD

```sh
SPECIFY_FEATURE_DIRECTORY=specs/013-camera-film-looks scripts/tdd gate
```

Kỳ vọng: mọi task test trong `tasks.md` đã đi qua chu trình `red → green`, `cargo fmt --all --check` và `cargo clippy --workspace --all-targets -- -D warnings` sạch lỗi, và cả hai suite `@rust` + `@app` đều xanh.

## 3. Xem trực quan bảng mẫu 34 màu và trải nghiệm trong app

```sh
# Xuất bảng tiếp xúc (contact sheet) của toàn bộ màu phim trên ảnh mẫu
# rồi mở index.html trong thư mục ra
cargo run --release -p mau-phim-core --example contact_sheet -- target/bang-mau samples/m3.jpg

# Mở ứng dụng thật để bấm thử 6 hãng, phím 1…9, 0 và thu phóng cửa sổ về 960×640
cargo run -p mau-phim-app
```
