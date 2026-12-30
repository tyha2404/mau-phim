# Tasks: Màu RAW như máy ảnh

**Input**: [plan.md](./plan.md), [spec.md](./spec.md), [data-model.md](./data-model.md), [research.md](./research.md)

## Phase 1: User Story 1 - Ảnh RAW mở ra có màu quen thuộc (P1) 🎯 MVP

**Independent Test**: ảnh RAW mẫu chưa chỉnh so với JPEG máy ghi.

- [X] T001 [US1] Test (unit): EC2, EC3, EC4, EC5, EC6 `learns_the_camera_colours` in crates/core/src/colours.rs
- [X] T002 [US1] Test (integration): US1/AC1, US1/AC3, EC1, EC6 `raw_looks_like_the_camera` in crates/core/tests/colours.rs
- [X] T003 [US1] Học và áp màu in crates/core/src/colours.rs, crates/core/src/photo.rs, crates/core/src/develop.rs, crates/core/src/auto.rs (makes T001, T002 pass)
- [X] T004 [US1] Test (integration): US1/AC2, US1/AC4 `every_view_has_the_camera_colours` in crates/service/tests/colours.rs
- [X] T005 [US1] Test (e2e): US1, US1/AC1, US1/AC2, US1/AC3, US1/AC4 `raw_opens_with_camera_colours` in crates/app/src/colours_ui_tests.rs

## Phase 2: User Story 2 - Chọn nền màu (P2)

**Independent Test**: ảnh RAW đã chỉnh bằng bản cũ giữ nguyên; tắt bật và hoàn tác được.

- [X] T006 [US2] Test (unit): US2/AC3, EC7 `old_raw_edits_keep_the_soft_base` in crates/core/src/edits.rs
- [X] T007 [US2] Test (integration): US2/AC2, US2/AC3 `old_raw_edits_look_the_same` in crates/service/tests/colours.rs
- [X] T008 [US2] Test (e2e): US2, US2/AC1, US2/AC2, US2/AC3, EC1 `the_base_can_be_chosen` in crates/app/src/colours_ui_tests.rs
- [X] T009 [US2] Lưu lựa chọn và nút in crates/core/src/edits.rs, crates/core/src/looks.rs, crates/service/src/lib.rs, crates/app/src/colours_view.rs, crates/app/src/sliders.rs, crates/app/src/tools.rs, crates/app/src/workspace.rs (makes T004, T005, T006, T007, T008 pass)

## Phase 3: Hoàn thiện

- [X] T010 Đo SC-002 in crates/service/tests/speed.rs, ghi vào specs/016-camera-colours/quickstart.md; cập nhật README.md, README.vi.md, PRODUCT.md, DESIGN.md, CHANGELOG.md, docs/roadmap.md
- [X] T011 `scripts/tdd gate`, `scripts/tdd mutate`, và xem trong app thật

## Dependencies

T003 trước T004. T009 cần T003.
