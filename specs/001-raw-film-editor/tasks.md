---
description: "Test-driven task list for a feature"
---

# Tasks: Chỉnh ảnh RAW với màu phim và AI

**Input**: Design documents from `/specs/001-raw-film-editor/`

**Prerequisites**: plan.md with its Test Strategy, spec.md, ui-brief.md, data-model.md, contracts/commands.md

**Tests**: Bắt buộc, ở ba cấp. Mỗi story bắt đầu bằng e2e test, giữ đỏ tới khi nối xong story.

**Điểm dừng chờ người dùng duyệt**: T040 (màu phim) và T041 (hướng giao diện).

## Phase 1: Setup

- [X] T001 Viết `scripts/fetch-sample.sh`: tải `samples/m3.CR2`, kiểm tra checksum, tách JPEG trong file thành `samples/m3.jpg`
- [X] T002 Dựng `crates/service`, `src-tauri`, giao diện React + Tailwind trống, Vitest và Playwright WebKit; chạy lại `sdd-tdd init` để có `@web` và `@e2e` trong `.specify/tdd.json`
- [X] T003 Viết dữ liệu test dùng chung trong `crates/core/tests/common/mod.rs`: ảnh M3, thư mục tạm, M3 bị cắt cụt, M3 sửa thẻ hướng

---

## Phase 2: Foundational (blocks every story)

- [X] T004 Test (integration): US1/AC2 đọc CR2 đủ 6000×4000 và độ sáng gần JPEG trong file, `opens_m3_raw` in crates/core/tests/raw.rs
- [X] T005 Đọc CR2 và tính độ sáng gốc trong crates/core/src/photo.rs (makes T004 pass)
- [X] T006 Test (integration): US1/AC9 JPEG chưa chỉnh thì giống file gốc, `jpeg_is_unchanged_without_edits` in crates/core/tests/jpeg.rs
- [X] T007 Đọc JPEG và khung xử lý không chỉnh gì trong crates/core/src/photo.rs, develop.rs (makes T006 pass)
- [X] T008 Test (integration): EC5 ảnh dọc CR2 và JPEG hiện đúng chiều, `turns_portrait_photos` in crates/core/tests/raw.rs
- [X] T009 Xoay theo thẻ hướng trong crates/core/src/photo.rs (makes T008 pass)
- [X] T010 Test (unit): EC11 vùng cháy sáng ra trắng trung tính, `clipped_light_is_neutral` in crates/core/src/photo.rs
- [X] T011 Xử lý vùng cháy sáng trong crates/core/src/photo.rs (makes T010 pass)
- [X] T012 Test (integration): EC2 CR2 bị cắt cụt hoặc không phải ảnh thì báo lỗi, không dừng app, `broken_raw_is_an_error` in crates/core/tests/raw.rs
- [X] T013 Bắt lỗi quanh phần đọc trong crates/core/src/photo.rs (makes T012 pass)
- [X] T014 Test (unit): giá trị ngoài giới hạn, NaN và trường thiếu, `params_are_kept_in_range` in crates/core/src/edits.rs
- [X] T015 Viết Params theo data-model.md: `Params.film`, `Params.strength`, `Params.exposure`, `Params.contrast`, `Params.highlights`, `Params.shadows`, `Params.temperature`, `Params.tint`, `Params.saturation`, `Params.grain` trong crates/core/src/edits.rs (makes T014 pass)

**Checkpoint**: phần lõi mở được ảnh thật và cho ra điểm ảnh đúng.

---

## Phase 3: User Story 1 - Mở ảnh, chọn màu phim, xuất JPEG (Priority: P1) 🎯 MVP

**Goal**: mở thư mục, chọn màu phim, xuất JPEG.

**Independent Test**: mở thư mục có ảnh M3, chọn Classic Chrome, xuất, kiểm tra file JPEG.

