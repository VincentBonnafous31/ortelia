//! Tests of the applications that begin in a folder without `app.json`, or that do not open and
//! are repaired in the window of design (specifications `new-application` and
//! `application-repair`, deltas of `configuration-preview`, `configuration-editor`,
//! `design-mode` and `session-state`).

use std::path::PathBuf;

use ortelia_service::builtin::DESIGN_MODEL_SOURCE;
use serde_json::{Value as Json, json};

use super::configuration::{configure, edit_source, reasons};
use super::*;
use crate::state::DialogKind;
use crate::test_support::{entry, file_names, outline};
use crate::tests::list_sizes::{design_heights, resize_columns};

/// An empty folder named `stock`.
pub(super) fn stock() -> (TempDir, PathBuf) {
    let dir = tempfile::tempdir().expect("temporary folder");
    let folder = dir.path().join("stock");
    fs::create_dir(&folder).expect("created");
    (dir, folder)
}

/// The new application of `folder`, in design mode, on a French system.
pub(super) fn begin(folder: &Path) -> AppState {
    let mut state = AppState::new_application(folder, &["fr-FR".into()]);
    state.prepare();
    state.dispatch(Intent::ToggleDesign);
    assert!(state.design().is_some(), "design mode");
    editor(&mut state).prepare();
    state
}

/// Changes the model edited, as it would be written, in one transaction.
pub(super) fn remodel(state: &mut AppState, change: impl FnOnce(&mut Json)) {
    edit_source(state, DESIGN_MODEL_SOURCE, change);
}

pub(super) fn save_design(state: &mut AppState) {
    state.dispatch(in_design(Intent::Save));
    let dialog = editor(state).dialog().map(|d| d.lines.to_vec());
    assert_eq!(dialog, None);
}

/// The model of the scenario "De rien à une table".
fn stock_model(json: &mut Json) {
    json["packages"] = json!([{ "name": "stock", "classes": [
        { "name": "Stock", "references": [
            { "name": "articles", "type": "Article", "upperBound": -1 } ] },
        { "name": "Article", "attributes": [
            { "name": "nom", "type": "String", "identifier": true, "lowerBound": 1 } ] },
    ] }]);
}

fn stock_configuration(json: &mut Json) {
    json["model"]["root"] = json!("Stock");
    json["sources"] = json!([{ "_type_": "File", "id": "articles", "format": "json",
        "file": "articles.json", "target": "/articles" }]);
    json["actions"]["items"] = json!([{ "_type_": "Create", "id": "ajouter", "owner": "Stock",
        "reference": "articles", "label": "ajouter" }]);
    json["labels"]["items"] = json!([
        { "_type_": "TextLabel", "key": "ajouter",
            "texts": [{ "lang": "fr", "text": "Ajouter" }] },
        { "_type_": "ElementLabel", "element": "Article.nom",
            "texts": [{ "lang": "fr", "text": "Nom" }] }]);
    json["window"]["content"] = json!({ "_type_": "View", "id": "table", "widget": {
        "_type_": "Table", "data": "/articles",
        "toolbar": [{ "_type_": "Item", "action": "ajouter" }] } });
}

pub(super) fn rows(state: &AppState, view: &str) -> usize {
    match state.view(view) {
        Some(ViewRef::Table(table)) => table.row_count(),
        _ => panic!("no table {view}"),
    }
}

/// Names the last object created in the main window.
fn name_last(state: &mut AppState, class: &str, attr: &str, name: &str) {
    state.change_document(|document| {
        let model = document.model().clone();
        let class = model.class_id(class).expect("class");
        let root = document.root();
        let obj = (document.store().descendants(root).into_iter())
            .rfind(|&obj| document.store().class_of(obj) == class);
        let attr = model.class(class).attribute(attr).expect("attribute");
        (document.edit())
            .set(obj.expect("an object"), attr, Value::Str(name))
            .expect("set");
    });
}

// --- New application ---

