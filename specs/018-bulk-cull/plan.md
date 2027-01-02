# Implementation Plan: Lọc hàng loạt và tìm ảnh nét tốt hơn

**Branch**: `018-bulk-cull` | **Date**: 2027-01-02 | **Spec**: [spec.md](./spec.md)

**Status**: Duyệt 2027-01-02

## Summary

Thêm nút cho nhóm ảnh đã chọn (giữ, loại, bỏ dấu, Thùng rác) và nút loại ảnh kém nét. Việc tìm ảnh nét đo ở vùng máy đã lấy nét, so cảnh chịu được xê dịch, đo nhanh hơn, và nhớ số đo giữa các lần mở.

## Technical Context

**Language/Version**: Rust, edition 2024, theo `rust-toolchain.toml`

**Primary Dependencies**: không thêm

**Storage**: một file JSON mỗi thư mục ảnh, trong dữ liệu của app ([data-model.md](./data-model.md))

**Testing**: suite `@rust` và `@app`

**Target Platform**: macOS 12 trở lên

**Project Type**: desktop-app

**Performance Goals**: 192 ảnh 24 MP dưới 6,3 giây (hiện 12,7); mở lại dưới 2 giây

**Constraints**: chạy trên máy; dùng được ở 960×640; hai ngôn ngữ; tối đa 6 ảnh lớn trong bộ nhớ khi xem

**Scale/Scope**: một thư mục mỗi lần, vài trăm ảnh

## Constitution Check

- **I. Spec First**: đạt; spec đã được duyệt ngày 2027-01-02, kế hoạch duyệt cùng ngày.
- **II. Test First**: đạt; đủ ba cấp, mỗi story có e2e.
- **III. Safe by Default**: đạt; chỉ vào Thùng rác sau khi hỏi; MakerNote là dữ liệu từ ngoài nên đọc có kiểm tra độ dài, sai thì coi như không có vùng lấy nét.

Xét lại sau thiết kế: không đổi.

## Design

**Xử lý hàng loạt** (`crates/app`)
- `batch.rs`: đặt hoặc bỏ dấu cho cả nhóm (không bật tắt như P, X), nhớ dấu cũ để hoàn tác qua nút trên câu báo.
- `bin_view.rs`: hộp thoại nhận danh sách ảnh chốt lúc hỏi (ảnh đã loại, ảnh đã chọn, hoặc ảnh đang mở), nói thêm số ảnh đang được giữ.
- `commands.rs`: lệnh mới cho Delete (`backspace`, `delete`); không làm gì khi đang cắt, so hai ảnh, gõ chữ hoặc có hộp thoại. ⌘⌫ giữ nguyên.
- `workspace.rs`: các nút nhóm ở khối "Đã chọn N ảnh" của bảng phải.
- `best_view.rs`: nút "Loại N ảnh kém nét và mờ"; dùng chung đường đánh dấu và hoàn tác.

**Tìm ảnh nét**
- `crates/core/src/focus.rs` (mới): đọc vùng lấy nét từ MakerNote; chỉ cho máy đã kiểm tra chiều trục dọc (research R1).
- `crates/core/src/best.rs`: `Look` mới; đo theo lưới ô; `judge` chọn vùng chung của loạt; gom loạt chịu xê dịch và nhìn lại 3 tấm (research R1–R3).
- `crates/core/src/seen.rs` (mới): đọc, ghi file nhớ.
- `crates/service/src/survey.rs`: nhớ và đọc lại; chỉ đo ảnh chưa đo; 6 luồng; dừng thì vẫn ghi phần đã đo.
- `crates/app`: đọc phần đã nhớ khi mở thư mục; nút xem tiếp; đưa thư mục dữ liệu cho service như kệ kiểu chỉnh.

**Thứ tự làm**: US1 → US2 → US3 → US6 → US4 → US5. Ba phần đầu dùng được ngay và không phụ thuộc ảnh người dùng chấm.

## Project Structure

```text
crates/core/src/{best,focus,seen,photo}.rs
crates/service/src/{lib,survey}.rs, crates/service/tests/{survey,speed}.rs
crates/app/src/{batch,bin_view,best_view,commands,workspace,notices,strip}.rs
crates/app/src/{cull,best}_ui_tests.rs
```

**Structure Decision**: giữ ba crate.

## Test Strategy *(mandatory)*

| Behavior | Level | Suite | Test file | Needs |
|---|---|---|---|---|
| Đọc vùng lấy nét; dữ liệu cụt hoặc lạ: US5/AC1 | unit | @rust | crates/core/src/focus.rs | – |
| Gom loạt: US4/AC1–AC3 | unit | @rust | crates/core/src/best.rs | – |
| Chấm theo vùng chung: US5/AC1–AC3, EC4, EC6, EC9 | unit | @rust | crates/core/src/best.rs | – |
| File nhớ: đổi file, hỏng, bản mới hơn: US6/AC2, EC7 | unit | @rust | crates/core/src/seen.rs | – |
| Đo, dừng, đo tiếp, mở lại, thư mục khoá ghi: US6/AC1–AC3, EC8 | integration | @rust | crates/service/tests/survey.rs | ảnh tạo trong test |
| US1 main path, US1/AC1–AC4, EC1 | e2e | @app | crates/app/src/cull_ui_tests.rs | – |
| US2 main path, US2/AC1–AC5, EC2, EC3, EC5, EC10 | e2e | @app | crates/app/src/cull_ui_tests.rs | – |
| US3 main path, US3/AC1–AC4, EC4, EC9; US4 và US5 main path | e2e | @app | crates/app/src/best_ui_tests.rs | – |
| US6 main path, US6/AC1–AC3 | e2e | @app | crates/app/src/best_ui_tests.rs | – |

Làm tay: SC-006 bằng `speed.rs`; SC-002, SC-003, SC-005 trên ảnh người dùng chấm; SC-004 bằng rung giả lập trên ảnh thật như spec 017; SC-001 và SC-007 trong app.

## Complexity Tracking

Không có.
