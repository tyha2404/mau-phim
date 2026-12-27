# Implementation Plan: Xuất ảnh để chia sẻ

**Branch**: `007-export-to-share` | **Date**: 2026-12-28 | **Spec**: [spec.md](./spec.md)

**Status**: Approved 2026-12-28 (người dùng giao quyền tự duyệt)

## Summary

`core::export` nhận thêm `Output { size, info }`. Ảnh vẫn được dựng ở cỡ đầy đủ rồi mới thu nhỏ, nên màu khớp bản xem. App giữ `Output` trong cài đặt.

## Technical Context

**Language/Version**: Rust, edition 2024, toolchain 1.100

**Primary Dependencies**: không thêm

**Storage**: `settings.json`: trường `output`

**Testing**: `cargo test`; test giao diện trong cửa sổ test của GPUI

**Target Platform**: macOS 12 trở lên

**Project Type**: desktop-app

**Performance Goals**: không chậm hơn xuất cỡ đầy đủ

**Constraints**: dùng được ở 960×640

**Scale/Scope**: ba cỡ

## Constitution Check

- **Spec First**: đạt. **Test First**: đạt, đủ ba mức.
- **Safe by Default**: đạt. Vẫn không ghi đè file nào.

## Design

- "Đăng mạng" là 2048 điểm ảnh, độ nén 95, vì mạng xã hội còn nén thêm lần nữa. "Gửi nhanh" là 1280, độ nén 85.
- Nhóm gập "Cách xuất" ở cuối bảng, dòng tiêu đề ghi cỡ đang chọn. Không thêm hộp thoại vào giữa nút xuất và chỗ lưu, vì phần lớn lần xuất dùng lại lựa chọn cũ.
- Nút xuất ghi thêm tên cỡ khi không phải cỡ đầy đủ.

## Project Structure

```text
crates/core/src/export.rs     # Output, Size
crates/service/src/lib.rs     # chuyển Output cho từng ảnh
crates/app/src/settings.rs    # nhớ lựa chọn
crates/app/src/export.rs      # nhóm "Cách xuất", nút xuất
crates/app/src/export_ui_tests.rs
```

**Structure Decision**: như các spec trước; không thêm crate.

## Test Strategy *(mandatory)*

| Behavior | Level | Suite | Test file | Needs |
|---|---|---|---|---|
| US1 main path, US1/AC1, US1/AC2, US1/AC3, EC2 | e2e | @app | crates/app/src/export_ui_tests.rs | – |
| US2 main path, US2/AC1 | e2e | @app | crates/app/src/export_ui_tests.rs | – |
| US1/AC1, US2/AC1, EC1 | integration | @rust | crates/core/tests/export.rs | ảnh mẫu |
| EC3 | unit | @app | crates/app/src/settings.rs | – |
