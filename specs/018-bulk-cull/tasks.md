# Tasks: Lọc hàng loạt và tìm ảnh nét tốt hơn

**Input**: [plan.md](./plan.md), [spec.md](./spec.md), [data-model.md](./data-model.md), [research.md](./research.md)

**Tests**: bắt buộc. Mỗi story bắt đầu bằng test e2e cho đường chính; test này còn đỏ tới khi story nối xong. Ghi đỏ, xanh bằng `scripts/tdd` (`@rust` cho core và service, `@app` cho giao diện).

Thứ tự theo plan.md: US1 → US2 → US3 → US6 → US4 → US5.

## Phase 1: User Story 1 - Giữ hoặc loại cả nhóm bằng một nút (P1) 🎯 MVP

**Independent Test**: chọn 3 trong 5 ảnh, bấm Loại của nhóm: đúng 3 ảnh đó bị loại.

- [X] T001 [US1] Test (e2e): US1, US1/AC1, US1/AC2 `marks_the_picked_photos` in crates/app/src/cull_ui_tests.rs (khai báo module in crates/app/src/main.rs)
- [X] T002 [US1] Nút Giữ, Loại, Bỏ dấu cho nhóm in crates/app/src/workspace.rs; đặt dấu không bật tắt in crates/app/src/batch.rs (makes T001 pass)
- [X] T003 [US1] Test (e2e): US1/AC3, US1/AC4, EC1 `a_group_mark_can_be_undone` in crates/app/src/cull_ui_tests.rs (cả lúc đang lọc; sang thư mục khác thì không còn Hoàn tác)
- [X] T004 [US1] Nhớ dấu cũ và nút Hoàn tác trên câu báo in crates/app/src/batch.rs, crates/app/src/notices.rs, theo data-model.md "Hoàn tác đánh dấu cả nhóm" (makes T003 pass)

## Phase 2: User Story 2 - Bỏ các ảnh đã chọn vào Thùng rác (P1)

**Independent Test**: chọn 2 trong 5 ảnh, bấm Delete, xác nhận: 2 ảnh vào Thùng rác.

- [X] T005 [US2] Test (e2e): US2, US2/AC1, US2/AC2, US2/AC3 `trashes_the_picked_photos` in crates/app/src/cull_ui_tests.rs (Thùng rác là thư mục tạm)
- [X] T006 [US2] Hộp thoại nhận danh sách ảnh chốt lúc hỏi in crates/app/src/bin_view.rs; nút nhóm in crates/app/src/workspace.rs; lệnh Delete (`backspace`, `delete`) in crates/app/src/commands.rs (makes T005 pass)
- [X] T007 [US2] Test (e2e): US2/AC4, US2/AC5, EC5, EC10 `delete_asks_for_the_open_photo_and_stays_out_of_the_way` in crates/app/src/cull_ui_tests.rs
- [X] T008 [US2] Ảnh đang mở, số ảnh đang giữ, và không làm gì khi gõ chữ, cắt, so hoặc có hộp thoại in crates/app/src/bin_view.rs, crates/app/src/commands.rs (makes T007 pass)
- [X] T009 [US2] Test (e2e): EC2, EC3 `what_cannot_be_trashed_stays` in crates/app/src/cull_ui_tests.rs (không có Thùng rác, đang bận, bấm xác nhận hai lần, đổi thư mục khi đang dọn)
- [X] T010 [US2] Khoá nút nhóm khi bận và dùng chung đường báo lỗi in crates/app/src/bin_view.rs, crates/app/src/workspace.rs (makes T009 pass)

## Phase 3: User Story 3 - Loại cả ảnh kém nét và mờ bằng một nút (P1)

**Independent Test**: một loạt ba tấm và một tấm mờ: một nút loại đúng các tấm kém nét và mờ.

- [X] T011 [US3] Test (e2e): US3, US3/AC1, US3/AC2, US3/AC3, US3/AC4, EC4 `rejects_the_softer_and_blurry` in crates/app/src/best_ui_tests.rs
- [X] T012 [US3] Nút "Loại N ảnh kém nét và mờ", không đụng ảnh đã giữ, dùng chung Hoàn tác in crates/app/src/best_view.rs, crates/app/src/strip.rs (makes T011 pass)
- [X] T013 [US3] Test (e2e): EC9 `a_series_left_with_nothing_is_said` in crates/app/src/best_ui_tests.rs
- [X] T014 [US3] Câu báo nói có loạt không còn tấm nào in crates/app/src/best_view.rs (makes T013 pass)

## Phase 4: User Story 6 - Nhanh hơn, và không phải làm lại (P2)

**Independent Test**: tìm xong, đóng app, mở lại: nhãn hiện mà không phải bấm.

- [X] T015 [US6] Test (e2e): US6, US6/AC1 `verdicts_come_back` in crates/app/src/best_ui_tests.rs
- [X] T016 [US6] Test (unit): US6/AC2, EC7 `seen_photos_are_kept_safely` in crates/core/src/seen.rs (đổi cỡ hoặc giờ sửa, file hỏng, bản mới hơn không bị ghi đè, trùng mã thư mục)
- [X] T017 [US6] Đọc, ghi file nhớ theo data-model.md "File nhớ" in crates/core/src/seen.rs, crates/core/src/lib.rs (makes T016 pass)
- [X] T018 [US6] Test (integration): US6/AC2, US6/AC3, EC8 `surveys_only_what_is_new` in crates/service/tests/survey.rs (dừng giữa chừng, đo tiếp, thư mục khoá ghi, không thêm file vào thư mục ảnh)
- [X] T019 [US6] Nhớ, đọc lại, chỉ đo ảnh chưa đo in crates/service/src/survey.rs, crates/service/src/lib.rs (makes T018 pass)
- [X] T020 [US6] Test (e2e): US6/AC2, US6/AC3 `offers_to_look_at_the_rest` in crates/app/src/best_ui_tests.rs
- [X] T021 [US6] Đọc phần đã nhớ khi mở thư mục, nút "xem tiếp", đưa thư mục dữ liệu cho service in crates/app/src/best_view.rs, crates/app/src/workspace.rs (makes T015, T020 pass)
- [X] T022 [US6] Thu nhỏ sang xám trong một lượt và 6 luồng theo research.md R4 in crates/core/src/best.rs, crates/service/src/survey.rs; đo SC-006 bằng crates/service/tests/speed.rs trước và sau (test cũ vẫn xanh; ngưỡng nét hiệu chỉnh ở T031)

