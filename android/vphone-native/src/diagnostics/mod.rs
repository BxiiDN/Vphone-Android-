//! "Diagnostik perangkat": checks of this device that need no VM and no firmware. Each one does
//! the thing it reports on (runs generated code, draws and reads the pixels back, maps and
//! touches memory) and gives what it measured. The report's words are Indonesian, as the app's
//! documentation and reports are.

pub mod gpu;

use crate::config::{online_cpus, VmConfig};
use crate::meminfo::MemInfo;
use crate::paths::Paths;
use serde::Serialize;
use std::fs;
use std::io::{Read, Seek, SeekFrom, Write};
use std::os::fd::{AsRawFd, FromRawFd};
use std::path::Path;
use std::time::Instant;

#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Outcome {
    /// Done, and what came out is right.
    Lulus,
    Gagal,
    /// Works, short of what the VM is best with.
    Perhatian,
    /// A fact, with nothing to pass.
    Info,
}

#[derive(Serialize, Clone, Debug)]
pub struct Check {
    pub id: &'static str,
    pub title: &'static str,
    pub outcome: Outcome,
    pub detail: String,
}

pub fn check(id: &'static str, title: &'static str, outcome: Outcome, detail: impl Into<String>) -> Check {
    Check { id, title, outcome, detail: detail.into() }
}

fn from_result(id: &'static str, title: &'static str, r: Result<String, String>) -> Check {
    match r {
        Ok(detail) => check(id, title, Outcome::Lulus, detail),
        Err(why) => check(id, title, Outcome::Gagal, why),
    }
}

/// Everything, in the order the report lists it. Takes 10 to 30 seconds.
pub fn run(paths: &Paths) -> Vec<Check> {
    let mut out = vec![kernel(), cpu()];
    out.push(atomics());
    out.push(from_result("jit", "Eksekusi kode JIT", jit()));
    out.push(kvm());
    out.extend(memory());
    out.push(from_result("ram-test", "Alokasi RAM guest (memfd)", touch_memfd(256)));
    let dir = crate::launcher::ram_dir(paths);
    out.push(from_result("ram-file", "RAM guest di penyimpanan", file_backed(&dir, 64)));
    out.push(from_result("storage", "Virtual disk (berkas sparse)", sparse_disk(&paths.files)));
    out.extend(gpu_checks(paths));
    out.push(engine(paths));
    out
}

pub fn report_text(checks: &[Check], app: &str) -> String {
    let mut out = format!("VPhone-Android: laporan diagnostik\n{app}\n\n");
    for c in checks {
        let mark = match c.outcome {
            Outcome::Lulus => "LULUS",
            Outcome::Gagal => "GAGAL",
            Outcome::Perhatian => "PERHATIAN",
            Outcome::Info => "INFO",
        };
        out += &format!("[{mark}] {}\n", c.title);
        for line in c.detail.lines() {
            out += &format!("    {line}\n");
        }
    }
    out += "\nDiagnostik ini menguji perangkat dan driver, bukan iOS. Bukti boot iOS ada di serial.log VM.\n";
    out
}

fn kernel() -> Check {
    // SAFETY: uname fills the struct it is given.
    let u = unsafe {
        let mut u: libc::utsname = std::mem::zeroed();
        libc::uname(&mut u);
        u
    };
    let text = |f: &[std::os::raw::c_char]| -> String {
        f.iter().take_while(|c| **c != 0).map(|c| *c as u8 as char).collect()
    };
    // SAFETY: a query with no memory behind it.
    let page = unsafe { libc::sysconf(libc::_SC_PAGESIZE) };
    check(
        "kernel",
        "Kernel",
        Outcome::Info,
        format!("Linux {} ({}), halaman {} KiB", text(&u.release), text(&u.machine), page / 1024),
    )
}

/// `max GHz x count`, fastest first, from each CPU's highest clock in kHz.
fn clusters(mut khz: Vec<u64>) -> String {
    khz.sort_unstable_by(|a, b| b.cmp(a));
    let mut groups: Vec<(u64, usize)> = Vec::new();
    for k in khz {
        match groups.last_mut() {
            Some((g, n)) if *g == k => *n += 1,
            _ => groups.push((k, 1)),
        }
    }
    groups.iter().map(|(k, n)| format!("{n}x {:.2} GHz", *k as f64 / 1e6)).collect::<Vec<_>>().join(" + ")
}

