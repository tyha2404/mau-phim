#!/usr/bin/env bash
# Đóng gói app vào dist/Màu Phim.app, ký tạm (ad-hoc) để macOS cho hiện thông báo.
# Dùng: scripts/package-macos.sh [--no-build]
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PATH"

VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' crates/app/Cargo.toml | head -1)
[ "${1:-}" = "--no-build" ] || cargo build --release -p mau-phim-app

APP="dist/Màu Phim.app"
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp target/release/mau-phim "$APP/Contents/MacOS/mau-phim"
sed "s/@VERSION@/$VERSION/g" packaging/macos/Info.plist > "$APP/Contents/Info.plist"
cp packaging/macos/MauPhim.icns "$APP/Contents/Resources/"
cp crates/app/assets/fonts/OFL.txt "$APP/Contents/Resources/Archivo-OFL.txt"
cp LICENSE THIRD_PARTY_LICENSES.txt "$APP/Contents/Resources/"
codesign --force --sign - "$APP"
codesign --verify --strict "$APP"
echo "Đã đóng gói $APP ($VERSION)"
