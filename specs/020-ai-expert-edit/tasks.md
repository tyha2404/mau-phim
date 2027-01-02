# Tasks: AI chỉnh ảnh như một chuyên gia hậu kỳ

## Phase 2: Foundational

- [X] T001 Test (unit): US1/AC5, US1/AC6, EC7 `measures_light_and_colour` in crates/core/src/measure.rs
- [X] T002 Số đo dải sáng, dải màu in crates/core/src/measure.rs (makes T001 pass)

## Phase 3: US1 - Một lần bấm, ảnh đẹp

- [X] T003 [US1] Test (unit): US1/AC2, EC3, EC5 `reads_the_whole_toolbox` in crates/service/src/ai.rs
- [X] T004 [US1] Lời dặn chuyên gia, sơ đồ đủ công cụ, `with_suggested` in crates/service/src/ai.rs, crates/core/src/edits.rs (makes T003 pass)
- [X] T005 [US1] Test (integration): US1/AC1, US1/AC5, EC6 `looks_at_its_own_work` in crates/service/tests/ai.rs
- [X] T006 [US1] Test (integration): EC1, EC2 `review_trouble_and_stop` in crates/service/tests/ai.rs
- [X] T007 [US1] Vòng xem lại, dừng in crates/service/src/ai.rs, crates/service/src/lib.rs (makes T005, T006 pass)
- [X] T008 [US1] Test (e2e): US1/AC2, US1/AC3, US1/AC4, EC2, EC4 `ai_shows_its_work` in crates/app/src/ai_ui_tests.rs
- [X] T009 [US1] Tiến trình, "Thôi", dấu AI in crates/app/src/ai_panel.rs, ai_marks.rs (makes T008 pass)

## Phase 4: US2 - Sửa tiếp bằng lời thường

- [X] T010 [US2] Test (e2e): US2/AC1, US2/AC2 `ai_adjusts_what_is_there` in crates/app/src/ai_ui_tests.rs
- [X] T011 [US2] Bốn nút sửa tiếp in crates/app/src/ai_panel.rs (makes T010 pass)

## Phase 5: US3 - Tham khảo trên mạng

- [X] T012 [US3] Test (integration): US3/AC1, US3/AC2 `searches_only_when_asked_in_words` in crates/service/tests/ai.rs
- [X] T013 [US3] Cấp công cụ tìm in crates/service/src/ai.rs (makes T012 pass)
- [X] T014 [US3] Test (e2e): US3/AC1 `asks_again_before_sending_more` in crates/app/src/ai_ui_tests.rs
- [X] T015 [US3] Đồng ý mới in crates/app/src/settings.rs, ai_panel.rs (makes T014 pass)

## Phase 6: Hoàn thiện

- [X] T016 Tài liệu: README.md, README.vi.md, PRODUCT.md, CHANGELOG.md
- [X] T017 Thử `claude` thật trên ảnh mẫu (US3/AC3, SC-002)
- [X] T018 `scripts/den-vang check`, `scripts/tdd gate`

## Phase 7: Convergence

- [X] T019 Characterize: `ways_to_adjust_fit_the_smallest_window` per spec Checks "States" (partial) in crates/app/src/ai_ui_tests.rs
