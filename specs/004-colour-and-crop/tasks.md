---
description: "Test-driven task list for a feature"
---

# Tasks: Chỉnh màu nâng cao và bố cục

**Input**: Design documents from `/specs/004-colour-and-crop/`

**Prerequisites**: plan.md with its Test Strategy, spec.md

## Phase 1: Foundational

- [ ] T001 Test (integration): EC1, EC2 bản chỉnh cũ đọc được, file có thông số mới mang version 2, file không có thì vẫn là version 1, `new_settings_are_versioned` in crates/service/tests/compat.rs
- [ ] T002 Thông số mới, giới hạn và phiên bản trong crates/core/src/edits.rs (makes T001 pass)

---

## Phase 2: User Story 1 - Cắt, xoay và làm thẳng (Priority: P1) 🎯 MVP

- [ ] T003 [US1] Test (e2e): US1, US1/AC1, US1/AC2, US1/AC5, US1/AC6, US1/AC7 cắt, bỏ, mở lại và xuất, `crops_a_photo` in crates/app/src/crop_ui_tests.rs (stays red until T010)
- [ ] T004 [US1] Test (unit): US1/AC4 xoay 90°, lật và cắt lấy đúng điểm ảnh, `takes_the_right_pixels` in crates/core/src/crop.rs
- [ ] T005 [US1] Test (unit): US1/AC3, EC3 làm thẳng không để góc trống, khung không quá nhỏ, `straightening_leaves_no_gaps` in crates/core/src/crop.rs
- [ ] T006 [US1] Khung cắt và lấy mẫu trong crates/core/src/crop.rs, develop.rs (makes T004, T005 pass)
- [ ] T007 [US1] Test (integration): US1/AC7 bản xem của ảnh đã cắt khớp ảnh xuất, `cropped_preview_matches` in crates/service/tests/pixels.rs
- [ ] T008 [US1] Giữ ảnh đã cắt và khử nhiễu trong crates/service/src/lib.rs (makes T007 pass)
- [ ] T009 [US1] Test (e2e): EC4, EC5, EC6 dán, AI, đổi ảnh và phím khi có khung cắt, `the_frame_belongs_to_its_photo` in crates/app/src/crop_ui_tests.rs
- [ ] T010 [US1] Chế độ cắt trong crates/app/src/crop_view.rs, workspace.rs, commands.rs, zoom.rs (makes T003, T009 pass)

---

## Phase 3: User Story 2 - Đường cong và từng màu (Priority: P2)

- [ ] T011 [US2] Test (e2e): US2, US2/AC1, US2/AC3, US2/AC4, US2/AC5 chỉnh một màu và kéo điểm trên đường cong, `mixes_colours_and_bends_the_curve` in crates/app/src/colour_ui_tests.rs (stays red until T016)
- [ ] T012 [US2] Test (unit): US2/AC2, EC7 chỉ màu được chọn đổi, xám đứng yên, đen trắng vẫn đổi độ sáng, `mixer_changes_one_colour` in crates/core/src/film.rs
- [ ] T013 [US2] Chỉnh từng màu trong crates/core/src/film.rs, develop.rs (makes T012 pass)
- [ ] T014 [US2] Test (unit): US2/AC3 đường cong đi qua các điểm và không gợn, `curve_goes_through_its_points` in crates/core/src/curves.rs
- [ ] T015 [US2] Đường cong trong crates/core/src/curves.rs, develop.rs (makes T014 pass)
- [ ] T016 [US2] Hai nhóm gập trong crates/app/src/curve_view.rs, sliders.rs, params.rs (makes T011 pass)

---

## Phase 4: User Story 3 - Nét, rõ, khử nhiễu, tối góc (Priority: P2)

- [ ] T017 [US3] Test (e2e): US3, EC9 kéo bốn thanh, xuất, và dùng ở 960×640, `sharpens_and_cleans` in crates/app/src/colour_ui_tests.rs (stays red until T023)
- [ ] T018 [US3] Test (unit): US3/AC1 giảm nhiễu mà giữ cạnh, `noise_goes_and_edges_stay` in crates/core/src/detail.rs
- [ ] T019 [US3] Test (unit): US3/AC2 nét và rõ, không ra viền, `sharpness_has_no_halos` in crates/core/src/detail.rs
- [ ] T020 [US3] Test (unit): US3/AC3 tối góc theo khung đã cắt, `vignette_follows_the_crop` in crates/core/src/develop.rs
- [ ] T021 [US3] Khử nhiễu, nét, rõ và tối góc trong crates/core/src/detail.rs, develop.rs (makes T018, T019, T020 pass)
- [ ] T022 [US3] Test (integration): US3/AC4 bản 100% cùng điểm ảnh với ảnh xuất khi mọi phần mới đang bật, `everything_on_matches_the_export` in crates/service/tests/pixels.rs
- [ ] T023 [US3] Nhóm "Nét và nhiễu" trong crates/app/src/sliders.rs, params.rs (makes T017 pass)

---

## Phase 5: User Story 4 - Biểu đồ sáng tối (Priority: P3)

- [ ] T024 [US4] Test (e2e): US4, US4/AC1, US4/AC2 biểu đồ đổi theo ảnh, cảnh báo không vào ảnh xuất, `shows_lost_light` in crates/app/src/colour_ui_tests.rs
- [ ] T025 [US4] Biểu đồ và cảnh báo trong crates/app/src/light.rs (makes T024 pass)

---

## Phase 6: User Story 5 - Kiểu chỉnh của tôi (Priority: P3)

- [ ] T026 [US5] Test (e2e): US5, US5/AC1, US5/AC2, US5/AC3, US5/AC4 lưu, áp, đổi tên, xoá, xuất và nhập, `keeps_my_looks` in crates/app/src/looks_ui_tests.rs (stays red until T029)
- [ ] T027 [US5] Test (unit): EC8 file hỏng, file mới hơn, trùng tên, `odd_look_files_are_refused` in crates/core/src/looks.rs
- [ ] T028 [US5] Đọc ghi kiểu chỉnh trong crates/core/src/looks.rs (makes T027 pass)
- [ ] T029 [US5] Nhóm "Kiểu của tôi" trong crates/app/src/looks_panel.rs (makes T026 pass)

---

## Phase 7: Finish

- [ ] T030 Đo EC10 và SC-001 tới SC-003 bằng crates/service/tests/speed.rs trên bản release, ghi vào quickstart.md
- [ ] T031 Xem app thật ở 1440×900 và 960×640 bằng hai ngôn ngữ, sửa hình thức, cập nhật DESIGN.md
- [ ] T032 README.md, README.vi.md, CHANGELOG.md; `scripts/tdd gate`
