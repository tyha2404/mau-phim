# TDD log

Written by `scripts/tdd`; do not edit by hand.

| Task | Step | Time (UTC) | Command | Result |
|---|---|---|---|---|
| T001 | RED | 2026-12-29 11:32 | `@app rejected_photos_go_to_the_bin` | 0 passed, 1 failed |
| T002 | RED | 2026-12-29 11:33 | `@rust -p mau-phim-service every_refusal_has_a_reason` | 0 passed, 1 failed |
| T003 | RED | 2026-12-29 11:33 | `@rust -p mau-phim-service --test bin bins_photos_one_by_one` | 0 passed, 1 failed |
| T002 | GREEN | 2026-12-29 11:34 | `@rust -p mau-phim-service every_refusal_has_a_reason` | 1 passed, 0 failed |
| T003 | GREEN | 2026-12-29 11:34 | `@rust -p mau-phim-service --test bin bins_photos_one_by_one` | 1 passed, 0 failed |
| T001 | GREEN | 2026-12-29 11:35 | `@app rejected_photos_go_to_the_bin` | 1 passed, 0 failed |
| T006 | RED | 2026-12-29 11:35 | `@app says_which_photos_stayed` | 0 passed, 1 failed |
| T006 | GREEN | 2026-12-29 11:36 | `@app says_which_photos_stayed` | 1 passed, 0 failed |
| T009 | RED | 2026-12-29 11:37 | `@rust -p mau-phim-service --test pixels a_glance_knows_the_real_size` | 0 passed, 1 failed |
| T008 | RED | 2026-12-29 11:37 | `@app raw_photos_show_at_once` | 0 passed, 1 failed |
| T011 | RED | 2026-12-29 11:37 | `@app marks_and_moves_on` | 0 passed, 1 failed |
| T012 | RED | 2026-12-29 11:37 | `@rust -p mau-phim-app culling_keys_are_listed` | 0 passed, 1 failed |
| T009 | GREEN | 2026-12-29 11:38 | `@rust -p mau-phim-service --test pixels a_glance_knows_the_real_size` | 1 passed, 0 failed |
| T011 | GREEN | 2026-12-29 11:39 | `@app marks_and_moves_on` | 1 passed, 0 failed |
| T012 | GREEN | 2026-12-29 11:39 | `@rust -p mau-phim-app culling_keys_are_listed` | 1 passed, 0 failed |
| T008 | GREEN | 2026-12-29 11:40 | `@app raw_photos_show_at_once` | 1 passed, 0 failed |
