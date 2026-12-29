---
description: "Test-driven task list for 34 camera-maker film looks"
---

# Tasks: Giả lập màu phim của nhiều hãng máy ảnh

**Input**: Design documents from `/specs/013-camera-film-looks/`

**Prerequisites**: [plan.md](./plan.md) with its Test Strategy, [spec.md](./spec.md), [data-model.md](./data-model.md), [research.md](./research.md)

**Tests**: Required, at three levels: unit, integration and e2e. Each story starts with its e2e test, which stays red while pairs of a smaller test and its code build the story, and turns green at the end.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: User story of the task (`[US1]`, `[US2]`, `[US3]`)
- **Test (unit):**, **Test (integration):** or **Test (e2e):** starts the description of a test task.

---

## Phase 1: Foundational (blocks every story)

- [X] T001 Test (unit): US2/AC1, EC3 danh mục 6 hãng máy ảnh (mỗi hãng 1..=9 màu), đủ 34 mã màu duy nhất giữ nguyên 9 mã Fujifilm đầu tiên, tiêu đề `"Hãng · Tên màu"` và mã màu lạ trả về `None`, `catalog_lists_six_makers_and_thirty_four_films` in crates/core/src/film.rs
- [X] T002 Khai báo `Maker` (`data-model.md`: `Maker::Fujifilm`, `Maker::Ricoh`, `Maker::Leica`, `Maker::Nikon`, `Maker::Sony`, `Maker::Canon`, `Maker::ALL`), mở rộng `Film` (`data-model.md`: `Film.id`, `Film.maker`, `Film.name`, `Film.description`, `Film::title`), hàm `by_maker` và danh mục khung 34 mục trong crates/core/src/film.rs (với thông số trung tính tạm cho 25 màu mới để Phase 3 kiểm định bằng TDD) (makes T001 pass)

---

## Phase 2: User Story 1 - Duyệt và áp màu phim theo từng hãng máy ảnh (Priority: P1) 🎯 MVP

**Goal**: Người dùng xem được hàng 6 hãng trên khay màu phim, chuyển hãng mượt mà không giật chiều cao ảnh, chọn màu bằng chuột, phím `1…9, 0` hoặc thanh menu macOS, và thấy tiêu đề `"Hãng · Tên màu"` trong bảng Màu.

**Independent Test**: Mở cửa sổ ở 1440×900 và 960×640, chuyển qua 6 hãng trên khay, kiểm tra ảnh mẫu xem trước, bấm chuột và phím `1…9, 0` (cả từ mục khác), đổi ngôn ngữ VI/EN.

- [X] T003 [US1] Test (e2e): US1, US1/AC1, US1/AC2, US1/AC3, US1/AC4, EC1, EC5, EC6 duyệt 6 hãng trên khay, dựng mẫu theo hãng, chọn màu bằng chuột và phím `1…9, 0` ở mọi mục, phím `6…9` trên hãng 5 màu giữ nguyên, dấu vàng trên hãng đang dùng, tiêu đề `"Hãng · Tên màu"`, bố cục 960×640 và đổi ngôn ngữ VI/EN, `browses_camera_makers_and_picks_films` in crates/app/src/film_ui_tests.rs (stays red until T006)
- [X] T004 [US1] Test (unit): EC1, FR-006, FR-007 phím `0…9` và thanh menu macOS `Chỉnh màu → Màu phim` có đủ 6 menu con cho 34 màu, gắn đúng phím tắt cho hãng đang mở và mọi câu chữ có đủ tiếng Việt – Anh, `menus_list_all_camera_makers` in crates/app/src/commands.rs
- [X] T005 [US1] Thêm `ChooseFilm`, cập nhật `menus` theo hãng đang mở trong crates/app/src/commands.rs và hàm lọc danh sách màu theo hãng trong crates/app/src/films.rs (makes T004 pass)
- [X] T006 [US1] Vẽ hàng 6 nút hãng kèm dấu vàng trên khay trong crates/app/src/films.rs, quản lý trạng thái hãng đang mở (`data-model.md`: `Workspace.maker`, `Params.film`), dựng mẫu lười theo hãng và hiển thị tiêu đề `Film::title()` trong crates/app/src/workspace.rs (makes T003 pass)

**Checkpoint**: E2E test `T003` và unit test `T004` của User Story 1 đều xanh.

---

## Phase 3: User Story 2 - Mỗi hãng và mỗi màu có cá tính quang học rõ ràng, tự nhiên (Priority: P1)

**Goal**: Toàn bộ 25 màu mới của `Ricoh GR`, `Leica`, `Nikon`, `Sony`, `Canon` tạo ra chất màu và đen trắng đúng đặc trưng quang học, an toàn với da người, điểm trắng/đen, khớp tuyệt đối giữa bản xem trước và ảnh xuất, và không làm đổi một điểm ảnh nào của 9 màu Fujifilm cũ.

**Independent Test**: Chạy kiểm định sắc độ trên toàn bộ 34 màu, kiểm tra Preview/Full/Export trên ảnh mẫu thật và mở cửa sổ chọn màu mới rồi xuất JPEG.

