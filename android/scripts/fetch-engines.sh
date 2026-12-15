#!/bin/bash
# Mengambil tiga engine (qemu, reims-vgpu, metal2vulkan) pada commit yang dikunci di
# android/engines.lock. Aman dijalankan ulang.
#
# Upstream memakai submodule git. Repositori ini berformat SHA-256, yang tidak dapat menyimpan
# gitlink ke repositori SHA-1, jadi kuncinya disimpan sebagai berkas biasa.
set -euo pipefail
ROOT=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)
while read -r name url commit; do
  case "$name" in ''|'#'*) continue ;; esac
  dir=$ROOT/$name
  if [ "$(git -C "$dir" rev-parse HEAD 2>/dev/null || true)" = "$commit" ] && [ -d "$dir/.git" ]; then
    echo "$name: $commit (sudah ada)"
    continue
  fi
  rm -rf "$dir"
  git init -q --object-format=sha1 "$dir"
  git -C "$dir" remote add origin "$url"
  git -C "$dir" fetch -q --depth 1 origin "$commit"
  git -C "$dir" -c advice.detachedHead=false checkout -q FETCH_HEAD
  echo "$name: $commit"
done < "$ROOT/android/engines.lock"
git -C "$ROOT/qemu" submodule update -q --init --depth 1 util/mlib