## Phase 5: User Story 4 - Gom đúng loạt (P2)

**Independent Test**: trên loạt người dùng chấm tay, so kết quả gom.

- [X] T023 [US4] Test (e2e): US4, US4/AC2 `an_odd_shot_does_not_split_a_series` in crates/app/src/best_ui_tests.rs
- [X] T024 [US4] Test (unit): US4/AC1, US4/AC2, US4/AC3 `groups_survive_a_nudge_and_an_odd_shot` in crates/core/src/best.rs
- [X] T025 [US4] Bản xám 24×24, thử xê dịch tới 3 ô, so với 3 tấm gần nhất theo research.md R3, data-model.md `Look.small` in crates/core/src/best.rs (makes T023, T024 pass)

## Phase 6: User Story 5 - Chấm nét vào đúng chủ thể (P2)

**Independent Test**: loạt có tấm nét chủ thể và tấm nét nền: tấm đầu là "Nét nhất".

- [X] T026 [US5] Ảnh thử ghi được vùng lấy nét (thẻ `0x3c`) in crates/core/tests/common/m3.rs
- [X] T027 [US5] Test (e2e): US5, US5/AC1 `the_subject_beats_the_background` in crates/app/src/best_ui_tests.rs
- [X] T028 [US5] Test (unit): US5/AC1 `reads_where_the_camera_focused` in crates/core/src/focus.rs (Y dương hướng xuống; chỉ máy "Canon EOS M3"; dữ liệu cụt, lạ hoặc không khoá nét thì không có vùng)
- [X] T029 [US5] Đọc vùng lấy nét theo research.md R1, data-model.md `Look.focus` in crates/core/src/focus.rs, crates/core/src/photo.rs, crates/core/src/lib.rs (makes T028 pass)
- [X] T030 [US5] Test (unit): US5/AC1, US5/AC2, US5/AC3, EC4, EC6, EC9 `a_series_is_judged_where_it_focused` in crates/core/src/best.rs
- [X] T036 [US5] Test (unit): US5/AC1 `a_tiny_focus_area_is_widened` in crates/core/src/best.rs (vùng lấy nét quá nhỏ được nới ra ít nhất 20% mỗi cạnh)
- [X] T031 [US5] Đo theo lưới ô, chọn vùng chung của loạt, hiệu chỉnh ngưỡng "Kém nét" và "Có thể mờ" trên ảnh thật (SC-004, SC-005) theo research.md R1, R2, data-model.md `Look.tiles` in crates/core/src/best.rs (makes T027, T030 pass)

## Phase 7: Hoàn thiện

- [X] T037 [US5] Test (unit): EC12 `shots_focused_on_the_same_spot_are_compared_whole` in crates/core/src/best.rs
- [X] T038 [US5] Chỉ đo theo vùng cho tấm lấy nét vào chỗ khác (makes T037 pass) in crates/core/src/best.rs
- [X] T032 Cập nhật README.md, README.vi.md, PRODUCT.md, DESIGN.md, CHANGELOG.md, docs/roadmap.md; ghi số đo vào specs/018-bulk-cull/research.md
- [X] T039 [US5] Test (unit): EC11 `a_sharp_focus_area_is_not_called_blurry` in crates/core/src/best.rs
- [X] T040 [US5] Chỉ ghi "Có thể mờ" khi vùng lấy nét cũng mờ (makes T039 pass) in crates/core/src/best.rs
- [X] T041 Characterize: sau khi bấm nút nhóm, phím trở lại cho ảnh; nút "Loại" khoá khi đang bận, in crates/app/src/cull_ui_tests.rs, crates/app/src/best_ui_tests.rs
- [X] T042 Characterize: cỡ ảnh lấy nét hỏng một chiều; trung bình 2×2 khi thu nhỏ, in crates/core/src/focus.rs, crates/core/src/best.rs
- [ ] T033 Làm tay: SC-001, đo lại SC-006, SC-007 và 960×640 trong app thật theo specs/018-bulk-cull/quickstart.md
- [ ] T034 Làm tay: SC-002, SC-003, SC-005 trên ảnh người dùng chấm (cần người dùng cho tên file; không đưa lên git)
- [X] T035 Chạy `scripts/den-vang check`, `scripts/tdd mutate --since main`, `scripts/tdd gate` và sửa những gì báo

## Dependencies & Execution Order

- US1 trước US2 và US3 (dùng chung khối nút nhóm và Hoàn tác). US6 trước US4, US5. US4 trước US5 (cùng crates/core/src/best.rs).
- Trong một story: test e2e, rồi từng cặp, rồi nối.
- Song song được rất ít: hầu hết cùng đụng `workspace.rs` hoặc `best.rs`. Riêng T016–T017 (`seen.rs`) và T026, T028–T029 (`focus.rs`) làm tách được.
- MVP: Phase 1. Dùng được trọn phần hàng loạt sau Phase 3.
