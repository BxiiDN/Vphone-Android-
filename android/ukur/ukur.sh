#!/bin/bash
# Ukur memori patch kernelcache. Firmware diambil dari server Apple, dipakai di runner ini saja,
# lalu dihapus: tidak diunggah, tidak di-cache, tidak masuk log.
set -euo pipefail
root=$(cd "$(dirname "$0")/../.." && pwd); export PATH=$HOME/swift/usr/bin:$PATH
src=$root/cpu-tree/vphone-cli; fw=$(mktemp -d); trap 'rm -rf "$fw"' EXIT
[ -d "$src" ] || git clone -q --depth 1 --branch 2.14.2 https://github.com/Lakr233/vphone-cli.git "$src"
cd "$root/linux-create"; mkdir -p Shims/libarchive/lib
ln -sfn "$(pkg-config --variable=libdir libarchive)/libarchive.so.13" Shims/libarchive/lib/libarchive.so
cp Package.swift Package.asli
bangun() {
cp Package.asli Package.swift
VPHONE_CLI=$src ./sync-sources.sh >/dev/null
mkdir -p Sources/ukur; cp "$root/android/ukur/main.swift" Sources/ukur/
python3 - <<'PY'
s = open("Package.swift").read()
# Hanya patcher-nya: modul restore butuh libimobiledevice yang tidak ada di Ubuntu 24.04.
import re
for name in ("vphone-cli", "MobileRecoveryCore", "MobileRestoreCore", "VPhoneRestore"):
    i = re.search(r'\n        \.(executableTarget|target)\(name: "%s"' % name, s).start()
    j = s.index("\n        .", i + 5)
    depth = 0; k = s.index("(", i)
    while True:
        depth += {"(": 1, ")": -1}.get(s[k], 0); k += 1
        if depth == 0: break
    s = s[:i] + s[k + 1:]
i = s.rindex("    ]\n)")
s = s[:i] + '        .executableTarget(name: "ukur", dependencies: ["VPhonePatchKit", "FirmwarePatcher"], path: "Sources/ukur", swiftSettings: swift6),\n' + s[i:]
open("Package.swift", "w").write(s)
PY
swift build -c release --product ukur 2>&1 | grep -vE '^\[[0-9]+/|warning:|note:|^ *[0-9]* *\||^$' | tail -60
cp "$(swift build -c release --product ukur --show-bin-path)/ukur" "$fw/ukur-$1"
}
mv edits/VPhonePatchKit.txt "$fw/edit"; bangun lama
mv "$fw/edit" edits/VPhonePatchKit.txt; bangun baru
pip3 install -q --break-system-packages remotezip
python3 - "$fw" <<'PY'
import shutil, sys
from remotezip import RemoteZip
u = "https://updates.cdn-apple.com/private-cloud-compute/c0ecdb4b310cf5239ab2b248dd3098eec297dc5aa3bbe6ada27273262b0b8b64"
with RemoteZip(u) as z:
    n = [x for x in z.namelist() if x.endswith("kernelcache.research.vphone600")]
    print("kernel:", n)
    with z.open(n[0]) as a, open(sys.argv[1] + "/kernelcache", "wb") as b: shutil.copyfileobj(a, b)
PY
presets=$(dirname "$(grep -rl --include=*.plist '>standard<' "$src" | head -1)"); echo "preset: $presets"
for v in lama baru; do
  mkdir "$fw/$v"; cp "$fw/kernelcache" "$fw/$v/"
  echo "######## $v"; python3 "$root/android/ukur/ukur.py" "$fw/ukur-$v" "$fw/$v/kernelcache" "$presets" > "$fw/$v.log"
  sed -n '/== PUNCAK/,$p' "$fw/$v.log"; sha256sum < "$fw/$v/kernelcache"; stat -c %s "$fw/$v/kernelcache"
done
cmp "$fw/lama/kernelcache" "$fw/baru/kernelcache" && echo "HASIL IDENTIK"
! cmp -s "$fw/kernelcache" "$fw/baru/kernelcache" && echo "dan berbeda dari kernel asli"
diff <(sed 's/^[^|]*|//;/== PUNCAK/,$d' "$fw/lama.log") <(sed 's/^[^|]*|//;/== PUNCAK/,$d' "$fw/baru.log") && echo "LOG PATCH IDENTIK"
