---
description: "Test-driven task list for a feature"
---

# Tasks: Tự chỉnh và tự làm thẳng

**Input**: Design documents from `/specs/008-auto-fix/`

**Prerequisites**: plan.md with its Test Strategy, spec.md

## Phase 1: Foundational

- [ ] T001 [US1] Test (unit): US1/AC1, US1/AC4, EC1, EC2 ảnh tối, cháy, đêm, đã cân, hoàng hôn, `tone_is_balanced` in crates/core/src/auto.rs
- [ ] T002 [US2] Test (unit): US2/AC1, US2/AC2, EC4 góc đúng, đã xoay, không có đường, `horizon_is_found` in crates/core/src/auto.rs
- [ ] T003 [US1] Test (integration): US1/AC1, US2/AC1, EC6 trên file thật, `fixes_the_open_photo` in crates/service/tests/auto.rs
- [ ] T004 [US1] `tone`, `level` trong crates/core/src/auto.rs và crates/service/src/lib.rs (makes T001, T002, T003 pass)

---

## Phase 2: User Story 1 và 2 - Hai nút 🎯 MVP

- [ ] T005 [US1] Test (e2e): US1, US1/AC1, US1/AC2, US1/AC3, US1/AC4, EC3, EC5 bấm, giữ phim và khung, hoàn tác, đổi ảnh, `balances_a_photo` in crates/app/src/auto_ui_tests.rs (stays red until T007)
- [ ] T006 [US2] Test (e2e): US2, US2/AC1, US2/AC2 làm thẳng khi đang cắt, `levels_a_photo` in crates/app/src/auto_ui_tests.rs (stays red until T007)
- [ ] T007 [US1] Hai nút và phím tắt trong crates/app/src/auto_fix.rs, commands.rs (makes T005, T006 pass)

---

## Phase 3: Finish

- [ ] T008 Đo SC-001, xem kết quả trên nhiều ảnh và app thật, cập nhật DESIGN.md, README, CHANGELOG, chạy cổng kiểm tra
