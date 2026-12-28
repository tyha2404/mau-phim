---
description: "Test-driven task list for a feature"
---

# Tasks: Giao diện gốc của máy, phím tắt và thông báo rõ hơn

**Input**: Design documents from `/specs/002-native-ui/`

**Prerequisites**: plan.md with its Test Strategy, spec.md, quickstart.md

**Tests**: Bắt buộc, ở ba cấp. Mỗi story bắt đầu bằng e2e test, giữ đỏ tới khi nối xong story.

## Phase 1: Setup

- [X] T001 Tạo nhánh `002-native-ui`; thêm crate `crates/app` với `gpui-kit` 0.12 và `rust-toolchain.toml` 1.100; mở được cửa sổ trống trong crates/app/src/main.rs
- [X] T002 Kèm Archivo TTF có tiếng Việt và giấy phép OFL trong crates/app/assets/fonts; màu và cỡ chữ của DESIGN.md trong crates/app/src/theme.rs, assets.rs
- [X] T003 Thêm bộ test `app` vào .specify/tdd.json (`cargo test -p mau-phim-app ui_tests`) và tách nó khỏi `@rust`; viết crates/app/src/test_support.rs: thư mục tạm, ảnh nhỏ, `claude` giả, thư mục cài đặt riêng cho test
- [X] T004 Viết packaging/macos/Info.plist và scripts/package-macos.sh theo Rowlens, có ký tạm, dùng biểu tượng hiện có
- [X] T005 Ghi dữ liệu mẫu từ app cũ vào crates/service/tests/golden: file bản chỉnh có dấu AI, và mã băm điểm ảnh của ảnh xuất với vài bộ thông số
- [X] T006 Thử trên app đóng gói đặt trong /Applications: thông báo macOS hiện và bấm được; gõ Telex vào một ô chữ. Code thử xong thì bỏ. **DỪNG để người dùng bấm thử**: cho phép thông báo và gõ tiếng Việt là việc chỉ họ làm được

---

## Phase 2: Foundational (blocks every story)

- [X] T007 Test (integration): mỗi lệnh có kiểu cho cùng kết quả với `call`, và `pixels` khớp ảnh JPEG của `render`, `typed_calls_match` in crates/service/tests/pixels.rs
- [X] T008 Thêm hàm có kiểu và `pixels` trong crates/service/src/lib.rs; `call` chỉ gọi lại các hàm đó (makes T007 pass)
- [X] T009 Test (unit): cài đặt còn sau khi mở lại, file hỏng thì về mặc định, `settings_survive` in crates/app/src/settings.rs
- [X] T010 Đọc và ghi settings.json trong crates/app/src/settings.rs (makes T009 pass)
- [X] T011 Test (unit): mỗi lệnh có tên, nhóm, và không phím nào trùng trong cùng vùng, `commands_are_complete` in crates/app/src/commands.rs
- [X] T012 Bảng lệnh và sinh `KeyBinding` trong crates/app/src/commands.rs (makes T011 pass)
- [X] T013 Test (unit): EC5 cùng khoá thì thay, tối đa ba cái, lỗi không bị đẩy mất, `errors_are_kept` in crates/app/src/notices.rs
- [X] T014 Hàng thông báo và lớp nổi cơ bản trong crates/app/src/notices.rs (makes T013 pass)

**Checkpoint**: khung app, dịch vụ, bảng lệnh và hàng thông báo sẵn sàng cho mọi story.

---

## Phase 3: User Story 1 - Mọi việc cũ trong giao diện mới (Priority: P1) 🎯 MVP

**Goal**: thay được app cũ mà không mất gì.

**Independent Test**: mở thư mục đã chỉnh bằng app cũ, chỉnh tiếp, nhờ AI, xuất một ảnh và một bộ.

