# Tasks: App và AI cùng chấm nét

## Phase 1: US1

- [X] T001 [US1] Test (e2e): US1/AC1, US1/AC2, US1/AC3, US1/AC4 `ai_gives_a_second_opinion` in crates/app/src/best_ui_tests.rs
- [X] T002 [US1] Test (unit): US1/AC1, US1/AC2, US1/AC3 `the_ai_gives_a_second_opinion` in crates/core/src/best.rs
- [X] T003 [US1] Bảng kết hợp in crates/core/src/best.rs (makes T002 pass)
- [X] T004 [US1] Test (unit): EC1, EC2 `asks_series_by_series` in crates/core/src/best.rs
- [X] T005 [US1] Chọn ảnh cần hỏi in crates/core/src/best.rs (makes T004 pass)
- [X] T006 [US1] Test (unit): EC4 `crops_around_the_focus_without_details` in crates/core/tests/crop.rs
- [X] T007 [US1] Cắt ảnh để gửi in crates/core/src/best.rs (makes T006 pass)
- [X] T008 [US1] Test (unit): EC3 `reads_sharpness_answers` in crates/service/src/ai.rs
- [X] T009 [US1] Hỏi `claude` về một loạt in crates/service/src/ai.rs (makes T008 pass)
- [X] T010 [US2] Test (integration): US2/AC2 `asks_and_remembers_what_the_ai_said` in crates/service/tests/survey.rs
- [X] T011 [US2] Nhớ ý kiến in crates/core/src/seen.rs, crates/service/src/survey.rs (makes T010 pass)
- [X] T012 [US1] Nút, đồng ý, tiến độ, lý do in crates/app/src/best_view.rs (makes T001 pass)

## Phase 2: US2, US3

- [X] T013 [US2] Test (e2e): US2/AC1 `ai_answers_come_back` in crates/app/src/best_ui_tests.rs
- [X] T014 [US2] Đọc lại ý kiến khi mở thư mục in crates/app/src/workspace.rs (makes T013 pass)
- [X] T015 [US3] Test (e2e): US3/AC1, US3/AC2, EC5 `ai_trouble_loses_nothing` in crates/app/src/best_ui_tests.rs
- [X] T016 [US3] "Thôi", lỗi, "Thử lại" in crates/app/src/best_view.rs (makes T015 pass)

## Phase 3: Hoàn thiện

- [X] T017 Tài liệu: README.md, README.vi.md, PRODUCT.md, CHANGELOG.md, docs/roadmap.md
- [X] T020 Characterize: đổi thư mục là dừng hỏi AI; thẻ lấy nét kiểu MM hoặc khai thiếu; vừa đủ bốn ô; Delete khi không có ảnh, in crates/app/src/best_ui_tests.rs, crates/core/src/focus.rs, crates/core/src/best.rs, crates/app/src/cull_ui_tests.rs
- [ ] T018 Thử tay trên ảnh thật (SC-001, SC-002): người dùng
- [X] T019 `scripts/den-vang check`, `scripts/tdd gate`

## Phase 4: Một nút (người dùng đổi ý ngày 2027-01-02)

- [X] T021 [US1] Test (e2e): US1/AC1, US1/AC4 `ai_gives_a_second_opinion` in crates/app/src/best_ui_tests.rs
- [X] T022 [US2] Test (e2e): US2/AC1 `ai_answers_come_back` in crates/app/src/best_ui_tests.rs
- [X] T023 [US3] Test (e2e): US3/AC1, US3/AC2, EC5 `ai_trouble_loses_nothing` in crates/app/src/best_ui_tests.rs
- [X] T024 [US1] Gộp vào nút "Tìm ảnh nét nhất" in crates/app/src/best_view.rs (makes T021, T022, T023 pass)

## Phase 5: Tìm lại (người dùng yêu cầu ngày 2027-01-02)

- [X] T025 [US4] Test (integration): US4/AC2 `measures_again_when_asked` in crates/service/tests/survey.rs
- [X] T026 [US4] `Survey::again` đo lại mà giữ ý kiến của AI in crates/service/src/survey.rs (makes T025 pass)
- [X] T027 [US4] Test (e2e): US4/AC1, EC6, EC7 `finds_again_when_asked` in crates/app/src/best_ui_tests.rs
- [X] T028 [US4] Nút "Tìm lại" in crates/app/src/best_view.rs (makes T027 pass)

## Phase 6: Bố cục theo app (người dùng yêu cầu ngày 2027-01-02)

- [X] T029 [US1] Test (e2e): US1/AC1, US4/AC1 `new_controls_sit_where_the_app_puts_them` in crates/app/src/best_ui_tests.rs
- [X] T030 [US1] Tiến độ vào thông báo nổi, lý do AI trên ảnh, Tìm lại cạnh tên thư mục, Thùng rác cùng hàng số ảnh in crates/app/src/best_view.rs, batch.rs, strip.rs, photo_view.rs (makes T029 pass)
