# Implementation Plan: App và AI cùng chấm nét

**Status**: Duyệt (người dùng dặn làm thẳng tới code)

## Cách làm

- `crates/core/src/best.rs`: `Opinion` và `judge_with` (bảng kết hợp); `asks` chọn ảnh cần hỏi theo loạt, tối đa 8; `crop` cắt vuông 1000 điểm quanh chỗ lấy nét, mã hoá lại thành JPEG trần.
- `crates/core/src/seen.rs`: mỗi ảnh đã xem nhớ thêm ý kiến của AI.
- `crates/service`: `ai.rs` hỏi một lần cho một loạt, cùng cách gọi `claude` như phần chỉnh ảnh; `survey.rs` lưu và đọc lại ý kiến.
- `crates/app/src/best_view.rs`: nút, hộp đồng ý, tiến độ, "Thôi", lỗi, lý do của ảnh đang mở.
- Không thêm thư viện.

## Constitution Check

Đạt: spec trước, test trước; test dùng `claude` giả, không bao giờ gọi AI thật; gửi ảnh chỉ khi người dùng bấm và đã đồng ý.

## Test Strategy

| Behavior | Level | Suite | File |
|---|---|---|---|
| US1, EC5 | e2e | @app | crates/app/src/best_ui_tests.rs |
| US1/AC1–AC3 bảng kết hợp, EC1, EC2 | unit | @rust | crates/core/src/best.rs |
| EC4 phần cắt | unit | @rust | crates/core/tests/crop.rs |
| EC3 đọc câu trả lời | unit | @rust | crates/service/src/ai.rs |
| US2/AC2, hỏi và nhớ | integration | @rust | crates/service/tests/survey.rs |
| US2/AC1, US3 | e2e | @app | crates/app/src/best_ui_tests.rs |
| SC-001, SC-002 | manual | – | người dùng kiểm trên ảnh thật |
