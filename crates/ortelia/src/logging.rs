//! File logging, set up once by the executable (the composition root).
//!
//! Libraries only use the `tracing` macros (`info!`, `warn!`...): `tracing` is the API, like
//! SLF4J in Java, and this module is the configuration, like Logback.
//!
//! Privacy rule: logs never contain values of the user's data (content of loaded files, typed
//! values). Types, technical identifiers, file paths and counters are fine.

use std::ffi::{OsStr, OsString};
use std::fmt;
use std::io;
use std::panic;
use std::path::{Path, PathBuf};

use tracing_appender::rolling::{RollingFileAppender, Rotation};
use tracing_log::LogTracer;
use tracing_subscriber::EnvFilter;

/// Replaces the log directory when set and not empty.
pub const LOG_DIR_VAR: &str = "ORTELIA_LOG_DIR";
/// Log filter: a level (`debug`) or per-crate directives (`ortelia_service=trace`).
pub const LOG_FILTER_VAR: &str = "ORTELIA_LOG";

/// Number of daily log files kept.
const MAX_LOG_FILES: usize = 7;

/// Directory of the log files: `ORTELIA_LOG_DIR` if set and not empty, otherwise
/// `<state dir>/ortelia/logs` (Linux: `$XDG_STATE_HOME`, `~/.local/state` by default),
/// otherwise `<local data dir>/ortelia/logs` (Windows: `%LOCALAPPDATA%`, as Windows has no
/// state directory).
///
/// The system directories are parameters, so that tests can give their own.
fn log_dir(
    override_dir: Option<OsString>,
    state_dir: Option<PathBuf>,
    data_local_dir: Option<PathBuf>,
) -> Option<PathBuf> {
    if let Some(dir) = override_dir.filter(|dir| !dir.is_empty()) {
        return Some(PathBuf::from(dir));
    }
    let base = state_dir.or(data_local_dir)?;
    Some(base.join("ortelia").join("logs"))
}

/// The log file cannot be opened in `dir`.
#[derive(Debug)]
pub struct LogFileError {
    pub dir: PathBuf,
    pub source: io::Error,
}

impl fmt::Display for LogFileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "cannot write log files to {}: {}",
            self.dir.display(),
            self.source
        )
    }
}

/// Opens the daily log file `ortelia.<YYYY-MM-DD>.log` (UTC date) in `dir`, creating the
/// directory if needed and deleting the oldest files beyond `MAX_LOG_FILES`.
fn open_log_file(dir: &Path) -> Result<RollingFileAppender, LogFileError> {
    let error = |source| LogFileError {
        dir: dir.to_path_buf(),
        source,
    };
    // Created here rather than by `build`, which first tries to list the missing directory to
    // delete old files and prints an error about it on stderr.
    std::fs::create_dir_all(dir).map_err(error)?;
    RollingFileAppender::builder()
        .rotation(Rotation::DAILY)
        .filename_prefix("ortelia")
        .filename_suffix("log")
        .max_log_files(MAX_LOG_FILES)
        .build(dir)
        .map_err(|e| error(io::Error::other(e)))
}

/// Builds the log filter from the value of `ORTELIA_LOG`: `info` by default. An invalid value
/// is ignored (the default applies) and the returned warning must be logged once the
/// subscriber is installed.
///
/// Note: a single word such as `abc` is a valid filter (a module name), not an error.
fn env_filter(spec: Option<&OsStr>) -> (EnvFilter, Option<String>) {
    let default = || EnvFilter::new("info");
    let Some(spec) = spec else {
        return (default(), None);
    };
    let Some(text) = spec.to_str() else {
        let warning = format!("ignoring {LOG_FILTER_VAR}: not valid Unicode; using 'info'");
        return (default(), Some(warning));
    };
    // `ortelia_service=trace` alone would silence every other crate. Starting with `info`
    // keeps that level for the other crates; a later global level (`debug`) replaces it.
    match EnvFilter::builder().parse(format!("info,{text}")) {
        Ok(filter) => (filter, None),
        Err(error) => {
            let warning = format!("ignoring {LOG_FILTER_VAR}={text:?}: {error}; using 'info'");
            (default(), Some(warning))
        }
    }
}

/// The subscriber: text lines without colour codes, UTC timestamps (RFC 3339).
///
/// Each line is written to the file at once, by the thread that logs it: a program that aborts or
/// is killed loses nothing. Ortelia writes a few hundred short lines a day, a few microseconds
/// each: no background thread is needed.
fn subscriber(
    appender: RollingFileAppender,
    filter: EnvFilter,
) -> impl tracing::Subscriber + Send + Sync {
    tracing_subscriber::fmt()
        .with_writer(appender)
        .with_ansi(false)
        .with_env_filter(filter)
        .finish()
}

/// Sets up file logging for the whole process.
///
/// If the log file cannot be opened, prints a warning on stderr: the application goes on without
/// a log file.
pub fn init(dir_override: Option<OsString>, filter_spec: Option<OsString>) {
    let Some(dir) = log_dir(dir_override, dirs::state_dir(), dirs::data_local_dir()) else {
        eprintln!("ortelia: warning: no directory for log files; continuing without a log file");
        return;
    };
    let appender = match open_log_file(&dir) {
        Ok(appender) => appender,
        Err(error) => {
            eprintln!("ortelia: warning: {error}; continuing without a log file");
            return;
        }
    };
    let (filter, warning) = env_filter(filter_spec.as_deref());
    if let Err(error) = tracing::subscriber::set_global_default(subscriber(appender, filter)) {
        eprintln!("ortelia: warning: cannot install the logger: {error}");
        return;
    }
    if let Err(error) = forward_log_records() {
        tracing::warn!("cannot forward the records of the log crate: {error}");
    }
    if let Some(warning) = warning {
        tracing::warn!("{warning}");
    }
}

/// eframe, wgpu and other third-party crates log through the `log` crate, not `tracing`:
/// forwards their warnings and errors to the current subscriber, for diagnosis. Their `info`
/// records are too verbose (adapter lists...) and stay out, whatever `ORTELIA_LOG` says.
/// (winit logs through `tracing` directly: it follows `ORTELIA_LOG` like Ortelia.) Some of
/// these crates log harmless ERROR lines while probing the system (EGL, desktop portal): only
/// Ortelia's own lines must be free of errors.
///
/// Can be called once per process (it installs the global logger of the `log` crate).
fn forward_log_records() -> Result<(), tracing_log::log::SetLoggerError> {
    LogTracer::init_with_filter(tracing_log::log::LevelFilter::Warn)
}

/// Logs panics at the `error` level, then calls the previous hook, which still prints the
/// panic on stderr.
pub fn install_panic_hook() {
    let previous = panic::take_hook();
    panic::set_hook(Box::new(move |info| {
        let message = info.payload_as_str().unwrap_or("(no message)");
        match info.location() {
            Some(location) => tracing::error!("panic at {location}: {message}"),
            None => tracing::error!("panic: {message}"),
        }
        previous(info);
    }));
}

#[cfg(test)]
mod tests;
