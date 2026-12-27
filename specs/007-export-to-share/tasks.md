---
description: "Test-driven task list for a feature"
---

# Tasks: Xuất ảnh để chia sẻ

**Input**: Design documents from `/specs/007-export-to-share/`

**Prerequisites**: plan.md with its Test Strategy, spec.md

## Phase 1: User Story 1 và 2 - Cỡ và thông tin 🎯 MVP

- [X] T001 [US1] Test (integration): US1/AC1, US2/AC1, EC1 cỡ, màu, thông tin chụp, không phóng to, `exports_for_sharing` in crates/core/tests/export.rs
- [X] T002 [US1] `Output` trong crates/core/src/export.rs và crates/service/src/lib.rs (makes T001 pass)
- [X] T003 [US1] Test (unit): EC3 cài đặt cũ hoặc lạ dùng cỡ đầy đủ, `unknown_size_exports_in_full` in crates/app/src/settings.rs
- [X] T004 [US1] Test (e2e): US1, US1/AC1, US1/AC2, US1/AC3, EC2 chọn cỡ, xuất cả bộ, mở lại app, `exports_at_a_size` in crates/app/src/export_ui_tests.rs (stays red until T006)
- [X] T005 [US2] Test (e2e): US2, US2/AC1 tắt thông tin chụp rồi xuất, `exports_without_shooting_info` in crates/app/src/export_ui_tests.rs (stays red until T006)
- [X] T006 [US1] Nhóm "Cách xuất" và nút xuất trong crates/app/src/export.rs, settings.rs (makes T003, T004, T005 pass)

---

## Phase 2: Finish

- [ ] T007 Đo SC-001, SC-002, xem app thật ở hai cỡ cửa sổ, cập nhật DESIGN.md, README, CHANGELOG, chạy cổng kiểm tra
