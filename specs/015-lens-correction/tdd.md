# TDD log

Written by `scripts/tdd`; do not edit by hand.

| Task | Step | Time (UTC) | Command | Result |
|---|---|---|---|---|
| T002 | RED | 2026-12-29 13:01 | `@rust -p mau-phim-core --lib bends_follow_the_measurements` | 0 passed, 1 failed |
| T003 | RED | 2026-12-29 13:01 | `@rust -p mau-phim-core --lib knows_what_is_left_to_fix` | 0 passed, 1 failed |
| T004 | RED | 2026-12-29 13:01 | `@rust -p mau-phim-core --lib lens_needs_a_new_number` | 0 passed, 1 failed |
| T005 | RED | 2026-12-29 13:01 | `@rust -p mau-phim-core --test lens lines_come_out_straight` | 0 passed, 1 failed |
| T002 | GREEN | 2026-12-29 13:02 | `@rust -p mau-phim-core --lib bends_follow_the_measurements` | 1 passed, 0 failed |
| T003 | GREEN | 2026-12-29 13:02 | `@rust -p mau-phim-core --lib knows_what_is_left_to_fix` | 1 passed, 0 failed |
| T004 | GREEN | 2026-12-29 13:02 | `@rust -p mau-phim-core --lib lens_needs_a_new_number` | 1 passed, 0 failed |
| T005 | GREEN | 2026-12-29 13:02 | `@rust -p mau-phim-core --test lens lines_come_out_straight` | 1 passed, 0 failed |
| T007 | RED | 2026-12-29 13:03 | `@rust -p mau-phim-service --test lens every_view_shows_the_same_fix` | 0 passed, 1 failed |
| T007 | GREEN | 2026-12-29 13:04 | `@rust -p mau-phim-service --test lens every_view_shows_the_same_fix` | 1 passed, 0 failed |
| T009 | RED | 2026-12-29 13:05 | `@app one_button_straightens` | 0 passed, 1 failed |
| T010 | RED | 2026-12-29 13:05 | `@app says_why_it_cannot` | 0 passed, 1 failed |
| T009 | GREEN | 2026-12-29 13:06 | `@app one_button_straightens` | 1 passed, 0 failed |
| T010 | GREEN | 2026-12-29 13:06 | `@app says_why_it_cannot` | 1 passed, 0 failed |
| T012 | RED | 2026-12-29 13:07 | `@rust -p mau-phim-core --test lens corners_and_fringes_go_away` | 0 passed, 1 failed |
| T013 | RED | 2026-12-29 13:07 | `@rust -p mau-phim-service --test lens raw_gets_all_three` | 0 passed, 1 failed |
| T014 | RED | 2026-12-29 13:07 | `@app raw_and_jpeg_get_their_own_fix` | 0 passed, 1 failed |
| T012 | GREEN | 2026-12-29 13:08 | `@rust -p mau-phim-core --test lens corners_and_fringes_go_away` | 1 passed, 0 failed |
| T013 | GREEN | 2026-12-29 13:08 | `@rust -p mau-phim-service --test lens raw_gets_all_three` | 1 passed, 0 failed |
| T014 | GREEN | 2026-12-29 13:13 | `@app raw_and_jpeg_get_their_own_fix` | 1 passed, 0 failed |
