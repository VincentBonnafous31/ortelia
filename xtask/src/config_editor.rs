//! `cargo xtask config-editor`: writes the configuration editor of the tests, and the copy of
//! the directory that it edits, to try it by hand. The editor is not an example, and is not
//! built into Ortelia: see `test_apps` in `ortelia-service`.

use std::io;
use std::path::{Path, PathBuf};

use ortelia_service::test_apps;

pub const USAGE: &str = "usage: cargo xtask config-editor --out <folder>

  --out  folder to write, created if needed: the editor goes to config-editor/ and the
         directory it edits to annuaire/, which must not exist yet";

/// Parses the arguments that follow `config-editor`: the folder to write.
pub fn parse_args(args: &[String]) -> Result<PathBuf, String> {
    match args {
        [option, folder] if option == "--out" => Ok(PathBuf::from(folder)),
        [option] if option == "--out" => Err("--out: missing value".to_owned()),
        [] => Err("--out is required".to_owned()),
        [option, ..] => Err(format!("unexpected arguments from `{option}`")),
    }
}

/// Writes the editor and the directory in `out`: the `app.json` to open. Writes nothing if one
/// of the two is already there, which may hold some work.
pub fn run(out: &Path) -> io::Result<PathBuf> {
    for name in ["config-editor", "annuaire"] {
        let path = out.join(name);
        if path.exists() {
            let message = format!("{} already exists", path.display());
            return Err(io::Error::new(io::ErrorKind::AlreadyExists, message));
        }
    }
    std::fs::create_dir_all(out)?;
    Ok(test_apps::copy_config_editor(out))
}

#[cfg(test)]
mod tests {
    use super::*;
    use ortelia_service::app::{AppContext, SourceStatus};

    /// Scenario "Dossier neuf".
    #[test]
    fn new_folder() {
        let dir = tempfile::tempdir().expect("temporary folder");
        let out = dir.path().join("essai/config");
        let app = run(&out).expect("write");
        let context = AppContext::open(&app).unwrap_or_else(|e| panic!("{e}"));
        assert!(context.warnings().is_empty());
        let loaded = |status: &SourceStatus| matches!(status, SourceStatus::Loaded { .. });
        assert!(context.sources().iter().all(|s| loaded(&s.status)));
        let edited = out.join("annuaire/app.json");
        AppContext::open(&edited).unwrap_or_else(|e| panic!("{e}"));
    }

    /// Scenario "Travail déjà commencé": with both folders, or only one.
    #[test]
    fn work_already_started() {
        let dir = tempfile::tempdir().expect("temporary folder");
        run(dir.path()).expect("write");
        let edited = dir.path().join("annuaire/app.json");
        std::fs::write(&edited, "work").expect("write");
        let error = run(dir.path()).expect_err("refused");
        assert!(error.to_string().contains("config-editor"), "{error}");
        std::fs::remove_dir_all(dir.path().join("config-editor")).expect("remove");
        let error = run(dir.path()).expect_err("refused");
        assert!(error.to_string().contains("annuaire"), "{error}");
        assert_eq!(std::fs::read_to_string(&edited).expect("read"), "work");
        assert!(!dir.path().join("config-editor").exists());
    }

    #[test]
    fn arguments() {
        let args =
            |args: &[&str]| parse_args(&args.iter().map(|a| a.to_string()).collect::<Vec<_>>());
        assert_eq!(args(&["--out", "a"]), Ok(PathBuf::from("a")));
        for wrong in [&[][..], &["--out"], &["--in", "a"], &["--out", "a", "b"]] {
            assert!(args(wrong).is_err(), "{wrong:?}");
        }
    }
}