- [X] T015 [US1] Test (e2e): US1 và US1/AC1 mở thư mục, thấy dải ảnh, 9 màu phim và bảng thông số, chọn Classic Chrome, xuất, `picks_a_film_and_exports` in crates/app/src/film_ui_tests.rs (stays red until T024)
- [X] T016 [US1] Characterize: US1/AC6 đọc file bản chỉnh do app cũ ghi, `old_edits_open` in crates/service/tests/compat.rs
- [X] T017 [US1] Characterize: US1/AC7 ảnh xuất có cùng mã băm điểm ảnh với app cũ, `old_exports_match` in crates/service/tests/compat.rs
- [X] T018 [US1] Test (unit): EC9 chỉ giữ yêu cầu mới nhất, nháp rồi bản đúng, `keeps_the_latest_render` in crates/app/src/render_queue.rs
- [X] T019 [US1] Hàng đợi dựng ảnh trong crates/app/src/render_queue.rs (makes T018 pass)
- [X] T020 [US1] Đọc `craft-floor.md` của impeccable, rồi viết dải ảnh và ảnh thu nhỏ trong crates/app/src/strip.rs
- [X] T021 [US1] Ảnh lớn vừa khung, gọi `drop_image` cho ảnh thay ra, giữ xem ảnh gốc trong crates/app/src/photo_view.rs
- [X] T022 [US1] Khay màu phim thử trên ảnh đang mở và cường độ trong crates/app/src/films.rs
- [X] T023 [US1] Nét bút sáp quanh ảnh đang mở, tôn trọng Reduce Motion, trong crates/app/src/wax.rs
- [X] T024 [US1] Nối mở thư mục, chọn ảnh, chọn màu, xuất trong crates/app/src/workspace.rs (makes T015 pass)
- [X] T025 [US1] Test (e2e): EC8 thư mục trống, thư mục mất, ảnh hỏng, ổ khoá ghi, `Thử lại` giữ nguyên ảnh, `every_problem_has_a_way_out` in crates/app/src/states_ui_tests.rs
- [X] T026 [US1] Các trạng thái trống, đang tải và lỗi trong crates/app/src/workspace.rs, strip.rs (makes T025 pass)
- [X] T027 [US1] Test (e2e): EC8 ở 960×640 ảnh, màu phim và nút chính đều thấy được; phím mũi tên đi theo ảnh đang mở, `smallest_window_works` in crates/app/src/states_ui_tests.rs
- [X] T028 [US1] Bố cục theo bề rộng cửa sổ trong crates/app/src/workspace.rs (makes T027 pass)
- [X] T029 [US1] Test (unit): US1/AC3 hoàn tác được việc đặt lại, `undoes_a_reset` in crates/app/src/history.rs
- [X] T030 [US1] Lịch sử trong crates/app/src/history.rs (makes T029 pass)
- [X] T031 [US1] Test (unit): US1/AC2 lưu bản cuối một lần, đúng thứ tự, lưu lỗi thì giữ lại và thử lại, `saves_in_order` in crates/app/src/saver.rs
- [X] T032 [US1] Hàng đợi lưu trong crates/app/src/saver.rs (makes T031 pass)
- [X] T033 [US1] Test (e2e): US1/AC2 và US1/AC3 kéo thanh, mở lại còn nguyên, hoàn tác, làm lại, đặt lại, ảnh gốc; nâng cao đang gập, `edits_are_still_there` in crates/app/src/adjust_ui_tests.rs
- [X] T034 [US1] Thanh kéo, câu giải thích và phần Nâng cao trong crates/app/src/sliders.rs, nối trong workspace.rs (makes T033 pass)
- [X] T035 [US1] Test (e2e): EC10 đóng app ngay sau khi chỉnh vẫn lưu, và ảnh chưa lưu được thì nêu tên, `closing_keeps_the_last_edit` in crates/app/src/adjust_ui_tests.rs
- [X] T036 [US1] Chờ lưu xong rồi mới thoát trong crates/app/src/main.rs, workspace.rs (makes T035 pass)
- [X] T037 [US1] Test (unit): US1/AC4 đánh dấu thanh AI đã kéo và nhớ vị trí cũ, `marks_what_ai_moved` in crates/app/src/ai_marks.rs
- [X] T038 [US1] Dấu AI trong crates/app/src/ai_marks.rs (makes T037 pass)
- [X] T039 [US1] Test (e2e): US1/AC4 hỏi đồng ý lần đầu, thanh chạy, lý do, hoàn tác; câu trả lời muộn về đúng ảnh của nó; thiếu Claude thì có hướng dẫn, `ai_moves_the_sliders` in crates/app/src/ai_ui_tests.rs
- [X] T040 [US1] Bảng AI, hộp đồng ý và chuyển động thanh trong crates/app/src/ai_panel.rs (makes T039 pass)
- [X] T041 [US1] Test (e2e): US1/AC5 chọn nhiều, áp kiểu, xuất, thấy tiến độ, dừng giữa chừng, `edits_a_whole_set` in crates/app/src/batch_ui_tests.rs
- [X] T042 [US1] Chọn nhiều và xuất bộ trong crates/app/src/strip.rs, workspace.rs (makes T041 pass)
- [X] T043 [US1] Đóng gói app mới cạnh app cũ, chụp màn hình ở 1440×900 và 960×640, so với DESIGN.md. **DỪNG để người dùng thử trước khi bỏ bản cũ**
- [X] T044 [US1] Sau khi người dùng đồng ý và mọi dòng trong bảng đối chiếu của quickstart.md đã đạt: commit, rồi bỏ `src/`, `e2e/`, `src-tauri/`, `dev-server`, `call` và cấu hình web; chuyển test của crates/service sang hàm có kiểu với cùng điều kiện; bỏ `@web` và `@e2e` trong .specify/tdd.json

