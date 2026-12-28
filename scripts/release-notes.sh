#!/usr/bin/env bash
# In ghi chú phát hành: phần của phiên bản này trong CHANGELOG.md, và hướng dẫn cài đặt.
# Dùng: scripts/release-notes.sh 0.3.1
set -euo pipefail
cd "$(dirname "$0")/.."
notes=$(awk -v head="## $1 " 'index($0, head) == 1 { on = 1; next } /^## / { on = 0 } on' CHANGELOG.md)
[ -n "$notes" ] || { echo "CHANGELOG.md không có phần $1" >&2; exit 1; }
cat <<NOTES
$notes

What the app does: [README](https://github.com/tyha2404/mau-phim#readme). Earlier changes: [CHANGELOG](https://github.com/tyha2404/mau-phim/blob/main/CHANGELOG.md).

## Install

Quick install on macOS (Apple silicon, macOS 12 or later):

\`\`\`sh
curl -fsSL https://raw.githubusercontent.com/tyha2404/mau-phim/main/scripts/install.sh | sh
\`\`\`

Or open the \`.dmg\` (or unzip the \`.zip\`) attached below and move **Màu Phim.app** to \`/Applications\`.

> **macOS:** if the app is blocked as coming from an unidentified developer, run \`xattr -cr "/Applications/Màu Phim.app"\` once (or choose **System Settings → Privacy & Security → Open Anyway**).
NOTES
