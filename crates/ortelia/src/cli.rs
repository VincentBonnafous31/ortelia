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
mod tests;