/// Scenarios "Dossier vide" and "Rien d'écrit".
#[test]
fn empty_folder() {
    let (_dir, folder) = stock();
    let mut state = AppState::new_application(&folder, &["fr-FR".into()]);
    state.prepare();
    let window = state.window();
    assert_eq!(
        (window.title.as_str(), window.width, window.height),
        ("stock", 1000.0, 700.0)
    );
    assert!(state.dialog().is_none() && !state.can_repair());
    assert_eq!(state.exit_code(), 0);
    let bar = state.menu_bar().expect("the menu bar");
    assert!(outline(&bar)[0].starts_with("Fichier"));
    drop(bar);

    state.dispatch(Intent::ToggleDesign);
    state.dispatch(Intent::ToggleDesign);
    assert!(state.design().is_none());
    state.dispatch(Intent::RequestClose);
    assert!(state.quit_requested());
    state.save_session();
    assert_eq!(file_names(&folder), [""; 0]);
}

/// Scenarios "Configuration et modèle de départ" and "Dossier vide" (`app-launch`).
#[test]
fn start_content() {
    let (_dir, folder) = stock();
    let mut state = begin(&folder);
    assert_eq!(reasons(&mut state), [""; 0]);
    configure(&mut state, |json| {
        assert_eq!(json["name"], "stock");
        assert_eq!(json["labels"]["languages"], json!([{ "code": "fr" }]));
        assert_eq!(json["model"], json!({ "file": "stock.model.json" }));
    });
    remodel(&mut state, |json| assert!(json.get("packages").is_none()));
    let design = editor(&mut state);
    assert_eq!(design.validation_count(), None);
    assert!(design.warnings.is_empty());
}

/// Scenario "Modèle déjà présent": and Recharger, greyed for `app.json` alone.
#[test]
fn model_already_there() {
    let (_dir, folder) = stock();
    let model = test_file("annuaire/annuaire.model.json");
    fs::write(folder.join("stock.model.json"), &model).expect("written");
    let mut state = begin(&folder);
    element(&state, "Class", "Personne");
    let bar = editor(&mut state).menu_bar().expect("the menu bar");
    let greyed = |label: &str| {
        let node = entry(&bar, label).expect("entry");
        outline(std::slice::from_ref(node))[0].contains("[off]")
    };
    assert!(greyed("Recharger la configuration"));
    assert!(!greyed("Recharger le modèle"));
}

/// Scenario "Enregistrer sans rien changer".
#[test]
fn saved_without_change() {
    let (_dir, folder) = stock();
    let mut state = begin(&folder);
    assert!(!editor(&mut state).is_modified());
    save_design(&mut state);
    assert_eq!(file_names(&folder), ["app.json", "stock.model.json"]);
    let state = AppState::open(&folder.join("app.json"));
    assert!(state.open_errors().is_empty() && state.warnings.is_empty());
}

/// Scenario "Modification abandonnée".
#[test]
fn changes_given_up() {
    let (_dir, folder) = stock();
    let mut state = begin(&folder);
    remodel(&mut state, stock_model);
    configure(&mut state, stock_configuration);
    state.prepare();
    assert_eq!(rows(&state, "table"), 0);
    state.dispatch(Intent::ToggleDesign);
    assert!(editor(&mut state).dialog().is_some());
    state.dispatch(in_design(Intent::Quit));
    assert!(state.design().is_none());
    state.prepare();
    assert!(matches!(state.content(), crate::MainContent::Nothing));
    assert_eq!(state.window().title, "stock");
    assert!(!state.is_modified());
    assert_eq!(file_names(&folder), [""; 0]);
}

/// Scenario "Fichier apparu entre-temps".
#[test]
fn file_appeared() {
    let (_dir, folder) = stock();
    let mut state = begin(&folder);
    fs::write(folder.join("app.json"), "{}").expect("written");
    state.dispatch(in_design(Intent::Save));
    let design = editor(&mut state);
    assert_eq!(design.dialog, Some(DialogKind::SaveFailed));
    let lines = design.dialog().expect("dialog").lines.join("\n");
    assert!(
        lines.contains("app.json") && lines.contains("existe déjà"),
        "{lines}"
    );
    assert_eq!(
        fs::read_to_string(folder.join("app.json")).expect("read"),
        "{}"
    );
}