- [X] T016 [US1] Test (e2e): US1 mở thư mục, US1/AC3 chọn Classic Chrome, US1/AC6 xem ảnh gốc, xuất, `picks a film and exports` in e2e/film.spec.ts (stays red until T044)
- [X] T017 [US1] Test (integration): US1/AC1 chỉ liệt kê CR2 và JPEG theo tên, `lists_only_photos` in crates/core/tests/folder.rs
- [X] T018 [US1] Liệt kê ảnh và ảnh thu nhỏ trong crates/core/src/photo.rs (makes T017 pass)
- [X] T019 [US1] Characterize: EC4 đường dẫn tiếng Việt có khoảng trắng, `vietnamese_paths_work` in crates/core/tests/folder.rs
- [X] T020 [US1] Test (unit): US1/AC4 cường độ 0% giống hệt không phim, `no_strength_is_no_film` in crates/core/src/film.rs
- [X] T021 [US1] Khung màu phim: đường cong, dải sắc OKLCh, bảng tra, trộn cường độ trong crates/core/src/film.rs (makes T020 pass)
- [X] T022 [US1] Test (unit): US1/AC5 Acros cho ba kênh bằng nhau, `acros_has_no_colour` in crates/core/src/film.rs
- [X] T023 [US1] Trọng số đen trắng trong crates/core/src/film.rs (makes T022 pass)
- [X] T024 [US1] Test (unit): đặc điểm từng màu, như Velvia đậm hơn Provia, Classic Chrome nhạt xanh lá, Eterna ít tương phản nhất, `films_keep_their_character` in crates/core/src/film.rs
- [X] T025 [US1] Dữ liệu 9 màu phim trong crates/core/src/film.rs (makes T024 pass)
- [X] T026 [US1] Test (integration): US1/AC7 JPEG 6000×4000, có EXIF, cùng màu với xem trước, `export_matches_preview` in crates/core/tests/export.rs
- [X] T027 [US1] Xuất JPEG kèm EXIF trong crates/core/src/export.rs (makes T026 pass)
- [X] T028 [US1] Test (integration): EC3 trùng tên thì thêm số, `never_overwrites` in crates/core/tests/export.rs
- [X] T029 [US1] Đặt tên không trùng trong crates/core/src/export.rs (makes T028 pass)
- [X] T030 [US1] Test (integration): EC12 hết dung lượng trên ổ đĩa ảo 3 MB, `full_disk_leaves_nothing` in crates/core/tests/export.rs
- [X] T031 [US1] Ghi file tạm rồi đổi tên, dọn khi lỗi trong crates/core/src/export.rs (makes T030 pass)
- [X] T032 [US1] Characterize: US1/AC8 checksum file gốc không đổi sau khi chỉnh và xuất, `original_is_untouched` in crates/core/tests/export.rs
- [X] T033 [US1] Test (integration): lỗi có `kind` và câu tiếng Việt theo contracts/commands.md, `errors_say_what_to_do` in crates/service/tests/commands.rs
- [X] T034 [US1] Các lệnh `list_folder`, `thumbnail`, `open_photo`, `render`, `films`, `export`, `export_status` trong crates/service/src/lib.rs (makes T033 pass)
- [X] T035 [US1] Test (integration): `dev-server` chỉ nghe ở 127.0.0.1 và trả đúng lệnh, `dev_server_answers_locally` in crates/service/tests/dev_server.rs
- [X] T036 [US1] Viết crates/service/src/bin/dev-server.rs (makes T035 pass)
- [X] T037 [US1] Test (unit): chỉ giữ kết quả xem trước mới nhất khi kéo nhanh, `keeps the latest render` in src/render-queue.test.ts
- [X] T038 [US1] Hàng đợi xem trước trong src/render-queue.ts (makes T037 pass)
- [X] T039 [US1] Lệnh xuất bảng so sánh 9 màu của một ảnh: crates/core/examples/contact_sheet.rs
- [X] T040 [US1] **DỪNG: người dùng duyệt màu phim** trên bảng so sánh của ảnh thật; chỉnh dữ liệu trong crates/core/src/film.rs tới khi đạt
- [X] T041 [US1] **DỪNG: người dùng duyệt hướng giao diện**: chạy `impeccable` new-work theo ui-brief.md, ghi `DESIGN.md`
- [X] T042 [US1] Test (e2e): EC1 thư mục trống có cách chọn thư mục khác, `empty folder says what to do` in e2e/states.spec.ts
- [X] T043 [US1] Màn hình lần đầu, đang đọc, thư mục trống, ảnh lỗi trong src/screens/ (makes T042 pass)
- [X] T044 [US1] Nối story: khung ảnh lớn, dải ảnh, chọn màu phim, cường độ, giữ xem ảnh gốc, xuất, trong src/ và src-tauri/src/lib.rs (makes T016 pass)

**Checkpoint**: dùng được app để chọn màu phim và xuất ảnh.

---

## Phase 4: User Story 2 - Tự chỉnh và mở lại sau (Priority: P2)

**Goal**: chỉnh tay, tự lưu, hoàn tác.

**Independent Test**: chỉnh một ảnh, mở lại thư mục, so thông số.

