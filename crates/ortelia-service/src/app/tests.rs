//! Tests of the opening of an application (specification `app-context`), with applications
//! written in temporary folders.

use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

use ortelia_model::builder::LoadErrorKind;
use ortelia_model::document::{Change, Target};
use ortelia_model::message::{MessageArg, UserMessage};
use ortelia_model::metamodel::ModelLoadErrorKind;
use ortelia_model::store::{LinkRef, ObjectId, Store};
use ortelia_model::validation::{Feature, ProblemKind, validate};
use ortelia_model::value::Value;
use tempfile::TempDir;

use super::{AppContext, OpenError, SourceError, SourceStatus};

/// `tracing` caches, per call site, whether a subscriber is interested: a test without
/// subscriber that reaches "source failed" first would hide the event from the test that
/// captures the log. The tests of the opening run one at a time.
static OPEN_TESTS: Mutex<()> = Mutex::new(());

pub(crate) fn lock() -> MutexGuard<'static, ()> {
    // A test that panicked while holding the lock "poisons" it; the lock is still usable.
    OPEN_TESTS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn test_data() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test-data")
}

fn test_file(path: &str) -> String {
    let path = test_data().join(path);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// A folder with the given files, `(name, content)`.
fn folder(files: &[(&str, &str)]) -> TempDir {
    let dir = TempDir::new().expect("temporary folder");
    for (name, content) in files {
        std::fs::write(dir.path().join(name), content).expect("write");
    }
    dir
}

/// An `app.json` with a model file and the sources `(id, file, target)`.
fn app_json(model: &str, root: &str, sources: &[(&str, &str, &str)]) -> String {
    let sources: Vec<String> = sources
        .iter()
        .map(|(id, file, target)| {
            format!(
                r#"{{ "_type_": "File", "id": "{id}", "format": "json", "file": "{file}", "target": "{target}" }}"#
            )
        })
        .collect();
    // A window that shows a list of the model.
    let data = match model {
        "reseau.model.json" => "/stations",
        "m.model.json" => "/a/b",
        _ => "/annuaire/personnes",
    };
    format!(
        r#"{{ "formatVersion": "0.67", "id": "test", "name": "Test", "presentations": {{}}, "icons": {{}}, "styles": {{}}, "actions": {{}}, "labels": {{ "languages": [{{ "code": "fr" }}] }},
             "model": {{ "file": "{model}", "root": "{root}" }},
             "sources": [ {} ],
             "window": {{ "content": {{ "_type_": "View", "id": "v",
                 "widget": {{ "_type_": "Table", "data": "{data}" }} }} }} }}"#,
        sources.join(", ")
    )
}

/// A network application in a temporary folder, with its data files `(name, content)` and its
/// sources `(id, file, target)`.
fn network_app(data: &[(&str, &str)], sources: &[(&str, &str, &str)]) -> TempDir {
    let app = app_json("reseau.model.json", "Reseau", sources);
    let model = test_file("reseau-meteo/reseau.model.json");
    let mut files = vec![
        ("app.json", app.as_str()),
        ("reseau.model.json", model.as_str()),
    ];
    files.extend_from_slice(data);
    folder(&files)
}

/// Copies the icons of the directory (`test-data/annuaire/icons/`) into `dir/icons`, beside an
/// `app.json` of the directory written there: an icon missing prevents the opening.
fn copy_icons(dir: &Path) {
    let icons = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test-data/annuaire/icons");
    crate::copy_files(&icons, &dir.join("icons"));
}

/// The directory application in a temporary folder, with another `personnes.json`, or none.
fn directory_app(persons: Option<&str>) -> TempDir {
    let app = test_file("annuaire/app.json");
    let model = test_file("annuaire/annuaire.model.json");
    let mut files = vec![
        ("app.json", app.as_str()),
        ("annuaire.model.json", model.as_str()),
    ];
    if let Some(persons) = persons {
        files.push(("personnes.json", persons));
    }
    let dir = folder(&files);
    copy_icons(dir.path());
    dir
}

