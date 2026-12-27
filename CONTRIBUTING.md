# Contributing to Màu Phim

Bug reports, ideas and pull requests are welcome, in English or Vietnamese. For a large change, open an issue first so we can agree on the approach.

## Set up

You need macOS 12 or later, [Rust](https://rustup.rs) and the Xcode Command Line Tools. The Rust version is pinned in `rust-toolchain.toml`.

```sh
scripts/fetch-sample.sh      # the CC0 test photo, about 40 MB
cargo run -p mau-phim-app
```

| Crate | Holds |
|---|---|
| `crates/core` | Reading photos, colour, looks, export. Knows nothing about the interface |
| `crates/service` | Everything the interface asks for: load, draw, save, export, call `claude` |
| `crates/app` | The [GPUI](https://github.com/zed-industries/zed) interface |

Code comments are in Vietnamese for now. You may write yours in English.

## How changes are made

Start with a test that fails, then write the code that makes it pass. For a bug, that test reproduces the bug. Larger features begin with a reviewed spec in `specs/`; [docs/sdd-tdd.md](docs/sdd-tdd.md) (in Vietnamese) describes the steps.

Two rules matter most:

- Never change a user's photo, and never overwrite edits made by a newer version of the app.
- The preview must match the exported file.

## Before you open a pull request

```sh
scripts/tdd gate --no-feature         # formatting, clippy and every test
scripts/third-party-licenses.py       # only after changing dependencies
```

Tests never call a real AI: they use `crates/app/tests/fake-claude.py`.

## RAW samples

To help support another camera, upload a RAW file to [raw.pixls.us](https://raw.pixls.us) under CC0 and link to it in an issue. Do not attach photos of people without their consent.

## License

By contributing you agree that your work is licensed under the [GNU AGPL 3.0](LICENSE). If you bring code from another project, name it in the pull request; its license must be compatible.
