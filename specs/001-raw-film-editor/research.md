# Research

Đo ngày 2026-12-27 trên máy của người dùng bằng code thử nghiệm (đã bỏ), với `samples/m3.CR2`: Canon EOS M3, ISO 5000, CC0 từ raw.pixls.us.

## Đọc RAW

- **Decision**: `rawler` 0.8, dùng các bước Rescale, Demosaic, CropActiveArea, WhiteBalance, Calibrate, CropDefault; không dùng bước SRgb của nó.
- **Rationale**: có sẵn dữ liệu của EOS M3. Giải mã 0,29 giây, khử khảm và chuyển màu 0,40 giây, ra đúng 6000×4000.
- **Findings**: giá trị tối đa là 1,51 và 0,44% điểm ảnh chạm ngưỡng, nên phải tự xử lý vùng cháy sáng. Trung vị tuyến tính là 0,105 so với 0,225 trong JPEG của máy, tức cần cộng khoảng 1,1 EV: vì vậy độ sáng gốc tính theo từng ảnh. JPEG trong file có đủ 6000×4000, đọc mất 0,08 giây.
- **Alternatives considered**: LibRaw (phải kèm thư viện C++), Core Image của Apple (khó kiểm soát từng bước màu), RapidRAW (AGPL, và người dùng muốn app riêng).

## Màu phim

- **Decision**: tự dựng 9 bảng thông số: đường cong sáng, đổi màu theo 8 dải sắc trong OKLCh, pha màu vùng tối/sáng, trọng số đen trắng, hạt.
- **Rationale**: sửa được theo mắt người dùng, trộn cường độ dễ, không dùng dữ liệu của người khác.
- **Alternatives considered**: file LUT có sẵn trên mạng (giấy phép không rõ, thường dựng cho JPEG của máy khác); nhờ AI vẽ lại ảnh (đổi nội dung ảnh, giảm độ phân giải).

## X-Trans

- **Decision**: không giả lập cách xếp điểm ảnh của X-Trans.
- **Rationale**: thông tin đó không có trong RAW của Canon. Màu Fujifilm đến từ khâu xử lý màu, không từ cách xếp bộ lọc.

## AI

- **Decision**: `claude -p` với đầu vào `stream-json` chứa ảnh base64, `--json-schema`, `--tools ""`, `--strict-mcp-config`, bỏ `ANTHROPIC_API_KEY` và `ANTHROPIC_AUTH_TOKEN` khỏi môi trường.
- **Rationale**: đã thử với một ảnh màu đỏ: nhận đúng `{"colour":"red"}` trong `structured_output` sau khoảng 3 giây. Không cần API key riêng, và Claude không đọc được file nào ngoài ảnh được gửi.
- **Findings**: khi có API key sai trong môi trường, lệnh trả `is_error: true` với `api_error_status: 401`. Dùng làm mẫu cho EC7.
- **Alternatives considered**: gọi API trực tiếp (cần key và trả tiền riêng); mô hình chạy trên máy (chất lượng nhận xét ảnh thấp hơn, thêm vài GB).

## E2E

- **Decision**: Playwright với WebKit, chạy giao diện thật nối tới `dev-server` dùng cùng các lệnh Rust.
- **Rationale**: máy không có `tauri-driver`, và nó không hỗ trợ macOS. WebKit cùng họ với WebView mà app dùng.
- **Alternatives considered**: giả dữ liệu trong giao diện (không chứng minh được ảnh thật); điều khiển màn hình (chậm, dễ hỏng).
