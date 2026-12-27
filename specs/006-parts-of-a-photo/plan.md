# Implementation Plan: Chỉnh từng vùng

**Branch**: `006-parts-of-a-photo` | **Date**: 2026-12-28 | **Spec**: [spec.md](./spec.md)

**Status**: Approved 2026-12-28 (người dùng giao quyền tự duyệt)

## Summary

`Params` có thêm danh sách vùng. Khi rửa ảnh, mỗi điểm ảnh tính mình thuộc các vùng bao nhiêu phần rồi đổi sáng, màu ánh sáng và độ đậm theo đó. Vùng được ghi theo toạ độ của ảnh gốc chưa cắt, nên cắt hay xoay không làm vùng lệch khỏi cảnh.

## Technical Context

**Language/Version**: Rust, edition 2024, toolchain 1.100

**Primary Dependencies**: không thêm

**Storage**: `.mauphim/<ảnh>.json`: trường `areas`, chỉ ghi khi có vùng; khi đó file mang `version: 3`

**Testing**: `cargo test`; test giao diện trong cửa sổ test của GPUI

**Target Platform**: macOS 12 trở lên

**Project Type**: desktop-app

**Performance Goals**: kéo dưới 0,1 giây; xuất 24 MP dưới 8 giây

**Constraints**: bản xem khớp ảnh xuất; dùng được ở 960×640

**Scale/Scope**: tối đa 6 vùng một ảnh

## Constitution Check

- **Spec First**: đạt. **Test First**: đạt, đủ ba mức.
- **Safe by Default**: đạt. App cũ từ chối file version 3 nên không làm mất vùng.

## Design

- Toạ độ: đơn vị là cạnh dài của ảnh gốc, gốc ở góc trên trái. Vòng tròn vì vậy vẫn tròn khi ảnh xoay hoặc nghiêng.
- `crop::Map` đổi qua lại giữa phần 0..1 của ảnh đã cắt và toạ độ đó; phần tính và phần vẽ hình dùng chung.
- Sáng và ấm lạnh của vùng áp trên ánh sáng tuyến tính bằng `compress`, trước tone và phim (EC7). Độ đậm áp sau phim. Các vùng chồng nhau thì cộng lại.
- Kiểu đã lưu vẫn là version 2 vì không mang vùng.
- Giao diện: nhóm gập "Từng vùng" ngay dưới "Nâng cao". Trên ảnh: hai chấm và đường nối cho dải chuyển, vòng và tâm cho vòng tròn. Chấm vàng là chỗ đổi nhiều nhất.

## Project Structure

```text
crates/core/src/areas.rs      # hình, phần thuộc vùng, thay đổi
crates/core/src/crop.rs       # Map
crates/core/src/develop.rs    # áp vùng
crates/app/src/areas_view.rs  # nhóm trong bảng, hình trên ảnh, kéo
crates/app/src/areas_ui_tests.rs
```

**Structure Decision**: như các spec trước; không thêm crate.

## Test Strategy *(mandatory)*

| Behavior | Level | Suite | Test file | Needs |
|---|---|---|---|---|
| US1 main path, US1/AC1, US1/AC2 | e2e | @app | crates/app/src/areas_ui_tests.rs | – |
| US1/AC3, EC1 | integration | @rust | crates/service/tests/pixels.rs | ảnh mẫu |
| US2 main path, US2/AC1, US2/AC2, US2/AC3, US2/AC4 | e2e | @app | crates/app/src/areas_ui_tests.rs | – |
| US3 main path, US3/AC1, US3/AC2 | e2e | @app | crates/app/src/areas_ui_tests.rs | – |
| EC1 | unit | @rust | crates/core/src/crop.rs | – |
| EC2 | integration | @rust | crates/service/tests/compat.rs | – |
| EC3, EC7 | unit | @rust | crates/core/src/areas.rs | – |
| EC4, EC5, EC6 | e2e | @app | crates/app/src/areas_ui_tests.rs | claude giả |
