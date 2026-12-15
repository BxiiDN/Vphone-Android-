#!/usr/bin/env bash
# Host test of the import thread patch 0010 gives Turnip (android/mesa/tests/userptr_thread_test.c),
# against the rule of KGSL of Linux 4.19. Takes the header from the patch itself: nothing fetched.
set -euo pipefail

REPO=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)
OUT=$REPO/android/build/tmp/userptr-test
mkdir -p "$OUT"
rm -rf "$OUT/src"
mkdir "$OUT/src"
(cd "$OUT/src" && git init -q && git apply --include='*/tu_kgsl_userptr.h' "$REPO"/android/patches/mesa/0010-*.patch)
for sanitize in "" -fsanitize=thread; do
    # shellcheck disable=SC2086
    ${CC:-cc} -std=gnu11 -O1 -g -Wall -Wextra -Werror $sanitize -I"$OUT/src/src/freedreno/vulkan" \
        -o "$OUT/userptr_thread_test" "$REPO/android/mesa/tests/userptr_thread_test.c" -lpthread
    "$OUT/userptr_thread_test"
done
