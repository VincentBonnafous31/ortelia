//! Integration tests of the startup: logging and failure to open the window.
//!
//! The tests never change their own environment (`std::env::set_var` is `unsafe` in edition
//! 2024, as other threads may read the environment): they pass variables to the child process.

use std::process::Command;

fn ortelia() -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_ortelia"));
    // Do not depend on the developer's own settings.
    command
        .env_remove("ORTELIA_LOG_DIR")
        .env_remove("ORTELIA_LOG");
    command
}

#[test]
fn version_writes_no_log() {
    let temp = tempfile::tempdir().unwrap();
    let logs = temp.path().join("logs");
    let output = ortelia()
        .arg("--version")
        .env("ORTELIA_LOG_DIR", &logs)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0));
    assert!(
        !logs.exists(),
        "--version must not create the log directory"
    );
}

/// Launching without a display: winit returns an error instead of panicking. Linux only: on
/// Windows the application would really open a window and the test would never end.
#[cfg(target_os = "linux")]
mod without_display {
    use super::*;
    use std::fs;
    use std::path::{Path, PathBuf};

    /// The directory application, which opens: a failure of the tests below is the one of the
    /// window.
    fn annuaire() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test-data/annuaire")
    }

    /// Content of all the files of a log directory.
    fn read_logs(dir: &Path) -> String {
        let mut content = String::new();
        for entry in fs::read_dir(dir).expect("log directory exists") {
            content += &fs::read_to_string(entry.unwrap().path()).unwrap();
        }
        content
    }

    fn ortelia_without_display() -> Command {
        let mut command = ortelia();
        command
            .env_remove("DISPLAY")
            .env_remove("WAYLAND_DISPLAY")
            .env_remove("WAYLAND_SOCKET");
        command
    }

    /// The directory application, without a display.
    fn annuaire_without_display() -> Command {
        let mut command = ortelia_without_display();
        command.arg(annuaire());
        command
    }

    #[test]
    fn fails_with_code_1_and_a_message() {
        let temp = tempfile::tempdir().unwrap();
        let output = annuaire_without_display()
            .env("ORTELIA_LOG_DIR", temp.path())
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(1));
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(stderr.contains("cannot open the main window"), "{stderr}");
    }

    #[test]
    fn log_dir_is_created_with_startup_line_and_error() {
        let temp = tempfile::tempdir().unwrap();
        let logs = temp.path().join("not").join("yet");
        let output = annuaire_without_display()
            .env("ORTELIA_LOG_DIR", &logs)
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(1));
        let content = read_logs(&logs);
        let startup = content
            .lines()
            .find(|line| line.contains("starting Ortelia"))
            .unwrap_or_else(|| panic!("no startup line in:\n{content}"));
        assert!(startup.contains(" INFO "), "{startup}");
        assert!(startup.contains(env!("CARGO_PKG_VERSION")), "{startup}");
        assert!(startup.contains("linux"), "{startup}");
        assert!(startup.contains(std::env::consts::ARCH), "{startup}");
        assert!(
            content
                .lines()
                .any(|line| line.contains("ERROR") && line.contains("cannot open the main window")),
            "{content}"
        );
    }

    #[test]
    fn default_log_dir_follows_xdg_state_home() {
        let temp = tempfile::tempdir().unwrap();
        let output = annuaire_without_display()
            .env("XDG_STATE_HOME", temp.path())
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(1));
        let content = read_logs(&temp.path().join("ortelia").join("logs"));
        assert!(content.contains("starting Ortelia"), "{content}");
    }

    #[test]
    fn unusable_log_dir_gives_a_warning_and_startup_goes_on() {
        let temp = tempfile::tempdir().unwrap();
        let file = temp.path().join("regular-file");
        fs::write(&file, "").unwrap();
        let logs = file.join("logs");
        let output = annuaire_without_display()
            .env("ORTELIA_LOG_DIR", &logs)
            .output()
            .unwrap();
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(stderr.contains("warning"), "{stderr}");
        assert!(stderr.contains(&logs.display().to_string()), "{stderr}");
        // The startup went on until the window: same failure as without the warning.
        assert!(stderr.contains("cannot open the main window"), "{stderr}");
        assert_eq!(output.status.code(), Some(1));
    }

    /// Scenario "Code de sortie": an `app.json` named that does not exist.
    #[test]
    fn application_that_does_not_open_gives_code_1() {
        let temp = tempfile::tempdir().unwrap();
        let output = ortelia_without_display()
            .arg(temp.path().join("app.json"))
            .env("ORTELIA_LOG_DIR", temp.path().join("logs"))
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(1));
        let stderr = String::from_utf8_lossy(&output.stderr);
        let expected = temp.path().join("app.json").display().to_string();
        assert!(stderr.contains(&expected), "{stderr}");
        let log = read_logs(&temp.path().join("logs"));
        assert!(
            log.lines()
                .any(|line| line.contains("ERROR") && line.contains(&expected)),
            "{log}"
        );
    }

    /// Scenario "Dossier sans `app.json`" (`app-launch`): an empty application, and no file
    /// written; only the window fails, without a display.
    #[test]
    fn folder_without_application() {
        let temp = tempfile::tempdir().unwrap();
        let folder = temp.path().join("stock");
        fs::create_dir(&folder).unwrap();
        for design in [false, true] {
            let mut command = ortelia_without_display();
            command.arg(&folder);
            if design {
                command.arg("--design");
            }
            let logs = temp.path().join(format!("logs-{design}"));
            let output = command.env("ORTELIA_LOG_DIR", &logs).output().unwrap();
            let stderr = String::from_utf8_lossy(&output.stderr);
            assert!(!stderr.contains("app.json"), "{stderr}");
            assert!(stderr.contains("cannot open the main window"), "{stderr}");
            assert_eq!(read_logs(&logs).contains("design mode entered"), design);
        }
        assert_eq!(fs::read_dir(&folder).unwrap().count(), 0);
    }

    /// `command` with `lang` for only language variable: what the system gives.
    fn with_only_lang(command: &mut Command, lang: &str) {
        command
            .env("LANG", lang)
            .env_remove("LANGUAGE")
            .env_remove("LC_ALL")
            .env_remove("LC_MESSAGES");
    }

    /// Scenario "Langues journalisées" (`ui-language`): on a copy of the directory, so that a
    /// session state left in `test-data/` by a manual test chooses nothing.
    #[test]
    fn languages_are_logged() {
        let temp = tempfile::tempdir().unwrap();
        let app = temp.path().join("annuaire");
        fs::create_dir(&app).unwrap();
        for file in ["app.json", "annuaire.model.json", "personnes.json"] {
            fs::copy(annuaire().join(file), app.join(file)).unwrap();
        }
        fs::create_dir(app.join("icons")).unwrap();
        for entry in fs::read_dir(annuaire().join("icons")).unwrap() {
            let path = entry.unwrap().path();
            fs::copy(&path, app.join("icons").join(path.file_name().unwrap())).unwrap();
        }
        let logs = temp.path().join("logs");
        let mut command = ortelia_without_display();
        command.arg(&app).env("ORTELIA_LOG_DIR", &logs);
        with_only_lang(&mut command, "en_US.UTF-8");
        let output = command.output().unwrap();
        assert_eq!(output.status.code(), Some(1));
        let log = read_logs(&logs);
        let system = log
            .lines()
            .find(|line| line.contains("system languages"))
            .unwrap_or_else(|| panic!("{log}"));
        assert!(
            system.contains(" INFO ") && system.contains("en-US"),
            "{system}"
        );
        let current = log
            .lines()
            .find(|line| line.contains("current language"))
            .unwrap_or_else(|| panic!("{log}"));
        assert!(
            current.contains(" INFO ") && current.contains("language=\"en\""),
            "{current}"
        );
    }

    /// Scenario "Ouverture impossible en français" (`ui-texts`): the standard error stays in
    /// English, whatever the language of the system.
    #[test]
    fn standard_error_in_english() {
        let temp = tempfile::tempdir().unwrap();
        let mut command = ortelia_without_display();
        command
            .arg(temp.path().join("app.json"))
            .env("ORTELIA_LOG_DIR", temp.path().join("logs"));
        with_only_lang(&mut command, "fr_FR.UTF-8");
        let output = command.output().unwrap();
        assert_eq!(output.status.code(), Some(1));
        let stderr = String::from_utf8_lossy(&output.stderr);
        let expected = temp.path().join("app.json").display().to_string();
        assert!(stderr.contains(&expected), "{stderr}");
        // Texts of the French catalog that could appear in an error.
        for french in [
            "Impossible",
            "Quitter",
            "Certaines données",
            "libellé",
            "autres",
        ] {
            assert!(!stderr.contains(french), "{french}: {stderr}");
        }
    }

    /// Scenario "Erreur d'ouverture sur la sortie d'erreur" (`error-messages`): an error of
    /// `app.json` stays in English on the standard error, though the system speaks French.
    #[test]
    fn open_error_on_the_standard_error() {
        let temp = tempfile::tempdir().unwrap();
        let app = fs::read_to_string(annuaire().join("app.json"))
            .unwrap()
            .replace(r#""root": "Racine""#, r#""root": "Annuaire2""#);
        fs::write(temp.path().join("app.json"), app).unwrap();
        fs::copy(
            annuaire().join("annuaire.model.json"),
            temp.path().join("annuaire.model.json"),
        )
        .unwrap();
        let mut command = ortelia_without_display();
        command
            .arg(temp.path())
            .env("ORTELIA_LOG_DIR", temp.path().join("logs"));
        with_only_lang(&mut command, "fr_FR.UTF-8");
        let output = command.output().unwrap();
        assert_eq!(output.status.code(), Some(1));
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(stderr.contains("no class `Annuaire2`"), "{stderr}");
        assert!(!stderr.contains("aucune classe"), "{stderr}");
    }

    /// Scenario "Sans argument": from the folder of the directory, the application opens
    /// (only the window fails, without a display).
    #[test]
    fn without_argument_the_app_json_of_the_current_folder() {
        let temp = tempfile::tempdir().unwrap();
        let output = ortelia_without_display()
            .current_dir(annuaire())
            .env("ORTELIA_LOG_DIR", temp.path())
            .output()
            .unwrap();
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(!stderr.contains("app.json"), "{stderr}");
        assert!(stderr.contains("cannot open the main window"), "{stderr}");
    }
}
