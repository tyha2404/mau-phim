#!/usr/bin/env bash
# Đóng gói app macOS vào dist/:
#   Màu Phim.app
#   MauPhim-<version>-macos-<arch>.zip
#   MauPhim-<version>-macos-<arch>.dmg
#   SHA256SUMS
#
# Hỗ trợ ký Developer ID + notarize khi có biến môi trường APPLE_SIGNING_IDENTITY / APPLE_NOTARY_*,
# hoặc tự động ký tạm (ad-hoc) khi chạy cục bộ chưa có chứng chỉ Apple.
#
# Dùng: scripts/package-macos.sh [--no-build] [--universal] [--no-dmg]
set -euo pipefail

cd "$(dirname "$0")/.."
ROOT=$PWD
export PATH="$HOME/.cargo/bin:$PATH"

VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' crates/app/Cargo.toml | head -1)
CARGO=${CARGO:-cargo}
[ -x "$HOME/.cargo/bin/cargo" ] && CARGO=${CARGO_OVERRIDE:-$HOME/.cargo/bin/cargo}

NO_BUILD=0
UNIVERSAL=0
NO_DMG=0
for arg in "$@"; do
  case "$arg" in
    --no-build) NO_BUILD=1 ;;
    --universal) UNIVERSAL=1 ;;
    --no-dmg) NO_DMG=1 ;;
    --zip) ;; # giữ tương thích ngược với lệnh cũ
    *) echo "Tuỳ chọn không hợp lệ: $arg" >&2; exit 1 ;;
  esac
done

DIST="$ROOT/dist"
APP_BUNDLE="$DIST/Màu Phim.app"
APP="$APP_BUNDLE/Contents"
rm -rf "$APP_BUNDLE"
mkdir -p "$APP/MacOS" "$APP/Resources"

if [ "$UNIVERSAL" -eq 1 ]; then
  ARCH=universal
  if [ "$NO_BUILD" -eq 0 ]; then
    "$CARGO" build --release --target aarch64-apple-darwin -p mau-phim-app
    "$CARGO" build --release --target x86_64-apple-darwin -p mau-phim-app
  fi
  ARM_BIN="$ROOT/target/aarch64-apple-darwin/release/mau-phim"
  X64_BIN="$ROOT/target/x86_64-apple-darwin/release/mau-phim"
  [ -x "$ARM_BIN" ] || { echo "Thiếu $ARM_BIN" >&2; exit 1; }
  [ -x "$X64_BIN" ] || { echo "Thiếu $X64_BIN" >&2; exit 1; }
  lipo -create "$ARM_BIN" "$X64_BIN" -output "$APP/MacOS/mau-phim"
  if [ -n "${CI:-}" ]; then
    echo "Dung lượng đĩa trước khi dọn target/:"; df -h / "$ROOT" || true
    rm -rf "$ROOT/target"
    echo "Dung lượng đĩa sau khi dọn target/:"; df -h / "$ROOT" || true
  fi
else
  HOST_ARCH=$(uname -m)
  case "$HOST_ARCH" in
    arm64|aarch64) ARCH=arm64 ;;
    x86_64) ARCH=x86_64 ;;
    *) ARCH=$HOST_ARCH ;;
  esac
  if [ "$NO_BUILD" -eq 0 ]; then
    "$CARGO" build --release -p mau-phim-app
  fi
  BIN="$ROOT/target/release/mau-phim"
  [ -x "$BIN" ] || { echo "Thiếu $BIN (cần build trước)" >&2; exit 1; }
  cp "$BIN" "$APP/MacOS/mau-phim"
fi

chmod +x "$APP/MacOS/mau-phim"
sed "s/@VERSION@/$VERSION/g" packaging/macos/Info.plist > "$APP/Info.plist"

# Tạo lại MauPhim.icns từ icon.svg nếu có công cụ render, nếu không dùng sẵn file MauPhim.icns trong repo.
ICON_BUILT=0
if command -v iconutil >/dev/null && [ -f packaging/macos/icon.svg ]; then
  ICON_TMP=$(mktemp -d)
  ICONSET="$ICON_TMP/MauPhim.iconset"
  mkdir -p "$ICONSET"
  render_png() {
    local size=$1 out=$2
    if command -v rsvg-convert >/dev/null; then
      rsvg-convert -w "$size" -h "$size" packaging/macos/icon.svg -o "$out"
    elif command -v magick >/dev/null; then
      magick -background none packaging/macos/icon.svg -resize "${size}x${size}" "$out"
    else
      return 1
    fi
  }
  if render_png 1024 "$ICONSET/icon_512x512@2x.png"; then
    for pair in "16 16x16" "32 16x16@2x" "32 32x32" "64 32x32@2x" "128 128x128" "256 128x128@2x" "256 256x256" "512 256x256@2x" "512 512x512"; do
      set -- $pair
      sips -z "$1" "$1" "$ICONSET/icon_512x512@2x.png" --out "$ICONSET/icon_${2}.png" >/dev/null
    done
    if iconutil -c icns "$ICONSET" -o "$APP/Resources/MauPhim.icns"; then
      ICON_BUILT=1
    fi
  fi
  rm -rf "$ICON_TMP"
