# Data model

- `Params`: không đổi. `with_suggested` lấy thêm `noise`, `sharpness`, `clarity`, `vignette`, `mixer`, `curves`.
- `Settings.ai_consent_review: bool` (mới, mặc định false).
- `ai::Watch { step: 0..=3, stop }`: lượt đang làm và lệnh dừng; không lưu xuống đĩa.
- `measure::Measured`: tính từ điểm ảnh, không lưu.
