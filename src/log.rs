//! Minimal file logger (only appends warnings/errors and debug messages when enabled).

use std::fs::OpenOptions;
use std::io::Write;
use std::sync::Mutex;

use crate::config;

static LOCK: Mutex<()> = Mutex::new(());

pub fn init() {
    let _ = log::set_logger(&LOGGER);
    let debug = std::env::var_os("PERCHWALLS_DEBUG").is_some();
    log::set_max_level(if debug {
        log::LevelFilter::Debug
    } else {
        log::LevelFilter::Warn
    });
}

pub fn debug(msg: &str) {
    if std::env::var_os("PERCHWALLS_DEBUG").is_some() {
        write_line("DEBUG", msg);
    }
}

fn write_line(level: &str, msg: &str) {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let path = config::data_dir().join("perchwalls.log");
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(f, "[{level}] {msg}");
    }
}

struct FileLogger;

static LOGGER: FileLogger = FileLogger;

impl log::Log for FileLogger {
    fn enabled(&self, metadata: &log::Metadata<'_>) -> bool {
        metadata.level() <= log::max_level()
    }

    fn log(&self, record: &log::Record<'_>) {
        if self.enabled(record.metadata()) {
            write_line(&record.level().to_string(), &format!("{}", record.args()));
        }
    }

    fn flush(&self) {}
}