fn open(dir: &TempDir) -> AppContext {
    AppContext::open(&dir.path().join("app.json")).unwrap_or_else(|e| panic!("{e}"))
}

fn open_error(dir: &TempDir) -> OpenError {
    AppContext::open(&dir.path().join("app.json")).expect_err("refused")
}

/// The identifiers of `lines`, each checked to give the file not found as its detail.
fn not_found_lines(lines: &[UserMessage]) -> Vec<&'static str> {
    for line in lines {
        let detail = match line.arg("detail") {
            Some(MessageArg::Message(detail)) => Some(detail.id),
            _ => None,
        };
        assert_eq!(detail, Some("system-not-found"), "{line:?}");
    }
    lines.iter().map(|line| line.id).collect()
}

/// The only child of a single reference, named in the class of `obj`.
fn child(store: &Store, obj: ObjectId, reference: &str) -> ObjectId {
    let children = children(store, obj, reference);
    assert_eq!(children.len(), 1, "{reference}");
    children[0]
}

fn children<'s>(store: &'s Store, obj: ObjectId, reference: &str) -> &'s [ObjectId] {
    let model = store.model();
    let id = model
        .class(store.class_of(obj))
        .reference(reference)
        .unwrap_or_else(|| panic!("{reference}"));
    store.children(obj, id)
}

fn text(store: &Store, obj: ObjectId, attr: &str) -> String {
    let model = store.model();
    let id = model
        .class(store.class_of(obj))
        .attribute(attr)
        .unwrap_or_else(|| panic!("{attr}"));
    match store.get(obj, id) {
        Value::Str(text) => text.to_owned(),
        other => panic!("{attr}: {other:?}"),
    }
}

/// The single link of the reference `reference` of `obj`.
fn link<'s>(store: &'s Store, obj: ObjectId, reference: &str) -> Option<LinkRef<'s>> {
    let class = store.model().class(store.class_of(obj));
    store.link(obj, class.reference(reference).expect(reference))
}

fn class_name(store: &Store, obj: ObjectId) -> &str {
    store.model().class(store.class_of(obj)).name()
}

/// The persons of the directory of an open application.
fn persons(context: &AppContext) -> Vec<String> {
    let store = context.document().store();
    let directory = child(store, context.document().root(), "annuaire");
    children(store, directory, "personnes")
        .iter()
        .map(|&p| text(store, p, "nom"))
        .collect()
}

// --- Opening ---

/// Scenario "Annuaire ouvert".
#[test]
fn directory_opened() {
    let _lock = lock();
    let context = AppContext::open(&test_data().join("annuaire/app.json")).expect("open");
    let store = context.document().store();
    assert_eq!(class_name(store, context.document().root()), "Racine");
    let names = persons(&context);
    assert_eq!(names.len(), 10);
    assert_eq!(names.first().map(String::as_str), Some("Dupont"));
    assert_eq!(names.last().map(String::as_str), Some("Garcia"));
    let source = &context.sources()[0];
    assert_eq!(source.id, "personnes");
    assert!(
        matches!(source.status, SourceStatus::Loaded { .. }),
        "{:?}",
        source.status
    );
    assert_eq!(validate(store), []);
    assert_eq!(context.app().id, "annuaire");
    // Scenario "Annuaire sans avertissement de configuration".
    assert!(context.warnings().is_empty(), "{:?}", context.warnings());
}

/// Scenario "Fichier de modèle introuvable".
#[test]
fn model_file_not_found() {
    let _lock = lock();
    let dir = folder(&[("app.json", &app_json("absent.model.json", "Racine", &[]))]);
    let error = open_error(&dir);
    assert!(
        matches!(
            error,
            OpenError::Io {
                kind: ErrorKind::NotFound,
                ..
            }
        ),
        "{error}"
    );
    assert!(error.to_string().contains("absent.model.json"), "{error}");
    assert_eq!(
        not_found_lines(&error.user_messages()),
        ["system-file-line"]
    );
}

