---
description: "Test-driven task list for a feature"
---

# Tasks: Chọn ảnh đẹp sau buổi chụp

**Input**: Design documents from `/specs/005-choose-photos/`

**Prerequisites**: plan.md with its Test Strategy, spec.md

## Phase 1: User Story 1 và 2 - Giữ, loại, lọc (Priority: P1) 🎯 MVP

- [ ] T001 [US1] Test (e2e): US1, US1/AC1, US1/AC2, US1/AC3, US1/AC4, EC1, EC7 đánh dấu bằng phím và nút, `marks_photos` in crates/app/src/choose_ui_tests.rs (stays red until T005)
- [ ] T002 [US2] Test (e2e): US2, US2/AC1, US2/AC2, US2/AC3, EC3, EC4 lọc, đi qua, xuất, `shows_only_the_kept_ones` in crates/app/src/choose_ui_tests.rs (stays red until T005)
- [ ] T003 [US1] Test (unit): EC2 file dấu còn sau khi mở lại, hỏng, và của bản mới hơn, `marks_stay_safe` in crates/core/src/marks.rs
- [ ] T004 [US1] File dấu trong crates/core/src/marks.rs (makes T003 pass)
- [ ] T005 [US1] Thanh dấu, dấu trên dải và bộ lọc trong crates/app/src/marks_bar.rs, strip.rs, workspace.rs, commands.rs (makes T001, T002 pass)

---

## Phase 2: User Story 3 - So hai ảnh (Priority: P2)

- [ ] T006 [US3] Test (e2e): US3, US3/AC1, US3/AC2, US3/AC3, US3/AC4, US3/AC5, EC5 so và chọn ảnh đẹp hơn, `compares_two_photos` in crates/app/src/choose_ui_tests.rs (stays red until T009)
- [ ] T007 [US3] Test (integration): US3/AC1 ảnh bên phải có đúng khung cắt và màu đã chỉnh, `glance_shows_the_edit` in crates/service/tests/pixels.rs
- [ ] T008 [US3] `Service::glance` trong crates/service/src/lib.rs (makes T007 pass)
- [ ] T009 [US3] Chế độ so trong crates/app/src/versus.rs (makes T006 pass)

---

## Phase 3: User Story 4 - Ảnh này chụp thế nào (Priority: P3)

- [ ] T010 [US4] Test (e2e): US4, US4/AC1, US4/AC2, EC6 thông tin chụp ở cuối bảng, `says_how_it_was_shot` in crates/app/src/choose_ui_tests.rs (stays red until T012)
- [ ] T011 [US4] Test (unit): US4/AC2 câu giải thích theo ISO và tốc độ, `explains_noise_and_blur` in crates/app/src/shot.rs
- [ ] T012 [US4] Đọc và viết thông tin chụp trong crates/core/src/photo.rs, crates/app/src/shot.rs (makes T010, T011 pass)

---

## Phase 4: Finish

- [ ] T013 Đo SC-002, xem app thật ở 1440×900 và 960×640, cập nhật DESIGN.md, README, CHANGELOG, chạy cổng kiểm tra
