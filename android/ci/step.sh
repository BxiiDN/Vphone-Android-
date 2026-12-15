#!/bin/bash
# Menjalankan satu langkah CI dan menyimpan keluarannya di $CI_LOGS/<nama>.log.
#   android/ci/step.sh <nama> <perintah...>
set -uo pipefail
name=$1; shift
mkdir -p "$CI_LOGS"
echo "\$ $*" > "$CI_LOGS/$name.log"
started=$SECONDS
"$@" 2>&1 | tee -a "$CI_LOGS/$name.log"
code=${PIPESTATUS[0]}
echo "== $name: kode $code, $((SECONDS - started)) detik" | tee -a "$CI_LOGS/$name.log"
exit "$code"
