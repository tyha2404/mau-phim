# Tasks: Tìm ảnh đẹp nhất trong loạt ảnh giống nhau

**Input**: [plan.md](./plan.md), [spec.md](./spec.md), [data-model.md](./data-model.md), [research.md](./research.md)

## Phase 1: User Story 1 - Thấy ngay tấm nét nhất mỗi loạt (P1) 🎯 MVP

**Independent Test**: loạt ba tấm có một tấm nhoè: nhãn đúng tấm.

- [X] T001 [US1] Test (unit): US1/AC2, EC1, EC2, EC3, EC9, EC10 `groups_get_one_best` in crates/core/src/best.rs
- [X] T002 [US1] Test (unit): EC4 `blur_lowers_sharpness` in crates/core/src/best.rs
- [X] T003 [US1] Gom loạt và đo độ nét in crates/core/src/best.rs, crates/core/src/photo.rs (makes T001, T002 pass)
- [X] T004 [US1] Test (integration): US1/AC3, EC3, EC5 `surveys_a_folder` in crates/service/tests/survey.rs
- [X] T005 [US1] Đọc cả thư mục ở nền in crates/service/src/survey.rs, crates/service/src/lib.rs (makes T004 pass)
- [X] T006 [US1] Test (e2e): US1, US1/AC1, US1/AC2, US1/AC3, EC5, EC6, EC7, EC8 `finds_the_sharpest` in crates/app/src/best_ui_tests.rs

## Phase 2: User Story 2 - Chỉ xem những ảnh đáng xem (P1)

**Independent Test**: hai bộ lọc chia thư mục thành hai phần, không trùng, không sót.

- [X] T007 [US2] Test (e2e): US2, US2/AC1, US2/AC2, US2/AC3, EC9 `two_filters_split_the_folder` in crates/app/src/best_ui_tests.rs
- [X] T008 [US2] Nút, tiến độ, nhãn và bộ lọc in crates/app/src/best_view.rs, crates/app/src/strip.rs, crates/app/src/marks_bar.rs, crates/app/src/bin_view.rs, crates/app/src/workspace.rs (makes T006, T007 pass)

## Phase 3: Hoàn thiện

- [X] T009 Đo SC-001 in crates/service/tests/speed.rs, ghi vào specs/017-best-shots/quickstart.md; cập nhật README.md, README.vi.md, PRODUCT.md, DESIGN.md, CHANGELOG.md, docs/roadmap.md
- [X] T010 `scripts/tdd gate`, `scripts/tdd mutate`, và xem trong app thật

## Dependencies

T003 trước T005, T005 trước T008.
