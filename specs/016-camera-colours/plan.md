# Implementation Plan: Màu RAW như máy ảnh

**Branch**: `016-camera-colours` | **Date**: 2026-12-29 | **Spec**: [spec.md](./spec.md)

**Status**: Approved 2026-12-29 ("làm tất cả")

## Summary

Khi mở RAW, app so ảnh với JPEG trong file để học một ma trận màu và một đường cong sáng, rồi áp chúng trước mọi thanh chỉnh. Nút "Màu như máy ảnh" trong mục Chi tiết tắt được phần này.

## Technical Context

**Language/Version**: Rust, edition 2024, theo `rust-toolchain.toml`

**Primary Dependencies**: không thêm

**Storage**: một trường mới và số 7 trong bản chỉnh (`data-model.md`)

**Testing**: suite `@rust` và `@app`

**Target Platform**: macOS 12 trở lên

**Project Type**: desktop-app

**Performance Goals**: mở RAW chậm thêm không quá 0,15 giây; kéo thanh dưới 0,1 giây

**Constraints**: không cần mạng; dùng được ở 960×640; hai ngôn ngữ; ảnh đã chỉnh không đổi một điểm ảnh nào

**Scale/Scope**: mọi file CR2 app đọc được

## Constitution Check

- **I. Spec First**: spec đã duyệt.
- **II. Test First**: đạt, đủ ba cấp test và mỗi story có e2e.
- **III. Safe by Default**: đạt. JPEG lạ hoặc khớp kém thì dùng nền cũ. Không gửi gì ra mạng.

## Design

- `crates/core/src/colours.rs` (mới): `Match::learn(ô RAW, ô JPEG, gain)`, `light(điểm)` cho ma trận, `tone(sáng)` cho đường cong.
- `crates/core/src/photo.rs`: `Photo.colours`, học trong `decode_raw`.
- `crates/core/src/develop.rs`: `colours_of(photo, params)`; `render` áp ma trận trước ánh sáng của vùng, đường cong sau bước nén. `auto.rs` tính trên cùng màu người dùng đang thấy.
- `crates/core/src/{edits,looks}.rs`: `soft`, số 7, chuyển bản cũ khi đọc. `with_look` giữ nền của ảnh.
- `crates/service/src/lib.rs`: `Opened.colours`; xem, xuất, tự chỉnh và AI theo `soft`.
- `crates/app/src/colours_view.rs` (mới): nút dưới "Sửa ống kính", chỉ với ảnh RAW. "Ảnh gốc" và ảnh mẫu màu phim giữ nền đang chọn.

## Project Structure

```text
crates/core/src/colours.rs, crates/core/tests/colours.rs
crates/core/src/{photo,develop,auto,edits,looks}.rs
crates/service/src/lib.rs, crates/service/tests/{colours,speed}.rs
crates/app/src/colours_view.rs, crates/app/src/colours_ui_tests.rs
crates/app/src/{sliders,tools,workspace}.rs
```

**Structure Decision**: giữ ba crate.

## Test Strategy *(mandatory)*

| Behavior | Level | Suite | Test file | Needs |
|---|---|---|---|---|
| Học lại được một cách chuyển màu cho trước; EC2, EC3, EC4, EC5 | unit | @rust | crates/core/src/colours.rs | – |
| US2/AC3 số 7, bản cũ thành nền dịu, JPEG như trước; EC7 | unit | @rust | crates/core/src/edits.rs | – |
| US1/AC1 (SC-001), US1/AC3, EC1, EC6 | integration | @rust | crates/core/tests/colours.rs | `samples/m3.CR2` |
| US1/AC2, US1/AC4, US2/AC2, US2/AC3 | integration | @rust | crates/service/tests/colours.rs | `samples/m3.CR2` |
| US1, US2 main path, US2/AC1, US2/AC2, EC1 | e2e | @app | crates/app/src/colours_ui_tests.rs | `samples/m3.CR2` |

Làm tay: SC-002 đo bằng `speed.rs`; SC-003 người dùng xem trên ảnh thật.

## Complexity Tracking

Không có.
