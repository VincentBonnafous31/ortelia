//! Tests of the module `logging`.

use super::*;
use std::fs;

#[test]
fn override_dir_replaces_default() {
    let dir = log_dir(
        Some(OsString::from("/custom/logs")),
        Some(PathBuf::from("/state")),
        Some(PathBuf::from("/data")),
    );
    assert_eq!(dir, Some(PathBuf::from("/custom/logs")));
}

#[test]
fn empty_override_is_ignored() {
    let dir = log_dir(Some(OsString::new()), Some(PathBuf::from("/state")), None);
    assert_eq!(dir, Some(Path::new("/state").join("ortelia").join("logs")));
}

#[test]
fn default_dir_is_under_state_dir() {
    let dir = log_dir(
        None,
        Some(PathBuf::from("/tmp/etat")),
        Some(PathBuf::from("/data")),
    );
    assert_eq!(
        dir,
        Some(Path::new("/tmp/etat").join("ortelia").join("logs"))
    );
}

#[test]
fn local_data_dir_when_no_state_dir() {
    // The Windows case: dirs::state_dir() returns None.
    let dir = log_dir(None, None, Some(PathBuf::from("/data")));
    assert_eq!(dir, Some(Path::new("/data").join("ortelia").join("logs")));
}

/// Runs `body` with a subscriber that writes to the daily file of `dir`, for this thread
/// only, then returns the names and the content of the log files.
fn log_to(dir: &Path, spec: Option<&str>, body: impl FnOnce()) -> (Vec<String>, String) {
    let appender = open_log_file(dir).expect("open log file");
    let (filter, warning) = env_filter(spec.map(OsStr::new));
    let subscriber = subscriber(appender, filter);
    tracing::subscriber::with_default(subscriber, || {
        if let Some(warning) = warning {
            tracing::warn!("{warning}");
        }
        body();
    });
    let mut names: Vec<String> = fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    let content = names
        .iter()
        .map(|name| fs::read_to_string(dir.join(name)).unwrap())
        .collect();
    (names, content)
}

#[test]
fn file_is_named_after_utc_date() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path().join("logs");
    let (names, content) = log_to(&dir, None, || tracing::info!("hello"));
    assert_eq!(names.len(), 1, "{names:?}");
    // ortelia.YYYY-MM-DD.log
    let name = &names[0];
    assert!(
        name.starts_with("ortelia.") && name.ends_with(".log"),
        "{name}"
    );
    let date = &name["ortelia.".len()..name.len() - ".log".len()];
    assert_eq!(date.len(), 10, "{name}");
    // The line timestamp is in UTC (RFC 3339, ending with Z) and has the same date.
    let line = content.lines().next().unwrap();
    assert!(line.starts_with(date), "{line}");
    let timestamp = line.split_whitespace().next().unwrap();
    assert!(timestamp.ends_with('Z'), "{line}");
}

#[test]
fn debug_is_filtered_by_default() {
    let temp = tempfile::tempdir().unwrap();
    let (_, content) = log_to(temp.path(), None, || {
        tracing::info!("info event");
        tracing::debug!("debug event");
    });
    assert!(content.contains("info event"), "{content}");
    assert!(!content.contains("debug event"), "{content}");
}

#[test]
fn debug_is_written_with_debug_filter() {
    let temp = tempfile::tempdir().unwrap();
    let (_, content) = log_to(temp.path(), Some("debug"), || {
        tracing::debug!("debug event");
    });
    assert!(content.contains("debug event"), "{content}");
}

#[test]
fn global_level_replaces_the_default() {
    let temp = tempfile::tempdir().unwrap();
    let (_, content) = log_to(temp.path(), Some("warn"), || {
        tracing::info!("info event");
        tracing::warn!("warn event");
    });
    assert!(content.contains("warn event"), "{content}");
    assert!(!content.contains("info event"), "{content}");
}

#[test]
fn per_crate_level_keeps_info_for_the_others() {
    let temp = tempfile::tempdir().unwrap();
    // The events of this test have the target `ortelia::logging::tests`.
    let (_, content) = log_to(temp.path(), Some("some_other_crate=trace"), || {
        tracing::info!("info event");
        tracing::debug!("debug event");
    });
    assert!(content.contains("info event"), "{content}");
    assert!(!content.contains("debug event"), "{content}");

    let temp = tempfile::tempdir().unwrap();
    let (_, content) = log_to(temp.path(), Some("ortelia::logging=debug"), || {
        tracing::debug!("debug event");
    });
    assert!(content.contains("debug event"), "{content}");
}

#[test]
fn invalid_filter_falls_back_to_info_with_warning() {
    let temp = tempfile::tempdir().unwrap();
    let (_, content) = log_to(temp.path(), Some("ortelia=verbeux"), || {
        tracing::info!("info event");
        tracing::debug!("debug event");
    });
    assert!(content.contains("WARN"), "{content}");
    assert!(content.contains("ortelia=verbeux"), "{content}");
    assert!(content.contains("info event"), "{content}");
    assert!(!content.contains("debug event"), "{content}");
}

#[test]
fn at_most_seven_files_are_kept() {
    let temp = tempfile::tempdir().unwrap();
    for day in 1..=8 {
        fs::write(
            temp.path().join(format!("ortelia.2020-01-0{day}.log")),
            "old\n",
        )
        .unwrap();
    }
    let (names, _) = log_to(temp.path(), None, || tracing::info!("new day"));
    assert_eq!(names.len(), MAX_LOG_FILES, "{names:?}");
    // Today's file is among them.
    assert!(
        names.iter().any(|name| !name.starts_with("ortelia.2020-")),
        "{names:?}"
    );
}

#[test]
fn directory_under_a_regular_file_is_an_error() {
    let temp = tempfile::tempdir().unwrap();
    let file = temp.path().join("not-a-directory");
    fs::write(&file, "").unwrap();
    let dir = file.join("logs");
    let error = open_log_file(&dir).unwrap_err();
    assert_eq!(error.dir, dir);
    assert!(
        error.to_string().contains(&dir.display().to_string()),
        "{error}"
    );
}

/// The only test that installs the global logger of the `log` crate (once per process).
#[test]
fn third_party_warnings_are_forwarded() {
    let temp = tempfile::tempdir().unwrap();
    let (_, content) = log_to(temp.path(), None, || {
        forward_log_records().expect("first installation of the log forwarder");
        tracing_log::log::warn!(target: "some_library", "library warning");
        tracing_log::log::info!(target: "some_library", "library info");
    });
    let line = content
        .lines()
        .find(|line| line.contains("library warning"))
        .unwrap_or_else(|| panic!("warning not forwarded:\n{content}"));
    assert!(line.contains(" WARN some_library:"), "{line}");
    assert!(!content.contains("library info"), "{content}");
}

#[test]
fn panics_are_logged() {
    let temp = tempfile::tempdir().unwrap();
    let (_, content) = log_to(temp.path(), None, || {
        install_panic_hook();
        let result = panic::catch_unwind(|| panic!("test panic"));
        // Back to the default hook: take_hook() unregisters the current one.
        drop(panic::take_hook());
        assert!(result.is_err());
    });
    let line = content
        .lines()
        .find(|line| line.contains("ERROR"))
        .unwrap_or_else(|| panic!("no ERROR line in:\n{content}"));
    assert!(line.contains("test panic"), "{line}");
    assert!(line.contains("tests.rs"), "{line}");
}
