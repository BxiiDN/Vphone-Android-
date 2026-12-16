//! A kernel panic of the guest, read off its serial log. XNU prints the reason first, then pages
//! of addresses, and here stays at the end of them instead of restarting, every vCPU spinning:
//! without this the boot looked stalled for a quarter of an hour, and the tail of the log that
//! was then reported no longer held the reason.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

const MARK: &str = "panic(cpu ";
/// XNU's last line of a panic.
const END: &str = "to report this panic";
/// How long the rest of a panic may take to print.
const PRINTING: Duration = Duration::from_secs(120);
/// How much of it is kept: the reason and the task it names are in its first lines.
const KEEP: usize = 64 * 1024;
const REASON: usize = 1500;

/// Follows one serial log. A shorter file, or another path, is another boot's.
#[derive(Default)]
pub struct PanicWatch {
    path: PathBuf,
    at: u64,
    /// Before a panic, the end of what was read; then the panic from its mark on.
    text: String,
    since: Option<Instant>,
}

impl PanicWatch {
    /// The panic's reason, once it has been printed whole.
    pub fn look(&mut self, log: &Path, now: Instant) -> Option<String> {
        let len = std::fs::metadata(log).map_or(0, |m| m.len());
        if self.path != log || len < self.at {
            *self = PanicWatch { path: log.to_path_buf(), ..Default::default() };
        }
        if len > self.at {
            if let Ok(new) = read_from(log, self.at) {
                self.at += new.len() as u64;
                self.text.push_str(&String::from_utf8_lossy(&new));
            }
        }
        if self.since.is_none() {
            match self.text.find(MARK) {
                Some(i) => {
                    self.text.drain(..i);
                    self.since = Some(now);
                }
                None => {
                    // A mark may be cut by the end of a read.
                    let cut = self.text.len().saturating_sub(MARK.len());
                    let cut = (cut..=self.text.len()).find(|i| self.text.is_char_boundary(*i)).unwrap_or(0);
                    self.text.drain(..cut);
                }
            }
        }
        let since = self.since?;
        let whole = self.text.contains(END);
        if !whole && self.text.len() > KEEP {
            let cut = (REASON * 8..).find(|i| self.text.is_char_boundary(*i)).unwrap_or(0);
            let tail = self.text.len() - END.len();
            let tail = (tail..).find(|i| self.text.is_char_boundary(*i)).unwrap_or(tail);
            let end = self.text[tail..].to_string();
            self.text.truncate(cut);
            self.text.push_str(&end);
        }
        (whole || now.duration_since(since) >= PRINTING).then(|| reason(&self.text))
    }
}

fn read_from(path: &Path, at: u64) -> std::io::Result<Vec<u8>> {
    let mut file = File::open(path)?;
    file.seek(SeekFrom::Start(at))?;
    let mut new = Vec::new();
    file.take(1 << 20).read_to_end(&mut new)?;
    Ok(new)
}

/// The panic's own words, up to XNU's "Debugger message", and the task and thread it was in.
pub fn reason(text: &str) -> String {
    let lines = || text.lines().map(|l| l.trim_end_matches('\r').trim_end());
    let mut out: Vec<&str> = lines().take_while(|l| !l.starts_with("Debugger message")).take(20).collect();
    out.extend(lines().filter(|l| l.starts_with("Panicked task") || l.starts_with("Panicked thread")).take(2));
    let out = out.into_iter().filter(|l| !l.is_empty()).collect::<Vec<_>>().join("\n");
    match out.char_indices().nth(REASON) {
        Some((i, _)) => format!("{}...", &out[..i]),
        None => out,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    const PANIC: &str = "panic(cpu 1 caller 0xfffffe00353efad4): userspace panic: an example\n\
        second line of it @kern_shutdown.c:1\n\
        Debugger message: panic\nMemory ID: 0x1\nOS version: 23G90\n\
        Panicked task 0xfffffe1: 900 pages, 4 threads: pid 1: launchd\n\
        Panicked thread: 0xfffffe2, backtrace: 0xfffffe3, tid: 15142\n\
        \t\t  lr: 0xfffffe0034be0344  fp: 0xfffffe7532e26d80\n";
    const REST: &str = "** Stackshot Succeeded ** Bytes Traced 1 **\n\nPlease go to https://panic.apple.com to report this panic\n";
    const REASON_OF_IT: &str = "panic(cpu 1 caller 0xfffffe00353efad4): userspace panic: an example\n\
        second line of it @kern_shutdown.c:1\n\
        Panicked task 0xfffffe1: 900 pages, 4 threads: pid 1: launchd\n\
        Panicked thread: 0xfffffe2, backtrace: 0xfffffe3, tid: 15142";

    fn log(name: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!("vphone-panic-{}-{name}.log", std::process::id()));
        let _ = std::fs::remove_file(&p);
        p
    }

    fn add(path: &Path, text: &str) {
        std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap().write_all(text.as_bytes()).unwrap();
    }

    #[test]
    fn a_panic_is_told_once_it_is_whole_and_by_its_reason() {
        let (p, t) = (log("whole"), Instant::now());
        let mut w = PanicWatch::default();
        assert_eq!(w.look(&p, t), None, "no log yet");
        add(&p, "Darwin é boots\nAppleSEPKeyStore: operation failed\npani");
        assert_eq!(w.look(&p, t), None);
        add(&p, PANIC.strip_prefix("pani").unwrap());
        assert_eq!(w.look(&p, t), None, "still printing");
        add(&p, REST);
        assert_eq!(w.look(&p, t).as_deref(), Some(REASON_OF_IT));
    }

    #[test]
    fn one_that_stops_printing_is_told_after_a_while_and_a_long_one_keeps_its_reason() {
        let (p, t) = (log("cut"), Instant::now());
        let mut w = PanicWatch::default();
        add(&p, PANIC);
        assert_eq!(w.look(&p, t), None);
        add(&p, &"\t\t  lr: 0xfffffe0034be0344\n".repeat(6000));
        assert_eq!(w.look(&p, t + PRINTING / 2), None);
        assert!(w.text.len() < KEEP);
        assert_eq!(w.look(&p, t + PRINTING).as_deref(), Some(REASON_OF_IT));
    }

    #[test]
    fn another_boot_starts_over() {
        let (p, t) = (log("again"), Instant::now());
        let mut w = PanicWatch::default();
        add(&p, PANIC);
        assert_eq!(w.look(&p, t), None);
        std::fs::write(&p, "a new boot\n").unwrap();
        assert_eq!(w.look(&p, t + PRINTING), None);
    }
}
