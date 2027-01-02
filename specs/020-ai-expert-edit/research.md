# Research

- **Xem lại**: gọi `claude` lần mới mỗi lượt, gửi ảnh gốc, ảnh đã chỉnh, số đo và thông số hiện tại. Giữ `--no-session-persistence`.
  Bỏ: phiên nhiều lượt (phải giữ tiến trình sống, khó dừng).
- **Ảnh để xem lại**: `Service::pixels(.., Detail::Preview)` rồi thu nhỏ, nên khớp ảnh xuất.
- **Dừng**: cờ dùng chung; vòng chờ kiểm tra 100 ms một lần và kill `claude`.
- **Tra mạng**: `--tools WebSearch --allowedTools WebSearch`, chỉ khi người dùng tự gõ yêu cầu.
- **Mô hình**: giữ `sonnet` để đạt SC-002 với ba lượt; đo thử tay trước khi đổi.
- **Đồng ý**: trường mới `ai_consent_review`; người đã đồng ý kiểu cũ được hỏi lại một lần.