- [X] T045 [US2] Test (e2e): US2 kéo thanh, mở lại thì US2/AC5 còn nguyên, `edits are still there` in e2e/adjust.spec.ts (stays red until T063)
- [X] T046 [US2] Test (unit): US2/AC1 tăng phơi sáng không làm tối vùng nào, `exposure_only_brightens` in crates/core/src/develop.rs
- [X] T047 [US2] Phơi sáng và tương phản trong crates/core/src/develop.rs (makes T046 pass)
- [X] T048 [US2] Test (unit): US2/AC2 ấm tăng đỏ giảm xanh dương, lạnh ngược lại, `temperature_goes_both_ways` in crates/core/src/develop.rs
- [X] T049 [US2] Nhiệt độ màu và sắc xanh lá/hồng trong crates/core/src/develop.rs (makes T048 pass)
- [X] T050 [US2] Test (unit): US2/AC3 vùng sáng và vùng tối chỉnh riêng, `tones_stay_in_their_range` in crates/core/src/develop.rs
- [X] T051 [US2] Vùng sáng, vùng tối trong crates/core/src/develop.rs (makes T050 pass)
- [X] T052 [US2] Test (unit): độ đậm màu về −100 thì hết màu, 0 thì giữ nguyên, `saturation_has_a_neutral_zero` in crates/core/src/develop.rs
- [X] T053 [US2] Độ đậm màu trong crates/core/src/develop.rs (makes T052 pass)
- [X] T054 [US2] Test (unit): US2/AC4 hạt phim lặp lại y hệt, `grain_is_repeatable` in crates/core/src/develop.rs
- [X] T055 [US2] Hạt phim trong crates/core/src/develop.rs (makes T054 pass)
- [X] T056 [US2] Test (integration): US2/AC5 lưu, đọc lại, và không ghi đè file của bản app mới hơn, `edits_survive_a_restart` in crates/core/tests/edits.rs
- [X] T057 [US2] Lưu `Edit.version`, `Edit.params`, `Edit.ai` theo data-model.md trong crates/core/src/edits.rs, và lệnh `save_edit` (makes T056 pass)
- [X] T058 [US2] Test (integration): EC6 thư mục bị khoá ghi, `locked_folder_is_reported` in crates/core/tests/edits.rs
- [X] T059 [US2] Báo lỗi `read_only`, vẫn cho chỉnh và xuất nơi khác, trong crates/core/src/edits.rs (makes T058 pass)
- [X] T060 [US2] Test (unit): US2/AC6 đặt lại, hoàn tác, làm lại; một lần kéo là một bước, `undoes a reset` in src/history.test.ts
- [X] T061 [US2] Lịch sử thông số trong src/history.ts (makes T060 pass)
- [X] T062 [US2] Test (e2e): US2/AC7 phần cơ bản, "Nâng cao" gập, câu giải thích, và EC6 thông báo không lưu được, `keeps it simple for beginners` in e2e/adjust.spec.ts (stays red until T063)
- [X] T063 [US2] Bảng thông số, tự lưu, phím tắt hoàn tác trong src/panel/ (makes T045 and T062 pass)

**Checkpoint**: story 1 và 2 chạy độc lập.

---

## Phase 5: User Story 3 - AI đề xuất cách chỉnh (Priority: P3)

**Goal**: bấm nút, AI chọn màu phim và kéo sẵn các thanh.

**Independent Test**: bấm nút, các thanh đổi theo đề xuất, rồi hoàn tác.

