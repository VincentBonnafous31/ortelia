//! Tests of the state of the sources and of the operations on one source (specification
//! `data-sources`), and of the locations given at the opening (`session-state`).

use std::fs;

use ortelia_model::store::Position;

use super::super::SourceLocation;
use super::*;

/// The codes of the stations of a network application.
fn station_codes(context: &AppContext) -> Vec<String> {
    let store = context.document().store();
    children(store, context.document().root(), "stations")
        .iter()
        .map(|&s| text(store, s, "code"))
        .collect()
}

/// The network with its two sources, `stations` and `zones`.
fn network() -> TempDir {
    network_app(
        &[("stations.json", STATIONS), ("zones.json", ZONES)],
        &[
            ("stations", "stations.json", "/stations"),
            ("zones", "zones.json", "/zones"),
        ],
    )
}

/// Changes the name of the first station, in one transaction.
fn rename_first_station(context: &mut AppContext, name: &str) {
    let root = context.document().root();
    let store = context.document().store();
    let station = children(store, root, "stations")[0];
    let nom = store
        .model()
        .class(store.class_of(station))
        .attribute("nom")
        .expect("nom");
    context
        .document_mut()
        .edit()
        .set(station, nom, Value::Str(name))
        .expect("set");
}

/// Scenario "Source de l'annuaire": loaded, its location the `file` of `app.json`, not
/// modified.
#[test]
fn state_of_the_source_of_the_directory() {
    let _lock = lock();
    let dir = directory_app(Some(&example("annuaire/personnes.json")));
    let context = open(&dir);
    let source = &context.sources()[0];
    assert_eq!(source.location, Some(dir.path().join("personnes.json")));
    assert_eq!(source.default_file, source.location);
    assert!(matches!(source.status, SourceStatus::Loaded { .. }));
    assert!(!context.is_source_modified(0));
    assert!(context.missing_files().is_empty());
}