/// Scenarios "De rien à une table" and "Enregistrée puis rouverte".
#[test]
fn from_nothing_to_a_table() {
    let (_dir, folder) = stock();
    let mut state = begin(&folder);
    remodel(&mut state, stock_model);
    configure(&mut state, stock_configuration);
    assert_eq!(reasons(&mut state), [""; 0]);
    state.prepare();
    assert_eq!(rows(&state, "table"), 0);
    assert!(!state.is_modified());
    state.dispatch(Intent::Action {
        view: "table".into(),
        action: "ajouter".into(),
    });
    state.prepare();
    assert_eq!(rows(&state, "table"), 1);
    name_last(&mut state, "Article", "nom", "Vis");
    assert!(state.is_modified());
    assert_eq!(file_names(&folder), [""; 0]);

    state.dispatch(Intent::Save);
    assert!(state.dialog.is_some());
    state.dispatch(Intent::SaveModelAndData);
    assert!(state.dialog().is_none(), "{:?}", state.dialog());
    assert_eq!(
        file_names(&folder),
        ["app.json", "articles.json", "stock.model.json"]
    );
    let mut state = AppState::open(&folder.join("app.json"));
    state.prepare();
    assert!(state.warnings.is_empty(), "{:?}", state.warnings);
    assert_eq!(rows(&state, "table"), 1);
    let articles = fs::read_to_string(folder.join("articles.json")).expect("read");
    assert!(articles.contains("Vis"));
}

/// Scenario "Nom du modèle à créer" (`configuration-editor`).
#[test]
fn model_to_create_renamed() {
    let (_dir, folder) = stock();
    let mut state = begin(&folder);
    let name = |json: &mut Json| json["model"]["file"] = json!("articles.model.json");
    configure(&mut state, name);
    assert_eq!(editor(&mut state).validation_count(), None);
    save_design(&mut state);
    assert_eq!(file_names(&folder), ["app.json", "articles.model.json"]);
}

/// Scenario "Nom d'un fichier existant" (`configuration-editor`).
#[test]
fn model_to_create_named_as_a_file() {
    let (_dir, folder) = stock();
    let model = test_file("annuaire/annuaire.model.json");
    fs::write(folder.join("articles.model.json"), &model).expect("written");
    let mut state = begin(&folder);
    configure(&mut state, |json| {
        json["model"]["file"] = json!("articles.model.json")
    });
    let lines = reasons(&mut state).join("\n");
    assert!(lines.contains("articles.model.json"), "{lines}");
}

/// Scenarios "Application sans modèle" and "Application sans modèle enregistrée"
/// (`design-mode`).
#[test]
fn application_without_model() {
    let (_dir, folder) = stock();
    let app = r#"{ "formatVersion": "0.72", "id": "essai", "name": "Essai", "presentations": {}, "icons": {}, "styles": {}, "actions": {},
        "labels": { "languages": [ { "code": "fr" } ] }, "window": {} }"#;
    fs::write(folder.join("app.json"), app).expect("written");
    let mut state = AppState::open(&folder.join("app.json"));
    state.dispatch(Intent::ToggleDesign);
    assert_eq!(reasons(&mut state), [""; 0]);
    save_design(&mut state);
    assert_eq!(file_names(&folder), ["app.json"]);
    assert_eq!(
        fs::read_to_string(folder.join("app.json")).expect("read"),
        app
    );
    // Named by its configuration, the model is written with it, though it did not change.
    configure(&mut state, |json| {
        assert!(json.get("model").is_none());
        json["model"] = json!({ "file": "essai.model.json" });
    });
    save_design(&mut state);
    assert_eq!(file_names(&folder), ["app.json", "essai.model.json"]);
    assert!(
        AppState::open(&folder.join("app.json"))
            .open_errors()
            .is_empty()
    );
}

// --- Data files to create (`configuration-preview`) ---

fn data_file(name: &'static str) -> impl FnOnce(&mut Json) {
    move |json| json["sources"][0]["file"] = json!(name)
}

/// Scenarios "Source à créer" and "Nom corrigé avant d'enregistrer".
#[test]
fn data_file_to_create() {
    let (dir, mut state) = directory();
    configure(&mut state, data_file("nouveau.json"));
    state.prepare();
    assert_eq!(rows(&state, "personnes"), 0);
    assert!(state.dialog().is_none() && !state.is_modified());
    assert!(state.warnings.is_empty(), "{:?}", state.warnings);
    assert!(!dir.path().join("nouveau.json").exists());

    configure(&mut state, data_file("gens.json"));
    save_design(&mut state);
    assert!(!dir.path().join("nouveau.json").exists());
    let written: Json = serde_json::from_str(&read(&dir, "gens.json")).expect("JSON");
    assert_eq!(written, json!([]));
    assert!(open_dir(&dir).warnings.is_empty());
}