- [X] T064 [US3] Viết `claude` giả ghi lại đầu vào và trả lời theo kịch bản: e2e/fake-claude/claude
- [X] T065 [US3] Test (e2e): US3/AC5 hỏi đồng ý trước, US3/AC1 các thanh tự chạy kèm lý do, US3/AC3 hoàn tác, `AI moves the sliders` in e2e/ai.spec.ts (stays red until T077)
- [X] T066 [US3] Test (unit): US3/AC1 đọc đề xuất và lý do, `reads_a_suggestion` in crates/service/src/ai.rs
- [X] T067 [US3] Khuôn trả lời và phần đọc, theo `Suggestion.reason` trong data-model.md, trong crates/service/src/ai.rs (makes T066 pass)
- [X] T068 [US3] Test (unit): EC8 số ngoài giới hạn và màu phim lạ, `odd_answers_are_made_safe` in crates/service/src/ai.rs
- [X] T069 [US3] Đưa đề xuất về giới hạn trong crates/service/src/ai.rs (makes T068 pass)
- [X] T070 [US3] Test (integration): US3/AC2 gửi ý muốn, ảnh mẫu, ảnh cạnh dài 1000 px không còn EXIF, không gửi khi chưa đồng ý, `sends_only_what_was_agreed` in crates/service/tests/ai.rs
- [X] T071 [US3] Lời nhắc và gọi `claude -p` trong crates/service/src/ai.rs, lệnh `suggest` (makes T070 pass)
- [X] T072 [US3] Test (integration): EC7 chưa cài, chưa đăng nhập, quá lâu, trả lời hỏng, `ai_problems_are_explained` in crates/service/tests/ai.rs
- [X] T073 [US3] Phân loại lỗi và dừng sau 90 giây trong crates/service/src/ai.rs (makes T072 pass)
- [X] T074 [US3] Test (unit): US3/AC6 thanh AI đã kéo và US3/AC4 sửa một thanh giữ phần còn lại, `marks what AI moved` in src/ai-marks.test.ts
- [X] T075 [US3] Tính dấu AI trong src/ai-marks.ts (makes T074 pass)
- [X] T076 [US3] Test (e2e): EC9 bấm hai lần chỉ chạy một lần, EC10 đổi ảnh khi AI đang chạy, `a late answer goes to its own photo` in e2e/ai.spec.ts (stays red until T077)
- [X] T077 [US3] Nút AI, ô ý muốn, ảnh mẫu, hỏi đồng ý, dấu AI, lưu đề xuất, trong src/ai/ (makes T065 and T076 pass)

**Checkpoint**: AI kéo sẵn các thanh, sửa và hoàn tác được.

---

## Phase 6: User Story 4 - Làm cả bộ ảnh (Priority: P4)

**Goal**: áp một kiểu chỉnh cho nhiều ảnh, xuất hết.

**Independent Test**: áp cho hai ảnh khác, xuất cả ba, kiểm tra ba file.

- [X] T078 [US4] Test (e2e): US4 chọn nhiều ảnh trên dải, áp, xuất tất cả, `edits a whole set` in e2e/batch.spec.ts (stays red until T085)
- [X] T079 [US4] Test (integration): US4/AC1 các ảnh được chọn có cùng thông số, `applies_to_selected_photos` in crates/service/tests/batch.rs
- [X] T080 [US4] Lệnh `apply_edit` trong crates/service/src/lib.rs (makes T079 pass)
- [X] T081 [US4] Test (integration): US4/AC2 tiến độ, dừng giữa chừng, không để lại file dở, `export_can_be_stopped` in crates/service/tests/batch.rs
- [X] T082 [US4] Hàng đợi xuất và lệnh `export_cancel` trong crates/service/src/lib.rs (makes T081 pass)
- [X] T083 [US4] Test (integration): US4/AC3 ảnh hỏng không chặn ảnh khác, `one_bad_photo_does_not_stop_the_rest` in crates/service/tests/batch.rs
- [X] T084 [US4] Gom lỗi theo từng ảnh trong crates/service/src/lib.rs (makes T083 pass)
- [X] T085 [US4] Chọn nhiều, áp, tiến độ và nút dừng trong src/filmstrip/ (makes T078 pass)

**Checkpoint**: cả bốn story chạy độc lập.

---

## Phase 7: Finish

- [X] T086 `scripts/tdd mutate --since main @rust` và `@web`: thêm test cho chỗ không ai nhận ra
- [X] T087 `impeccable` harden, audit, polish ở 960×640 và 1440×900, rồi `impeccable detect`; mọi e2e test vẫn xanh
- [X] T088 Viết README.md và cập nhật CLAUDE.md
- [ ] T089 Kiểm tra tay theo quickstart.md: màu phim, app đã đóng gói và hộp chọn thư mục, tốc độ, AI thật trên ảnh thật, mất mạng
- [X] T090 Chạy `scripts/tdd gate` và sửa những gì nó báo

---

## Dependencies & Execution Order

- Setup → Foundational → US1 → US2 → US3 → US4 → Finish. US3 cần các thanh của US2; US4 chỉ cần US1 và US2.
- T040 và T041 chặn mọi việc giao diện (T042 trở đi). Trong lúc chờ duyệt màu, có thể làm trước T046–T061 vì không có giao diện.
- Trong một story: e2e test, từng cặp test và code, rồi nối lại.

## Implementation Strategy

1. **Dừng lần 1 ở T040**: phần lõi chạy và 9 màu trên ảnh thật, chưa có giao diện.
2. **Dừng lần 2 ở T041**: chốt hướng giao diện.
3. **MVP ở T044**: đã dùng được để đổi màu và xuất. Sau đó mới tới chỉnh tay, AI, và cả bộ ảnh.
