# TDD log

Written by `scripts/tdd`; do not edit by hand.

| Task | Step | Time (UTC) | Command | Result |
|---|---|---|---|---|
| T029 | RED | 2027-01-02 12:44 | `@app new_controls_sit` | 0 passed, 1 failed |
| T029 | GREEN | 2027-01-02 12:45 | `@app new_controls_sit` | 1 passed, 0 failed |
| T001 | RED | 2027-01-02 12:47 | `@rust -p mau-phim-core measures_light_and_colour` | 0 passed, 1 failed |
| T001 | GREEN | 2027-01-02 12:47 | `@rust -p mau-phim-core measures_light_and_colour` | 1 passed, 0 failed |
| T003 | RED | 2027-01-02 12:48 | `@rust -p mau-phim-service --lib reads_the_whole_toolbox` | 0 passed, 1 failed |
| T003 | GREEN | 2027-01-02 12:48 | `@rust -p mau-phim-service --lib reads_the_whole_toolbox` | 1 passed, 0 failed |
| T005 | RED | 2027-01-02 12:49 | `@rust -p mau-phim-service --test ai looks_at_its_own_work` | 0 passed, 1 failed |
| T006 | RED | 2027-01-02 12:49 | `@rust -p mau-phim-service --test ai review_trouble_and_stop` | 0 passed, 1 failed |
| T012 | RED | 2027-01-02 12:49 | `@rust -p mau-phim-service --test ai searches_only_when_asked_in_words` | 0 passed, 1 failed |
| T005 | GREEN | 2027-01-02 12:51 | `@rust -p mau-phim-service --test ai looks_at_its_own_work` | 1 passed, 0 failed |
| T006 | GREEN | 2027-01-02 12:51 | `@rust -p mau-phim-service --test ai review_trouble_and_stop` | 1 passed, 0 failed |
| T012 | GREEN | 2027-01-02 12:51 | `@rust -p mau-phim-service --test ai searches_only_when_asked_in_words` | 1 passed, 0 failed |
| T008 | RED | 2027-01-02 12:56 | `@app ai_shows_its_work` | 0 passed, 1 failed |
| T010 | RED | 2027-01-02 12:56 | `@app ai_adjusts_what_is_there` | 0 passed, 1 failed |
| T014 | RED | 2027-01-02 12:56 | `@app asks_again_before_sending_more` | 0 passed, 1 failed |
| T008 | GREEN | 2027-01-02 12:57 | `@app ai_shows_its_work` | 1 passed, 0 failed |
| T010 | GREEN | 2027-01-02 12:57 | `@app ai_adjusts_what_is_there` | 1 passed, 0 failed |
| T014 | GREEN | 2027-01-02 12:57 | `@app asks_again_before_sending_more` | 1 passed, 0 failed |