/// Scenario "Source sans fichier": loaded, without location, an empty list, not modified.
#[test]
fn source_without_file() {
    let _lock = lock();
    let dir = directory_app(None);
    let app = example("annuaire/app.json").replace(r#""file": "personnes.json","#, "");
    fs::write(dir.path().join("app.json"), app).expect("write");
    let context = open(&dir);
    let source = &context.sources()[0];
    assert_eq!(
        (source.location.as_ref(), source.default_file.as_ref()),
        (None, None)
    );
    assert!(matches!(source.status, SourceStatus::Loaded { .. }));
    assert!(persons(&context).is_empty());
    assert!(context.modified_sources().is_empty());
}

/// Scenario "Modèle vide de l'éditeur": a `Model` of format 0.4, without package.
#[test]
fn empty_model_of_the_editor() {
    let _lock = lock();
    let dir = TempDir::new().expect("temporary folder");
    crate::copy_model_editor(&examples(), dir.path());
    let path = dir.path().join("model-editor/app.json");
    let app = fs::read_to_string(&path)
        .expect("read")
        .replace(r#""file": "../annuaire/annuaire.model.json","#, "");
    fs::write(&path, app).expect("write");
    let context = AppContext::open(&path).unwrap_or_else(|e| panic!("{e}"));
    let store = context.document().store();
    let model = child(store, context.document().root(), "model");
    assert_eq!(class_name(store, model), "Model");
    assert_eq!(text(store, model, "formatVersion"), "0.4");
    assert!(children(store, model, "packages").is_empty());
    assert_eq!(context.sources()[0].location, None);
    assert!(context.modified_sources().is_empty());
}

/// Scenario "Une source modifiée sur deux".
#[test]
fn one_source_modified_of_two() {
    let _lock = lock();
    let dir = network();
    let mut context = open(&dir);
    rename_first_station(&mut context, "Morlaix");
    assert!(context.is_source_modified(0));
    assert!(!context.is_source_modified(1));
}

/// Requirement "Nouvelle source": the branch emptied, no location, loaded, not modified; a later
/// change modifies it.
#[test]
fn source_reset() {
    let _lock = lock();
    let dir = network();
    let mut context = open(&dir);
    rename_first_station(&mut context, "Morlaix");
    let revision = context.document().revision();
    context.reset_source(0);
    assert_eq!(context.document().revision(), revision + 1);
    assert!(station_codes(&context).is_empty());
    let source = &context.sources()[0];
    assert_eq!(source.location, None);
    assert_eq!(source.default_file, Some(dir.path().join("stations.json")));
    assert!(!context.is_source_modified(0));
    let root = context.document().root();
    let store = context.document().store();
    let stations = store
        .model()
        .class(store.class_of(root))
        .reference("stations")
        .expect("stations");
    let station = store.model().class_id("Station").expect("Station");
    context
        .document_mut()
        .edit()
        .create_child(root, stations, Position::End, station)
        .expect("create");
    assert!(context.is_source_modified(0));
    // The file is unchanged.
    assert_eq!(
        fs::read_to_string(dir.path().join("stations.json")).expect("read"),
        STATIONS
    );
}

/// Requirement "Ouvrir une source": the file read replaces the branch and becomes the location;
/// the source is loaded and not modified.
#[test]
fn source_loaded_from_another_file() {
    let _lock = lock();
    let dir = network();
    fs::write(
        dir.path().join("autres.json"),
        r#"[ { "code": "S9", "nom": "Brest" } ]"#,
    )
    .expect("write");
    let mut context = open(&dir);
    rename_first_station(&mut context, "Morlaix");
    let path = dir.path().join("autres.json");
    assert_eq!(context.load_source_from(0, &path).expect("load"), 1);
    assert_eq!(station_codes(&context), ["S9"]);
    assert_eq!(context.sources()[0].location, Some(path));
    assert!(context.modified_sources().is_empty());
}

/// Requirement "Échec de l'ouverture d'une source": nothing changes.
#[test]
fn failed_loading_changes_nothing() {
    let _lock = lock();
    let dir = network();
    fs::write(dir.path().join("mauvais.json"), "[ { ").expect("write");
    let mut context = open(&dir);
    rename_first_station(&mut context, "Morlaix");
    let revision = context.document().revision();
    let error = context
        .load_source_from(0, &dir.path().join("mauvais.json"))
        .expect_err("refused");
    assert!(matches!(error, SourceError::Data(_)), "{error:?}");
    let error = context
        .load_source_from(0, &dir.path().join("absent.json"))
        .expect_err("refused");
    assert!(matches!(error, SourceError::Io { .. }), "{error:?}");
    assert_eq!(context.document().revision(), revision);
    assert_eq!(station_codes(&context), ["S1", "S2"]);
    assert_eq!(
        context.sources()[0].location,
        Some(dir.path().join("stations.json"))
    );
    assert!(context.is_source_modified(0));
}

/// Requirement "Recharger une source": the changes are given up; a source that failed and has
/// a location becomes loaded once its file reads.
#[test]
fn source_reloaded() {
    let _lock = lock();
    let dir = network_app(
        &[("stations.json", STATIONS), ("zones.json", "[ { ")],
        &[
            ("stations", "stations.json", "/stations"),
            ("zones", "zones.json", "/zones"),
        ],
    );
    let mut context = open(&dir);
    rename_first_station(&mut context, "Morlaix");
    assert_eq!(context.reload_source(0).expect("reload"), 2);
    let store = context.document().store();
    let first = children(store, context.document().root(), "stations")[0];
    assert_eq!(text(store, first, "nom"), "Brest");
    assert!(!context.is_source_modified(0));

    assert!(matches!(
        context.sources()[1].status,
        SourceStatus::Failed(_)
    ));
    fs::write(dir.path().join("zones.json"), ZONES).expect("write");
    assert_eq!(context.reload_source(1).expect("reload"), 1);
    assert!(matches!(
        context.sources()[1].status,
        SourceStatus::Loaded { .. }
    ));
}

/// Requirement "Enregistrer une source sous un autre nom": the file written, the old one
/// unchanged, the new location, not modified; after a failure, nothing changes.
#[test]
fn source_saved_as() {
    let _lock = lock();
    let dir = network();
    let mut context = open(&dir);
    rename_first_station(&mut context, "Morlaix");
    let other = dir.path().join("copie.json");
    assert_eq!(context.save_source_as(0, &other), Ok(2));
    assert!(
        fs::read_to_string(&other)
            .expect("read")
            .contains("Morlaix")
    );
    assert_eq!(
        fs::read_to_string(dir.path().join("stations.json")).expect("read"),
        STATIONS
    );
    assert_eq!(context.sources()[0].location, Some(other.clone()));
    assert!(!context.is_source_modified(0));

    rename_first_station(&mut context, "Brest");
    let nowhere = dir.path().join("absent/copie.json");
    let error = context.save_source_as(0, &nowhere).expect_err("refused");
    assert_eq!(error.file, nowhere);
    assert_eq!(context.sources()[0].location, Some(other));
    assert!(context.is_source_modified(0));
}

/// Requirement "Journal des opérations sur une source": the source, the operation, the file and
/// the count, never a value of the data.
#[test]
fn operations_logged() {
    let _lock = lock();
    let dir = network();
    let buffer = SharedBuffer::default();
    let writer = buffer.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(move || writer.clone())
        .with_ansi(false)
        .finish();
    tracing::subscriber::with_default(subscriber, || {
        let mut context = open(&dir);
        rename_first_station(&mut context, "Morlaix");
        context
            .save_source_as(0, &dir.path().join("copie.json"))
            .expect("save");
        context
            .load_source_from(0, &dir.path().join("absent.json"))
            .expect_err("no file");
        context.reload_source(0).expect("reload");
        context.reset_source(1);
    });
    let log = String::from_utf8(buffer.0.lock().expect("log").clone()).expect("UTF-8");
    for part in [
        "source saved as",
        "copie.json",
        "objects=2",
        "source not opened",
        "absent.json",
        "source opened",
        "source emptied",
        "source=zones",
    ] {
        assert!(log.contains(part), "{part}:\n{log}");
    }
    for value in ["Morlaix", "Quimper"] {
        assert!(!log.contains(value), "{value}:\n{log}");
    }
}

/// Requirement "Emplacement des sources restauré": the file given is read in place of the
/// `file`; a missing one gives the `file` and a missing file; an unknown source is ignored.
#[test]
fn locations_given_at_the_opening() {
    let _lock = lock();
    let dir = network();
    fs::write(
        dir.path().join("autres.json"),
        r#"[ { "code": "S9", "nom": "Brest" } ]"#,
    )
    .expect("write");
    let path = dir.path().join("app.json");
    let other = dir.path().join("autres.json");
    let gone = dir.path().join("disparu.json");
    let context = AppContext::open_with(
        &path,
        &[
            SourceLocation {
                source: "stations".into(),
                file: other.clone(),
            },
            SourceLocation {
                source: "zones".into(),
                file: gone.clone(),
            },
            SourceLocation {
                source: "inconnue".into(),
                file: other.clone(),
            },
        ],
    )
    .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(station_codes(&context), ["S9"]);
    assert_eq!(context.sources()[0].location, Some(other));
    assert_eq!(
        context.sources()[1].location,
        Some(dir.path().join("zones.json"))
    );
    assert_eq!(
        context.missing_files(),
        [SourceLocation {
            source: "zones".into(),
            file: gone
        }]
    );
    assert!(context.modified_sources().is_empty());
}
