# Implementation Plan: Sắp xếp lại giao diện

**Branch**: `012-tool-tabs` | **Date**: 2026-12-28 | **Spec**: [spec.md](./spec.md)

**Status**: Approved 2026-12-28 (người dùng duyệt spec, bản vẽ và giao làm tới cùng)

## Summary

Bảng bên phải thành năm mục. Các nút dùng chung lên thanh trên ảnh, cách xuất nằm cạnh nút xuất, dải ảnh gọn lại. Chỉ `crates/app` thay đổi.

## Technical Context

**Language/Version**: Rust, edition 2024, toolchain 1.100

**Primary Dependencies**: không thêm

**Storage**: không đổi; mục đang mở không được lưu, mở app luôn bắt đầu ở Màu

**Testing**: test giao diện trong cửa sổ test của GPUI, cộng test logic trong `crates/app`

**Target Platform**: macOS 12 trở lên

**Project Type**: desktop-app

**Performance Goals**: đổi mục không dựng lại ảnh; kéo thanh vẫn khoảng 0,1 giây

**Constraints**: dùng được ở 960×640; mọi câu chữ có hai ngôn ngữ; phím cũ giữ nguyên

**Scale/Scope**: một cửa sổ, năm mục

## Constitution Check

- **Spec First**: đạt. **Test First**: đạt; test cũ được sửa đường đi tới nút, không bỏ điều chúng kiểm tra.
- **Safe by Default**: đạt. Không đụng tới file ảnh và bản chỉnh.

## Design

- `Tool` thay cho cờ "Nâng cao" và các nhóm Vùng, Xoá vết, Kiểu, Cách xuất. Mục Cắt không được lưu riêng: đang cắt nghĩa là đang ở mục Cắt, nên hai trạng thái không thể lệch nhau. Vào Cắt thì mục phía sau về Màu.
- Rời mục Cắt là nhận khung, như khi đổi ảnh lúc đang cắt.
- Chấm của mỗi mục tính từ thông số, không ghi nhớ riêng.
- Khay phim ở cửa sổ hẹp: ô rộng ít nhất 74, một hàng cuộn ngang, cuộn tới màu đang chọn khi màu đó đổi.
- Hình trên nút vẽ trên lưới 24, nét 1,8, trong `icons.rs`.

## Project Structure

```text
crates/app/src/tools.rs      # Tool, các nút mục, đổi mục
crates/app/src/icons.rs      # hình trên nút
crates/app/src/workspace.rs  # ghép bảng, đáy bảng
crates/app/src/marks_bar.rs  # thanh trên ảnh
crates/app/src/{sliders,areas_view,heal_view,looks_panel,export,crop_view,films,strip,ai_panel,zoom,commands}.rs
```

**Structure Decision**: như các spec trước; không thêm crate.

## Test Strategy *(mandatory)*

No integration tests: chỉ sắp xếp lại giao diện; phần lõi và phần đọc, lưu, xuất ảnh không đổi, và các test integration đang có vẫn chạy trong cổng kiểm tra.

| Behavior | Level | Suite | Test file | Needs |
|---|---|---|---|---|
| US1/AC4 | unit | @rust | crates/app/src/tools.rs | – |
| US1 main path, US1/AC1, US1/AC2, US1/AC3, US1/AC4, US1/AC5, US1/AC6, EC1, EC3 | e2e | @app | crates/app/src/layout_ui_tests.rs | – |
| EC4, EC5 | e2e | @app | crates/app/src/layout_ui_tests.rs | claude giả |
| US2 main path, US2/AC1, US2/AC2, US2/AC3, US2/AC4 | e2e | @app | crates/app/src/layout_ui_tests.rs | – |
| US3 main path, US3/AC1, US3/AC2, EC2 | e2e | @app | crates/app/src/layout_ui_tests.rs | – |
| US4 main path, US4/AC1, EC6 | e2e | @app | crates/app/src/layout_ui_tests.rs | – |
