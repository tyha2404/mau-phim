#!/usr/bin/env bash
# In ghi chú phát hành: phần của phiên bản này trong CHANGELOG.md, và cách mở app chưa có chữ ký Apple.
# Dùng: scripts/release-notes.sh 0.3.1
set -euo pipefail
cd "$(dirname "$0")/.."
notes=$(awk -v head="## $1 " 'index($0, head) == 1 { on = 1; next } /^## / { on = 0 } on' CHANGELOG.md)
[ -n "$notes" ] || { echo "CHANGELOG.md không có phần $1" >&2; exit 1; }
cat <<NOTES
$notes

What the app does: [README](https://github.com/tyha2404/mau-phim#readme). Earlier changes: [CHANGELOG](https://github.com/tyha2404/mau-phim/blob/main/CHANGELOG.md).

## Install

For Macs with Apple silicon, macOS 12 or later. Unzip and move the app to \`/Applications\`.

The app is not signed with an Apple Developer ID yet, so macOS blocks it the first time. Open it once, then choose **System Settings → Privacy & Security → Open Anyway**.
NOTES
