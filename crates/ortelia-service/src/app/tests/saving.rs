//! Tests of the saving of the sources (specification `data-saving`): modified sources, writing,
//! failures.

use std::fs;

use ortelia_model::store::Position;

use super::*;

/// The attribute `name` of the class of `obj`.
fn attr(store: &Store, obj: ObjectId, name: &str) -> ortelia_model::metamodel::AttrId {
    store
        .model()
        .class(store.class_of(obj))
        .attribute(name)
        .unwrap_or_else(|| panic!("{name}"))
}

/// The person of the directory whose `nom` is `name`.
fn person(context: &AppContext, name: &str) -> ObjectId {
    let store = context.document().store();
    let directory = child(store, context.document().root(), "annuaire");
    *children(store, directory, "personnes")
        .iter()
        .find(|&&p| text(store, p, "nom") == name)
        .unwrap_or_else(|| panic!("no {name}"))
}

/// Sets the first name of `name` to `first_name`, in one transaction.
fn set_first_name(context: &mut AppContext, name: &str, first_name: &str) {
    let obj = person(context, name);
    let prenom = attr(context.document().store(), obj, "prenom");
    let mut edit = context.document_mut().edit();
    edit.set(obj, prenom, Value::Str(first_name)).expect("set");
}

/// The directory with the persons of `test-data/`.
fn directory() -> TempDir {
    directory_app(Some(&test_file("annuaire/personnes.json")))
}

/// Nothing changed since the opening: no modified source.
#[test]
fn not_modified_at_opening() {
    let _lock = lock();
    let dir = directory();
    assert!(open(&dir).modified_sources().is_empty());
}

/// Scenario "Prénom enregistré" of the service: a `Set` modifies the source, its writing gives
/// the file read back with the new value, and the source is no longer modified.
#[test]
fn first_name_saved() {
    let _lock = lock();
    let dir = directory();
    let mut context = open(&dir);
    set_first_name(&mut context, "Dupont", "Anne");
    assert_eq!(context.modified_sources(), [0]);
    assert_eq!(context.save(0), Ok(10));
    assert!(context.modified_sources().is_empty());
    let SourceStatus::Loaded { saved_at, .. } = context.sources()[0].status else {
        panic!("loaded")
    };
    assert_eq!(saved_at, context.document().revision());
    // Read back by a new opening.
    let again = open(&dir);
    let dupont = person(&again, "Dupont");
    assert_eq!(text(again.document().store(), dupont, "prenom"), "Anne");
    assert_eq!(persons(&again), persons(&context));
}

/// A creation or a deletion in a branch modifies its source only.
#[test]
fn creation_and_deletion() {
    let _lock = lock();
    let dir = network_app(
        &[("stations.json", STATIONS), ("zones.json", ZONES)],
        &[
            ("stations", "stations.json", "/stations"),
            ("zones", "zones.json", "/zones"),
        ],
    );
    let mut context = open(&dir);
    let root = context.document().root();
    let store = context.document().store();
    let model = store.model();
    let stations = model
        .class(store.class_of(root))
        .reference("stations")
        .expect("stations");
    let station = model.class_id("Station").expect("Station");
    let zone = children(store, root, "zones")[0];
    context
        .document_mut()
        .edit()
        .create_child(root, stations, Position::End, station)
        .expect("created");
    assert_eq!(context.modified_sources(), [0]);
    assert_eq!(context.save(0), Ok(3));
    context.document_mut().edit().delete(zone).expect("deleted");
    assert_eq!(context.modified_sources(), [1]);
}

/// Scenario "Source en échec" of the service: a source that failed is never modified, even if
/// its branch changes.
#[test]
fn failed_source_never_modified() {
    let _lock = lock();
    let dir = network_app(
        &[("stations.json", STATIONS)],
        &[
            ("stations", "stations.json", "/stations"),
            ("zones", "zones.json", "/zones"),
        ],
    );
    let mut context = open(&dir);
    assert!(matches!(
        context.sources()[1].status,
        SourceStatus::Failed(_)
    ));
    let root = context.document().root();
    let store = context.document().store();
    let model = store.model();
    let zones = model
        .class(store.class_of(root))
        .reference("zones")
        .expect("zones");
    let zone = model.class_id("ZoneAlerte").expect("ZoneAlerte");
    context
        .document_mut()
        .edit()
        .create_child(root, zones, Position::End, zone)
        .expect("created");
    assert!(context.modified_sources().is_empty());
    assert!(!dir.path().join("zones.json").exists());
}

