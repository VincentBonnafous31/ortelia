//! Command line parsing. With three options and one path, a parsing library brings nothing.

use std::ffi::OsString;
use std::fmt;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

/// What the user asked for on the command line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    /// Opens the application at `path` (a folder or an `app.json`), or the `app.json` of the
    /// current folder; in design mode with `--design`.
    Run { path: Option<PathBuf>, design: bool },
    /// `--version`
    Version,
    /// `--help`
    Help,
}

/// Text printed by `--help`.
pub const HELP: &str = "\
Ortelia: build data applications without code.

Usage: ortelia [OPTION]
       ortelia [--design] [PATH]

Arguments:
  PATH        the application to open: a folder that contains an app.json, or the
              app.json file itself (default: the app.json of the current folder)

Options:
  --design    open the application in design mode, its window of design beside it
  --version   print the version and exit
  --help      print this help and exit
";

/// The name of the file of an application, in its folder.
const APP_FILE: &str = "app.json";

/// An argument that is not recognised (exit code 2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UsageError {
    /// The argument as typed, made printable if it is not valid Unicode.
    pub argument: String,
}

impl fmt::Display for UsageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "unrecognised argument '{}'\nRun 'ortelia --help' for the list of options.",
            self.argument
        )
    }
}

/// Parses the arguments, program name excluded.
///
/// The arguments are `OsString`s (as returned by `std::env::args_os`) because `std::env::args`
/// panics on an argument that is not valid Unicode, and a path need not be valid Unicode.
pub fn parse(args: impl IntoIterator<Item = OsString>) -> Result<Command, UsageError> {
    let mut args = args.into_iter();
    let mut path = None;
    let mut design = false;
    let mut first = true;
    while let Some(arg) = args.next() {
        match arg.to_str() {
            // `--version` and `--help` stand alone: nothing before, nothing after.
            Some(option @ ("--version" | "--help")) if first => {
                if let Some(extra) = args.next() {
                    return Err(usage_error(&extra));
                }
                return Ok(match option {
                    "--version" => Command::Version,
                    _ => Command::Help,
                });
            }
            // Before or after the path, once.
            Some("--design") if !design => design = true,
            // Any other option is unknown, `--design` twice too; anything else is the path of the
            // application, once.
            Some(option) if option.starts_with('-') => return Err(usage_error(&arg)),
            _ if path.is_none() => path = Some(PathBuf::from(arg)),
            _ => return Err(usage_error(&arg)),
        }
        first = false;
    }
    Ok(Command::Run { path, design })
}

fn usage_error(argument: &OsString) -> UsageError {
    UsageError {
        argument: argument.to_string_lossy().into_owned(),
    }
}

/// The `app.json` to open: the one of a folder, the file given, or the one of the current
/// folder (a relative path, which the system resolves against the current folder).
pub fn app_file(path: Option<&Path>) -> PathBuf {
    match path {
        Some(path) if path.is_dir() => path.join(APP_FILE),
        Some(path) => path.to_owned(),
        None => PathBuf::from(APP_FILE),
    }
}

/// `true` if `file`, the `app.json` to open for `path`, is that of an existing folder that has
/// none yet: a new application. A path that does not exist, or a file named, is an error to show.
pub fn is_new_application(path: Option<&Path>, file: &Path) -> bool {
    // Certainly absent: a link broken or a folder that cannot be entered is an error to show.
    let absent = matches!(file.symlink_metadata(), Err(e) if e.kind() == ErrorKind::NotFound);
    path.is_none_or(Path::is_dir) && absent
}

#[cfg(test)]
mod tests {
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
}
