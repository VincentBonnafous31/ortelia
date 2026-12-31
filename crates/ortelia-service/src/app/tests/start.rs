//! Applications without a file, or whose files have errors (specifications `new-application` and
//! `application-repair`).

use std::fs;
use std::path::Path;

use super::*;
use crate::app::{DesignFile, SaveCause, repairable_files};

/// An empty folder named `stock`, in a temporary folder.
fn stock() -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().expect("a folder");
    let folder = dir.path().join("stock");
    fs::create_dir(&folder).expect("created");
    (dir, folder)
}

fn is_empty(folder: &Path) -> bool {
    fs::read_dir(folder).expect("the folder").next().is_none()
}

/// The configuration that the design mode begins with, once written, opens without problem: it
/// follows the versions of the format.
#[test]
fn start_files_written_open() {
    let (_dir, folder) = stock();
    let app = AppContext::empty(&folder.join("app.json"), "fr", true);
    assert_eq!(app.app().name, "stock");
    assert!(app.can_design());
    let files = app.design_files().expect("files to edit");
    assert!(matches!(&files.model, DesignFile::ToCreate { path, .. }
        if path.ends_with("stock.model.json")));

    let mut design = AppContext::open_design_files(files.model, Some(files.configuration))
        .unwrap_or_else(|e| panic!("{e}"));
    let to_create: Vec<usize> = (0..design.sources().len())
        .filter(|&index| design.sources()[index].to_create)
        .collect();
    assert_eq!(to_create.len(), 2);
    assert!(design.modified_sources().is_empty());
    assert!(is_empty(&folder));
    for index in to_create {
        design.save(index).unwrap_or_else(|e| panic!("{e}"));
        assert!(!design.sources()[index].to_create);
    }

    let app = AppContext::open(&folder.join("app.json")).unwrap_or_else(|e| panic!("{e}"));
    assert!(app.warnings().is_empty());
    assert_eq!(app.app().languages, ["fr"]);
    assert!(app.model_file().expect("a model").exists());
}

/// Scenario "Fichier apparu entre-temps" (`new-application`), in the service.
#[test]
fn file_that_appeared_is_kept() {
    let (_dir, folder) = stock();
    let file = folder.join("app.json");
    let files = AppContext::empty(&file, "fr", true)
        .design_files()
        .expect("files");
    let mut design =
        AppContext::open_design_files(files.model, Some(files.configuration)).expect("design");
    fs::write(&file, "{}").expect("written");
    let index = (design
        .sources()
        .iter()
        .position(|s| s.location.as_deref() == Some(&file)))
    .expect("the configuration");
    let error = design.save(index).expect_err("it exists");
    let kind = std::io::ErrorKind::AlreadyExists;
    assert!(matches!(error.cause, SaveCause::System { kind: found, .. } if found == kind));
    assert_eq!(fs::read_to_string(&file).expect("read"), "{}");
    assert!(design.sources()[index].to_create);
}

/// Scenarios of « Application réparable » (`application-repair`).
#[test]
fn what_can_be_repaired() {
    let dir = tempfile::tempdir().expect("a folder");
    let app = dir.path().join("app.json");
    let model = dir.path().join("annuaire.model.json");
    let app_text = test_file("annuaire/app.json");
    let model_text = test_file("annuaire/annuaire.model.json");
    let repairable = |app_text: &str, model_text: &str| {
        fs::write(&app, app_text).expect("written");
        fs::write(&model, model_text).expect("written");
        assert!(
            AppContext::open(&app).is_err(),
            "the application must not open"
        );
        repairable_files(&app).is_some()
    };
    let renamed = model_text.replace("\"Racine\"", "\"Base\"");
    assert!(repairable(&app_text, &renamed));
    // A model that does not compile, a required key missing, no icon (their folder is absent).
    assert!(repairable(
        &app_text,
        &model_text.replace("\"String\"", "\"Texte\"")
    ));
    assert!(repairable(
        &app_text.replace("\"name\": \"Annuaire des personnes\",", ""),
        &model_text
    ));
    assert!(repairable(&app_text, &model_text));

    assert!(!repairable(
        app_text.trim_end().trim_end_matches('}'),
        &model_text
    ));
    let version = format!("\"{}\"", ortelia_config::APP_FORMAT_VERSION);
    assert!(!repairable(
        &app_text.replace(&version, "\"0.29\""),
        &model_text
    ));
    assert!(!repairable(
        &app_text.replace("\"window\"", "\"fenetre\""),
        &model_text
    ));
    assert!(!repairable(&app_text, "{"));
    let reserved = app_text.replace("annuaire.model.json", "ortelia:metamodel");
    assert!(!repairable(&reserved, &model_text));
    fs::write(&app, &app_text).expect("written");
    fs::remove_file(&model).expect("removed");
    assert!(repairable_files(&app).is_none());
}
