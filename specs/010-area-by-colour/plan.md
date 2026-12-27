# Implementation Plan: Vùng theo màu

**Branch**: `010-area-by-colour` | **Date**: 2026-12-28 | **Spec**: [spec.md](./spec.md)

**Status**: Approved 2026-12-28 (người dùng giao quyền tự duyệt)

## Summary

`Area` có thêm `only`: màu mẫu và mức gần giống. Phần thuộc vùng được nhân với độ giống màu của điểm ảnh trước mọi chỉnh sửa.

## Technical Context

**Language/Version**: Rust, edition 2024, toolchain 1.100

**Primary Dependencies**: không thêm

**Storage**: `areas[].only` trong `.mauphim/<ảnh>.json`, chỉ ghi khi có; khi đó file mang `version: 5`

**Testing**: `cargo test`; test giao diện trong cửa sổ test của GPUI

**Target Platform**: macOS 12 trở lên

**Project Type**: desktop-app

**Performance Goals**: kéo thanh khoảng 0,1 giây

**Constraints**: bản xem khớp ảnh xuất; dùng được ở 960×640

**Scale/Scope**: một màu cho mỗi vùng

## Constitution Check

- **Spec First**: đạt. **Test First**: đạt, đủ ba mức.
- **Safe by Default**: đạt. App cũ từ chối file version 5.

## Design

- So màu trên căn bậc hai của ánh sáng ảnh gốc, đã khử nhiễu. Sắc màu nặng hơn độ sáng, để trời đậm ở trên và nhạt ở dưới vẫn là một màu.
- Màu mẫu là trung bình một ô nhỏ quanh chỗ bấm.
- Đang chờ bấm màu thì hình vùng ẩn đi, để cú bấm không thành kéo vùng.

## Project Structure

```text
crates/core/src/areas.rs      # Near, độ giống, màu mẫu
crates/core/src/develop.rs
crates/service/src/lib.rs     # colour_at
crates/app/src/areas_view.rs  # nút, thanh, bấm màu
```

**Structure Decision**: như các spec trước; không thêm crate.

## Test Strategy *(mandatory)*

| Behavior | Level | Suite | Test file | Needs |
|---|---|---|---|---|
| US1/AC1, US1/AC2, EC3, EC5 | unit | @rust | crates/core/src/areas.rs | – |
| US1/AC4 | integration | @rust | crates/service/tests/pixels.rs | ảnh mẫu |
| EC2 | integration | @rust | crates/service/tests/compat.rs | – |
| US1 main path, US1/AC1, US1/AC2, US1/AC3, EC1, EC4 | e2e | @app | crates/app/src/areas_ui_tests.rs | – |
