#!/usr/bin/env sh
# Cài MauPhim vào /Applications (hoặc ~/Applications nếu không có quyền ghi).
# - Cài từ bản phát hành trên GitHub:
#     curl -fsSL https://raw.githubusercontent.com/tyha2404/mau-phim/main/scripts/install.sh | sh
# - Cài từ bản vừa đóng gói trên máy:
#     scripts/install.sh --local [--build]
set -eu

REPO="${MAU_PHIM_REPO:-tyha2404/mau-phim}"
VERSION="${MAU_PHIM_VERSION:-latest}"

LOCAL=0
FORCE_BUILD=0
for arg in "$@"; do
  case "$arg" in
    --local) LOCAL=1 ;;
    --build) LOCAL=1; FORCE_BUILD=1 ;;
    *) echo "Tuỳ chọn không hợp lệ: $arg" >&2; exit 1 ;;
  esac
done

OS="$(uname -s | tr '[:upper:]' '[:lower:]')"
if [ "$OS" != "darwin" ]; then
  echo "mau-phim: chỉ hỗ trợ macOS (macOS 12 trở lên)." >&2
  exit 1
fi

ARCH="$(uname -m)"
case "$ARCH" in
  arm64|aarch64) MAC_ARCH="arm64" ;;
  x86_64|amd64) MAC_ARCH="x86_64" ;;
  *) echo "Kiến trúc không hỗ trợ: $ARCH" >&2; exit 1 ;;
esac

if [ -n "${MAU_PHIM_APP_DIR:-}" ]; then
  APP_DIR="$MAU_PHIM_APP_DIR"
elif [ -w /Applications ]; then
  APP_DIR="/Applications"
else
  APP_DIR="$HOME/Applications"
fi

install_bundle() {
  src_app="$1"
  mkdir -p "$APP_DIR"
  # Bản cũ mang tên "Màu Phim.app": gỡ để máy không có hai app.
  rm -rf "$APP_DIR/Màu Phim.app" "$APP_DIR/MauPhim.app"
  ditto "$src_app" "$APP_DIR/MauPhim.app"
  xattr -cr "$APP_DIR/MauPhim.app" 2>/dev/null || true
  echo "Đã cài MauPhim.app vào $APP_DIR/MauPhim.app"
}

if [ "$LOCAL" -eq 1 ]; then
  SCRIPT_DIR="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"
  ROOT="$(CDPATH= cd -- "$SCRIPT_DIR/.." && pwd)"
  if [ "$FORCE_BUILD" -eq 1 ] || [ ! -d "$ROOT/dist/MauPhim.app" ]; then
    "$ROOT/scripts/package-macos.sh"
  fi
  install_bundle "$ROOT/dist/MauPhim.app"
  exit 0
fi

if [ "$VERSION" = "latest" ]; then
  TAG="$(curl -fsSLI -o /dev/null -w '%{url_effective}' "https://github.com/$REPO/releases/latest" 2>/dev/null | sed 's#.*/##' || true)"
  case "$TAG" in
    v*) VERSION="$TAG" ;;
    *)
      echo "mau-phim: chưa có bản phát hành công khai tại https://github.com/$REPO/releases." >&2
      echo "Bạn có thể tự đóng gói và cài từ mã nguồn: git clone https://github.com/$REPO.git && cd mau-phim && scripts/install.sh --local" >&2
      exit 1
      ;;
  esac
fi
VER="${VERSION#v}"
BASE_URL="https://github.com/$REPO/releases/download/v${VER}"

TMP_DIR="$(mktemp -d)"
trap 'rm -rf "$TMP_DIR"' EXIT

# verify <file> <asset name>: bản tải về phải khớp SHA256SUMS của bản phát hành.
verify() {
  curl -fsSL "$BASE_URL/SHA256SUMS" -o "$TMP_DIR/SHA256SUMS" || {
    echo "mau-phim: không tải được SHA256SUMS; chưa cài gì vào máy." >&2
    exit 1
  }
  EXPECTED="$(awk -v name="$2" '{ sub(/^[*]?([.]\/)?/, "", $2) } $2 == name { print $1; exit }' "$TMP_DIR/SHA256SUMS")"
  if command -v sha256sum >/dev/null 2>&1; then
    ACTUAL="$(sha256sum "$1" | cut -d' ' -f1)"
  else
    ACTUAL="$(shasum -a 256 "$1" | cut -d' ' -f1)"
  fi
  if [ -z "$EXPECTED" ] || [ "$EXPECTED" != "$ACTUAL" ]; then
    echo "mau-phim: mã kiểm tra của $2 không khớp SHA256SUMS; chưa cài gì vào máy." >&2
    exit 1
  fi
}

URL="${BASE_URL}/MauPhim-${VER}-macos-universal.zip"
if ! curl -fsSL "$URL" -o "$TMP_DIR/mau-phim.zip" 2>/dev/null; then
  URL="${BASE_URL}/MauPhim-${VER}-macos-${MAC_ARCH}.zip"
  echo "Đang tải MauPhim từ $URL..."
  if ! curl -fsSL "$URL" -o "$TMP_DIR/mau-phim.zip"; then
    echo "mau-phim: không tìm thấy gói cài sẵn cho kiến trúc ${MAC_ARCH} ở bản v${VER}." >&2
    exit 1
  fi
else
  echo "Đã tải MauPhim từ $URL"
fi

verify "$TMP_DIR/mau-phim.zip" "${URL##*/}"
ditto -x -k "$TMP_DIR/mau-phim.zip" "$TMP_DIR/app"
# Bản phát hành đến 0.5.0 còn gói app dưới tên cũ.
BUNDLE="$TMP_DIR/app/MauPhim.app"
[ -d "$BUNDLE" ] || BUNDLE="$TMP_DIR/app/Màu Phim.app"
install_bundle "$BUNDLE"
