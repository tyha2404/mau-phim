# Quickstart: kiểm tra tính năng chạy đúng

## Chuẩn bị

```sh
scripts/fetch-sample.sh        # ảnh M3 mẫu, 39 MB
npm install
npx playwright install webkit
```

## Tự động

```sh
scripts/tdd gate               # nhật ký đỏ/xanh, linter, mọi test
scripts/tdd mutate @rust       # test có nhận ra code bị hỏng không
```

## Bằng tay

1. **Màu phim (SC-005)**, làm trước khi dựng giao diện: xuất bảng 9 màu của vài ảnh thật. Phân biệt được từng màu; Classic Chrome trầm và ít xanh lá, Velvia rực, Acros đen trắng sâu.
2. **App thật**: `npm run tauri build`, mở app, chọn thư mục bằng hộp thoại. Thu cửa sổ về 960×640: mọi nút vẫn bấm được.
3. **Tốc độ (SC-001…003)**, bản release: mở ảnh RAW < 3 giây; kéo thanh thấy đổi ngay; xuất một ảnh < 6 giây.
4. **AI thật (SC-004)**: nhờ AI chỉnh 20 ảnh của bạn. Đếm số ảnh chỉ cần sửa tối đa 2 thanh; cần ít nhất 12.
5. **AI khi không có mạng**: tắt Wi-Fi, bấm nút AI. App nói cách xử lý và thông số không đổi.
