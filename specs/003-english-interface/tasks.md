---
description: "Test-driven task list for a feature"
---

# Tasks: Giao diện tiếng Anh và tiếng Việt

**Input**: Design documents from `/specs/003-english-interface/`

**Prerequisites**: plan.md with its Test Strategy, spec.md

## Phase 1: Foundational

- [X] T001 Test (unit): US1/AC1, US1/AC2 chọn ngôn ngữ từ danh sách của máy, `follows_the_system` in crates/core/src/lang.rs
- [X] T002 `Lang`, `tr`, `Say` trong crates/core/src/lang.rs (makes T001 pass)
- [X] T003 Test (unit): EC3 cài đặt cũ không có ngôn ngữ vẫn giữ thư mục và đồng ý AI, `old_settings_follow_the_system` in crates/app/src/settings.rs
- [X] T004 Mục `language` trong crates/app/src/settings.rs (makes T003 pass)

---

## Phase 2: User Story 1 - Dùng app bằng ngôn ngữ của mình (Priority: P1) 🎯 MVP

- [X] T005 [US1] Test (e2e): US1, US1/AC3 làm trọn một ảnh và gặp lỗi bằng tiếng Anh, không còn chữ tiếng Việt nào trên màn hình, `whole_edit_in_english` in crates/app/src/language_ui_tests.rs (stays red until T011)
- [X] T006 [US1] Test (integration): FR-001 không chữ tiếng Việt nào nằm ngoài `tr`, `every_text_has_two_languages` in crates/app/src/texts.rs (stays red until T011)
- [X] T007 [US1] Test (unit): EC4 số thập phân và số nhiều, `numbers_follow_the_language` in crates/app/src/params.rs
- [X] T008 [US1] Test (integration): US1/AC4 lý do của AI theo ngôn ngữ, `reason_follows_the_language` in crates/service/tests/ai.rs
- [X] T009 [US1] Lỗi và lời nhắc AI trong crates/service/src/lib.rs, ai.rs (makes T008 pass)
- [X] T010 [US1] Số và tên thanh trong crates/app/src/params.rs (makes T007 pass)
- [X] T011 [US1] Mọi câu chữ trong crates/app/src và mô tả màu phim trong crates/core/src/film.rs (makes T005, T006 pass)

---

## Phase 3: User Story 2 - Tự chọn ngôn ngữ (Priority: P2)

- [X] T012 [US2] Test (e2e): US2, US2/AC1, US2/AC2, US2/AC3, EC2 đổi trong menu, đổi ngay, còn sau khi mở lại, `switches_language` in crates/app/src/language_ui_tests.rs
- [X] T013 [US2] Menu ngôn ngữ trong crates/app/src/commands.rs, workspace.rs (makes T012 pass)
- [X] T014 [US2] Test (e2e): EC1 cửa sổ nhỏ nhất bằng tiếng Anh, `english_fits_the_smallest_window` in crates/app/src/language_ui_tests.rs

- [X] T017 [US2] Test (e2e): US2/AC4 đổi bằng nút trong cửa sổ, ở cả hai cỡ và ở màn hình chọn thư mục, `language_is_one_click_away` in crates/app/src/language_ui_tests.rs
- [X] T018 [US2] Hai nút ngôn ngữ trong crates/app/src/language_view.rs, strip.rs, workspace.rs (makes T017 pass)

---

## Phase 4: Finish

- [X] T015 Cập nhật README.md, README.vi.md, CHANGELOG.md, Info.plist (hai ngôn ngữ)
- [X] T016 `scripts/tdd gate`; xem app thật bằng tiếng Anh ở 1440×900 và 960×640
