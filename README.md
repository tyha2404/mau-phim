# Màu Phim

App chỉnh ảnh cá nhân cho macOS: mở ảnh RAW (`.CR2`) của Canon EOS M3 hoặc JPEG, chọn một trong 9 màu gợi theo phim Fujifilm, để AI kéo sẵn các thanh rồi sửa lại theo ý mình.

App không bao giờ sửa ảnh gốc. Bản chỉnh nằm trong thư mục ẩn `.mauphim` cạnh ảnh, nên chép cả thư mục ảnh đi nơi khác thì bản chỉnh đi theo.

## Dùng

1. Bấm **Chọn thư mục ảnh**.
2. Bấm một màu phim dưới ảnh, hoặc ghi ý muốn rồi bấm **AI chỉnh ảnh**.
3. Kéo lại các thanh nếu cần. App tự lưu.
4. Bấm **Xuất ảnh**. Muốn làm cả bộ thì bấm **Chọn nhiều ảnh**.

| Phím | Việc |
|---|---|
| ← → ↑ ↓ | Đổi ảnh |
| 1…9, 0 | Chọn màu phim, bỏ màu phim |
| [ ] và ; ' | Tối/sáng, lạnh/ấm |
| Z hoặc bấm đúp vào ảnh | Phóng to 100%, rồi kéo để xem chỗ khác |
| giữ `\` | Xem ảnh gốc |
| ⌘Z, ⇧⌘Z, ⌘⌫ | Hoàn tác, làm lại, đặt lại ảnh |
| ⌘C, ⌘V | Chép kiểu chỉnh sang ảnh khác |
| dấu cách, ⌘-bấm, ⇧-bấm, ⌘A, Esc | Chọn nhiều ảnh, thôi chọn |
| ⌘↩ | AI chỉnh ảnh |
| ⌘E | Xuất ảnh |
| ⌘O | Mở thư mục ảnh |
| ⌘/ | Bảng phím tắt đầy đủ |

## AI

Cần [Claude Code](https://claude.com/claude-code) đã đăng nhập trên máy. Khi bạn bấm nút, app gửi tới Anthropic một bản thu nhỏ (cạnh dài 1000 px, không có ngày chụp, máy ảnh hay vị trí), ảnh mẫu nếu có, và điều bạn ghi. AI chỉ trả về màu phim và con số cho các thanh, không vẽ lại ảnh. Mọi việc khác chạy không cần mạng.

## Phát triển

Cần Rust và Xcode Command Line Tools.

```sh
scripts/fetch-sample.sh            # ảnh RAW mẫu (CC0) cho test
cargo run -p mau-phim-app          # chạy app
scripts/package-macos.sh           # đóng gói ra dist/Màu Phim.app
scripts/tdd gate                   # linter và mọi test
```

Màu phim là bản tự dựng theo mắt, không chép dữ liệu của Fujifilm. App không liên quan tới Fujifilm hay Canon.
