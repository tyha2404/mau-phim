# Security

## Reporting a vulnerability

Please report it privately with [GitHub's private vulnerability reporting](https://github.com/tyha2404/mau-phim/security/advisories/new), not in a public issue. Include the version, your macOS version and the steps to reproduce it. Do not send private photos.

Fixes go into the latest version; older versions are not patched.

## How Màu Phim handles your data

- **Photos** are only read. Edits are written to a `.mauphim` folder next to them, and exports to the folder you choose.
- **Location and camera data.** Exported files keep the date, camera and lens settings of the original. The copy sent to AI has none of this.
- **Network.** The app itself connects to nothing. When you ask AI for help it runs the `claude` program on your Mac, which sends Anthropic a shrunken copy of the photo, your reference photo if any, and what you typed. It asks for consent before the first time.
- **Accounts.** The app stores no password or key. Signing in is handled by Claude Code.
- **Files from others.** Photos are parsed by the `rawler` and `image` libraries. A crash or worse on a crafted file is a security problem: please report it.
