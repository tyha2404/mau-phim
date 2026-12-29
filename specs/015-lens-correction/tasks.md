# Tasks: Sửa ống kính

**Input**: [plan.md](./plan.md), [spec.md](./spec.md), [data-model.md](./data-model.md), [research.md](./research.md)

## Phase 1: Chuẩn bị

- [X] T001 Số đo của Lensfun kèm nguồn và giấy phép in crates/core/data/ef-m-15-45.json; ảnh thử có thông tin chụp như EOS M3 in crates/core/tests/common/m3.rs

## Phase 2: User Story 1 - Đường thẳng trông thẳng (P1) 🎯 MVP

**Independent Test**: ảnh lưới bị méo như ở 15mm, bật sửa: đường lưới thẳng khi xem lẫn khi xuất.

- [X] T002 [US1] Test (unit): EC2 nội suy đều, đi ngược về đúng chỗ, không lấy mẫu ngoài ảnh, `bends_follow_the_measurements` in crates/core/src/lens.rs
- [X] T003 [US1] Test (unit): EC1, EC3, EC4, EC8 `knows_what_is_left_to_fix` in crates/core/src/lens.rs
- [X] T004 [US1] Test (unit): US1/AC4 bản chỉnh có sửa ống kính mang số 6, kiểu mang số 3, còn lại như cũ, `lens_needs_a_new_number` in crates/core/src/edits.rs
- [X] T005 [US1] Test (integration): US1/AC2, EC6 `lines_come_out_straight` in crates/core/tests/lens.rs
- [X] T006 [US1] Đọc số đo và MakerNote, nắn trong bước cắt, lưu lựa chọn (data-model.md) in crates/core/src/lens.rs, crates/core/src/photo.rs, crates/core/src/crop.rs, crates/core/src/develop.rs, crates/core/src/edits.rs, crates/core/src/looks.rs (makes T002, T003, T004, T005 pass)
- [X] T007 [US1] Test (integration): US1/AC3, US1/AC5, EC5, EC7 `every_view_shows_the_same_fix` in crates/service/tests/lens.rs
- [X] T008 [US1] Bản xem, 100%, xuất, tự chỉnh và AI dùng cùng ảnh đã sửa in crates/service/src/lib.rs (makes T007 pass)
- [X] T009 [US1] Test (e2e): US1, US1/AC1, US1/AC2, US1/AC3, US1/AC4, US1/AC5, EC5, EC7 `one_button_straightens` in crates/app/src/lens_ui_tests.rs
- [X] T010 [US1] Test (e2e): EC1, EC4, EC8 `says_why_it_cannot` in crates/app/src/lens_ui_tests.rs
- [X] T011 [US1] Nút, câu giải thích, và vết với vùng đi theo ảnh đã nắn in crates/app/src/lens_view.rs, crates/app/src/sliders.rs, crates/app/src/tools.rs, crates/app/src/areas_view.rs, crates/app/src/heal_view.rs (makes T009, T010 pass)

## Phase 3: User Story 2 - Bốn góc sáng đều (P2)

**Independent Test**: ảnh RAW nền đều bị tối góc: sửa xong góc sáng gần bằng giữa; JPEG máy đã sửa thì góc giữ nguyên.

- [X] T012 [US2] Test (integration): US2/AC1, US2/AC2, US2/AC3 `corners_and_fringes_go_away` in crates/core/tests/lens.rs
- [X] T013 [US2] Test (integration): US2/AC1 cả đường đi của một file RAW, `raw_gets_all_three` in crates/service/tests/lens.rs
- [X] T014 [US2] Test (e2e): US2, US2/AC1, US2/AC2, US2/AC3 `raw_and_jpeg_get_their_own_fix` in crates/app/src/lens_ui_tests.rs
- [X] T015 [US2] Sửa tối góc và viền màu in crates/core/src/lens.rs, crates/core/src/crop.rs, crates/service/src/lib.rs, crates/app/src/lens_view.rs (makes T012, T013, T014 pass)

## Phase 4: Hoàn thiện

- [X] T016 Đo SC-003 in crates/service/tests/speed.rs và ghi vào specs/015-lens-correction/quickstart.md
- [X] T017 [P] Giấy phép của Lensfun in scripts/third-party-licenses.py, THIRD_PARTY_LICENSES.txt; cập nhật README.md, README.vi.md, PRODUCT.md, DESIGN.md, CHANGELOG.md, docs/roadmap.md
- [X] T018 `scripts/tdd gate`, `scripts/tdd mutate`, và xem trong app thật

## Dependencies

T001 trước mọi việc. T006 trước T008, T008 trước T011. US2 dựa trên US1.
