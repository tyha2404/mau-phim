# TDD log

Written by `scripts/tdd`; do not edit by hand.

| Task | Step | Time (UTC) | Command | Result |
|---|---|---|---|---|
| T001 | RED | 2027-01-02 08:39 | `@app marks_the_picked_photos` | 0 passed, 1 failed |
| T001 | GREEN | 2027-01-02 08:39 | `@app marks_the_picked_photos` | 1 passed, 0 failed |
| T003 | RED | 2027-01-02 08:39 | `@app a_group_mark_can_be_undone` | 0 passed, 1 failed |
| T003 | GREEN | 2027-01-02 08:41 | `@app a_group_mark_can_be_undone` | 1 passed, 0 failed |
| T005 | RED | 2027-01-02 08:41 | `@app trashes_the_picked_photos` | 0 passed, 1 failed |
| T005 | GREEN | 2027-01-02 08:42 | `@app trashes_the_picked_photos` | 1 passed, 0 failed |
| T007 | RED | 2027-01-02 08:42 | `@app delete_asks_for_the_open_photo` | 0 passed, 1 failed |
| T009 | RED | 2027-01-02 08:42 | `@app what_cannot_be_trashed_stays` | 0 passed, 1 failed |
| T007 | GREEN | 2027-01-02 08:43 | `@app delete_asks_for_the_open_photo` | 1 passed, 0 failed |
| T009 | GREEN | 2027-01-02 08:43 | `@app what_cannot_be_trashed_stays` | 1 passed, 0 failed |
| T011 | RED | 2027-01-02 08:43 | `@app rejects_the_softer_and_blurry` | 0 passed, 1 failed |
| T011 | GREEN | 2027-01-02 08:44 | `@app rejects_the_softer_and_blurry` | 1 passed, 0 failed |
| T013 | RED | 2027-01-02 08:44 | `@app a_series_left_with_nothing_is_said` | 0 passed, 1 failed |
| T013 | GREEN | 2027-01-02 08:45 | `@app a_series_left_with_nothing_is_said` | 1 passed, 0 failed |
| T016 | RED | 2027-01-02 08:46 | `@rust -p mau-phim-core seen_photos_are_kept_safely` | 0 passed, 1 failed |
| T016 | GREEN | 2027-01-02 08:47 | `@rust -p mau-phim-core seen_photos_are_kept_safely` | 1 passed, 0 failed |
| T018 | RED | 2027-01-02 08:47 | `@rust -p mau-phim-service surveys_only_what_is_new` | 0 passed, 1 failed |
| T018 | GREEN | 2027-01-02 08:48 | `@rust -p mau-phim-service surveys_only_what_is_new` | 1 passed, 0 failed |
| T015 | RED | 2027-01-02 08:48 | `@app verdicts_come_back` | 0 passed, 1 failed |
| T020 | RED | 2027-01-02 08:48 | `@app offers_to_look_at_the_rest` | 0 passed, 1 failed |
| T015 | GREEN | 2027-01-02 08:49 | `@app verdicts_come_back` | 1 passed, 0 failed |
| T020 | GREEN | 2027-01-02 08:49 | `@app offers_to_look_at_the_rest` | 1 passed, 0 failed |
| T023 | RED | 2027-01-02 08:55 | `@app an_odd_shot_does_not_split` | 0 passed, 1 failed |
| T024 | RED | 2027-01-02 08:55 | `@rust -p mau-phim-core groups_survive_a_nudge` | 0 passed, 1 failed |
| T024 | GREEN | 2027-01-02 08:55 | `@rust -p mau-phim-core groups_survive_a_nudge` | 1 passed, 0 failed |
| T023 | GREEN | 2027-01-02 08:56 | `@app an_odd_shot_does_not_split` | 1 passed, 0 failed |
| T028 | RED | 2027-01-02 08:57 | `@rust -p mau-phim-core reads_where_the_camera_focused` | 0 passed, 1 failed |
| T027 | RED | 2027-01-02 08:57 | `@app the_subject_beats_the_background` | 0 passed, 1 failed |
| T028 | GREEN | 2027-01-02 08:58 | `@rust -p mau-phim-core reads_where_the_camera_focused` | 1 passed, 0 failed |
| T030 | RED | 2027-01-02 09:00 | `@rust -p mau-phim-core a_series_is_judged_where_it_focused` | 0 passed, 1 failed |
| T027 | GREEN | 2027-01-02 09:01 | `@app the_subject_beats_the_background` | 1 passed, 0 failed |
| T030 | RED | 2027-01-02 09:01 | `@rust -p mau-phim-core a_series_is_judged_where_it_focused` | 0 passed, 1 failed |
| T030 | GREEN | 2027-01-02 09:02 | `@rust -p mau-phim-core a_series_is_judged_where_it_focused` | 1 passed, 0 failed |
| T036 | RED | 2027-01-02 09:07 | `@rust -p mau-phim-core a_tiny_focus_area_is_widened` | 0 passed, 1 failed |
| T036 | GREEN | 2027-01-02 09:08 | `@rust -p mau-phim-core a_tiny_focus_area_is_widened` | 1 passed, 0 failed |
| T036 | GREEN | 2027-01-02 09:33 | `@rust -p mau-phim-core a_tiny_focus_area_is_widened` | 1 passed, 0 failed |
| T037 | RED | 2027-01-02 09:34 | `@rust -p mau-phim-core shots_focused_on_the_same_spot` | 0 passed, 1 failed |
| T036 | RED | 2027-01-02 09:34 | `@rust -p mau-phim-core a_tiny_focus_area_is_widened` | 0 passed, 1 failed |
| T036 | GREEN | 2027-01-02 09:34 | `@rust -p mau-phim-core a_tiny_focus_area_is_widened` | 1 passed, 0 failed |
| T037 | GREEN | 2027-01-02 09:34 | `@rust -p mau-phim-core shots_focused_on_the_same_spot` | 1 passed, 0 failed |
| T030 | GREEN | 2027-01-02 09:34 | `@rust -p mau-phim-core a_series_is_judged_where_it_focused` | 1 passed, 0 failed |
| T037 | GREEN | 2027-01-02 09:59 | `@rust -p mau-phim-core shots_focused_on_the_same_spot` | 1 passed, 0 failed |
| T039 | RED | 2027-01-02 09:59 | `@rust -p mau-phim-core a_sharp_focus_area_is_not_called_blurry` | 0 passed, 1 failed |
| T039 | GREEN | 2027-01-02 09:59 | `@rust -p mau-phim-core a_sharp_focus_area_is_not_called_blurry` | 1 passed, 0 failed |