fn cpu() -> Check {
    let cpus = online_cpus();
    let khz: Vec<u64> = (0..cpus)
        .filter_map(|n| {
            let f = format!("/sys/devices/system/cpu/cpu{n}/cpufreq/cpuinfo_max_freq");
            fs::read_to_string(f).ok()?.trim().parse().ok()
        })
        .collect();
    let clocks = if khz.is_empty() { "clock tidak terbaca".into() } else { clusters(khz) };
    let info = fs::read_to_string("/proc/cpuinfo").unwrap_or_default();
    let field = |name: &str| {
        info.lines()
            .find(|l| l.split(':').next().is_some_and(|k| k.trim() == name))
            .and_then(|l| l.split(':').nth(1))
            .map(|v| v.trim().to_string())
    };
    let features = field("Features").unwrap_or_else(|| "tidak terbaca".into());
    let hardware = field("Hardware").map_or(String::new(), |h| format!("\nHardware: {h}"));
    check("cpu", "CPU", Outcome::Info, format!("{cpus} core: {clocks}{hardware}\nFitur: {features}"))
}

#[cfg(target_arch = "aarch64")]
fn atomics() -> Check {
    use std::arch::is_aarch64_feature_detected as has;
    let (lse, lse2, rcpc) = (has!("lse"), has!("lse2"), has!("rcpc"));
    let (outcome, text) = match (lse && rcpc, lse2) {
        (false, _) => (Outcome::Gagal, "LSE atau RCPC tidak ada: engine GPU butuh ARMv8.2 ke atas"),
        (true, false) => (Outcome::Lulus, "LSE dan RCPC ada, LSE2 tidak ada (wajar di ARMv8.2): akses atomik tak sejajar memakai CASPAL"),
        (true, true) => (Outcome::Lulus, "LSE, RCPC, dan LSE2 ada"),
    };
    check("atomics", "Instruksi atomik", outcome, text)
}

#[cfg(not(target_arch = "aarch64"))]
fn atomics() -> Check {
    check("atomics", "Instruksi atomik", Outcome::Info, "bukan ARM64")
}

/// Maps memory the way QEMU's code cache does, writes a small function into it, makes it visible
/// to the instruction side and calls it, 1000 times with a new constant each time.
pub fn jit() -> Result<String, String> {
    let len = 16384;
    // SAFETY: a fresh anonymous mapping, unmapped at the end; the code written is a whole
    // function of no arguments that returns a constant.
    unsafe {
        let at = libc::mmap(
            std::ptr::null_mut(),
            len,
            libc::PROT_READ | libc::PROT_WRITE | libc::PROT_EXEC,
            libc::MAP_PRIVATE | libc::MAP_ANONYMOUS,
            -1,
            0,
        );
        if at == libc::MAP_FAILED {
            return Err(format!("Android menolak memori yang dapat dieksekusi: {}", std::io::Error::last_os_error()));
        }
        let started = Instant::now();
        for n in 0..1000u32 {
            write_constant_function(at.cast(), n);
            let f: extern "C" fn() -> u32 = std::mem::transmute(at);
            let got = f();
            if got != n {
                libc::munmap(at, len);
                return Err(format!("kode yang dibuat mengembalikan {got}, seharusnya {n}"));
            }
        }
        let took = started.elapsed();
        libc::munmap(at, len);
        Ok(format!("1000 fungsi dibuat dan dijalankan dalam {:.1} ms, semua hasilnya benar", took.as_secs_f64() * 1e3))
    }
}

/// # Safety
/// `at` is 8 writable and executable bytes.
#[cfg(target_arch = "aarch64")]
unsafe fn write_constant_function(at: *mut u8, n: u32) {
    let code = at.cast::<u32>();
    // mov w0, #n (movz, 16 bits); ret
    code.write_volatile(0x5280_0000 | ((n & 0xffff) << 5));
    code.add(1).write_volatile(0xd65f_03c0);
    // Both words are in one cache line.
    std::arch::asm!(
        "dc cvau, {a}", "dsb ish", "ic ivau, {a}", "dsb ish", "isb",
        a = in(reg) at, options(nostack, preserves_flags)
    );
}

/// # Safety
/// As the aarch64 one.
#[cfg(target_arch = "x86_64")]
unsafe fn write_constant_function(at: *mut u8, n: u32) {
    // mov eax, n; ret
    at.write_volatile(0xb8);
    for (i, b) in n.to_le_bytes().iter().enumerate() {
        at.add(1 + i).write_volatile(*b);
    }
    at.add(5).write_volatile(0xc3);
}

fn kvm() -> Check {
    let text = match fs::OpenOptions::new().read(true).write(true).open("/dev/kvm") {
        Ok(_) => "/dev/kvm dapat dibuka, tetapi aplikasi ini tetap memakai emulasi (TCG)".to_string(),
        Err(e) => format!("/dev/kvm tidak dapat dipakai ({e}). Ini wajar tanpa root: CPU guest diemulasikan (TCG)"),
    };
    check("kvm", "Virtualisasi perangkat keras", Outcome::Info, text)
}

