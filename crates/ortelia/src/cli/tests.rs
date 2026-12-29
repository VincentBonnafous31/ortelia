//! Tests of the module `cli`.

use super::*;

fn parse_strs(args: &[&str]) -> Result<Command, UsageError> {
    parse(args.iter().map(OsString::from))
}

fn test_data() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test-data")
}

#[test]
fn no_argument_runs_the_application() {
    assert_eq!(
        parse_strs(&[]),
        Ok(Command::Run {
            path: None,
            design: false
        })
    );
}

#[test]
fn new_application_in_a_folder_only() {
    let dir = test_data();
    let new = |path: &Path| is_new_application(Some(path), &app_file(Some(path)));
    assert!(new(&dir));
    assert!(!new(&dir.join("annuaire")));
    assert!(!new(&dir.join("missing")));
    assert!(!new(&dir.join("missing/app.json")));
}

/// A link whose target is missing is an error to show, not a new application.
#[cfg(unix)]
#[test]
fn broken_link_is_not_a_new_application() {
    let dir = tempfile::tempdir().unwrap();
    std::os::unix::fs::symlink("missing.json", dir.path().join(APP_FILE)).unwrap();
    assert!(!is_new_application(
        Some(dir.path()),
        &app_file(Some(dir.path()))
    ));
}

#[test]
fn path_argument() {
    assert_eq!(
        parse_strs(&["examples/annuaire"]),
        Ok(Command::Run {
            path: Some(PathBuf::from("examples/annuaire")),
            design: false
        })
    );
}

/// Scenarios "Annuaire en mode design" and "Option après le chemin" (`app-launch`).
#[test]
fn design_before_or_after_the_path() {
    let design = Ok(Command::Run {
        path: Some(PathBuf::from("examples/annuaire")),
        design: true,
    });
    assert_eq!(parse_strs(&["--design", "examples/annuaire"]), design);
    assert_eq!(parse_strs(&["examples/annuaire", "--design"]), design);
    assert_eq!(
        parse_strs(&["--design"]),
        Ok(Command::Run {
            path: None,
            design: true
        })
    );
}

/// Scenario "Deux chemins avec le mode design", and `--design` twice or with `--help`.
#[test]
fn design_with_extra_arguments() {
    let error = parse_strs(&["--design", "examples/annuaire", "autre"]).unwrap_err();
    assert_eq!(error.argument, "autre");
    assert!(error.to_string().contains("--help"));
    assert_eq!(
        parse_strs(&["--design", "--design"]).unwrap_err().argument,
        "--design"
    );
    assert_eq!(
        parse_strs(&["--design", "--help"]).unwrap_err().argument,
        "--help"
    );
}

/// Scenario "Aide demandée": the help names `--design`.
#[test]
fn help_names_the_design_mode() {
    assert!(HELP.contains("--design"));
}

#[test]
fn version_and_help() {
    assert_eq!(parse_strs(&["--version"]), Ok(Command::Version));
    assert_eq!(parse_strs(&["--help"]), Ok(Command::Help));
}

/// Scenario "Option inconnue".
#[test]
fn unknown_argument_is_an_error() {
    let error = parse_strs(&["--frobnicate"]).unwrap_err();
    assert_eq!(error.argument, "--frobnicate");
    let message = error.to_string();
    assert!(message.contains("--frobnicate"), "{message}");
    assert!(message.contains("--help"), "{message}");
}

#[test]
fn extra_argument_is_an_error() {
    let error = parse_strs(&["--version", "extra"]).unwrap_err();
    assert_eq!(error.argument, "extra");
}

/// Scenario "Deux chemins".
#[test]
fn two_paths_are_an_error() {
    let error = parse_strs(&["examples/annuaire", "autre"]).unwrap_err();
    assert_eq!(error.argument, "autre");
    assert!(error.to_string().contains("--help"));
}

/// Scenario "Aide demandée" (the text; the exit code is tested on the executable).
#[test]
fn help_lists_the_options_and_the_path() {
    assert!(HELP.contains("--version"));
    assert!(HELP.contains("--help"));
    assert!(HELP.contains("PATH"));
}

/// Scenario "Dossier".
#[test]
fn folder_gives_its_app_json() {
    let folder = test_data().join("annuaire");
    assert_eq!(app_file(Some(&folder)), folder.join("app.json"));
}

/// Scenario "Fichier".
#[test]
fn file_gives_itself() {
    let file = test_data().join("annuaire/app.json");
    assert_eq!(app_file(Some(&file)), file);
}

/// Scenario "Sans argument": `app.json`, relative to the current folder.
#[test]
fn no_path_gives_the_app_json_of_the_current_folder() {
    assert_eq!(app_file(None), PathBuf::from("app.json"));
}