/// An `app.json` that does not exist: the error of the system, by its kind.
#[test]
fn app_file_not_found() {
    let _lock = lock();
    let dir = folder(&[]);
    let error = open_error(&dir);
    assert!(
        matches!(
            error,
            OpenError::Io {
                kind: ErrorKind::NotFound,
                ..
            }
        ),
        "{error}"
    );
    assert_eq!(error.lines(), [error.to_string()]);
    assert_eq!(
        not_found_lines(&error.user_messages()),
        ["system-file-line"]
    );
}

/// Scenario "Modèle qui ne compile pas".
#[test]
fn model_that_does_not_compile() {
    let model = r#"{ "formatVersion": "0.12", "packages": [ { "name": "p", "classes": [
        { "name": "Racine", "attributes": [ { "name": "age", "type": "Entier" } ] } ] } ] }"#;
    let _lock = lock();
    let dir = folder(&[
        ("app.json", &app_json("faux.model.json", "Racine", &[])),
        ("faux.model.json", model),
    ]);
    let error = open_error(&dir);
    let OpenError::Model(errors) = &error else {
        panic!("{error}")
    };
    assert_eq!(errors.len(), 1, "{error}");
    assert!(
        matches!(errors[0].kind, ModelLoadErrorKind::Compile(_)),
        "{error}"
    );
    let message = error.to_string();
    for part in ["faux.model.json", "Racine", "age"] {
        assert!(message.contains(part), "{part}: {message}");
    }
}

/// Scenario "Modèle à plusieurs erreurs" (`app-launch`): one line per error, each citing the
/// model file.
#[test]
fn model_with_several_errors() {
    let model = r#"{ "formatVersion": "0.12", "packages": [ { "name": "p", "classes": [
        { "name": "Racine", "attributes": [ { "name": "age", "type": "Entier" } ] },
        { "name": "Autre", "attributes": [ { "name": "taille", "type": "Reel" } ] } ] } ] }"#;
    let _lock = lock();
    let dir = folder(&[
        ("app.json", &app_json("faux.model.json", "Racine", &[])),
        ("faux.model.json", model),
    ]);
    let error = open_error(&dir);
    let lines = error.lines();
    assert_eq!(lines.len(), 2, "{lines:?}");
    for (line, type_name) in lines.iter().zip(["Entier", "Reel"]) {
        assert!(
            line.contains("faux.model.json") && line.contains(type_name),
            "{line}"
        );
    }
    let messages = error.user_messages();
    let ids: Vec<&str> = messages.iter().map(|message| message.id).collect();
    assert_eq!(ids, ["model-file", "model-file"]);
}

/// Scenario "Nom réservé inconnu" (`app-config`).
#[test]
fn reserved_names_refused() {
    let _lock = lock();
    let dir = folder(&[("app.json", &app_json("ortelia:inconnu", "Model", &[]))]);
    let error = open_error(&dir);
    assert!(
        matches!(&error, OpenError::Model(errors) if errors.len() == 1),
        "{error}"
    );
    assert!(error.to_string().contains("ortelia:inconnu"), "{error}");
}

/// Scenario "Métamodèle cité par son nom réservé" (`app-config`): the editor of models opens
/// without a file `ortelia:metamodel` in its folder.
#[test]
fn metamodel_cited_by_its_reserved_name() {
    let _lock = lock();
    let dir = TempDir::new().expect("temporary folder");
    let path = crate::test_apps::copy_model_editor(dir.path());
    assert!(!path.with_file_name("ortelia:metamodel").exists());
    // Scenario "Métamodèle intégré cité" (`model-editor`).
    let app =
        ortelia_config::AppFile::parse(&crate::test_apps::design_text("app.json")).expect("app");
    assert_eq!(app.model.expect("a model").file, "editor.model.json");
    let editor = ortelia_model::metamodel::ModelFile::parse(&crate::test_apps::design_text(
        "editor.model.json",
    ))
    .expect("editor.model.json");
    let imports: Vec<&str> = editor.imports.iter().map(|i| i.model.as_str()).collect();
    assert_eq!(imports, ["ortelia:metamodel", "ortelia:app"]);
    let context = AppContext::open(&path).unwrap_or_else(|error| panic!("{error}"));
    let model = context.document().store().model();
    assert!(model.metamodel_class("Model").is_some());
    assert!(model.class_id("Workspace").is_some());
}

