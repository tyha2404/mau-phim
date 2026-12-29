# Tasks: Lọc ảnh nhanh và dọn ảnh hỏng

**Input**: [plan.md](./plan.md), [spec.md](./spec.md), [data-model.md](./data-model.md), [research.md](./research.md)

## Phase 1: User Story 1 - Dọn ảnh đã loại vào Thùng rác (P1) 🎯 MVP

**Independent Test**: loại 2 trong 5 ảnh, dọn, xác nhận: thư mục còn 3 ảnh.

- [X] T001 [US1] Test (e2e): US1, US1/AC1, US1/AC2, US1/AC3, US1/AC4, EC3, EC5 `rejected_photos_go_to_the_bin` in crates/app/src/cull_ui_tests.rs (stays red until T005)
- [X] T002 [US1] Test (unit): EC1, EC2 mỗi lỗi của macOS thành một lý do người dùng xử lý được, `every_refusal_has_a_reason` in crates/service/src/bin.rs
- [X] T003 [US1] Test (integration): US1/AC3, EC1, EC2, EC4 `bins_photos_one_by_one` in crates/service/tests/bin.rs
- [X] T004 [US1] Thêm `Bin`, `Binned` và `Service::bin` in crates/service/src/bin.rs (makes T002, T003 pass)
- [X] T005 [US1] Nút dọn, hộp thoại và cập nhật dải ảnh, dấu in crates/app/src/bin_view.rs (makes T001 pass)
- [X] T006 [US1] Test (e2e): EC1, EC2, EC4, EC6 `says_which_photos_stayed` in crates/app/src/cull_ui_tests.rs
- [X] T007 [US1] Báo ảnh không dọn được, khoá lẫn nhau với xuất ảnh và áp kiểu in crates/app/src/bin_view.rs, crates/app/src/export.rs, crates/app/src/batch.rs (makes T006 pass)

## Phase 2: User Story 2 - Lướt và đánh dấu liền tay (P1)

**Independent Test**: lướt qua các ảnh RAW: ảnh hiện ngay, rồi chuyển sang bản chính xác.

- [X] T008 [US2] Test (e2e): US2, US2/AC1, US2/AC2, EC7, EC8 `raw_photos_show_at_once` in crates/app/src/cull_ui_tests.rs (stays red until T010)
- [X] T009 [US2] Test (integration): US2/AC1 bản xem nhanh biết cỡ ảnh thật, kể cả khi đã cắt và xoay, `a_glance_knows_the_real_size` in crates/service/tests/pixels.rs
- [X] T010 [US2] `Glance` có cỡ ảnh, và mở ảnh RAW theo hai bước in crates/core/src/photo.rs, crates/service/src/lib.rs, crates/app/src/workspace.rs, crates/app/src/photo_view.rs, crates/app/src/zoom.rs (makes T008, T009 pass)
- [X] T011 [US2] Test (e2e): US2/AC3, EC9, EC10 `marks_and_moves_on` in crates/app/src/cull_ui_tests.rs (stays red until T013)
- [X] T012 [US2] Test (unit): US2/AC3 ⇧P và ⇧X có trong bảng phím và menu, `culling_keys_are_listed` in crates/app/src/commands.rs
- [X] T013 [US2] Lệnh `KeepAndGo`, `RejectAndGo` in crates/app/src/commands.rs, crates/app/src/marks_bar.rs, crates/app/src/workspace.rs (makes T011, T012 pass)

## Phase 3: Hoàn thiện

- [X] T014 Đo SC-001, SC-002 in crates/service/tests/speed.rs và ghi vào specs/014-cull-photos/quickstart.md
- [X] T015 [P] Cập nhật README.md, README.vi.md, PRODUCT.md, DESIGN.md, CHANGELOG.md, docs/roadmap.md, THIRD_PARTY_LICENSES.txt nếu đổi
- [X] T016 `scripts/tdd gate`, `scripts/den-vang check`, và xem trong app thật
- [X] T017 Characterize: nút dọn và hộp thoại vừa cửa sổ 960×640, `binning_fits_the_smallest_window` in crates/app/src/cull_ui_tests.rs
- [X] T018 Characterize: EC4, EC11 đổi thư mục khi đang dọn, và mọi ảnh đã mất từ trước, `binning_survives_a_folder_change` in crates/app/src/cull_ui_tests.rs

## Dependencies

US1 và US2 độc lập. T004 trước T005; T005 trước T007; T010 trước T013.
