"""Nama fungsi di rantai panic: string yang dirujuk tiap fungsi. Kernel dari server Apple, tidak disimpan."""
import re, struct, sys
import pyimg4
from remotezip import RemoteZip
from capstone import Cs, CS_ARCH_ARM64, CS_MODE_LITTLE_ENDIAN
u = "https://updates.cdn-apple.com/private-cloud-compute/c0ecdb4b310cf5239ab2b248dd3098eec297dc5aa3bbe6ada27273262b0b8b64"
with RemoteZip(u) as z:
    n = [x for x in z.namelist() if x.endswith("kernelcache.research.vphone600")][0]
    im = pyimg4.IM4P(z.read(n))
im.payload.decompress(); k = bytes(im.payload.output().data); print("kernel", len(k))
ncmds = struct.unpack_from("<I", k, 16)[0]; o = 32; segs = []; inner = []
for _ in range(ncmds):
    c, s = struct.unpack_from("<II", k, o)
    if c == 0x19:
        nm = k[o + 8:o + 24].rstrip(b"\0").decode(); va, vs, fo, fs = struct.unpack_from("<QQQQ", k, o + 24); segs.append((nm, va, vs, fo, fs))
    o += s
def va(f): return next((a + f - fo for _, a, _, fo, fs in segs if fo <= f < fo + fs), None)
def off(v): return next((fo + v - a for _, a, _, fo, fs in segs if a <= v < a + fs), None)
PANIC = 0x24F92E8; delta = 0xfffffe00353e12e8 - PANIC
print("slide", hex(0xfffffe00353e12e8 - va(PANIC)), "segmen", [s[0] for s in segs])
md = Cs(CS_ARCH_ARM64, CS_MODE_LITTLE_ENDIAN); md.skipdata = True
def func(f):
    s = f
    while struct.unpack_from("<I", k, s)[0] != 0xd503237f and f - s < 0x8000: s -= 4
    e = f + 4
    while struct.unpack_from("<I", k, e)[0] != 0xd503237f and e - f < 0x4000: e += 4
    return s, e
def strings(s, e):
    reg = {}; out = []
    for f in range(s, e, 4):
        w = struct.unpack_from("<I", k, f)[0]
        if w & 0x9f000000 == 0x90000000:
            imm = ((w >> 5 & 0x7ffff) << 2 | w >> 29 & 3); imm -= (imm >> 20) << 21; reg[w & 31] = (va(f) & ~0xfff) + (imm << 12)
        elif w & 0xffc00000 == 0x91000000 and (w >> 5 & 31) in reg:
            t = off(reg[w >> 5 & 31] + (w >> 10 & 0xfff))
            if t:
                b = k[t:t + 160].split(b"\0")[0]
                if len(b) > 5 and all(32 <= c < 127 or c in (9, 10) for c in b): out.append((f, b.decode()))
    return out
for a in sys.argv[1:]:
    lr = int(a, 16); f = lr - delta; s, e = func(f)
    print("\n==", a, "foff", hex(f), "fungsi", hex(s), "ukuran", hex(e - s))
    i = next(md.disasm(k[f - 4:f], 0)); print("   panggilan:", i.mnemonic, hex(va(f - 4) ))
    ss = strings(s, e)
    for g, t in sorted(ss, key=lambda x: abs(x[0] - f))[:14]: print("   %+6d %r" % (g - f, t[:110]))