/// An error in `app.json` names it: when reading it, and when checking it.
#[test]
fn error_in_app_json() {
    let _lock = lock();
    let model = test_file("annuaire/annuaire.model.json");
    for app in [
        "{ \"formatVersion\": \"0.12\" ".to_owned(),
        app_json("annuaire.model.json", "Racinne", &[]),
    ] {
        let dir = folder(&[("app.json", &app), ("annuaire.model.json", &model)]);
        let error = open_error(&dir);
        assert!(matches!(error, OpenError::App { .. }), "{error}");
        assert!(error.to_string().contains("app.json"), "{error}");
    }
}

/// Scenario "Ouverture avec avertissement": a label whose element names nothing.
#[test]
fn opening_with_a_warning() {
    let _lock = lock();
    let app = test_file("annuaire/app.json").replacen(
        r#""element": "Personne.notes""#,
        r#""element": "Personne.nmo""#,
        1,
    );
    let model = test_file("annuaire/annuaire.model.json");
    let data = test_file("annuaire/personnes.json");
    let dir = folder(&[
        ("app.json", &app),
        ("annuaire.model.json", &model),
        ("personnes.json", &data),
    ]);
    copy_icons(dir.path());
    let context = open(&dir);
    assert_eq!(persons(&context).len(), 10);
    let warnings: Vec<String> = context.warnings().iter().map(ToString::to_string).collect();
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    assert!(warnings[0].contains("Personne.nmo"), "{warnings:?}");
}

// --- Root and skeleton ---

/// Scenario "Squelette de l'annuaire".
#[test]
fn skeleton_of_the_directory() {
    let _lock = lock();
    let dir = directory_app(Some(&test_file("annuaire/personnes.json")));
    let context = open(&dir);
    let document = context.document();
    let journal = document.journal();
    assert_eq!(journal.len(), 2);
    let store = document.store();
    let root = document.root();
    let directory = child(store, root, "annuaire");
    let racine = store.model().class(store.class_of(root));
    assert_eq!(
        journal[0].changes,
        [Change::Created {
            obj: directory,
            class: store.class_of(directory),
            parent: root,
            reference: racine.reference("annuaire").expect("annuaire"),
            index: 0
        }]
    );
    assert_eq!(class_name(store, directory), "Annuaire");
    assert!(matches!(journal[1].changes[..], [Change::Replaced { .. }]));
}

/// A small model: a single reference `a`, whose class has two lists `b` and `c`.
const SHARED_MODEL: &str = r#"{ "formatVersion": "0.12", "packages": [ { "name": "p", "classes": [
    { "name": "Racine", "references": [ { "name": "a", "type": "A", "upperBound": 1 } ] },
    { "name": "A", "references": [
        { "name": "b", "type": "X", "upperBound": -1 },
        { "name": "c", "type": "X", "upperBound": -1 } ] },
    { "name": "X", "attributes": [ { "name": "nom", "type": "String" } ] } ] } ] }"#;

