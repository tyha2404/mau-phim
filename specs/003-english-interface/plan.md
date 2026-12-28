# Implementation Plan: Giao diện tiếng Anh và tiếng Việt

**Branch**: `003-english-interface` | **Date**: 2026-12-27 | **Spec**: [spec.md](./spec.md)

**Status**: Approved 2026-12-27 (người dùng giao quyền tự duyệt)

## Summary

Mỗi câu chữ được viết bằng cả hai ngôn ngữ ngay tại chỗ dùng: `tr("Xuất ảnh", "Export")`. Thiếu một bản thì không biên dịch được, và người đọc code thấy câu chữ ở đúng chỗ. Ngôn ngữ đang dùng là một giá trị của luồng giao diện. Đổi ngôn ngữ là vẽ lại cửa sổ và menu.

## Technical Context

**Language/Version**: Rust, edition 2024, toolchain 1.100

**Primary Dependencies**: thêm `sys-locale` để đọc ngôn ngữ của máy

**Storage**: thêm `language` (`system`, `vi`, `en`) vào `settings.json`; không có thì là `system`

**Testing**: `cargo test`; test giao diện trong cửa sổ test của GPUI

**Target Platform**: macOS 12 trở lên

**Project Type**: desktop-app

**Performance Goals**: đổi ngôn ngữ dưới 0,2 giây

**Constraints**: câu tiếng Việt giữ nguyên; dùng được ở 960×640

**Scale/Scope**: khoảng 170 câu

## Constitution Check

- **Spec First**: đạt. Spec duyệt 2026-12-27.
- **Test First**: đạt, đủ ba mức.
- **Safe by Default**: đạt. Cài đặt cũ đọc được; không ghi gì mới vào ảnh.

## Design

- `crates/core/src/lang.rs`: `Lang`, `tr(vi, en)`, `Say` (một câu giữ sẵn cả hai ngôn ngữ, cho thông báo còn trên màn hình khi đổi ngôn ngữ). Ngôn ngữ là `thread_local`: mọi câu chữ được tạo ở luồng giao diện, và test chạy song song không ảnh hưởng nhau.
- `Failure` của service chỉ mang loại lỗi; `message()` chọn câu lúc hiện ra.
- `suggest` nhận `Lang` để yêu cầu Claude viết lý do bằng ngôn ngữ đó. Phần còn lại của lời nhắc giữ nguyên để kết quả chọn màu không đổi.
- Menu **Màu Phim › Ngôn ngữ / Language**: Theo máy, Tiếng Việt, English; hai tên sau không dịch để ai cũng tìm được.
- Test quét mã nguồn: chữ tiếng Việt trong code giao diện mà nằm ngoài `tr` thì báo lỗi.

## Project Structure

```text
crates/core/src/lang.rs          # mới
crates/core/src/film.rs          # mô tả hai ngôn ngữ
crates/service/src/{lib,ai}.rs
crates/app/src/*.rs              # mọi câu chữ qua tr
crates/app/src/language_ui_tests.rs
```

**Structure Decision**: không thêm crate, không dùng file dịch riêng: chỉ có hai ngôn ngữ, và để cạnh nhau thì khó quên hơn.

## Test Strategy *(mandatory)*

| Behavior | Level | Suite | Test file | Needs |
|---|---|---|---|---|
| US1 main path, US1/AC3 | e2e | @app | crates/app/src/language_ui_tests.rs | claude giả |
| US1/AC1, US1/AC2 | unit | @rust | crates/core/src/lang.rs | – |
| US1/AC4 | integration | @rust | crates/service/tests/ai.rs | claude giả |
| US2 main path, US2/AC1, US2/AC2, US2/AC3, US2/AC4 | e2e | @app | crates/app/src/language_ui_tests.rs | – |
| EC1 | e2e | @app | crates/app/src/language_ui_tests.rs | – |
| EC2 | e2e | @app | crates/app/src/language_ui_tests.rs | – |
| EC3 | unit | @rust | crates/app/src/settings.rs | – |
| EC4 | unit | @rust | crates/app/src/params.rs | – |
| FR-001 | integration | @rust | crates/app/src/texts.rs | – |
