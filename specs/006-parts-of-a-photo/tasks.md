---
description: "Test-driven task list for a feature"
---

# Tasks: Chỉnh từng vùng

**Input**: Design documents from `/specs/006-parts-of-a-photo/`

**Prerequisites**: plan.md with its Test Strategy, spec.md

## Phase 1: Foundational

- [ ] T001 Test (integration): EC2 file có vùng mang version 3, `new_settings_are_versioned` in crates/service/tests/compat.rs
- [ ] T002 Test (unit): EC1 đổi qua lại giữa ảnh đã cắt và ảnh gốc khớp với phần cắt, `map_agrees_with_the_cut` in crates/core/src/crop.rs
- [ ] T003 `crop::Map` và trường `areas` trong crates/core/src/crop.rs, edits.rs (makes T001, T002 pass)

---

## Phase 2: User Story 1 - Bấm một nút (Priority: P1) 🎯 MVP

- [ ] T004 [US1] Test (e2e): US1, US1/AC1, US1/AC2 thêm vùng và kéo thanh, `changes_one_part` in crates/app/src/areas_ui_tests.rs (stays red until T008)
- [ ] T005 [US1] Test (unit): EC3, EC7 vùng đổi đúng chỗ, chuyển dần, không cháy, số lạ về giới hạn, `areas_change_their_part` in crates/core/src/areas.rs
- [ ] T006 [US1] Test (integration): US1/AC3, EC1 bản xem khớp ảnh xuất khi có vùng và khung cắt, `areas_match_the_export` in crates/service/tests/pixels.rs
- [ ] T007 [US1] Áp vùng trong crates/core/src/areas.rs, develop.rs (makes T005, T006 pass)
- [ ] T008 [US1] Nhóm "Từng vùng" trong crates/app/src/areas_view.rs, params.rs (makes T004 pass)

---

## Phase 3: User Story 2 và 3 - Đặt đúng chỗ, vài vùng

- [ ] T009 [US2] Test (e2e): US2, US2/AC1, US2/AC2, US2/AC3, US2/AC4, EC5 kéo hình trên ảnh, hoàn tác, đảo, `drags_an_area` in crates/app/src/areas_ui_tests.rs (stays red until T011)
- [ ] T010 [US3] Test (e2e): US3, US3/AC1, US3/AC2, EC4, EC6 chọn, xoá, giới hạn, mỗi ảnh giữ vùng của mình, `keeps_several_areas` in crates/app/src/areas_ui_tests.rs (stays red until T011)
- [ ] T011 [US2] Hình trên ảnh và việc kéo trong crates/app/src/areas_view.rs, zoom.rs (makes T009, T010 pass)

---

## Phase 4: Finish

- [ ] T012 Đo SC-001, SC-002, xem app thật ở hai cỡ cửa sổ, cập nhật DESIGN.md, README, CHANGELOG, chạy cổng kiểm tra