fn memory() -> Vec<Check> {
    let mem = MemInfo::read();
    let d = VmConfig::default();
    let usable = mem.usable_mib();
    let need = u64::from(d.ram_mib + d.tb_mib) + 1536;
    let outcome = if usable < u64::from(d.ram_mib) + 512 {
        Outcome::Gagal
    } else if usable < need {
        Outcome::Perhatian
    } else {
        Outcome::Lulus
    };
    vec![
        check(
            "ram",
            "RAM",
            outcome,
            format!(
                "Total {} MiB, tersedia {} MiB, swap kosong {} MiB\nProfil bawaan: guest {} MiB + cache JIT {} MiB, {} vCPU. Yang longgar butuh sekitar {need} MiB, yang dapat dipakai {usable} MiB",
                mem.total_mib, mem.available_mib, mem.swap_free_mib, d.ram_mib, d.tb_mib, d.vcpus
            ),
        ),
        check("ram-app", "RAM aplikasi ini", Outcome::Info, format!("{} MiB (RSS)", rss_mib())),
    ]
}

/// This process's resident memory.
pub fn rss_mib() -> u64 {
    fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| s.lines().find_map(|l| l.strip_prefix("VmRSS:")?.split_whitespace().next()?.parse::<u64>().ok()))
        .map_or(0, |kib| kib / 1024)
}

/// Maps `len` bytes of `file` shared, writes a word into each 4 KiB page, reads them all back.
fn touch_pages(file: &fs::File, len: usize) -> Result<std::time::Duration, String> {
    // SAFETY: a shared mapping of a file of `len` bytes this process just made; every access is
    // inside it, and it is unmapped before returning.
    unsafe {
        let at = libc::mmap(std::ptr::null_mut(), len, libc::PROT_READ | libc::PROT_WRITE, libc::MAP_SHARED, file.as_raw_fd(), 0);
        if at == libc::MAP_FAILED {
            return Err(format!("mmap: {}", std::io::Error::last_os_error()));
        }
        let word = |page: usize| at.cast::<u8>().add(page * 4096).cast::<u64>();
        let value = |page: usize| (page as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15);
        let started = Instant::now();
        for page in 0..len / 4096 {
            word(page).write_volatile(value(page));
        }
        let took = started.elapsed();
        let wrong = (0..len / 4096).filter(|p| word(*p).read_volatile() != value(*p)).count();
        libc::munmap(at, len);
        if wrong > 0 {
            return Err(format!("{wrong} halaman tidak kembali seperti yang ditulis"));
        }
        Ok(took)
    }
}

fn touch_memfd(mib: usize) -> Result<String, String> {
    // SAFETY: the name is a C string; the descriptor is owned by the File at once.
    let file = unsafe {
        let fd = libc::memfd_create(c"vphone-diag".as_ptr(), libc::MFD_CLOEXEC);
        if fd < 0 {
            return Err(format!("memfd_create: {}", std::io::Error::last_os_error()));
        }
        fs::File::from_raw_fd(fd)
    };
    file.set_len((mib as u64) << 20).map_err(|e| format!("ukuran memfd: {e}"))?;
    let took = touch_pages(&file, mib << 20)?;
    Ok(format!("{mib} MiB ditulis dan dibaca kembali dengan benar ({:.0} ms)", took.as_secs_f64() * 1e3))
}

fn file_backed(dir: &Path, mib: usize) -> Result<String, String> {
    fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let path = dir.join(".diag");
    let file = fs::OpenOptions::new().read(true).write(true).create(true).truncate(true).open(&path).map_err(|e| e.to_string())?;
    // Unnamed from here on, as QEMU's is.
    let _ = fs::remove_file(&path);
    file.set_len((mib as u64) << 20).map_err(|e| e.to_string())?;
    let took = touch_pages(&file, mib << 20)?;
    let started = Instant::now();
    file.sync_data().map_err(|e| format!("menulis ke penyimpanan: {e}"))?;
    let rate = mib as f64 / started.elapsed().as_secs_f64().max(1e-6);
    Ok(format!(
        "{mib} MiB dipetakan dari penyimpanan, isinya benar ({:.0} ms), ditulis balik {rate:.0} MiB/s",
        took.as_secs_f64() * 1e3
    ))
}