- [X] T007 [US2] Test (e2e): US2, US2/AC1, US2/AC2, US2/AC3, US1/AC5 chọn màu có sắc và đen trắng của các hãng mới trên cửa sổ, kéo thanh Cường độ 0%..100%, giữ xem ảnh gốc và xuất JPEG khớp đặc tính màu/đen trắng, `camera_makers_render_distinct_colour_and_mono_looks` in crates/app/src/film_ui_tests.rs (stays red until T010)
- [X] T008 [P] [US2] Test (unit): US2/AC1, US2/AC2, US2/AC3 kiểm tra 6 màu đen trắng không ám sắc với sắc độ phong phú, và 28 màu có sắc tăng sáng đơn điệu, giữ trắng/đen/màu da và đúng cá tính từng hãng, `all_maker_films_keep_their_optical_character` in crates/core/src/film.rs
- [X] T009 [P] [US2] Test (integration): US1/AC5, EC2, EC3 dựng `Preview`, `Full` và xuất JPEG cho màu hãng mới ở các mức cường độ khớp nhau, lưu `.mauphim` giữ `version: 1` (`data-model.md`: `Params.film`), golden Fujifilm cũ giữ nguyên và mã màu lạ mở như không phim, `new_maker_films_match_export_and_keep_v1_format` in crates/service/tests/pixels.rs
- [X] T010 [US2] Tinh chỉnh công thức quang học của 25 màu mới (`data-model.md`: `Film.curve`, `Film.tone`) trong crates/core/src/film.rs và cập nhật bảng tiếp xúc nhiều hàng trong crates/core/examples/contact_sheet.rs (makes T007, T008, T009 pass)

**Checkpoint**: E2E test `T007`, unit test `T008` và integration test `T009` đều xanh; golden test cũ vẫn khớp 100%.

---

## Phase 4: User Story 3 - AI, kiểu đã lưu và chép kiểu hoạt động xuyên suốt mọi hãng (Priority: P2)

**Goal**: AI gợi ý được màu hợp nhất từ cả 6 hãng; khi AI trả về, khi áp "Kiểu của tôi", chép-dán kiểu hoặc chuyển qua lại giữa các ảnh, khay màu phim tự đồng bộ về đúng hãng của màu đang dùng.

**Independent Test**: Nhờ AI với lời nhắn gợi phong cách hãng mới, lưu/áp kiểu cá nhân và chuyển giữa ảnh có phim hãng khác với ảnh chưa dùng phim.

- [X] T011 [US3] Test (e2e): US3, US3/AC1, US3/AC2, EC2, EC4 nhờ AI trả về màu hãng mới tự chuyển hãng trên khay, lưu và áp "Kiểu của tôi", chép-dán kiểu và chuyển qua lại giữa ảnh dùng màu hãng mới với ảnh chưa dùng phim, `ai_and_saved_looks_follow_the_film_maker` in crates/app/src/film_ui_tests.rs (stays red until T014)
- [X] T012 [US3] Test (integration): US3/AC1, FR-007 prompt và JSON Schema của AI chứa đủ 34 màu kèm tên hãng và nhận đề xuất màu thuộc hãng mới, `suggests_films_from_all_camera_makers` in crates/service/tests/ai.rs
- [X] T013 [US3] Đưa tên hãng kèm tên màu của 34 màu vào prompt AI trong crates/service/src/ai.rs và hỗ trợ từ khoá trả về màu hãng mới trong crates/app/tests/fake-claude.py (makes T012 pass)
- [X] T014 [US3] Đồng bộ `Workspace.maker` theo `Params.film` (`data-model.md`: `Workspace.maker`, `Params.film`) khi mở ảnh, nhận gợi ý AI, hoàn tác/làm lại, dán kiểu, áp kiểu đã lưu và chọn từ thanh menu trong crates/app/src/workspace.rs (makes T011 pass)

**Checkpoint**: E2E test `T011` và integration test `T012` của User Story 3 đều xanh.

---

## Phase 5: Finish

- [X] T015 [P] Cập nhật tài liệu sản phẩm và cam kết thương hiệu (FR-003) cho 34 màu thuộc 6 hãng trong README.md, README.vi.md, PRODUCT.md, DESIGN.md và CHANGELOG.md
- [X] T016 Chạy `cargo run -p mau-phim-core --example contact_sheet` để kiểm tra bảng mẫu 34 màu và chạy `SPECIFY_FEATURE_DIRECTORY=specs/013-camera-film-looks scripts/tdd gate` để vượt qua toàn bộ cổng kiểm định

---

## Dependencies & Execution Order

- **Thứ tự giai đoạn**: Phase 1 (Foundational) → Phase 2 (US1 🎯 MVP) → Phase 3 (US2) → Phase 4 (US3) → Phase 5 (Finish).
- **Trong mỗi User Story**: Viết và chạy `scripts/tdd red` cho E2E test trước → thực hiện từng cặp test nhỏ (`red`) + code (`green`) → nối giao diện/luồng để chạy `scripts/tdd green` cho E2E test ở cuối giai đoạn.
- **Cơ hội song song (`[P]`)**:
  - Trong Phase 3 (US2): hai bài test `T008` (`crates/core/src/film.rs`) và `T009` (`crates/service/tests/pixels.rs`) nằm ở hai crate khác nhau, có thể viết độc lập trước khi `T010` làm cả hai cùng xanh.

## Implementation Strategy

- **MVP (sau Phase 2 & 3)**: Người dùng đã duyệt được toàn bộ 6 hãng (34 màu hoàn chỉnh về quang học) bằng chuột, phím tắt `1…9, 0`, menu macOS và xuất ảnh.
- **Hoàn thiện (Phase 4 & 5)**: Bổ sung gợi ý AI đa hãng, đồng bộ khay tự động khi chuyển ảnh / dùng kiểu cá nhân, cập nhật tài liệu và khoá bằng `scripts/tdd gate`.
