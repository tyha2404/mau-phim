# TDD log

Written by `scripts/tdd`; do not edit by hand.

| Task | Step | Time (UTC) | Command | Result |
|---|---|---|---|---|
| T001 | RED | 2026-12-29 13:38 | `@rust -p mau-phim-core --lib colours::tests` | 0 passed, 2 failed |
| T002 | RED | 2026-12-29 13:38 | `@rust -p mau-phim-core --test colours raw_looks_like_the_camera` | 0 passed, 1 failed |
| T006 | RED | 2026-12-29 13:38 | `@rust -p mau-phim-core --lib old_raw_edits_keep_the_soft_base` | 0 passed, 1 failed |
| T001 | GREEN | 2026-12-29 13:46 | `@rust -p mau-phim-core --lib colours::tests` | 2 passed, 0 failed |
| T002 | GREEN | 2026-12-29 13:46 | `@rust -p mau-phim-core --test colours raw_looks_like_the_camera` | 1 passed, 0 failed |
| T006 | GREEN | 2026-12-29 13:46 | `@rust -p mau-phim-core --lib old_raw_edits_keep_the_soft_base` | 1 passed, 0 failed |
| T004 | RED | 2026-12-29 13:46 | `@rust -p mau-phim-service --test colours every_view_has_the_camera_colours` | 0 passed, 1 failed |
| T007 | RED | 2026-12-29 13:46 | `@rust -p mau-phim-service --test colours old_raw_edits_look_the_same` | 0 passed, 1 failed |
| T004 | GREEN | 2026-12-29 13:46 | `@rust -p mau-phim-service --test colours every_view_has_the_camera_colours` | 1 passed, 0 failed |
| T007 | GREEN | 2026-12-29 13:46 | `@rust -p mau-phim-service --test colours old_raw_edits_look_the_same` | 1 passed, 0 failed |
| T005 | RED | 2026-12-29 13:48 | `@app raw_opens_with_camera_colours` | 0 passed, 1 failed |
| T008 | RED | 2026-12-29 13:48 | `@app the_base_can_be_chosen` | 0 passed, 1 failed |
| T005 | GREEN | 2026-12-29 13:49 | `@app raw_opens_with_camera_colours` | 1 passed, 0 failed |
| T008 | GREEN | 2026-12-29 13:49 | `@app the_base_can_be_chosen` | 1 passed, 0 failed |
