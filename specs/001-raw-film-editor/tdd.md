# TDD log

Written by `scripts/tdd`; do not edit by hand.

| Task | Step | Time (UTC) | Command | Result |
|---|---|---|---|---|
| T004 | RED | 2026-12-27 10:35 | `@rust -p mau-phim-core --test raw opens_m3_raw` | 0 passed, 1 failed |
| T006 | RED | 2026-12-27 10:35 | `@rust -p mau-phim-core --test jpeg jpeg_is_unchanged_without_edits` | 0 passed, 1 failed |
| T008 | RED | 2026-12-27 10:35 | `@rust -p mau-phim-core --test raw turns_portrait_photos` | 0 passed, 1 failed |
| T010 | RED | 2026-12-27 10:35 | `@rust -p mau-phim-core --lib clipped_light_is_neutral` | 0 passed, 1 failed |
| T012 | RED | 2026-12-27 10:35 | `@rust -p mau-phim-core --test raw broken_raw_is_an_error` | 0 passed, 1 failed |
| T014 | RED | 2026-12-27 10:35 | `@rust -p mau-phim-core --lib params_are_kept_in_range` | 0 passed, 1 failed |
| T004 | GREEN | 2026-12-27 10:36 | `@rust -p mau-phim-core --test raw opens_m3_raw` | 1 passed, 0 failed |
| T006 | GREEN | 2026-12-27 10:36 | `@rust -p mau-phim-core --test jpeg jpeg_is_unchanged_without_edits` | 1 passed, 0 failed |
| T008 | GREEN | 2026-12-27 10:36 | `@rust -p mau-phim-core --test raw turns_portrait_photos` | 1 passed, 0 failed |
| T010 | GREEN | 2026-12-27 10:36 | `@rust -p mau-phim-core --lib clipped_light_is_neutral` | 1 passed, 0 failed |
| T014 | GREEN | 2026-12-27 10:36 | `@rust -p mau-phim-core --lib params_are_kept_in_range` | 1 passed, 0 failed |
| T012 | GREEN | 2026-12-27 10:36 | `@rust -p mau-phim-core --test raw broken_raw_is_an_error` | 1 passed, 0 failed |
| T016 | RED | 2026-12-27 10:39 | `@e2e e2e/film.spec.ts -g 'picks a film and exports'` | 0 passed, 1 failed |
| T017 | RED | 2026-12-27 10:39 | `@rust -p mau-phim-core --test folder lists_only_photos` | 0 passed, 1 failed |
| T020 | RED | 2026-12-27 10:39 | `@rust -p mau-phim-core --lib no_strength_is_no_film` | 0 passed, 1 failed |
| T022 | RED | 2026-12-27 10:39 | `@rust -p mau-phim-core --lib acros_has_no_colour` | 0 passed, 1 failed |
| T024 | RED | 2026-12-27 10:39 | `@rust -p mau-phim-core --lib films_keep_their_character` | 0 passed, 1 failed |
| T026 | RED | 2026-12-27 10:39 | `@rust -p mau-phim-core --test export export_matches_preview` | 0 passed, 1 failed |
| T028 | RED | 2026-12-27 10:39 | `@rust -p mau-phim-core --test export never_overwrites` | 0 passed, 1 failed |
| T030 | RED | 2026-12-27 10:39 | `@rust -p mau-phim-core --test export full_disk_leaves_nothing` | 0 passed, 1 failed |
| T017 | GREEN | 2026-12-27 10:40 | `@rust -p mau-phim-core --test folder lists_only_photos` | 1 passed, 0 failed |
| T020 | GREEN | 2026-12-27 10:40 | `@rust -p mau-phim-core --lib no_strength_is_no_film` | 1 passed, 0 failed |
| T022 | GREEN | 2026-12-27 10:40 | `@rust -p mau-phim-core --lib acros_has_no_colour` | 1 passed, 0 failed |
| T024 | GREEN | 2026-12-27 10:40 | `@rust -p mau-phim-core --lib films_keep_their_character` | 1 passed, 0 failed |
| T028 | GREEN | 2026-12-27 10:40 | `@rust -p mau-phim-core --test export never_overwrites` | 1 passed, 0 failed |
| T030 | GREEN | 2026-12-27 10:40 | `@rust -p mau-phim-core --test export full_disk_leaves_nothing` | 1 passed, 0 failed |
| T026 | GREEN | 2026-12-27 10:43 | `@rust -p mau-phim-core --test export export_matches_preview` | 1 passed, 0 failed |
| T033 | RED | 2026-12-27 10:44 | `@rust -p mau-phim-service --test commands errors_say_what_to_do` | 0 passed, 1 failed |
| T035 | RED | 2026-12-27 10:49 | `@rust -p mau-phim-service --test dev_server dev_server_answers_locally` | 0 passed, 1 failed |
| T037 | RED | 2026-12-27 10:49 | `@web src/render-queue.test.ts -t 'keeps the latest render'` | 0 passed, 1 failed |
| T033 | GREEN | 2026-12-27 10:49 | `@rust -p mau-phim-service --test commands errors_say_what_to_do` | 1 passed, 0 failed |
| T037 | GREEN | 2026-12-27 10:49 | `@web src/render-queue.test.ts -t 'keeps the latest render'` | 1 passed, 0 failed |
| T035 | GREEN | 2026-12-27 10:50 | `@rust -p mau-phim-service --test dev_server dev_server_answers_locally` | 1 passed, 0 failed |
| T035 | RED | 2026-12-27 11:04 | `@rust -p mau-phim-service --test dev_server dev_server_answers_locally` | 0 passed, 1 failed |
| T042 | RED | 2026-12-27 11:05 | `@e2e e2e/states.spec.ts -g 'empty folder says what to do'` | 0 passed, 1 failed |
| T035 | GREEN | 2026-12-27 11:05 | `@rust -p mau-phim-service --test dev_server dev_server_answers_locally` | 1 passed, 0 failed |
| T016 | GREEN | 2026-12-27 11:07 | `@e2e e2e/film.spec.ts -g 'picks a film and exports'` | 1 passed, 0 failed |
| T042 | GREEN | 2026-12-27 11:07 | `@e2e e2e/states.spec.ts -g 'empty folder says what to do'` | 1 passed, 0 failed |
| T046 | RED | 2026-12-27 11:21 | `@rust -p mau-phim-core --lib exposure_only_brightens` | 0 passed, 1 failed |
| T048 | RED | 2026-12-27 11:21 | `@rust -p mau-phim-core --lib temperature_goes_both_ways` | 0 passed, 1 failed |
| T050 | RED | 2026-12-27 11:21 | `@rust -p mau-phim-core --lib tones_stay_in_their_range` | 0 passed, 1 failed |
| T052 | RED | 2026-12-27 11:21 | `@rust -p mau-phim-core --lib saturation_has_a_neutral_zero` | 0 passed, 1 failed |
| T054 | RED | 2026-12-27 11:21 | `@rust -p mau-phim-core --lib grain_is_repeatable` | 0 passed, 1 failed |
| T056 | RED | 2026-12-27 11:22 | `@rust -p mau-phim-core --test edits edits_survive_a_restart` | 0 passed, 1 failed |
| T058 | RED | 2026-12-27 11:22 | `@rust -p mau-phim-core --test edits locked_folder_is_reported` | 0 passed, 1 failed |
| T060 | RED | 2026-12-27 11:22 | `@web src/history.test.ts -t 'undoes a reset'` | 0 passed, 1 failed |
| T045 | RED | 2026-12-27 11:23 | `@e2e e2e/adjust.spec.ts -g 'edits are still there'` | 0 passed, 1 failed |
| T062 | RED | 2026-12-27 11:23 | `@e2e e2e/adjust.spec.ts -g 'keeps it simple for beginners'` | 0 passed, 1 failed |
| T052 | RED | 2026-12-27 11:23 | `@rust -p mau-phim-core --lib saturation_has_a_neutral_zero` | 0 passed, 1 failed |
| T054 | RED | 2026-12-27 11:23 | `@rust -p mau-phim-core --lib grain_is_repeatable` | 0 passed, 1 failed |
| T046 | GREEN | 2026-12-27 11:25 | `@rust -p mau-phim-core --lib exposure_only_brightens` | 1 passed, 0 failed |
| T048 | GREEN | 2026-12-27 11:25 | `@rust -p mau-phim-core --lib temperature_goes_both_ways` | 1 passed, 0 failed |
| T050 | GREEN | 2026-12-27 11:25 | `@rust -p mau-phim-core --lib tones_stay_in_their_range` | 1 passed, 0 failed |
| T052 | GREEN | 2026-12-27 11:25 | `@rust -p mau-phim-core --lib saturation_has_a_neutral_zero` | 1 passed, 0 failed |
| T054 | GREEN | 2026-12-27 11:25 | `@rust -p mau-phim-core --lib grain_is_repeatable` | 1 passed, 0 failed |
| T056 | GREEN | 2026-12-27 11:25 | `@rust -p mau-phim-core --test edits edits_survive_a_restart` | 1 passed, 0 failed |
| T058 | GREEN | 2026-12-27 11:25 | `@rust -p mau-phim-core --test edits locked_folder_is_reported` | 1 passed, 0 failed |
| T060 | GREEN | 2026-12-27 11:25 | `@web src/history.test.ts -t 'undoes a reset'` | 1 passed, 0 failed |
| T045 | GREEN | 2026-12-27 11:25 | `@e2e e2e/adjust.spec.ts -g 'edits are still there'` | 1 passed, 0 failed |
| T062 | GREEN | 2026-12-27 11:25 | `@e2e e2e/adjust.spec.ts -g 'keeps it simple for beginners'` | 1 passed, 0 failed |
| T066 | RED | 2026-12-27 11:27 | `@rust -p mau-phim-service --lib reads_a_suggestion` | 0 passed, 1 failed |
| T068 | RED | 2026-12-27 11:27 | `@rust -p mau-phim-service --lib odd_answers_are_made_safe` | 0 passed, 1 failed |
| T070 | RED | 2026-12-27 11:27 | `@rust -p mau-phim-service --test ai sends_only_what_was_agreed` | 0 passed, 1 failed |
| T072 | RED | 2026-12-27 11:27 | `@rust -p mau-phim-service --test ai ai_problems_are_explained` | 0 passed, 1 failed |
| T065 | RED | 2026-12-27 11:28 | `@e2e e2e/ai.spec.ts -g 'AI moves the sliders'` | 0 passed, 1 failed |
| T076 | RED | 2026-12-27 11:29 | `@e2e e2e/ai.spec.ts -g 'a late answer goes to its own photo'` | 0 passed, 1 failed |
| T074 | RED | 2026-12-27 11:31 | `@web src/ai-marks.test.ts -t 'marks what AI moved'` | 0 passed, 1 failed |
| T066 | GREEN | 2026-12-27 11:33 | `@rust -p mau-phim-service --lib reads_a_suggestion` | 1 passed, 0 failed |
| T068 | GREEN | 2026-12-27 11:33 | `@rust -p mau-phim-service --lib odd_answers_are_made_safe` | 1 passed, 0 failed |
| T070 | GREEN | 2026-12-27 11:34 | `@rust -p mau-phim-service --test ai sends_only_what_was_agreed` | 1 passed, 0 failed |
| T072 | GREEN | 2026-12-27 11:34 | `@rust -p mau-phim-service --test ai ai_problems_are_explained` | 1 passed, 0 failed |
| T074 | GREEN | 2026-12-27 11:34 | `@web src/ai-marks.test.ts -t 'marks what AI moved'` | 1 passed, 0 failed |
| T065 | GREEN | 2026-12-27 11:34 | `@e2e e2e/ai.spec.ts -g 'AI moves the sliders'` | 1 passed, 0 failed |
| T076 | GREEN | 2026-12-27 11:35 | `@e2e e2e/ai.spec.ts -g 'a late answer goes to its own photo'` | 1 passed, 0 failed |
| T079 | RED | 2026-12-27 11:36 | `@rust -p mau-phim-service --test batch applies_to_selected_photos` | 0 passed, 1 failed |
| T081 | RED | 2026-12-27 11:36 | `@rust -p mau-phim-service --test batch export_can_be_stopped` | 0 passed, 1 failed |
| T083 | RED | 2026-12-27 11:36 | `@rust -p mau-phim-service --test batch one_bad_photo_does_not_stop_the_rest` | 0 passed, 1 failed |
| T078 | RED | 2026-12-27 11:37 | `@e2e e2e/batch.spec.ts -g 'edits a whole set'` | 0 passed, 1 failed |
| T079 | GREEN | 2026-12-27 11:38 | `@rust -p mau-phim-service --test batch applies_to_selected_photos` | 1 passed, 0 failed |
| T081 | GREEN | 2026-12-27 11:38 | `@rust -p mau-phim-service --test batch export_can_be_stopped` | 1 passed, 0 failed |
| T083 | GREEN | 2026-12-27 11:38 | `@rust -p mau-phim-service --test batch one_bad_photo_does_not_stop_the_rest` | 1 passed, 0 failed |
| T078 | GREEN | 2026-12-27 11:39 | `@e2e e2e/batch.spec.ts -g 'edits a whole set'` | 1 passed, 0 failed |
