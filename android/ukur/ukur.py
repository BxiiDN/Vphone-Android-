"""Jalankan perintah dan catat memori anonimnya tiap 0,25 detik bersama baris log terakhir."""
import subprocess, sys, threading, time
p = subprocess.Popen(sys.argv[1:], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, errors="replace")
last = [""]; stage = [""]; peak = {}; order = []
def read():
    for l in p.stdout:
        print("%7.1f | %s" % (time.time() - t0, l.rstrip()[:150]), flush=True)
        last[0] = l.strip()
        if l.startswith("[") or l.startswith("  [+]") or l.startswith("SELESAI"):
            stage[0] = l.strip()[:90]
t0 = time.time(); th = threading.Thread(target=read); th.start(); series = []
while p.poll() is None:
    try:
        f = dict(x.split(":", 1) for x in open("/proc/%d/status" % p.pid).read().splitlines() if ":" in x)
        a = int(f["RssAnon"].split()[0]) // 1024; s = stage[0]
        series.append((time.time() - t0, a))
        if s not in peak: order.append(s); peak[s] = 0
        peak[s] = max(peak[s], a); hwm = f["VmHWM"]
    except (KeyError, FileNotFoundError, ProcessLookupError): pass
    time.sleep(0.05)
th.join()
print("\n== PUNCAK PER TAHAP (MiB anonim)")
for s in order: print("%6d  %s" % (peak[s], s))
print("== deret", " ".join("%.0f:%d" % x for x in series[::max(1, len(series) // 60)]))
print("== kode", p.returncode, "puncak anonim", max(x[1] for x in series), "MiB; VmHWM", hwm.strip(), "; lama %.1f s" % (time.time() - t0))