fn sparse_disk(dir: &Path) -> Result<String, String> {
    use std::os::unix::fs::MetadataExt;
    let path = dir.join(".diag-disk");
    let result = (|| -> std::io::Result<String> {
        let mut f = fs::OpenOptions::new().read(true).write(true).create(true).truncate(true).open(&path)?;
        // A 64 GiB disk with 64 MiB written 40 GiB into it.
        f.set_len(64 << 30)?;
        let block: Vec<u8> = (0..1usize << 20).map(|i| (i ^ (i >> 8)) as u8).collect();
        f.seek(SeekFrom::Start(40 << 30))?;
        let started = Instant::now();
        for _ in 0..64 {
            f.write_all(&block)?;
        }
        f.sync_all()?;
        let write = 64.0 / started.elapsed().as_secs_f64();
        let used = f.metadata()?.blocks() * 512 / (1 << 20);
        f.seek(SeekFrom::Start(40 << 30))?;
        let mut back = vec![0; 1 << 20];
        for _ in 0..64 {
            f.read_exact(&mut back)?;
            if back != block {
                return Err(std::io::Error::other("isi yang dibaca berbeda dari yang ditulis"));
            }
        }
        if used > 1024 {
            return Err(std::io::Error::other(format!("berkas 64 GiB memakai {used} MiB: bukan sparse")));
        }
        Ok(format!("Disk 64 GiB hanya memakai {used} MiB, isi benar, tulis {write:.0} MiB/s"))
    })();
    let _ = fs::remove_file(&path);
    let free = crate::create::engine::free_bytes(dir) >> 30;
    result.map(|s| format!("{s}\nRuang kosong {free} GiB (membuat VM butuh sekitar 60 GiB)")).map_err(|e| e.to_string())
}

fn gpu_checks(paths: &Paths) -> Vec<Check> {
    let gipa = match vulkan(paths) {
        Ok(g) => g,
        Err(why) => return vec![check("gpu", "GPU (Turnip)", Outcome::Gagal, why)],
    };
    // SAFETY: gipa is vkGetInstanceProcAddr of a loader that stays loaded.
    match unsafe { gpu::run(gipa) } {
        Ok(checks) => checks,
        Err(why) => vec![check("gpu", "GPU (Turnip)", Outcome::Gagal, why)],
    }
}

#[cfg(target_os = "android")]
fn vulkan(paths: &Paths) -> Result<*mut std::os::raw::c_void, String> {
    crate::runtime::load_vulkan(paths)
}

/// Off Android (the tests): the machine's own loader.
#[cfg(not(target_os = "android"))]
fn vulkan(_paths: &Paths) -> Result<*mut std::os::raw::c_void, String> {
    // SAFETY: constant C strings.
    let gipa = unsafe {
        let h = libc::dlopen(c"libvulkan.so.1".as_ptr(), libc::RTLD_NOW);
        if h.is_null() { h } else { libc::dlsym(h, c"vkGetInstanceProcAddr".as_ptr()) }
    };
    if gipa.is_null() { Err("tidak ada loader Vulkan".into()) } else { Ok(gipa) }
}

fn engine(paths: &Paths) -> Check {
    let missing: Vec<&str> =
        crate::preflight::REQUIRED_LIBS.into_iter().filter(|l| !paths.lib(l).is_file()).collect();
    if !missing.is_empty() {
        return check("engine", "Engine VM", Outcome::Gagal, format!("tidak ada di APK: {}", missing.join(", ")));
    }
    match crate::runtime::load_qemu(paths) {
        Ok(_) => check("engine", "Engine VM", Outcome::Lulus, "QEMU (vresearch101, TCG) termuat di proses aplikasi"),
        Err(why) => check("engine", "Engine VM", Outcome::Gagal, why),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_code_runs_here() {
        assert!(jit().unwrap().contains("1000 fungsi"));
    }

    #[test]
    fn memory_and_disk_checks_pass_here() {
        let dir = std::env::temp_dir().join(format!("vphone-diag-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        touch_memfd(16).unwrap();
        file_backed(&dir.join("ram"), 8).unwrap();
        assert_eq!(fs::read_dir(dir.join("ram")).unwrap().count(), 0, "the file has no name left");
        let disk = sparse_disk(&dir).unwrap();
        assert!(disk.contains("isi benar"), "{disk}");
        assert!(!dir.join(".diag-disk").exists());
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_snapdragon_870s_clusters() {
        let khz = vec![1_804_800, 1_804_800, 1_804_800, 1_804_800, 2_419_200, 2_419_200, 2_419_200, 3_187_200];
        assert_eq!(clusters(khz), "1x 3.19 GHz + 3x 2.42 GHz + 4x 1.80 GHz");
    }

    #[test]
    fn the_report_says_what_it_does_not_prove() {
        let text = report_text(&[check("x", "Uji", Outcome::Gagal, "a\nb")], "app");
        assert!(text.contains("[GAGAL] Uji\n    a\n    b\n"));
        assert!(text.contains("bukan iOS"));
    }
}
