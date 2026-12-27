#!/usr/bin/env bash
# Tải ảnh RAW mẫu của Canon EOS M3 (CC0, raw.pixls.us) cho test, và tách JPEG máy ảnh lưu trong đó.
set -euo pipefail
cd "$(dirname "$0")/.."
mkdir -p samples
sum=6f12a02a21f64b284328ee6d3b2d1bab4439720cad2e881adf3da72592128b11
check() { echo "$sum  samples/m3.CR2" | shasum -a 256 -c - >/dev/null 2>&1; }
if ! check; then
  curl -fL --retry 2 -o samples/m3.CR2.part \
    "https://raw.pixls.us/getfile.php/1002/nice/Canon%20-%20EOS%20M3%20-%20RAW%20(3:2).CR2"
  mv samples/m3.CR2.part samples/m3.CR2
  check || { echo "samples/m3.CR2 sai checksum" >&2; exit 1; }
fi
# IFD0 của CR2 trỏ tới một JPEG đủ độ phân giải: thẻ 0x0111 (vị trí) và 0x0117 (độ dài).
python3 - <<'PY'
import struct
data = open("samples/m3.CR2", "rb").read()
start = struct.unpack_from("<I", data, 4)[0]
tags = {}
for i in range(struct.unpack_from("<H", data, start)[0]):
    tag, kind, count, value = struct.unpack_from("<HHII", data, start + 2 + 12 * i)
    tags[tag] = value
jpeg = data[tags[0x0111]:tags[0x0111] + tags[0x0117]]
assert jpeg[:2] == b"\xff\xd8", "không tìm thấy JPEG trong CR2"
open("samples/m3.jpg", "wb").write(jpeg)
PY
ls -l samples/m3.CR2 samples/m3.jpg
