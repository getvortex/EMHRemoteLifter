//! Logs to stderr and to a size-rotated file (5 MB, 3 backups), in the same
//! format as the Python version.

use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use log::{Level, LevelFilter, Log, Metadata, Record};

const MAX_BYTES: u64 = 5_000_000;
const BACKUP_COUNT: u32 = 3;

struct Logger {
    path: PathBuf,
    file: Mutex<Option<File>>,
}

pub fn init(path: impl Into<PathBuf>) {
    let path = path.into();
    let file = open(&path);
    let logger = Box::leak(Box::new(Logger { path, file: Mutex::new(file) }));
    if log::set_logger(logger).is_ok() {
        log::set_max_level(LevelFilter::Info);
    }
}

fn open(path: &Path) -> Option<File> {
    OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .inspect_err(|e| eprintln!("cannot open log file {}: {e}", path.display()))
        .ok()
}

fn backup(path: &Path, n: u32) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(format!(".{n}"));
    name.into()
}

impl Logger {
    fn rotate(&self, file: &mut Option<File>) {
        *file = None;
        for n in (1..BACKUP_COUNT).rev() {
            let _ = fs::rename(backup(&self.path, n), backup(&self.path, n + 1));
        }
        let _ = fs::rename(&self.path, backup(&self.path, 1));
        *file = open(&self.path);
    }
}

impl Log for Logger {
    fn enabled(&self, metadata: &Metadata) -> bool {
        metadata.level() <= Level::Info && metadata.target().starts_with(env!("CARGO_CRATE_NAME"))
    }

    fn log(&self, record: &Record) {
        if !self.enabled(record.metadata()) {
            return;
        }
        let level = match record.level() {
            Level::Error => "ERROR",
            Level::Warn => "WARNING",
            Level::Info => "INFO",
            Level::Debug => "DEBUG",
            Level::Trace => "TRACE",
        };
        let line = format!("{} {level} {}\n", chrono::Local::now().format("%Y-%m-%d %H:%M:%S"), record.args());
        eprint!("{line}");

        let mut file = self.file.lock().unwrap_or_else(|e| e.into_inner());
        let full = file
            .as_ref()
            .and_then(|f| f.metadata().ok())
            .is_some_and(|m| m.len() + line.len() as u64 > MAX_BYTES);
        if full {
            self.rotate(&mut file);
        }
        if let Some(f) = file.as_mut() {
            let _ = f.write_all(line.as_bytes());
        }
    }

    fn flush(&self) {}
}
