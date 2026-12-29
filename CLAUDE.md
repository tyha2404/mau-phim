# Màu Phim

App GPUI mã nguồn mở (AGPL-3.0) chỉnh ảnh RAW/JPEG cho người mới học chỉnh ảnh. Chú thích trong code bằng tiếng Việt.

Mọi câu người dùng thấy được viết bằng cả tiếng Việt và tiếng Anh ngay tại chỗ: `tr("…", "…")`, hoặc `say!`/`both` khi câu đó được giữ lại (thông báo, lỗi). Test `every_text_has_two_languages` bắt câu bị thiếu.

- `crates/core`: đọc ảnh, thông số, màu phim, xuất file. Không biết gì về giao diện.
- `crates/service`: mọi việc giao diện nhờ (đọc, dựng, lưu, xuất ảnh), và gọi `claude` (`ai.rs`).
- `crates/app`: giao diện GPUI (`gpui-kit`). `workspace.rs` giữ trạng thái; `commands.rs` là nguồn duy nhất của mọi phím tắt. Việc nặng chạy bằng `work`, việc chờ lâu bằng `work_apart`.
- E2e là các file `*_ui_tests.rs`: mở cửa sổ test của GPUI, bấm và gõ như người dùng. Chúng dùng `crates/app/tests/fake-claude.py`; test không bao giờ gọi AI thật.
- `samples/` không lên git. Ngoài `m3.*` và `bang-mau*`, đó là ảnh riêng của người dùng: không sửa, xoá hay gửi đi đâu.
- Bản xem trước phải khớp ảnh xuất: áp màu ở cỡ đầy đủ rồi mới thu nhỏ. Chỉ bản nháp khi đang kéo thanh được làm ngược lại.
- Không bao giờ ghi đè ảnh, hay bản chỉnh của phiên bản app mới hơn.

<!-- sdd-tdd:start -->
## Workflow: spec first, test first

New features and changes to what the user sees go through Spec Kit, with TDD inside it (`docs/sdd-tdd.md`):
`/speckit-specify` → `/speckit-plan` → `/speckit-tasks` → `/speckit-analyze` → `/speckit-implement` →
`/speckit-converge`. Wait for the user's review after the spec, the plan and the tasks.
`.specify/memory/constitution.md` holds the principles.

```sh
scripts/tdd suites                        # the test suites of this project (.specify/tdd.json)
scripts/tdd red   T004 [@suite] <test>    # the new test must fail (recorded in specs/<feature>/tdd.md)
scripts/tdd green T004 [@suite] <test>    # the same test must pass
scripts/tdd gate                          # red and green for every test task, linters, every suite
scripts/tdd gate --no-feature             # the same without a feature: bug fixes, refactoring, CI
scripts/tdd mutate [--since main] [@suite]  # breaks the changed lines one by one: does a test notice?
```

A feature needs unit, integration and e2e tests, unless `plan.md` gives a reason (`scripts/tdd check` enforces this).

A bug fix needs no spec: write a test that reproduces the bug, record it with `scripts/tdd red BUG-12 [@suite] <test>`, fix the
bug, then record `green` with the same id and arguments. The id is the ticket's, or a short name such as `BUG-empty-cart`. Docs,
packaging and pure styling are done directly.

The `speckit-*` skills, `scripts/tdd` and `.specify/` (except `memory/`, `project/` and `tdd.json`) are installed by `sdd-tdd`. Do
not edit them by hand: rules of this project for a step or template go into `.specify/project/`, then run `sdd-tdd init` again.
<!-- sdd-tdd:end -->

<!-- den-vang:start -->
## Desktop App Standard (den-vang)

When building or changing a desktop app in this repository, read `.den-vang/standard/index.md` first and follow the rules in `.den-vang/standard/`.

- New app: use the `den-vang-new-app` skill.
- New or changed page: use the `den-vang-new-page` skill.
- Code review: use the `den-vang-review` skill.
- Before finishing any change, run `scripts/den-vang check`.
<!-- den-vang:end -->