/// Scenario "Objet ajouté avant d'enregistrer".
#[test]
fn object_added_before_the_saving() {
    let (dir, mut state) = directory();
    configure(&mut state, data_file("nouveau.json"));
    state.prepare();
    state.dispatch(Intent::Action {
        view: "personnes".into(),
        action: "ajouter-personne".into(),
    });
    name_last(&mut state, "Personne", "nom", "Noether");
    // The configuration alone changed: no question, and it is not written.
    state.dispatch(Intent::Save);
    assert!(state.dialog().is_none(), "{:?}", state.dialog());
    assert!(read(&dir, "nouveau.json").contains("Noether"));
    assert!(!state.is_modified());
}

/// Scenario "Fichier déplacé".
#[test]
fn data_file_moved_away() {
    let dir = directory_copy();
    fs::remove_file(dir.path().join(PERSONS)).expect("removed");
    let mut state = open_dir(&dir);
    state.dispatch(Intent::CloseDialog);
    state.dispatch(Intent::ToggleDesign);
    configure(&mut state, |json| {
        json["presentations"]["items"][2]["table"]["columns"][0]["width"] = json!(321);
    });
    save_design(&mut state);
    assert!(read(&dir, "app.json").contains("321"));
    assert!(!dir.path().join(PERSONS).exists());
    assert!(source_failed(&state));
}

fn source_failed(state: &AppState) -> bool {
    let app = state.app.as_ref().expect("opened");
    matches!(
        app.context.sources()[0].status,
        ortelia_service::app::SourceStatus::Failed(_)
    )
}

/// A file created, then moved away while the design mode goes on: an error, as for any other.
#[test]
fn data_file_created_then_moved_away() {
    let (dir, mut state) = directory();
    configure(&mut state, data_file("nouveau.json"));
    save_design(&mut state);
    configure(&mut state, data_file(PERSONS));
    fs::remove_file(dir.path().join("nouveau.json")).expect("created before");
    configure(&mut state, data_file("nouveau.json"));
    assert!(source_failed(&state));
    assert!(!dir.path().join("nouveau.json").exists());
}

/// The configuration is saved while the preview waits for the data: the file is created once
/// they are saved.
#[test]
fn data_file_created_after_the_data() {
    let (dir, mut state) = directory();
    set_value(&mut state, "Dupont", "prenom", "Anne");
    configure(&mut state, data_file("nouveau.json"));
    assert!(state.preview_stale().is_some());
    save_design(&mut state);
    assert!(!dir.path().join("nouveau.json").exists());
    state.dispatch(Intent::Save);
    assert!(state.dialog().is_none(), "{:?}", state.dialog());
    assert_eq!(reasons(&mut state), [""; 0]);
    assert!(!source_failed(&state));
    assert!(dir.path().join("nouveau.json").exists());
    assert!(read(&dir, PERSONS).contains("Anne"));
}

/// An application repaired, shown, then left without saving.
#[test]
fn repair_given_up() {
    let dir = broken();
    let mut state = repair(&dir);
    configure(&mut state, corrected);
    state.prepare();
    state.dispatch(Intent::ToggleDesign);
    state.dispatch(in_design(Intent::Quit));
    state.prepare();
    assert!(state.design().is_none());
    // The application stays as it was last shown.
    assert_eq!(rows(&state, "personnes"), 10);
    assert!(state.dialog().is_none() && state.left_behind);
    state.dispatch(Intent::RequestClose);
    assert!(state.quit_requested());
    state.save_session();
}

/// The changes given up on leaving the design mode create no data file.
#[test]
fn data_file_given_up() {
    let (dir, mut state) = directory();
    configure(&mut state, data_file("nouveau.json"));
    state.dispatch(Intent::ToggleDesign);
    state.dispatch(in_design(Intent::Quit));
    state.prepare();
    assert!(state.design().is_none());
    assert_eq!(rows(&state, "personnes"), 10);
    assert!(!dir.path().join("nouveau.json").exists());
}

// --- Repair ---

/// A copy of the directory whose class `Racine` is renamed `Base` in its model.
fn broken() -> TempDir {
    let dir = directory_copy();
    break_model(&dir);
    dir
}

