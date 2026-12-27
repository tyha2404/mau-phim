---
description: "Test-driven task list for a feature"
---

# Tasks: Xoá vết

**Input**: Design documents from `/specs/009-heal-spots/`

**Prerequisites**: plan.md with its Test Strategy, spec.md

## Phase 1: Foundational

- [X] T001 [US1] Test (unit): US1/AC1, US2/AC1, EC5, EC6 lấp khớp nền, chỗ khác, sát mép, số lạ, `spots_disappear` in crates/core/src/heal.rs
- [X] T002 [US1] Test (integration): US1/AC2, EC1 bản xem, bản phóng, ảnh xuất khớp nhau khi đã cắt và xoay, `healed_spots_match_the_export` in crates/service/tests/pixels.rs
- [X] T003 [US1] Test (integration): EC4 file có vết mang version 4, `spots_need_a_new_version` in crates/service/tests/compat.rs
- [X] T004 [US1] `heal.rs`, trường `spots`, bộ nhớ đệm trong crates/core và crates/service (makes T001, T002, T003 pass)

---

## Phase 2: User Story 1 và 2 🎯 MVP

- [X] T005 [US1] Test (e2e): US1, US1/AC1, US1/AC3, EC2, EC7 bấm để xoá, hoàn tác, khi phóng, `heals_with_a_click` in crates/app/src/heal_ui_tests.rs (stays red until T007)
- [X] T006 [US2] Test (e2e): US2, US2/AC1, US2/AC2, US2/AC3, EC3, EC8 chỗ khác, bỏ, cỡ, giới hạn, `healing_can_be_corrected` in crates/app/src/heal_ui_tests.rs (stays red until T007)
- [X] T007 [US1] Nhóm "Xoá vết" và việc bấm trong crates/app/src/heal_view.rs, zoom.rs (makes T005, T006 pass)

---

## Phase 3: Finish

- [ ] T008 Đo SC-001, SC-002, xem kết quả trên ảnh và app thật, cập nhật DESIGN.md, README, CHANGELOG, chạy cổng kiểm tra