fi
if [ "$ICON_BUILT" -eq 0 ]; then
  cp packaging/macos/MauPhim.icns "$APP/Resources/MauPhim.icns"
fi

# Chép giấy phép trước khi ký để chữ ký bao phủ toàn bộ gói .app.
cp crates/app/assets/fonts/OFL.txt "$APP/Resources/Archivo-OFL.txt"
cp LICENSE THIRD_PARTY_LICENSES.txt "$APP/Resources/"

if [ -n "${APPLE_SIGNING_IDENTITY:-}" ]; then
  echo "Đang ký Màu Phim.app với chứng chỉ: $APPLE_SIGNING_IDENTITY"
  codesign --force --deep --options runtime --timestamp \
    --sign "$APPLE_SIGNING_IDENTITY" "$APP_BUNDLE"
  codesign --verify --deep --strict --verbose=2 "$APP_BUNDLE"
else
  codesign --force --sign - "$APP_BUNDLE"
  codesign --verify --strict "$APP_BUNDLE"
fi
echo "Đã đóng gói $APP_BUNDLE ($VERSION, $ARCH)"

ZIP_NAME="MauPhim-$VERSION-macos-$ARCH.zip"
rm -f "$DIST/$ZIP_NAME"
(cd "$DIST" && ditto -c -k --keepParent "Màu Phim.app" "$ZIP_NAME")
echo "Đã tạo $DIST/$ZIP_NAME"

NOTARIZED=0
if [ -n "${APPLE_SIGNING_IDENTITY:-}" ] \
  && [ -n "${APPLE_NOTARY_KEY_PATH:-}" ] \
  && [ -n "${APPLE_NOTARY_KEY_ID:-}" ] \
  && [ -n "${APPLE_NOTARY_ISSUER_ID:-}" ]; then
  echo "Đang notarize Màu Phim.app..."
  xcrun notarytool submit "$DIST/$ZIP_NAME" \
    --key "$APPLE_NOTARY_KEY_PATH" \
    --key-id "$APPLE_NOTARY_KEY_ID" \
    --issuer "$APPLE_NOTARY_ISSUER_ID" \
    --wait
  xcrun stapler staple "$APP_BUNDLE"
  rm -f "$DIST/$ZIP_NAME"
  (cd "$DIST" && ditto -c -k --keepParent "Màu Phim.app" "$ZIP_NAME")
  NOTARIZED=1
fi

ARTIFACTS=("$ZIP_NAME")

if [ "$NO_DMG" -eq 0 ] && command -v hdiutil >/dev/null; then
  DMG_NAME="MauPhim-$VERSION-macos-$ARCH.dmg"
  rm -f "$DIST/$DMG_NAME"
  [ -n "${CI:-}" ] && { echo "Dung lượng đĩa trước khi tạo DMG:"; df -h / "${TMPDIR:-/tmp}" || true; }
  DMG_STAGE=$(mktemp -d)
  cp -R "$APP_BUNDLE" "$DMG_STAGE/"
  ln -s /Applications "$DMG_STAGE/Applications"
  DMG_SIZE_MB=$(( $(du -sm "$DMG_STAGE" | cut -f1) * 13 / 10 + 50 ))
  DMG_OK=0
  for attempt in 1 2 3; do
    if hdiutil create -volname "Màu Phim" -srcfolder "$DMG_STAGE" -fs HFS+ \
        -size "${DMG_SIZE_MB}m" -ov -format UDZO "$DIST/$DMG_NAME" >/dev/null; then
      DMG_OK=1
      break
    fi
    echo "hdiutil create thất bại (lần $attempt, ${DMG_SIZE_MB}m); thử lại..." >&2
    sleep 5
  done
  rm -rf "$DMG_STAGE"
  [ "$DMG_OK" -eq 1 ] || { echo "Không tạo được $DMG_NAME" >&2; exit 1; }
  if [ -n "${APPLE_SIGNING_IDENTITY:-}" ]; then
    codesign --force --timestamp --sign "$APPLE_SIGNING_IDENTITY" "$DIST/$DMG_NAME"
  fi
  if [ "$NOTARIZED" -eq 1 ]; then
    echo "Đang notarize $DMG_NAME..."
    xcrun notarytool submit "$DIST/$DMG_NAME" \
      --key "$APPLE_NOTARY_KEY_PATH" \
      --key-id "$APPLE_NOTARY_KEY_ID" \
      --issuer "$APPLE_NOTARY_ISSUER_ID" \
      --wait
    xcrun stapler staple "$DIST/$DMG_NAME"
  fi
  ARTIFACTS+=("$DMG_NAME")
  echo "Đã tạo $DIST/$DMG_NAME"
fi

if command -v shasum >/dev/null; then
  (cd "$DIST" && shasum -a 256 "${ARTIFACTS[@]}" > SHA256SUMS)
  echo "Đã ghi mã kiểm tra tại $DIST/SHA256SUMS"
fi