fn break_model(dir: &TempDir) {
    let model = read(dir, MODEL).replace("\"Racine\"", "\"Base\"");
    fs::write(dir.path().join(MODEL), model).expect("written");
}

/// The application of `dir`, opened with its session state, then in design mode by the dialog of
/// its errors.
fn repair(dir: &TempDir) -> AppState {
    let mut state = AppState::open_with_session(&dir.path().join("app.json"), &["fr".into()]);
    let dialog = state.dialog().expect("the errors");
    let buttons: Vec<&str> = dialog.buttons.iter().map(|b| b.text).collect();
    assert_eq!(buttons, ["Ouvrir en mode design", "Quitter"]);
    state.dispatch(Intent::Repair);
    assert!(state.design().is_some(), "design mode");
    editor(&mut state).prepare();
    state.prepare();
    state
}

/// `Base` in the place of `Racine`, in the root and in the presentations.
fn corrected(json: &mut Json) {
    json["model"]["root"] = json!("Base");
    json["presentations"]["items"][0]["class"] = json!("Base");
    for label in json["labels"]["items"].as_array_mut().expect("labels") {
        if label["element"] == "Racine" {
            label["element"] = json!("Base");
        }
    }
}

/// Scenarios "Fenêtre de design ouverte", "Erreur corrigée" and "Réparation enregistrée".
#[test]
fn application_repaired() {
    let dir = broken();
    let mut state = repair(&dir);
    assert!(matches!(state.content(), crate::MainContent::Nothing));
    assert!(state.dialog().is_none());
    assert!(state.preview_stale().is_some());
    assert!(!reasons(&mut state).is_empty());
    assert!(!editor(&mut state).is_modified());

    configure(&mut state, corrected);
    assert_eq!(reasons(&mut state), [""; 0]);
    state.prepare();
    assert_eq!(rows(&state, "personnes"), 10);
    assert!(state.warnings.is_empty(), "{:?}", state.warnings);
    assert!(!state.is_modified());
    save_design(&mut state);
    state.dispatch(Intent::ToggleDesign);
    state.prepare();
    assert_eq!(rows(&state, "personnes"), 10);
    let state = open_dir(&dir);
    assert!(state.open_errors().is_empty() && state.warnings.is_empty());
}

/// Scenarios "Rien de corrigé" and "Correction abandonnée".
#[test]
fn left_without_repair() {
    let dir = broken();
    let app = read(&dir, "app.json");
    let errors = open_dir(&dir).open_errors();
    let mut state = repair(&dir);
    state.dispatch(Intent::ToggleDesign);
    assert!(state.design().is_none());
    assert_eq!(state.dialog, Some(DialogKind::OpenFailed));
    assert_eq!(state.open_errors(), errors);
    assert!(state.can_repair());

    state.dispatch(Intent::Repair);
    configure(&mut state, |json| json["model"]["root"] = json!("Base"));
    assert!(state.preview_stale().is_some());
    state.dispatch(Intent::ToggleDesign);
    state.dispatch(in_design(Intent::Quit));
    assert_eq!(state.dialog, Some(DialogKind::OpenFailed));
    assert_eq!(state.open_errors(), errors);
    assert_eq!(read(&dir, "app.json"), app);
}

/// The unit that the user chose stays, though the application declares another one.
#[test]
fn unit_kept_by_a_repair() {
    let dir = directory_copy();
    let app = read(&dir, "app.json");
    let mut app: Json = serde_json::from_str(&app).expect("json");
    app["units"] = json!({ "shown": [ { "unit": "K" } ] });
    fs::write(dir.path().join("app.json"), app.to_string()).expect("written");
    let units = json!([ { "quantity": "temperature", "unit": "degF" } ]);
    let session = json!({ "formatVersion": "1", "units": units });
    fs::write(dir.path().join(SESSION), session.to_string()).expect("written");
    break_model(&dir);
    let mut state = repair(&dir);
    configure(&mut state, corrected);
    state.save_session();
    let session: Json = serde_json::from_str(&read(&dir, SESSION)).expect("json");
    assert_eq!(session["units"], units);
}

/// An application corrected in its files while the window of design is open is shown on leaving.
#[test]
fn corrected_elsewhere() {
    let dir = broken();
    let mut state = repair(&dir);
    fs::write(
        dir.path().join(MODEL),
        test_file("annuaire/annuaire.model.json"),
    )
    .expect("written");
    state.dispatch(Intent::ToggleDesign);
    state.prepare();
    assert_eq!(rows(&state, "personnes"), 10);
}