/// Scenario "Objet intermédiaire commun à deux cibles".
#[test]
fn intermediate_object_shared_by_two_targets() {
    let _lock = lock();
    let app = app_json(
        "m.model.json",
        "Racine",
        &[("b", "b.json", "/a/b"), ("c", "c.json", "/a/c")],
    );
    let dir = folder(&[
        ("app.json", &app),
        ("m.model.json", SHARED_MODEL),
        ("b.json", r#"[ { "nom": "b1" }, { "nom": "b2" } ]"#),
        ("c.json", r#"[ { "nom": "c1" } ]"#),
    ]);
    let context = open(&dir);
    let store = context.document().store();
    let a = child(store, context.document().root(), "a");
    assert_eq!(children(store, a, "b").len(), 2);
    assert_eq!(text(store, children(store, a, "c")[0], "nom"), "c1");
    // One object created by the skeleton.
    assert_eq!(context.document().journal()[0].changes.len(), 1);
}

// --- Sources ---

const STATIONS: &str =
    r#"[ { "code": "S1", "nom": "Brest" }, { "code": "S2", "nom": "Quimper" } ]"#;
const ZONES: &str = r#"[ { "code": "Z1" } ]"#;

/// Scenario "Deux sources dans deux branches".
#[test]
fn two_sources_in_two_branches() {
    let _lock = lock();
    let dir = network_app(
        &[("stations.json", STATIONS), ("zones.json", ZONES)],
        &[
            ("stations", "stations.json", "/stations"),
            ("zones", "zones.json", "/zones"),
        ],
    );
    let context = open(&dir);
    let document = context.document();
    let store = document.store();
    let root = document.root();
    let names: Vec<String> = children(store, root, "stations")
        .iter()
        .map(|&s| text(store, s, "nom"))
        .collect();
    assert_eq!(names, ["Brest", "Quimper"]);
    assert_eq!(children(store, root, "zones").len(), 1);
    // No intermediate object: one transaction per source, in the order of `app.json`.
    let targets: Vec<Target> = document
        .journal()
        .iter()
        .map(|t| match t.changes[..] {
            [Change::Replaced { target, .. }] => target,
            ref other => panic!("{other:?}"),
        })
        .collect();
    let sources: Vec<Target> = context.sources().iter().map(|s| s.target).collect();
    assert_eq!(targets, sources);
    assert_eq!(targets.len(), 2);
}

/// Scenario "Source à la racine".
#[test]
fn source_at_the_root() {
    let _lock = lock();
    let network = r#"{ "nom": "Bretagne", "stations": [ { "code": "S1", "nom": "Brest" } ] }"#;
    let dir = network_app(
        &[("reseau.json", network)],
        &[("reseau", "reseau.json", "/")],
    );
    let context = open(&dir);
    let document = context.document();
    let root = document.root();
    assert_eq!(text(document.store(), root, "nom"), "Bretagne");
    assert_eq!(context.sources()[0].target, Target::Root);
    assert_eq!(
        document.journal().last().expect("transaction").changes,
        [Change::Replaced {
            target: Target::Root,
            objects: vec![root]
        }]
    );
}

/// Scenario "Fichier de données absent".
#[test]
fn data_file_missing() {
    let _lock = lock();
    let dir = directory_app(None);
    let context = open(&dir);
    assert!(persons(&context).is_empty());
    let source = &context.sources()[0];
    let SourceStatus::Failed(
        error @ SourceError::Io {
            kind: ErrorKind::NotFound,
            ..
        },
    ) = &source.status
    else {
        panic!("{:?}", source.status)
    };
    assert!(error.to_string().contains("personnes.json"), "{error}");
    assert_eq!(
        not_found_lines(&error.user_messages(source.location.as_deref().expect("file"))),
        ["system-file-line"]
    );
}

/// Scenario "Données refusées dans une source sur deux".
#[test]
fn data_refused_in_one_source_of_two() {
    let _lock = lock();
    let stations = r#"[ { "code": "S1", "nom": "Brest" }, { "code": "S2", "nmo": "Quimper" } ]"#;
    let dir = network_app(
        &[("stations.json", stations), ("zones.json", ZONES)],
        &[
            ("stations", "stations.json", "/stations"),
            ("zones", "zones.json", "/zones"),
        ],
    );
    let context = open(&dir);
    let store = context.document().store();
    let root = context.document().root();
    assert!(children(store, root, "stations").is_empty());
    assert_eq!(children(store, root, "zones").len(), 1);
    let SourceStatus::Failed(SourceError::Data(failure)) = &context.sources()[0].status else {
        panic!("{:?}", context.sources()[0].status)
    };
    assert_eq!(failure.error_count, 1);
    assert_eq!(
        failure.errors[0].kind,
        LoadErrorKind::UnknownKey { key: "nmo".into() }
    );
    assert_eq!(failure.errors[0].path.to_string(), "/stations/1");
    assert!(matches!(
        context.sources()[1].status,
        SourceStatus::Loaded { .. }
    ));
}

// --- State of each source ---

/// Scenario "Personne sans nom".
#[test]
fn person_without_a_name() {
    let _lock = lock();
    let dir = directory_app(Some(
        r#"[ { "nom": "A" }, { "nom": "B" }, { "prenom": "C" }, { "nom": "D" } ]"#,
    ));
    let context = open(&dir);
    assert!(matches!(
        context.sources()[0].status,
        SourceStatus::Loaded { .. }
    ));
    let store = context.document().store();
    let directory = child(store, context.document().root(), "annuaire");
    let persons = children(store, directory, "personnes");
    assert_eq!(persons.len(), 4);
    // The name missing is a problem of validation, not of the source.
    let problems = validate(store);
    assert_eq!(problems.len(), 1);
    let nom = store
        .model()
        .class(store.class_of(persons[2]))
        .attribute("nom");
    assert_eq!(
        (problems[0].object, problems[0].feature, &problems[0].kind),
        (
            persons[2],
            Some(Feature::Attribute(nom.expect("nom"))),
            &ProblemKind::Required { lower_bound: 1 }
        )
    );
}

/// Scenario "Lien entre source et branche".
#[test]
fn link_between_source_and_branch() {
    let _lock = lock();
    let context = AppContext::open(&test_data().join("annuaire/app.json")).expect("open");
    let document = context.document();
    let store = document.store();
    let directory = child(store, document.root(), "annuaire");
    let source = &context.sources()[0];
    assert_eq!(
        source.target,
        Target::Reference {
            parent: directory,
            reference: store
                .model()
                .class(store.class_of(directory))
                .reference("personnes")
                .expect("personnes")
        }
    );
    assert!(
        source
            .location
            .as_deref()
            .expect("file")
            .ends_with("personnes.json")
    );
    assert_eq!(source.location, source.default_file);
    let SourceStatus::Loaded { integrated_at, .. } = source.status else {
        panic!("{:?}", source.status)
    };
    let last = document.journal().last().expect("transaction");
    assert_eq!(integrated_at, last.revision);
    assert!(
        matches!(last.changes[..], [Change::Replaced { target, .. }] if target == source.target)
    );
}

// --- Log ---

/// In-memory log output shared between the subscriber and the test.
#[derive(Clone, Default)]
pub(crate) struct SharedBuffer(pub(crate) std::sync::Arc<Mutex<Vec<u8>>>);

impl std::io::Write for SharedBuffer {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// Scenario "Valeur fautive non journalisée": the log gives the application, the files, the
/// counts and the path of the error, never a value of the data.
#[test]
fn offending_value_not_logged() {
    let _lock = lock();
    let stations = r#"[ { "code": "S1", "nom": "Brest", "altitude": "haute" } ]"#;
    let dir = network_app(
        &[("stations.json", stations), ("zones.json", ZONES)],
        &[
            ("stations", "stations.json", "/stations"),
            ("zones", "zones.json", "/zones"),
        ],
    );
    let buffer = SharedBuffer::default();
    let writer = buffer.clone();
    // A closure returning a writer is a `MakeWriter` for tracing-subscriber.
    let subscriber = tracing_subscriber::fmt()
        .with_writer(move || writer.clone())
        .with_ansi(false)
        .finish();
    // Installed for this thread only: no global subscriber shared with other tests.
    let context = tracing::subscriber::with_default(subscriber, || open(&dir));
    assert!(matches!(
        context.sources()[0].status,
        SourceStatus::Failed(SourceError::Data(_))
    ));
    let log = String::from_utf8(buffer.0.lock().expect("log").clone()).expect("UTF-8");
    for part in [
        "source failed",
        "stations.json",
        "/stations/0/altitude",
        "errors=1",
        "source loaded",
        "objects=1",
        "application opened",
        "app=test",
    ] {
        assert!(log.contains(part), "{part}:\n{log}");
    }
    // Long enough not to appear by chance in the name of the temporary folder.
    for value in ["haute", "Brest"] {
        assert!(!log.contains(value), "{value}:\n{log}");
    }
}

/// A folder in place of the file of a source: on Linux it opens and its reading fails; on
/// Windows its opening fails. Either way, the message gives the file.
#[test]
fn folder_in_place_of_a_data_file() {
    let _lock = lock();
    let dir = directory_app(None);
    std::fs::create_dir(dir.path().join("personnes.json")).expect("folder");
    let context = open(&dir);
    let source = &context.sources()[0];
    let SourceStatus::Failed(error) = &source.status else {
        panic!("{:?}", source.status)
    };
    let lines = error.user_messages(source.location.as_deref().expect("file"));
    assert_eq!(
        lines.iter().map(|l| l.id).collect::<Vec<_>>(),
        ["system-file-line"],
        "{lines:?}"
    );
}

mod config;
mod empty;
mod examples;
mod export;
mod icons;
mod imports;
mod links;
mod model_files;
mod model_imports;
mod rebuild;
mod saving;
mod sources;
mod start;

/// Scenarios "Application de design ouverte sur l'annuaire" and "Icônes incluses" (`design-mode`): the application of design is read from the files built into Ortelia, its
/// icons included, and its source `modele` from the model file given.
#[test]
fn application_of_design_opened_on_a_model() {
    let _lock = lock();
    let model = test_data().join("annuaire/annuaire.model.json");
    let context = AppContext::open_design(&model, None).unwrap_or_else(|error| panic!("{error}"));
    assert!(context.warnings().is_empty(), "{:?}", context.warnings());
    assert_eq!(context.app().icons.len(), context.icons().len());
    assert!(!context.icons().is_empty());
    let source = &context.sources()[0];
    assert_eq!(source.location.as_deref(), Some(model.as_path()));
    assert!(
        matches!(source.status, SourceStatus::Loaded { .. }),
        "{:?}",
        source.status
    );
    // The types of base, a built-in file read as data.
    assert!(matches!(
        context.sources()[1].status,
        SourceStatus::Loaded { .. }
    ));
    // Its model is never written to a built-in file.
    let error = crate::fs::write_atomically(&crate::builtin::design_app(), |_| Ok(()))
        .expect_err("refused");
    assert_eq!(error.kind(), std::io::ErrorKind::PermissionDenied);
}

/// Scenario "Fichier inclus introuvable" (`design-mode`): a built-in name that designates no
/// file is an error of the system on that name.
#[test]
fn unknown_built_in_application() {
    let _lock = lock();
    let error = AppContext::open(Path::new("ortelia:design/absent.json")).expect_err("absent");
    assert!(
        matches!(
            &error,
            OpenError::Io {
                kind: std::io::ErrorKind::NotFound,
                ..
            }
        ),
        "{error}"
    );
}

/// The folder of the paths written in an object is that of the file of its source, even for a
/// branch still empty; an object that no source holds has none, nor the branch of a source
/// without file.
#[test]
fn folder_of_the_paths_of_an_object() {
    let _lock = lock();
    let app = app_json(
        "reseau.model.json",
        "Reseau",
        &[
            ("stations", "donnees/stations.json", "/stations"),
            ("zones", "zones.json", "/zones"),
        ],
    )
    .replace(r#""file": "zones.json", "#, "");
    let model = test_file("reseau-meteo/reseau.model.json");
    let dir = folder(&[("app.json", &app), ("reseau.model.json", &model)]);
    std::fs::create_dir(dir.path().join("donnees")).expect("a folder");
    std::fs::write(dir.path().join("donnees/stations.json"), STATIONS).expect("written");
    let context = open(&dir);
    let root = context.document().root();
    let station = children(context.document().store(), root, "stations")[0];
    let data = dir.path().join("donnees");
    assert_eq!(context.folder_of(station), Some(data.as_path()));
    assert_eq!(context.folder_of(root), None);
    let targets: Vec<Target> = context.sources().iter().map(|s| s.target).collect();
    assert_eq!(context.folder_in(targets[0]), Some(data.as_path()));
    assert_eq!(context.folder_in(targets[1]), None);
}
