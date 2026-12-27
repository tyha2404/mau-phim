# Implementation Plan: Chọn ảnh đẹp sau buổi chụp

**Branch**: `005-choose-photos` | **Date**: 2026-12-28 | **Spec**: [spec.md](./spec.md)

**Status**: Approved 2026-12-28 (người dùng giao quyền tự duyệt)

## Summary

Thêm một file dấu cho mỗi thư mục, một thanh nhỏ trên ảnh lớn với Giữ, Loại và So sánh, bộ lọc trên dải ảnh, và chế độ so hai ảnh. Danh sách ảnh có bản đầy đủ và bản đã lọc; mọi việc đang có (mũi tên, chọn, xuất) dùng bản đã lọc.

## Technical Context

**Language/Version**: Rust, edition 2024, toolchain 1.100

**Primary Dependencies**: không thêm

**Storage**: `.mauphim/marks.json` cạnh ảnh: `{"version": 1, "marks": {"IMG_1.CR2": "keep"}}`

**Testing**: `cargo test`; test giao diện trong cửa sổ test của GPUI

**Target Platform**: macOS 12 trở lên

**Project Type**: desktop-app

**Performance Goals**: ảnh bên phải dưới 1 giây với RAW 24 MP

**Constraints**: dùng được ở 960×640; không giữ hai ảnh cỡ đầy đủ trong bộ nhớ

**Scale/Scope**: 4 story, thư mục vài nghìn ảnh

## Constitution Check

- **Spec First**: đạt. **Test First**: đạt, đủ ba mức.
- **Safe by Default**: đạt. Không đụng tới ảnh; file dấu của app mới hơn không bị ghi đè.

## Design

- `core::marks` đọc và ghi file dấu. Ghi file tạm rồi đổi tên. Ghi lần lượt ở nền, chỉ giữ bản mới nhất; đóng app thì ghi nốt.
- `Service::glance` dựng ảnh bên phải từ ảnh nhỏ có sẵn trong file, áp bản chỉnh của ảnh đó. Nhanh và nhẹ hơn đọc RAW; màu của RAW có thể lệch nhẹ so với bản xem chính.
- Trong dải ảnh: giữ là ngôi sao vàng, loại là ảnh mờ có gạch chéo đỏ nhạt, theo cách người ta gạch trên tờ in phim.
- Chế độ so: hai ảnh chiếm hết chỗ của bảng và khay phim. Phím ← → P X dùng chung lệnh với cửa sổ chính, chỉ khác ảnh nhận.
- `photo::Info` có thêm tốc độ, khẩu độ, ISO, tiêu cự. Câu giải thích: ISO từ 1600; tốc độ chậm hơn 1/(tiêu cự × 1,6).

## Project Structure

```text
crates/core/src/marks.rs        # file dấu
crates/app/src/marks_bar.rs     # thanh Giữ, Loại, So sánh; bộ lọc
crates/app/src/versus.rs        # so hai ảnh
crates/app/src/shot.rs          # thông tin chụp bằng lời
crates/app/src/choose_ui_tests.rs
```

**Structure Decision**: như các spec trước; không thêm crate.

## Test Strategy *(mandatory)*

| Behavior | Level | Suite | Test file | Needs |
|---|---|---|---|---|
| US1 main path, US1/AC1, US1/AC2, US1/AC3, US1/AC4 | e2e | @app | crates/app/src/choose_ui_tests.rs | – |
| US2 main path, US2/AC1, US2/AC2, US2/AC3 | e2e | @app | crates/app/src/choose_ui_tests.rs | – |
| US3 main path, US3/AC1, US3/AC2, US3/AC3, US3/AC4, US3/AC5 | e2e | @app | crates/app/src/choose_ui_tests.rs | – |
| US3/AC1 | integration | @rust | crates/service/tests/pixels.rs | ảnh mẫu |
| US4 main path, US4/AC1, US4/AC2, EC6 | e2e | @app | crates/app/src/choose_ui_tests.rs | ảnh mẫu |
| US4/AC2 | unit | @rust | crates/app/src/shot.rs | – |
| EC1, EC3, EC4, EC5, EC7 | e2e | @app | crates/app/src/choose_ui_tests.rs | – |
| EC2 | unit | @rust | crates/core/src/marks.rs | – |
