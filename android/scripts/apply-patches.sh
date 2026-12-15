#!/bin/bash
# Mengambil engine yang dikunci, menerapkan android/patches/<nama>.patch (patch Android upstream),
# lalu android/patches/pad6/<nama>/*.patch (perubahan untuk Snapdragon 870 / Adreno 650) sesuai
# urutan nama. Aman dijalankan ulang.
set -euo pipefail
ROOT=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)
"$ROOT/android/scripts/fetch-engines.sh"
for name in qemu reims-vgpu metal2vulkan; do
  patches=("$ROOT/android/patches/$name.patch")
  for p in "$ROOT/android/patches/pad6/$name"/*.patch; do [ -f "$p" ] && patches+=("$p"); done
  stamp=$(cat "${patches[@]}" | sha256sum | cut -d' ' -f1)
  mark=$ROOT/$name/.git/vphone-patched
  if [ "$(cat "$mark" 2>/dev/null || true)" = "$stamp" ]; then
    echo "$name: patch sudah terpasang"
    continue
  fi
  git -C "$ROOT/$name" reset -q --hard HEAD
  git -C "$ROOT/$name" clean -qfd
  for p in "${patches[@]}"; do
    git -C "$ROOT/$name" apply --binary --whitespace=nowarn "$p"
    echo "$name: $(basename "$p")"
  done
  echo "$stamp" > "$mark"
done
