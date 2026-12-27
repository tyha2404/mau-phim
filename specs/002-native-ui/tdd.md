# TDD log

Written by `scripts/tdd`; do not edit by hand.

| Task | Step | Time (UTC) | Command | Result |
|---|---|---|---|---|
| T007 | RED | 2026-12-27 12:59 | `@rust -p mau-phim-service --test pixels typed_calls_match` | 0 passed, 1 failed |
| T007 | GREEN | 2026-12-27 13:00 | `@rust -p mau-phim-service --test pixels typed_calls_match` | 1 passed, 0 failed |
| T009 | RED | 2026-12-27 13:04 | `@rust -p mau-phim-app settings_survive` | 0 passed, 1 failed |
| T011 | RED | 2026-12-27 13:04 | `@rust -p mau-phim-app commands_are_complete` | 0 passed, 1 failed |
| T013 | RED | 2026-12-27 13:04 | `@rust -p mau-phim-app errors_are_kept` | 0 passed, 1 failed |
| T018 | RED | 2026-12-27 13:04 | `@rust -p mau-phim-app keeps_the_latest_render` | 0 passed, 1 failed |
| T029 | RED | 2026-12-27 13:04 | `@rust -p mau-phim-app undoes_a_reset` | 0 passed, 1 failed |
| T031 | RED | 2026-12-27 13:04 | `@rust -p mau-phim-app saves_in_order` | 0 passed, 1 failed |
| T037 | RED | 2026-12-27 13:04 | `@rust -p mau-phim-app marks_what_ai_moved` | 0 passed, 1 failed |
| T009 | GREEN | 2026-12-27 13:05 | `@rust -p mau-phim-app settings_survive` | 1 passed, 0 failed |
| T011 | GREEN | 2026-12-27 13:05 | `@rust -p mau-phim-app commands_are_complete` | 1 passed, 0 failed |
| T013 | GREEN | 2026-12-27 13:05 | `@rust -p mau-phim-app errors_are_kept` | 1 passed, 0 failed |
| T018 | GREEN | 2026-12-27 13:05 | `@rust -p mau-phim-app keeps_the_latest_render` | 1 passed, 0 failed |
| T029 | GREEN | 2026-12-27 13:05 | `@rust -p mau-phim-app undoes_a_reset` | 1 passed, 0 failed |
| T031 | GREEN | 2026-12-27 13:05 | `@rust -p mau-phim-app saves_in_order` | 1 passed, 0 failed |
| T037 | GREEN | 2026-12-27 13:05 | `@rust -p mau-phim-app marks_what_ai_moved` | 1 passed, 0 failed |
| T015 | RED | 2026-12-27 13:11 | `@app picks_a_film_and_exports` | 0 passed, 1 failed |
| T025 | RED | 2026-12-27 13:12 | `@app every_problem_has_a_way_out` | 0 passed, 1 failed |
| T027 | RED | 2026-12-27 13:12 | `@app smallest_window_works` | 0 passed, 1 failed |
| T015 | GREEN | 2026-12-27 13:15 | `@app picks_a_film_and_exports` | 1 passed, 0 failed |
| T025 | GREEN | 2026-12-27 13:15 | `@app every_problem_has_a_way_out` | 1 passed, 0 failed |
| T027 | GREEN | 2026-12-27 13:15 | `@app smallest_window_works` | 1 passed, 0 failed |
| T033 | RED | 2026-12-27 13:19 | `@app edits_are_still_there` | 0 passed, 1 failed |
| T035 | RED | 2026-12-27 13:19 | `@app closing_keeps_the_last_edit` | 0 passed, 1 failed |
| T033 | GREEN | 2026-12-27 13:20 | `@app edits_are_still_there` | 1 passed, 0 failed |
| T035 | GREEN | 2026-12-27 13:20 | `@app closing_keeps_the_last_edit` | 1 passed, 0 failed |
| T039 | RED | 2026-12-27 13:21 | `@app ai_moves_the_sliders` | 0 passed, 3 failed |
| T041 | RED | 2026-12-27 13:21 | `@app edits_a_whole_set` | 0 passed, 1 failed |
| T033 | GREEN | 2026-12-27 13:25 | `@app edits_are_still_there` | 1 passed, 0 failed |
| T039 | GREEN | 2026-12-27 13:26 | `@app ai_moves_the_sliders` | 3 passed, 0 failed |
| T041 | GREEN | 2026-12-27 13:26 | `@app edits_a_whole_set` | 1 passed, 0 failed |
| T033 | GREEN | 2026-12-27 13:33 | `@app edits_are_still_there` | 1 passed, 0 failed |
| T045 | RED | 2026-12-27 13:41 | `@app every_shortcut_works` | 0 passed, 1 failed |
| T046 | RED | 2026-12-27 13:41 | `@app typing_is_not_a_shortcut` | 0 passed, 1 failed |
| T048 | RED | 2026-12-27 13:41 | `@app dialogs_block_shortcuts` | 0 passed, 1 failed |
| T050 | RED | 2026-12-27 13:41 | `@app held_keys_run_once` | 0 passed, 1 failed |
| T052 | RED | 2026-12-27 13:41 | `@app pastes_a_look` | 0 passed, 1 failed |
| T057 | RED | 2026-12-27 13:41 | `@app lists_the_shortcuts` | 0 passed, 1 failed |
| T055 | RED | 2026-12-27 13:41 | `@rust -p mau-phim-app menus_show_the_shortcuts` | 0 passed, 1 failed |
| T045 | GREEN | 2026-12-27 13:43 | `@app every_shortcut_works` | 1 passed, 0 failed |
| T046 | GREEN | 2026-12-27 13:43 | `@app typing_is_not_a_shortcut` | 1 passed, 0 failed |
| T048 | GREEN | 2026-12-27 13:43 | `@app dialogs_block_shortcuts` | 1 passed, 0 failed |
| T050 | GREEN | 2026-12-27 13:43 | `@app held_keys_run_once` | 1 passed, 0 failed |
| T052 | GREEN | 2026-12-27 13:43 | `@app pastes_a_look` | 1 passed, 0 failed |
| T057 | GREEN | 2026-12-27 13:43 | `@app lists_the_shortcuts` | 1 passed, 0 failed |
| T055 | GREEN | 2026-12-27 13:43 | `@rust -p mau-phim-app menus_show_the_shortcuts` | 1 passed, 0 failed |
