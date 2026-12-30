# Implementation Plan: Tìm ảnh đẹp nhất trong loạt ảnh giống nhau

**Branch**: `017-best-shots` | **Date**: 2026-12-29 | **Spec**: [spec.md](./spec.md)

**Status**: Làm theo "làm tất cả" ngày 2026-12-29

## Summary

Một nút trong dải ảnh đọc cả thư mục ở nền, đo độ nét và độ giống nhau, rồi gắn nhãn lên ảnh thu nhỏ và mở thêm hai bộ lọc.

## Technical Context

**Language/Version**: Rust, edition 2024, theo `rust-toolchain.toml`

**Primary Dependencies**: không thêm

**Storage**: không lưu

**Testing**: suite `@rust` và `@app`

**Target Platform**: macOS 12 trở lên

**Project Type**: desktop-app

**Performance Goals**: 200 ảnh 24 MP dưới 30 giây

**Constraints**: chạy trên máy; dùng được ở 960×640; hai ngôn ngữ; tối đa 4 ảnh lớn trong bộ nhớ cùng lúc

**Scale/Scope**: một thư mục mỗi lần

## Constitution Check

- **I. Spec First**: có spec; người dùng yêu cầu làm luôn, và sẽ xem lại giao diện khi xong.
- **II. Test First**: đạt, đủ ba cấp test và mỗi story có e2e.
- **III. Safe by Default**: đạt. Chỉ đọc ảnh, chỉ gợi ý.

## Design

- `crates/core/src/best.rs` (mới): `look(path)`, `judge(...)`. `photo.rs`: `open_shown` trả ảnh 8 bit máy ghi, đúng chiều.
- `crates/service/src/survey.rs` (mới): `Service::survey(paths, &Survey)`; `Survey` có số ảnh đã xem và cờ dừng. 4 luồng riêng.
- `crates/app/src/best_view.rs` (mới): nút, tiến độ, nhãn trên ảnh thu nhỏ, câu báo. `marks_bar.rs`: `Show::Worth` và `Show::Rest`. `bin_view.rs`: tính lại nhãn sau khi dọn.

## Project Structure

```text
crates/core/src/{best,photo}.rs
crates/service/src/{lib,survey}.rs, crates/service/tests/{survey,speed}.rs
crates/app/src/{best_view,best_ui_tests}.rs
crates/app/src/{strip,marks_bar,bin_view,workspace}.rs
```

**Structure Decision**: giữ ba crate.

## Test Strategy *(mandatory)*

| Behavior | Level | Suite | Test file | Needs |
|---|---|---|---|---|
| Gom loạt và chọn nhãn: US1/AC2, EC1, EC2, EC3, EC9, EC10 | unit | @rust | crates/core/src/best.rs | – |
| Đo độ nét trên ảnh nét, nhoè, nền mờ, ít chi tiết: EC4 | unit | @rust | crates/core/src/best.rs | – |
| Đọc file thật, đếm tiến độ, dừng, file hỏng: US1/AC3, EC3, EC5 | integration | @rust | crates/service/tests/survey.rs | `samples/m3.CR2` |
| US1 main path, US1/AC1, US1/AC2, US1/AC3, EC5, EC6, EC7, EC8 | e2e | @app | crates/app/src/best_ui_tests.rs | – |
| US2 main path, US2/AC1, US2/AC2, US2/AC3, EC9 | e2e | @app | crates/app/src/best_ui_tests.rs | – |

Làm tay: SC-001 bằng `speed.rs`; SC-002 và SC-003 đã đo trong research.md.

## Complexity Tracking

Không có.
