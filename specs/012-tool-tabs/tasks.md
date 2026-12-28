---
description: "Test-driven task list for a feature"
---

# Tasks: Sắp xếp lại giao diện

**Input**: Design documents from `/specs/012-tool-tabs/`

**Prerequisites**: plan.md with its Test Strategy, spec.md

## Phase 1: User Story 1 🎯 MVP

- [X] T001 [US1] Test (unit): US1/AC4 mục nào đã chỉnh, `a_tool_knows_what_it_changed` in crates/app/src/tools.rs
- [X] T002 [US1] Test (e2e): US1, US1/AC1, US1/AC2, US1/AC3, US1/AC4, US1/AC5, US1/AC6, EC1, EC3 năm mục, `one_tool_at_a_time` in crates/app/src/layout_ui_tests.rs (stays red until T005)
- [X] T003 [US1] Test (e2e): EC4 chưa có ảnh thì khoá, `tools_wait_for_a_photo` in crates/app/src/layout_ui_tests.rs (stays red until T005)
- [X] T004 [US1] Test (e2e): EC5 AI không nhảy mục, `ai_does_not_switch_tools` in crates/app/src/layout_ui_tests.rs (stays red until T005)
- [X] T005 [US1] `Tool`, các nút mục, ghép lại bảng trong crates/app/src/tools.rs, workspace.rs, sliders.rs, areas_view.rs, heal_view.rs, looks_panel.rs, crop_view.rs, commands.rs (makes T001, T002, T003, T004 pass)

---

## Phase 2: User Story 2

- [X] T006 [US2] Test (e2e): US2, US2/AC1, US2/AC2, US2/AC3, US2/AC4 thanh trên ảnh, `tools_over_the_photo` in crates/app/src/layout_ui_tests.rs (stays red until T007)
- [X] T007 [US2] Hình và thanh trên ảnh trong crates/app/src/icons.rs, marks_bar.rs, zoom.rs (makes T006 pass)

---

## Phase 3: User Story 3

- [X] T008 [US3] Test (e2e): US3, US3/AC1, US3/AC2, EC2 xuất ở một chỗ, `exports_from_one_place` in crates/app/src/layout_ui_tests.rs (stays red until T009)
- [X] T009 [US3] Dòng cách xuất và đáy bảng trong crates/app/src/export.rs, workspace.rs (makes T008 pass)

---

## Phase 4: User Story 4

- [X] T010 [US4] Test (e2e): US4, US4/AC1, EC6 dải ảnh và khay phim, `everything_fits` in crates/app/src/layout_ui_tests.rs (stays red until T011)
- [X] T011 [US4] Dải ảnh gọn, khay phim cuộn ngang trong crates/app/src/strip.rs, films.rs (makes T010 pass)

---

## Phase 5: Finish

- [X] T012 Cho các test cũ đi theo bố cục mới, xem app thật ở hai cỡ cửa sổ, cập nhật DESIGN.md, PRODUCT.md, README, CHANGELOG, chạy cổng kiểm tra
