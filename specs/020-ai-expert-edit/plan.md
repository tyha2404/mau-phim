# Implementation Plan: AI chỉnh ảnh như một chuyên gia hậu kỳ

**Branch**: `020-ai-expert-edit` | **Date**: 2027-01-02 | **Spec**: [spec.md](./spec.md)

## Summary

Một lần bấm chạy tối đa ba lượt gọi `claude`: chỉnh, rồi tự xem lại tối đa hai lần trên ảnh đã áp thông số (dựng như ảnh xuất). Mỗi
ảnh gửi kèm số đo dải sáng, dải màu. AI được đặt thêm trộn màu, đường cong, độ rõ, tối góc, độ nét, khử nhiễu.

## Technical Context

- Rust, GPUI (`gpui-kit`); `claude -p` qua stream-json như hiện nay. Không thêm thư viện.
- Test: `cargo test`, suite `rust` (unit, integration) và `app` (e2e), `claude` giả.
- Lưu trữ: `.mauphim` và `settings.json`, chỉ thêm trường.

## Constitution Check

- Spec First: người dùng đã duyệt spec, và dặn không dừng ở plan và tasks (2027-01-02).
- Test First: mỗi hành vi có test đỏ trước (`tdd.md`).
- Safe by Default: hỏi đồng ý lại; số AI trả về bị ép trong giới hạn; công cụ duy nhất có thể cấp là tìm trên mạng.

## Project Structure

- `crates/core/src/measure.rs` (mới): số đo dải sáng, dải màu.
- `crates/core/src/edits.rs`: `with_suggested` nhận thêm các chỉnh mới.
- `crates/service/src/ai.rs`: lời dặn chuyên gia, sơ đồ trả lời, vòng xem lại, dừng, tra mạng.
- `crates/service/src/lib.rs`: dựng ảnh cho AI xem lại.
- `crates/app/src/ai_panel.rs`, `ai_marks.rs`, `settings.rs`: tiến trình, "Thôi", nút sửa tiếp, dấu AI, đồng ý mới.

## Test Strategy

| Behavior | Level | Where |
|---|---|---|
| US1/AC5, US1/AC6, EC7: số đo dải sáng, dải màu | unit | core/src/measure.rs |
| US1/AC2, EC3, EC5: thêm các chỉnh, ép giới hạn, giữ khung cắt | unit | service/src/ai.rs |
| US1/AC1, US1/AC5, EC6: tối đa hai lượt xem lại, gửi số đo | integration | service/tests/ai.rs |
| EC1, EC2: lượt xem lại hỏng, dừng | integration | service/tests/ai.rs |
| US3/AC1, US3/AC2: công cụ tìm chỉ khi có yêu cầu | integration | service/tests/ai.rs |
| US1/AC2, US1/AC3, US1/AC4, EC2, EC4: tiến trình, dấu AI, dừng, hoàn tác | e2e | app/src/ai_ui_tests.rs |
| US2/AC1, US2/AC2: nút sửa tiếp | e2e | app/src/ai_ui_tests.rs |
| US3/AC1: hỏi đồng ý lại | e2e | app/src/ai_ui_tests.rs |
| US3/AC3: tra không được thì vẫn chỉnh | manual | thử tay với `claude` thật |
