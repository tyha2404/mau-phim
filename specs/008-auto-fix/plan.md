# Implementation Plan: Tự chỉnh và tự làm thẳng

**Branch**: `008-auto-fix` | **Date**: 2026-12-28 | **Spec**: [spec.md](./spec.md)

**Status**: Approved 2026-12-28 (người dùng giao quyền tự duyệt)

## Summary

`core::auto` đọc bản nhỏ của ảnh đang mở và trả về số cho sáu thanh, hoặc một góc. App áp chúng như một bước chỉnh bình thường.

## Technical Context

**Language/Version**: Rust, edition 2024, toolchain 1.100

**Primary Dependencies**: không thêm

**Storage**: không đổi

**Testing**: `cargo test`; test giao diện trong cửa sổ test của GPUI

**Target Platform**: macOS 12 trở lên

**Project Type**: desktop-app

**Performance Goals**: dưới 1 giây với ảnh đang mở

**Constraints**: dùng được ở 960×640; không gửi gì ra mạng

**Scale/Scope**: hai hàm, hai nút

## Constitution Check

- **Spec First**: đạt. **Test First**: đạt, đủ ba mức.
- **Safe by Default**: đạt. Chỉ đổi khi bấm, hoàn tác được.

## Design

- **Sáng**: tìm số nấc đưa độ sáng trung bình về mức vừa mắt, rồi chỉ đi một phần quãng đó và có giới hạn (EC1). Sau đó vùng sáng, vùng tối và tương phản theo phần ảnh còn quá sáng, quá tối, hoặc quá phẳng.
- **Màu**: chỉ dựa vào các điểm gần như xám. Ít điểm như vậy thì không đụng tới màu (EC2).
- Kết quả tính từ ảnh gốc đã cắt, không từ các thanh hiện tại, nên bấm lại vẫn vậy (EC3).
- **Góc**: lấy các cạnh gần ngang hoặc gần dọc, thử từng góc và chọn góc mà các cạnh dồn vào ít đường nhất. Góc thắng không rõ thì trả về "không thấy".
- Nút "Tự chỉnh" ở ngay trên ba thanh cơ bản, kiểu thường, vì màu vàng dành cho AI và lựa chọn. Nút "Tự làm thẳng" ở ngay dưới thanh Làm thẳng.

## Project Structure

```text
crates/core/src/auto.rs       # tone, level
crates/service/src/lib.rs     # auto_tone, auto_level trên ảnh đang mở
crates/app/src/auto_fix.rs    # hai nút và việc áp
crates/app/src/auto_ui_tests.rs
```

**Structure Decision**: như các spec trước; không thêm crate.

## Test Strategy *(mandatory)*

| Behavior | Level | Suite | Test file | Needs |
|---|---|---|---|---|
| US1/AC1, US1/AC4, EC1, EC2 | unit | @rust | crates/core/src/auto.rs | – |
| US2/AC1, US2/AC2, EC4 | unit | @rust | crates/core/src/auto.rs | – |
| US1/AC1, US2/AC1, EC6 | integration | @rust | crates/service/tests/auto.rs | ảnh mẫu |
| US1 main path, US1/AC1, US1/AC2, US1/AC3, US1/AC4, EC3, EC5 | e2e | @app | crates/app/src/auto_ui_tests.rs | – |
| US2 main path, US2/AC1, US2/AC2 | e2e | @app | crates/app/src/auto_ui_tests.rs | – |