**Checkpoint**: app mới làm được mọi việc của spec 001, không còn mã web.

---

## Phase 4: User Story 2 - Làm nhanh bằng bàn phím (Priority: P2)

**Goal**: lướt cả buổi chụp mà không cần chuột.

**Independent Test**: chỉ dùng bàn phím: ảnh thứ hai, Velvia, tăng sáng, hoàn tác, xuất.

- [X] T045 [US2] Test (e2e): US2 và US2/AC1 mọi phím trong bảng của spec trừ `Z`, `every_shortcut_works` in crates/app/src/keys_ui_tests.rs (stays red until T054)
- [X] T046 [US2] Test (e2e): EC1 đang gõ ý muốn thì phím thường là chữ, ⌘Z ⌘A ⌘C ⌘V của ô chữ; EC2 Enter lúc đang ghép chữ không gửi, `typing_is_not_a_shortcut` in crates/app/src/keys_ui_tests.rs
- [X] T047 [US2] Tách vùng `Workspace` và `Photo` trong crates/app/src/commands.rs, workspace.rs (makes T046 pass)
- [X] T048 [US2] Test (e2e): EC3 hộp thoại đang mở thì phím không tác động ảnh phía sau, `dialogs_block_shortcuts` in crates/app/src/keys_ui_tests.rs
- [X] T049 [US2] Tắt hai vùng phím khi có hộp thoại trong crates/app/src/workspace.rs (makes T048 pass)
- [X] T050 [US2] Test (e2e): EC4 giữ ⌘E hoặc ⌘↩ chỉ chạy một lần, `held_keys_run_once` in crates/app/src/keys_ui_tests.rs
- [X] T051 [US2] Khoá việc đang chạy trong crates/app/src/workspace.rs (makes T050 pass)
- [X] T052 [US2] Test (e2e): US2/AC4 chép kiểu, dán vào vài ảnh, một lần hoàn tác trả lại tất cả, `pastes_a_look` in crates/app/src/batch_ui_tests.rs
- [X] T053 [US2] Chép, dán và hoàn tác cả nhóm trong crates/app/src/workspace.rs, history.rs (makes T052 pass)
- [X] T054 [US2] Nối các phím còn lại: màu phim, sáng, ấm/lạnh, chọn ảnh, mở thư mục, trong crates/app/src/workspace.rs (makes T045 pass)
- [X] T055 [US2] Test (unit): US2/AC3 menu và chú thích nút lấy phím từ bảng lệnh, `menus_show_the_shortcuts` in crates/app/src/commands.rs
- [X] T056 [US2] Menu macOS trong crates/app/src/main.rs và chú thích nút (makes T055 pass)
- [X] T057 [US2] Test (e2e): US2/AC2 ⌘/ mở bảng phím theo nhóm, Esc đóng, `lists_the_shortcuts` in crates/app/src/keys_ui_tests.rs
- [X] T058 [US2] Bảng phím tắt trong crates/app/src/shortcuts.rs (makes T057 pass)

