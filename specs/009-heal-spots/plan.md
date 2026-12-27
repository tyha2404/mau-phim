# Implementation Plan: Xoá vết

**Branch**: `009-heal-spots` | **Date**: 2026-12-28 | **Spec**: [spec.md](./spec.md)

**Status**: Approved 2026-12-28 (người dùng giao quyền tự duyệt)

## Summary

`Params` có thêm danh sách vết. Mỗi vết ghi cả chỗ lấy mẫu, được tìm một lần lúc bấm, nên bản xem, bản phóng và ảnh xuất luôn lấp giống nhau. Vết được lấp trên ảnh gốc trước khi cắt.

## Technical Context

**Language/Version**: Rust, edition 2024, toolchain 1.100

**Primary Dependencies**: không thêm

**Storage**: `.mauphim/<ảnh>.json`: trường `spots`, chỉ ghi khi có; khi đó file mang `version: 4`

**Testing**: `cargo test`; test giao diện trong cửa sổ test của GPUI

**Target Platform**: macOS 12 trở lên

**Project Type**: desktop-app

**Performance Goals**: bấm tới lúc thấy dưới 0,3 giây; kéo thanh dưới 0,1 giây

**Constraints**: bản xem khớp ảnh xuất; dùng được ở 960×640

**Scale/Scope**: tối đa 60 vết một ảnh

## Constitution Check

- **Spec First**: đạt. **Test First**: đạt, đủ ba mức.
- **Safe by Default**: đạt. App cũ từ chối file version 4.

## Design

- **Tìm chỗ lấy mẫu**: thử các chỗ quanh vết, ở nhiều hướng và khoảng cách; so vành quanh vết với vành quanh chỗ đó, và bỏ qua chỗ có gì nổi bật ở giữa hoặc đè lên vết khác.
- **Lấp**: chép phần trong vòng, cộng phần chênh sáng và màu ở viền, nội suy vào trong. Viền chuyển dần nên không thấy đường ghép.
- **Bộ nhớ đệm**: phần đã cắt và khử nhiễu của `Open` nhớ thêm danh sách vết.
- **Giao diện**: nhóm gập "Xoá vết" dưới "Từng vùng". Nhóm mở là chế độ xoá vết; mở nhóm này thì nhóm "Từng vùng" gập, vì cả hai cùng dùng chuột trên ảnh.

## Project Structure

```text
crates/core/src/heal.rs       # vết, tìm chỗ lấy mẫu, lấp
crates/core/src/develop.rs    # lấp trước khi cắt
crates/service/src/lib.rs     # find_patch, bộ nhớ đệm
crates/app/src/heal_view.rs   # nhóm trong bảng, vòng trên ảnh, bấm
crates/app/src/heal_ui_tests.rs
```

**Structure Decision**: như các spec trước; không thêm crate.

## Test Strategy *(mandatory)*

| Behavior | Level | Suite | Test file | Needs |
|---|---|---|---|---|
| US1/AC1, US2/AC1, EC5, EC6 | unit | @rust | crates/core/src/heal.rs | – |
| US1/AC2, EC1 | integration | @rust | crates/service/tests/pixels.rs | ảnh mẫu |
| EC4 | integration | @rust | crates/service/tests/compat.rs | – |
| US1 main path, US1/AC1, US1/AC3, EC2, EC7 | e2e | @app | crates/app/src/heal_ui_tests.rs | – |
| US2 main path, US2/AC1, US2/AC2, US2/AC3, EC3, EC8 | e2e | @app | crates/app/src/heal_ui_tests.rs | – |