/// Scenario "Personne sans nom" of the service: written as it is, and still reported by the
/// validation.
#[test]
fn invalid_data_written() {
    let _lock = lock();
    let dir = directory_app(Some(r#"[ { "nom": "Dupont" }, { "prenom": "Sans nom" } ]"#));
    let mut context = open(&dir);
    set_first_name(&mut context, "Dupont", "Anne");
    assert_eq!(context.save(0), Ok(2));
    assert_eq!(
        ortelia_model::validation::validate(context.document().store()).len(),
        1
    );
    let written = fs::read_to_string(dir.path().join("personnes.json")).expect("read");
    assert_eq!(written.matches("\"nom\"").count(), 1, "{written}");
}

/// Scenario "Dossier en lecture seule" of the service: the error of the system, the file
/// unchanged, no temporary file, and the source still modified.
#[cfg(unix)]
#[test]
fn read_only_folder() {
    use std::os::unix::fs::PermissionsExt;

    use crate::app::{SaveCause, SaveError};

    let _lock = lock();
    let dir = directory();
    let file = dir.path().join("personnes.json");
    let before = fs::read_to_string(&file).expect("read");
    let mut context = open(&dir);
    set_first_name(&mut context, "Dupont", "Anne");
    let mode = fs::Permissions::from_mode;
    fs::set_permissions(dir.path(), mode(0o555)).expect("read only");
    let result = context.save(0);
    // Writable again, so that the folder can be removed, before any assertion.
    fs::set_permissions(dir.path(), mode(0o755)).expect("writable");
    let Err(SaveError {
        file: failed,
        cause: SaveCause::System { kind, .. },
    }) = result
    else {
        panic!("{result:?}")
    };
    assert_eq!(kind, ErrorKind::PermissionDenied);
    assert_eq!(failed, file);
    assert_eq!(fs::read_to_string(&file).expect("read"), before);
    let mut names: Vec<String> = fs::read_dir(dir.path())
        .expect("folder")
        .map(|e| e.expect("entry").file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    assert_eq!(
        names,
        ["annuaire.model.json", "app.json", "icons", "personnes.json"]
    );
    assert_eq!(context.modified_sources(), [0]);
}

/// Deletes the directory, which holds the branch of the source `personnes`, in one transaction.
fn delete_directory(context: &mut AppContext) {
    let directory = child(
        context.document().store(),
        context.document().root(),
        "annuaire",
    );
    context
        .document_mut()
        .edit()
        .delete(directory)
        .expect("delete");
}

/// The text of the file of the persons, without its blanks.
fn persons_file(dir: &TempDir) -> String {
    let text = fs::read_to_string(dir.path().join("personnes.json")).expect("read");
    text.split_whitespace().collect()
}

/// Scenario "Annuaire supprimé": the source is modified, written as an empty list, and the
/// directory read back has no person.
#[test]
fn directory_deleted() {
    let _lock = lock();
    let dir = directory();
    let mut context = open(&dir);
    delete_directory(&mut context);
    assert_eq!(context.modified_sources(), [0]);
    assert_eq!(context.save(0), Ok(0));
    assert_eq!(persons_file(&dir), "[]");
    assert!(context.modified_sources().is_empty());
    let again = open(&dir);
    assert!(persons(&again).is_empty());
}

/// Scenario "Personne ajoutée puis annuaire supprimé".
#[test]
fn person_added_then_directory_deleted() {
    let _lock = lock();
    let dir = directory();
    let mut context = open(&dir);
    let store = context.document().store();
    let directory = child(store, context.document().root(), "annuaire");
    let model = store.model();
    let personnes = model
        .class(store.class_of(directory))
        .reference("personnes")
        .expect("personnes");
    let personne = model.class_id("Personne").expect("Personne");
    context
        .document_mut()
        .edit()
        .create_child(directory, personnes, Position::End, personne)
        .expect("create");
    delete_directory(&mut context);
    assert_eq!(context.modified_sources(), [0]);
    assert_eq!(context.save(0), Ok(0));
    assert_eq!(persons_file(&dir), "[]");
    assert!(context.modified_sources().is_empty());
}
