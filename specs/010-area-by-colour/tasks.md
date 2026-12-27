---
description: "Test-driven task list for a feature"
---

# Tasks: Vùng theo màu

**Input**: Design documents from `/specs/010-area-by-colour/`

**Prerequisites**: plan.md with its Test Strategy, spec.md

## Phase 1: Foundational

- [ ] T001 [US1] Test (unit): US1/AC1, US1/AC2, EC3, EC5 chỉ màu gần giống đổi, `areas_can_follow_a_colour` in crates/core/src/areas.rs
- [ ] T002 [US1] Test (integration): US1/AC4 bản xem khớp ảnh xuất, `areas_by_colour_match_the_export` in crates/service/tests/pixels.rs
- [ ] T003 [US1] Test (integration): EC2 file mang version 5, `areas_by_colour_need_a_new_version` in crates/service/tests/compat.rs
- [ ] T004 [US1] `Near`, độ giống, `colour_at` trong crates/core và crates/service (makes T001, T002, T003 pass)

---

## Phase 2: User Story 1 🎯 MVP

- [ ] T005 [US1] Test (e2e): US1, US1/AC1, US1/AC2, US1/AC3, EC1, EC4 bấm màu, kéo, bỏ, thôi, `an_area_follows_the_clicked_colour` in crates/app/src/areas_ui_tests.rs (stays red until T006)
- [ ] T006 [US1] Nút, thanh và việc bấm màu trong crates/app/src/areas_view.rs (makes T005 pass)

---

## Phase 3: Finish

- [ ] T007 Đo SC-001, xem trên ảnh thật, cập nhật DESIGN.md, README, CHANGELOG, chạy cổng kiểm tra