**Checkpoint**: làm trọn một ảnh chỉ bằng bàn phím.

---

## Phase 5: User Story 3 - Thông báo dễ thấy (Priority: P2)

**Goal**: biết ngay việc nào xong, việc nào lỗi.

**Independent Test**: xuất một bộ có một ảnh hỏng, chuyển sang app khác rồi quay lại.

- [X] T059 [US3] Test (e2e): US3 và US3/AC1 xuất một bộ có một ảnh hỏng, thấy số ảnh đã xuất, lỗi riêng và nút Hiện trong Finder, `tells_how_the_export_went` in crates/app/src/notices_ui_tests.rs (stays red until T072)
- [X] T060 [US3] Test (e2e): US3/AC2 thành công tự mất sau 5 giây, chuột ở trên thì ở lại, `success_goes_away` in crates/app/src/notices_ui_tests.rs
- [X] T061 [US3] Đếm giờ và dừng khi rê chuột trong crates/app/src/notices.rs (makes T060 pass)
- [X] T062 [US3] Test (e2e): US3/AC3 lỗi ở lại, có biểu tượng và nút Thử lại, mất khi thử lại thành công, `errors_stay` in crates/app/src/notices_ui_tests.rs
- [X] T063 [US3] Kiểu lỗi và nút làm tiếp trong crates/app/src/notices.rs (makes T062 pass)
- [X] T064 [US3] Test (e2e): US3/AC4 tiến độ và nút Dừng còn thấy khi đổi ảnh và chỉnh tiếp, `progress_stays_visible` in crates/app/src/notices_ui_tests.rs
- [X] T065 [US3] Thông báo đang chạy trong crates/app/src/notices.rs (makes T064 pass)
- [X] T066 [US3] Test (e2e): US3/AC6 áp hoặc dán kiểu cho nhiều ảnh thì có nút hoàn tác cả nhóm, `undo_from_the_notice` in crates/app/src/notices_ui_tests.rs
- [X] T067 [US3] Nút hoàn tác trong crates/app/src/workspace.rs (makes T066 pass)
- [X] T068 [US3] Test (e2e): EC6 ở 960×640 với tên file rất dài, thông báo không che nút chính, `notices_fit_the_smallest_window` in crates/app/src/notices_ui_tests.rs
- [X] T069 [US3] Vị trí và rút gọn chữ trong crates/app/src/notices.rs (makes T068 pass)
- [X] T070 [US3] Test (unit): US3/AC5 chỉ gửi qua macOS khi cửa sổ không ở phía trước, không có tên file, `notifies_only_in_the_background` in crates/app/src/notices.rs
- [X] T071 [US3] Gửi thông báo hệ thống, bấm vào thì mở lại app, trong crates/app/src/notices.rs, main.rs (makes T070 pass)
- [X] T072 [US3] Chuyển mọi câu báo ở đáy bảng thông số sang thông báo nổi trong crates/app/src/workspace.rs (makes T059 pass)

**Checkpoint**: không còn câu báo nào chỉ nằm ở góc bảng.

