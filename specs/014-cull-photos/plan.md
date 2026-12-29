# Implementation Plan: Lọc ảnh nhanh và dọn ảnh hỏng

**Branch**: `014-cull-photos` | **Date**: 2026-12-29 | **Spec**: [spec.md](./spec.md)

**Status**: Approved 2026-12-29 (người dùng duyệt làm toàn bộ)

## Summary

Thêm nút dọn các ảnh đã loại vào Thùng rác của macOS, hiện ngay bản JPEG có sẵn khi mở ảnh RAW, và hai phím ⇧P, ⇧X để đánh dấu rồi sang ảnh kế.

## Technical Context

**Language/Version**: Rust, edition 2024, theo `rust-toolchain.toml`

**Primary Dependencies**: `objc2-foundation` 0.3 cho `crates/service`, đã có trong `Cargo.lock`

**Storage**: không đổi dạng file (`data-model.md`)

**Testing**: suite `@rust` (unit, integration) và `@app` (e2e trong cửa sổ test GPUI)

**Target Platform**: macOS 12 trở lên

**Project Type**: desktop-app

**Performance Goals**: thấy ảnh RAW dưới 0,2 giây; dọn 100 ảnh dưới 5 giây

**Constraints**: dùng được ở 960×640; mọi câu có hai ngôn ngữ; không bao giờ xoá hẳn ảnh

**Scale/Scope**: thư mục vài trăm ảnh

## Constitution Check

- **I. Spec First**: đạt, spec và kế hoạch được duyệt ngày 2026-12-29.
- **II. Test First**: đạt, đủ ba cấp test và mỗi story có e2e.
- **III. Safe by Default**: đạt. Hỏi trước khi dọn, chỉ dùng Thùng rác, lỗi thô chỉ vào log. Test giao diện dùng thùng rác giả trong thư mục tạm; một test tích hợp dùng Thùng rác thật với file của chính nó rồi dọn đi.

## Design

- `crates/service/src/bin.rs`: `Bin::System` gọi `trashItemAtURL`; `Bin::Folder` cho test. `Service::bin(paths) -> Vec<Binned>` làm từng ảnh. File không còn mà thư mục vẫn còn thì coi là đã đi; thư mục cũng mất thì là lỗi.
- `crates/app/src/bin_view.rs`: nút trong bộ lọc "Đã loại", hộp thoại hỏi lại (Esc là huỷ), chạy ở nền, cập nhật dải ảnh và dấu, thông báo. Đang dọn thì khoá dọn, xuất và áp kiểu hàng loạt; đang xuất hoặc đang áp thì khoá dọn.
- Đổi thư mục khi đang dọn: dấu của thư mục cũ được sửa thẳng trên đĩa, và dải ảnh mới không bị đụng tới.
- `workspace.rs`: `open_photo` xem nhanh trước (RAW), rồi đọc cả ảnh. Trước mỗi việc nặng đều kiểm tra ảnh đó còn đang mở.
- `marks_bar.rs`: `mark_and_go` đặt dấu (không bật tắt) rồi mở ảnh kế.

## Project Structure

```text
crates/service/src/bin.rs, crates/service/src/lib.rs, crates/service/tests/bin.rs
crates/core/src/photo.rs            # open_small trả thêm cỡ ảnh thật
crates/app/src/bin_view.rs          # nút, hộp thoại, kết quả dọn
crates/app/src/{commands,marks_bar,workspace,photo_view,zoom,export,batch}.rs
crates/app/src/cull_ui_tests.rs
```

**Structure Decision**: giữ ba crate, thêm một file ở service và một ở app.

## Test Strategy *(mandatory)*

| Behavior | Level | Suite | Test file | Needs |
|---|---|---|---|---|
| EC2 và lý do của từng lỗi từ macOS | unit | @rust | crates/service/src/bin.rs | – |
| US2/AC3 phím mới có trong bảng và menu | unit | @rust | crates/app/src/commands.rs | – |
| US1/AC3, EC1, EC2, EC4 dọn từng ảnh, lỗi một ảnh không chặn ảnh khác | integration | @rust | crates/service/tests/bin.rs | Thùng rác của macOS |
| US2/AC1 cỡ của bản xem nhanh khớp ảnh thật | integration | @rust | crates/service/tests/pixels.rs | `samples/m3.CR2` |
| US1 main path, US1/AC1, US1/AC2, US1/AC3, US1/AC4, EC3, EC5 | e2e | @app | crates/app/src/cull_ui_tests.rs | thùng rác giả |
| EC1, EC2, EC4, EC6, EC11 | e2e | @app | crates/app/src/cull_ui_tests.rs | thùng rác giả |
| US2 main path, US2/AC1, US2/AC2, EC7, EC8 | e2e | @app | crates/app/src/cull_ui_tests.rs | `samples/m3.CR2` |
| US2/AC3, EC9, EC10 | e2e | @app | crates/app/src/cull_ui_tests.rs | – |

## Complexity Tracking

Không có.