const SESSION: &str = "app.session.json";

/// Scenarios "Réparation abandonnée" and "Réglages retrouvés après la réparation"
/// (`session-state`).
#[test]
fn session_of_a_repaired_application() {
    let dir = directory_copy();
    let mut state = AppState::open_with_session(&dir.path().join("app.json"), &["fr".into()]);
    state.dispatch(Intent::table(
        "personnes",
        TableIntent::ResizeColumn {
            column: 0,
            width: 200.0,
        },
    ));
    state.dispatch(Intent::WindowResized {
        width: 900.0,
        height: 500.0,
    });
    state.save_session();
    break_model(&dir);
    let session = read(&dir, SESSION);

    let mut state = repair(&dir);
    state.dispatch(Intent::RequestClose);
    assert!(state.quit_requested());
    state.save_session();
    assert_eq!(read(&dir, SESSION), session);

    let mut state = repair(&dir);
    configure(&mut state, corrected);
    let Some(ViewRef::Table(table)) = state.view("personnes") else {
        panic!("no table")
    };
    assert_eq!(table.columns()[0].width(), 200.0);
    assert_eq!(state.reported_window_size(), (900.0, 500.0));
    save_design(&mut state);
    state.save_session();
    assert!(read(&dir, SESSION).contains("200"));
}

/// A size of the window of design given up during a repair does not come back from the file.
#[test]
fn size_given_up_during_a_repair() {
    let dir = broken();
    let list = json!({ "class": "TableSection", "reference": "columns", "height": 150.0 });
    let view = json!({ "id": "proprietes", "form": { "lists": [ list ] } });
    let session = json!({ "formatVersion": "1", "design": { "views": [view] } });
    fs::write(dir.path().join(SESSION), session.to_string()).expect("written");
    let mut state = repair(&dir);
    assert_eq!(design_heights(&state).len(), 1);
    resize_columns(&mut state, None);
    assert_eq!(design_heights(&state), []);
    fs::write(
        dir.path().join(MODEL),
        test_file("annuaire/annuaire.model.json"),
    )
    .expect("written");
    state.dispatch(Intent::ToggleDesign);
    assert!(state.design().is_none() && state.open_errors().is_empty());
    assert_eq!(design_heights(&state), []);
}

/// Scenario "Application non réparable" (`app-launch`), and the intent without effect.
#[test]
fn not_repairable() {
    let dir = folder(&[("app.json", "{")]);
    let mut state = open_dir(&dir);
    assert_eq!(state.dialog().expect("errors").buttons.len(), 1);
    state.dispatch(Intent::Repair);
    assert!(state.design().is_none());
    assert_eq!(state.dialog, Some(DialogKind::OpenFailed));
}