---

## Phase 6: User Story 4 - Phóng to 100% để soi nét (Priority: P3)

**Goal**: soi nét, nhiễu và hạt phim ở kích thước thật.

**Independent Test**: phóng ảnh, so một vùng với file xuất cùng thông số.

- [X] T073 [US4] Test (e2e): US4, US4/AC1 bấm đúp phóng đúng chỗ rồi về vừa khung, US4/AC2 phím Z, `zooms_to_the_spot` in crates/app/src/zoom_ui_tests.rs (stays red until T080)
- [X] T074 [US4] Test (integration): US4/AC5 điểm ảnh cỡ đầy đủ khớp ảnh xuất trước khi nén, `full_size_matches_export` in crates/service/tests/pixels.rs
- [X] T075 [US4] `pixels` cỡ đầy đủ trong crates/service/src/lib.rs (makes T074 pass)
- [X] T076 [US4] Test (e2e): US4/AC3 kéo và cuộn không quá mép; EC11 ảnh nhỏ hơn khung nằm giữa, không kéo được, `panning_stops_at_the_edge` in crates/app/src/zoom_ui_tests.rs
- [X] T077 [US4] Tính vị trí theo điểm vật lý của màn hình trong crates/app/src/photo_view.rs (makes T076 pass)
- [X] T078 [US4] Test (e2e): US4/AC4 đổi màu, kéo thanh, xem ảnh gốc thì giữ nguyên chỗ; EC12 đổi ảnh thì về vừa khung, `zoom_keeps_its_place` in crates/app/src/zoom_ui_tests.rs
- [X] T079 [US4] Dựng cỡ đầy đủ khi đang phóng trong crates/app/src/photo_view.rs, render_queue.rs (makes T078 pass)
- [X] T080 [US4] Nối bấm đúp, phím Z và lệnh trong menu; bỏ bản cỡ đầy đủ khi thu về, trong crates/app/src/photo_view.rs, commands.rs (makes T073 pass)

**Checkpoint**: vùng đang xem khớp ảnh xuất.

---

## Phase 7: Finish

- [X] T081 Đo trên app đóng gói: kéo thanh 100 lần, phóng to, mở app, mở RAW, xuất; sửa chỗ không đạt SC-002, SC-003, SC-004, SC-006; ghi số vào specs/002-native-ui/quickstart.md
- [X] T082 Rà soát hình thức bằng `impeccable-finish-reviewer` trên ảnh chụp app thật và sửa lỗi; cập nhật DESIGN.md, .impeccable/design.json, PRODUCT.md
- [X] T083 Cập nhật README.md và phần dự án trong CLAUDE.md
- [X] T084 Chạy `scripts/tdd gate` và `scripts/tdd mutate` trên phần logic; sửa những gì chúng báo
- [X] T085 Đóng gói bản cuối; người dùng thử các mục tay trong quickstart.md: EC2 bộ gõ thật, US3/AC5, EC7, SC-005

- [X] T086 [US4] Test (e2e): US4/AC6, US4/AC7 chụm, bánh xe, ⌘ cuộn, về vừa khung, `zooms_smoothly_at_the_pointer` in crates/app/src/zoom_ui_tests.rs (stays red until T087)
- [X] T087 [US4] Mức phóng bất kỳ trong crates/app/src/zoom.rs, photo_view.rs, workspace.rs (makes T086 pass)

---

## Dependencies & Execution Order

- Setup, Foundational, US1, rồi US2 → US3 → US4, cuối cùng Finish.
- US2, US3 và US4 không cần nhau, nhưng cùng sửa `workspace.rs` nên làm lần lượt.
- Trong một story: e2e test trước, rồi từng cặp test và code, rồi nối lại.
- Điểm dừng chờ người dùng: T006 và T043. Trong lúc chờ T006 vẫn làm tiếp được Phase 2. T044 không được bắt đầu trước khi có câu trả lời của T043.
