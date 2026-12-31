//! Tests of the writing of an export (specification `table-export`, "Écriture d'un export").

use std::fs;
use std::io::Write as _;
use std::sync::Arc;

use ortelia_config::AppFile;

use super::empty::app;
use super::model_imports::{model, workspace};
use super::*;
use crate::app::{SaveCause, SaveError};

fn export(context: &AppContext, path: &Path) -> Result<(), SaveError> {
    context.export(path, |writer| writer.write_all(b"new"))
}

/// Scenario "Fichier d'une source": every file of the application, by another path too.
#[test]
fn files_of_the_application_are_kept() {
    let _lock = lock();
    let dir = directory_app(Some(&test_file("annuaire/personnes.json")));
    let context = open(&dir);
    for name in [
        "personnes.json",
        "app.json",
        "annuaire.model.json",
        "icons/../personnes.json",
    ] {
        let file = dir.path().join(name);
        let before = fs::read(&file).expect("read");
        let cause = SaveCause::OwnFile;
        let expected = SaveError {
            file: file.clone(),
            cause,
        };
        assert_eq!(export(&context, &file), Err(expected));
        assert_eq!(fs::read(&file).expect("read"), before);
    }
}

/// The files that the model imports now, not only those read at the opening.
#[test]
fn model_files_since_the_opening() {
    let _lock = lock();
    let dir = tempfile::tempdir().expect("temp dir");
    let write = |name: &str, text: &str| fs::write(dir.path().join(name), text).expect("write");
    write("app.json", &app(""));
    write("a.model.json", &model(&["b.model.json"], "a", "A"));
    write("b.model.json", &model(&[], "b", "B"));
    let mut context = open(&dir);
    let refused = |context: &AppContext, name: &str| {
        let result = export(context, &dir.path().join(name));
        matches!(result, Err(error) if error.cause == SaveCause::OwnFile)
    };
    // As after the design mode.
    let file = AppFile::parse(&app(r#""model": { "file": "a.model.json" },"#)).expect("parse");
    context.file = Arc::new(file);
    assert!(refused(&context, "a.model.json"));
    assert!(refused(&context, "b.model.json"));
}

/// The files of the models that a source loads.
#[test]
fn files_of_the_imported_models() {
    let _lock = lock();
    let imported = model(&[], "b", "B");
    let dir = workspace(&["b.model.json"], &[("b.model.json", &imported)]);
    let context = open(&dir);
    let error = export(&context, &dir.path().join("b.model.json")).expect_err("refused");
    assert_eq!(error.cause, SaveCause::OwnFile);
}

/// Another file is replaced whole; scenario "Dossier absent".
#[test]
fn other_files() {
    let _lock = lock();
    let dir = directory_app(None);
    let context = open(&dir);
    let file = dir.path().join("export.json");
    fs::write(&file, "a longer text").expect("write");
    assert_eq!(export(&context, &file), Ok(()));
    assert_eq!(fs::read_to_string(&file).expect("read"), "new");
    // The source of the directory has no file yet: its name is reserved all the same.
    let persons = dir.path().join("personnes.json");
    assert!(export(&context, &persons).is_err());
    let other_path = dir.path().join("icons").join("..").join("personnes.json");
    assert!(export(&context, &other_path).is_err());

    let absent = dir.path().join("absent").join("export.json");
    let error = export(&context, &absent).expect_err("no folder");
    assert_eq!(error.file, absent);
    assert!(matches!(
        error.cause,
        SaveCause::System {
            kind: std::io::ErrorKind::NotFound,
            ..
        }
    ));
}
