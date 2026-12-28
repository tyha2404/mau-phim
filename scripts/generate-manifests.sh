#!/usr/bin/env bash
# Sinh Homebrew Cask manifest từ dist/SHA256SUMS.
# Dùng: scripts/generate-manifests.sh [version]
set -euo pipefail

cd "$(dirname "$0")/.."
ROOT=$PWD
VERSION=${1:-$(sed -n 's/^version = "\(.*\)"/\1/p' crates/app/Cargo.toml | head -1)}
VERSION=${VERSION#v}
DIST="$ROOT/dist"
SUMS="$DIST/SHA256SUMS"

if [ ! -f "$SUMS" ]; then
  echo "Thiếu $SUMS (cần chạy scripts/package-macos.sh trước)" >&2
  exit 1
fi

lookup_sha() {
  local pattern=$1
  awk -v pat="$pattern" '{ sub(/^[*]?([.]\/)?/, "", $2) } $2 ~ pat { print $1; exit }' "$SUMS"
}

MACOS_ARCH="universal"
MACOS_DMG_SHA=$(lookup_sha "^MauPhim-${VERSION}-macos-universal\\.dmg$")
DEPENDS_ON_ARCH=""

if [ -z "$MACOS_DMG_SHA" ]; then
  MACOS_ARCH="arm64"
  MACOS_DMG_SHA=$(lookup_sha "^MauPhim-${VERSION}-macos-arm64\\.dmg$")
  DEPENDS_ON_ARCH="depends_on arch: :arm64"
fi

OUT="$DIST/manifests"
mkdir -p "$OUT/homebrew/Casks"

if [ -n "$MACOS_DMG_SHA" ]; then
  sed -e "s/@VERSION@/$VERSION/g" \
      -e "s/@MACOS_DMG_SHA256@/$MACOS_DMG_SHA/g" \
      -e "s/@MACOS_ARCH@/$MACOS_ARCH/g" \
      -e "s/  @DEPENDS_ON_ARCH@/${DEPENDS_ON_ARCH:+  $DEPENDS_ON_ARCH}/g" \
      packaging/homebrew/mau-phim.rb.tmpl \
    | awk '!(NF == 0 && prev_empty) { print } { prev_empty = (NF == 0) }' \
    > "$OUT/homebrew/Casks/mau-phim.rb"
  echo "Đã sinh $OUT/homebrew/Casks/mau-phim.rb ($MACOS_ARCH)"
else
  echo "Bỏ qua Homebrew Cask (không tìm thấy mã kiểm tra DMG cho bản $VERSION)"
fi