/// The files where the user had the sources are kept, though `app.json` lacks a required key.
#[test]
fn locations_kept_by_a_repair() {
    let dir = directory_copy();
    let app = dir.path().join("app.json");
    let other = dir.path().join("gens.json");
    fs::write(&other, r#"[ { "nom": "Noether" } ]"#).expect("written");
    let session =
        json!({ "formatVersion": "1", "sources": [{ "id": "personnes", "file": other }] });
    fs::write(dir.path().join(SESSION), session.to_string()).expect("written");
    let mut state = AppState::open_with_session(&app, &["fr".into()]);
    state.prepare();
    assert_eq!(rows(&state, "personnes"), 1);
    let text = read(&dir, "app.json");
    let mut json: Json = serde_json::from_str(&text).expect("JSON");
    json.as_object_mut().expect("object").remove("name");
    fs::write(&app, json.to_string()).expect("written");

    let mut state = repair(&dir);
    configure(&mut state, |json| json["name"] = json!("Annuaire"));
    assert_eq!(reasons(&mut state), [""; 0]);
    state.prepare();
    assert_eq!(rows(&state, "personnes"), 1);
}

// --- Files that disappear, or that cannot be created ---

/// A source declared by `app.json` outside Ortelia, whose file is missing, stays failed.
#[test]
fn source_declared_elsewhere() {
    let (dir, mut state) = directory();
    let app = read(&dir, "app.json").replace("\"personnes.json\"", "\"villes.json\"");
    fs::write(dir.path().join("app.json"), app).expect("written");
    let bar = editor(&mut state).menu_bar().expect("the menu bar");
    let reload = crate::test_support::entry_intent(&bar, "Recharger la configuration");
    drop(bar);
    state.dispatch(in_design(reload));
    assert!(source_failed(&state));
    assert!(!dir.path().join("villes.json").exists());

    // The same when the design mode begins after the change.
    let (dir, mut state) = directory();
    state.dispatch(Intent::ToggleDesign);
    let app = read(&dir, "app.json").replace("\"personnes.json\"", "\"villes.json\"");
    fs::write(dir.path().join("app.json"), app).expect("written");
    state.dispatch(Intent::ToggleDesign);
    state.dispatch(in_design(Intent::CloseDialog));
    assert!(source_failed(&state));
    assert!(!dir.path().join("villes.json").exists());
}

/// The window closes while the preview waits for the data: once they are saved, the file that
/// the saved configuration names is created.
#[test]
fn data_file_created_at_the_closing() {
    let (dir, mut state) = directory();
    set_value(&mut state, "Dupont", "prenom", "Anne");
    configure(&mut state, data_file("nouveau.json"));
    save_design(&mut state);
    state.dispatch(Intent::RequestClose);
    assert_eq!(state.dialog, Some(DialogKind::UnsavedChanges));
    state.dispatch(Intent::SaveAndClose);
    assert!(state.quit_requested());
    assert!(read(&dir, PERSONS).contains("Anne"));
    assert!(dir.path().join("nouveau.json").exists());
    assert!(open_dir(&dir).warnings.is_empty());
}

/// The model of a new application, moved away once written: an error, not an empty model.
#[test]
fn model_moved_away() {
    let (_dir, folder) = stock();
    let mut state = begin(&folder);
    save_design(&mut state);
    state.dispatch(Intent::ToggleDesign);
    fs::remove_file(folder.join("stock.model.json")).expect("created before");
    state.dispatch(Intent::ToggleDesign);
    let design = editor(&mut state);
    assert_eq!(design.dialog, Some(DialogKind::OpenFailed));
    design.dispatch(Intent::Save);
    assert_eq!(file_names(&folder), ["app.json"]);
}

/// A file that could not be created is written by the next Enregistrer.
#[test]
fn creation_tried_again() {
    let (dir, mut state) = directory();
    configure(&mut state, data_file("data/nouveau.json"));
    save_design(&mut state);
    assert_eq!(state.dialog, Some(DialogKind::SaveFailed));
    state.dispatch(Intent::CloseDialog);
    assert!(state.dialog().is_none());
    fs::create_dir(dir.path().join("data")).expect("created");
    state.dispatch(Intent::Save);
    assert!(state.dialog().is_none(), "{:?}", state.dialog());
    assert!(dir.path().join("data/nouveau.json").exists());
}

/// A single object of an abstract class has to be created first: no error at the saving.
#[test]
fn data_file_without_object() {
    let (_dir, folder) = stock();
    let mut state = begin(&folder);
    remodel(&mut state, |json| {
        json["packages"] = json!([{ "name": "stock", "classes": [
            { "name": "Stock", "references": [{ "name": "forme", "type": "Forme" }] },
            { "name": "Forme", "abstract": true },
        ] }]);
    });
    configure(&mut state, |json| {
        json["model"]["root"] = json!("Stock");
        json["sources"] = json!([{ "_type_": "File", "id": "forme", "format": "json",
            "file": "forme.json", "target": "/forme" }]);
    });
    assert_eq!(reasons(&mut state), [""; 0]);
    save_design(&mut state);
    assert!(state.dialog().is_none(), "{:?}", state.dialog());
    assert_eq!(file_names(&folder), ["app.json", "stock.model.json"]);
}

/// The model never takes the name of `app.json`, still to create too.
#[test]
fn model_named_as_the_application() {
    let (_dir, folder) = stock();
    let mut state = begin(&folder);
    configure(&mut state, |json| json["model"]["file"] = json!("app.json"));
    assert!(state.preview_stale().is_some());
    state.dispatch(in_design(Intent::Save));
    state.dispatch(in_design(Intent::SaveAnyway));
    let app = fs::read_to_string(folder.join("app.json")).expect("written");
    assert!(app.contains("languages"), "{app}");
}
