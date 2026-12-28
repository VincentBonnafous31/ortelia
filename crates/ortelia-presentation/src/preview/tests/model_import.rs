//! Tests of the creation of a model from a data file (specifications `model-from-file` and
//! `file-chooser`): from the entry of the menu of the window of design to the data shown by the
//! main window.

use std::path::PathBuf;

use ortelia_model::analysis::{models_of, to_model_file};
use ortelia_service::builtin::{DESIGN_APP_SOURCE, DESIGN_MODEL_SOURCE};
use ortelia_service::model_import::import_json;
use serde_json::{Value as Json, json};

use super::configuration::{edited_source, reasons, selected_in_the_tree};
use super::start::{begin, remodel, rows, save_design, stock};
use super::view_config::{apply as apply_view, send};
use super::*;
use crate::test_support::{entry_intent, file_names, outline, test_data};
use crate::tests::content::revision;
use crate::tests::model_editor::{attr, problems, select, type_and_leave};
use crate::{
    FileMode, FileRequest, ImportRow, ModelImportIntent, ModelImportRef, ViewConfigIntent,
};

const ENTRY: &str = "Créer le modèle depuis un fichier JSON…";
const NETWORK: &str = "reseau-exemple.json";

fn send_import(state: &mut AppState, intent: ModelImportIntent) {
    state.dispatch(in_design(Intent::ModelImport(intent)));
    state.prepare();
}

fn name(state: &mut AppState, package: &str, root_class: &str) {
    send_import(state, ModelImportIntent::Package(package.into()));
    send_import(state, ModelImportIntent::RootClass(root_class.into()));
}

fn dialog(state: &mut AppState) -> ModelImportRef<'_> {
    editor(state).model_import().expect("the dialog")
}

/// The lines of the dialog.
fn lines(state: &mut AppState) -> Vec<String> {
    let dialog = dialog(state);
    let rows = dialog.rows();
    rows.into_iter().map(|row| dialog.row_text(row)).collect()
}

/// Clicks on the entry of the menu; gives the request of the file.
fn ask(state: &mut AppState) -> FileRequest {
    let intent = entry_intent(&editor(state).menu_bar().expect("menu"), ENTRY);
    state.dispatch(in_design(intent));
    editor(state).file_request().expect("a request").clone()
}

fn answer(state: &mut AppState, path: Option<PathBuf>) {
    let id = ask(state).id;
    state.dispatch(Intent::FileChosen { id, path });
    state.prepare();
}

/// An empty folder but for `file`, of content `text`, in design mode, this file chosen.
fn opened_on(file: &str, text: &str) -> (TempDir, PathBuf, AppState) {
    let (dir, folder) = stock();
    fs::write(folder.join(file), text).expect("written");
    let mut state = begin(&folder);
    answer(&mut state, Some(folder.join(file)));
    (dir, folder, state)
}

fn network() -> (TempDir, PathBuf, AppState) {
    opened_on(NETWORK, &test_file("reseau-meteo/reseau-exemple.json"))
}

fn edited(state: &AppState) -> (Json, Json) {
    let of = |id| edited_source(state, id).1;
    (of(DESIGN_MODEL_SOURCE), of(DESIGN_APP_SOURCE))
}

/// The entry of the menu is greyed out.
fn is_off(state: &AppState, label: &str) -> bool {
    let bar = state.menu_bar().expect("menu");
    let lines = outline(&bar);
    let line = lines.iter().find(|line| line.contains(label));
    line.expect("the entry").contains("[off]")
}

// --- The request of the file ---

/// Scenarios "Fichier demandé" and "Demande annulée" (`file-chooser`).
#[test]
fn file_request() {
    let (dir, mut state) = directory();
    let before = edited(&state);
    let request = ask(&mut state);
    assert_eq!(request.mode, FileMode::Open);
    assert_eq!(request.filter_name, "Fichiers JSON");
    assert_eq!(request.extensions, ["json"]);
    assert_eq!(
        request.folder.canonicalize().expect("folder"),
        dir.path().canonicalize().expect("folder")
    );
    let id = request.id;
    state.dispatch(Intent::FileChosen { id, path: None });
    assert!(editor(&mut state).model_import().is_none());
    assert!(editor(&mut state).dialog().is_none());
    assert_eq!(edited(&state), before);
}

/// Scenario "JSON mal formé"; then a file without object.
#[test]
fn unreadable_file() {
    let (dir, folder) = stock();
    let mut state = begin(&folder);
    let before = edited(&state);
    for (text, expected) in [
        (
            "{\n  \"nom\": \"a\"\n",
            "bad.json : JSON invalide à la ligne 3, colonne 0",
        ),
        (
            "[1, 2]",
            "bad.json : le fichier ne contient ni un objet, ni une liste d'objets",
        ),
    ] {
        fs::write(folder.join("bad.json"), text).expect("written");
        answer(&mut state, Some(folder.join("bad.json")));
        let design = editor(&mut state);
        let failure = design.dialog().expect("the failure");
        assert_eq!(failure.title, "Ouverture du fichier impossible");
        assert_eq!(failure.lines, [expected]);
        assert!(design.model_import().is_none());
        state.dispatch(in_design(Intent::CloseDialog));
        assert!(editor(&mut state).model_import().is_none());
    }
    assert_eq!(edited(&state), before);
    drop(dir);
}

/// Scenario "Hors de la fenêtre de design".
#[test]
fn outside_the_window_of_design() {
    let (dir, _) = directory();
    let mut app: Json = serde_json::from_str(&read(&dir, "app.json")).expect("JSON");
    let actions = app["actions"]["items"].as_array_mut().expect("actions");
    actions.push(json!({ "_type_": "ImportModel", "id": "importer" }));
    app["window"]["menu"] = json!([{ "_type_": "Menu", "label": "annuaire-titre",
        "entries": [{ "_type_": "Item", "action": "importer" }] }]);
    fs::write(dir.path().join("app.json"), app.to_string()).expect("written");
    let mut state = open_dir(&dir);
    state.prepare();
    assert!(is_off(&state, ENTRY));
    state.dispatch(Intent::ImportModel);
    assert!(state.file_request().is_none());
}

/// Scenario "Formulaire à appliquer".
#[test]
fn form_to_apply() {
    let (_dir, mut state) = directory();
    let design = editor(&mut state);
    design.prepare();
    assert!(!is_off(design, ENTRY));
    select(design, "Classe : Personne");
    let attr = attr(design, "Class", "name");
    type_and_leave(design, attr, "Individu");
    assert!(is_off(design, ENTRY));
    design.dispatch(Intent::ImportModel);
    assert!(design.file_request().is_none());
}

// --- The dialog ---

/// Scenarios "Fichier choisi", "Réseau" and "Noms du réseau".
#[test]
fn dialog_of_the_network() {
    let (_dir, _folder, mut state) = network();
    let untouched = begin(&stock().1);
    assert_eq!(edited(&state).0, edited(&untouched).0);
    assert!(edited(&state).1.get("sources").is_none());
    let shown = dialog(&mut state);
    assert_eq!(shown.title(), "Créer le modèle");
    assert_eq!(shown.file(), "D'après le fichier reseau-exemple.json");
    let (package, root) = (shown.package(), shown.root_class());
    assert_eq!((package.value, package.problem), ("reseau_exemple", None));
    assert_eq!((root.value, root.problem), ("ReseauExemple", None));
    assert!(root.is_editable && shown.can_create());
    assert_eq!(
        shown.link_text(),
        "La configuration recevra la classe racine et une source pour reseau-exemple.json."
    );
    let titles: Vec<String> = (shown.rows().into_iter())
        .filter(|row| row.is_title())
        .map(|row| shown.row_text(row))
        .collect();
    assert_eq!(titles[..2], ["21 classes", "5 énumérés"]);
    assert!(!shown.rows().contains(&ImportRow::Dropped));
    let lines = lines(&mut state);
    assert!(lines[1].starts_with("ReseauExemple : "), "{lines:?}");
    let inherits = |line: &String| line.starts_with("Thermometre, sous-classe de Equipement : ");
    assert!(lines.iter().any(inherits), "{lines:?}");
    let has_literals = |line: &String| line.starts_with("Qualite : BONNE, DOUTEUSE");
    assert!(lines.iter().any(has_literals), "{lines:?}");
}

/// Scenario "Contenu écarté", in the dialog then after « Créer ».
#[test]
fn content_left_out() {
    let text = r#"{ "stations": [ { "code": "A", "tags": ["x"], "vides": [] } ] }"#;
    let (_dir, _folder, mut state) = opened_on("reseau.json", text);
    let lines = lines(&mut state);
    let from = lines.iter().position(|line| line == "Contenu non repris");
    assert_eq!(
        lines[from.expect("the part")..],
        [
            "Contenu non repris",
            "stations.tags : liste de valeurs simples",
            "À vérifier dans le modèle",
            "stations.vides : liste toujours vide",
        ]
    );
    let link = dialog(&mut state).link_text();
    assert!(link.starts_with("Le modèle ne reprend pas tout le fichier"));
    send_import(&mut state, ModelImportIntent::Create);
    let (model, app) = edited(&state);
    assert_eq!(model["packages"][0]["name"], "reseau");
    assert!(app["model"].get("root").is_none() && app.get("sources").is_none());
}

/// Scenarios "Classe racine déjà prise" and "Package existant".
#[test]
fn names_refused() {
    let (_dir, _folder, mut state) = network();
    let root_problem = |state: &mut AppState, text: &str| {
        send_import(state, ModelImportIntent::RootClass(text.into()));
        let dialog = dialog(state);
        assert_eq!(dialog.can_create(), dialog.root_class().problem.is_none());
        dialog.root_class().problem
    };
    let taken = "Une classe, un énuméré ou un type de base a déjà ce nom";
    for name in ["Station", "Qualite", "String"] {
        assert_eq!(root_problem(&mut state, name).as_deref(), Some(taken));
    }
    assert_eq!(
        root_problem(&mut state, "").as_deref(),
        Some("Donnez un nom")
    );
    for name in ["a.b", "1a", "é", "a b"] {
        let problem = root_problem(&mut state, name).expect("refused");
        assert!(
            problem.starts_with("Un nom n'a que des lettres"),
            "{problem}"
        );
    }
    let before = edited(&state);
    send_import(&mut state, ModelImportIntent::Create);
    assert_eq!(edited(&state), before);
    assert_eq!(root_problem(&mut state, "Reseau"), None);
    send_import(&mut state, ModelImportIntent::Create);

    // Again: the package proposed exists.
    let folder = _folder;
    answer(&mut state, Some(folder.join(NETWORK)));
    let problem = dialog(&mut state).package().problem;
    assert_eq!(problem.as_deref(), Some("Un package a déjà ce nom"));
    assert!(!dialog(&mut state).can_create());
    let link = dialog(&mut state).link_text();
    assert!(link.starts_with("La configuration a déjà"), "{link}");
    send_import(&mut state, ModelImportIntent::Package("autre".into()));
    assert!(dialog(&mut state).can_create());
}

/// The root class named by the file keeps its name.
#[test]
fn root_class_of_the_file() {
    let text = r#"{ "_type_": "Reseau", "nom": "a" }"#;
    let (_dir, _folder, mut state) = opened_on("a.json", text);
    send_import(&mut state, ModelImportIntent::RootClass("Autre".into()));
    let root = dialog(&mut state).root_class();
    assert_eq!((root.value, root.is_editable), ("Reseau", false));
}

/// While the dialog is open, the rest of the window receives nothing; « Annuler » changes
/// nothing (scenario "Annulation").
#[test]
fn cancelled() {
    let (_dir, _folder, mut state) = network();
    let before = (edited(&state), revision(editor(&mut state)));
    let design = editor(&mut state);
    design.dispatch(Intent::ImportModel);
    assert!(design.file_request().is_none());
    send_import(&mut state, ModelImportIntent::Cancel);
    assert!(editor(&mut state).model_import().is_none());
    assert_eq!((edited(&state), revision(editor(&mut state))), before);
}

// --- The creation ---

/// Scenarios "Réseau créé", "Libellés créés" and "Données chargées": the package written in the
/// model is the one deduced.
#[test]
fn network_created() {
    let (_dir, folder, mut state) = network();
    name(&mut state, "meteo", "Reseau");
    let before = revision(editor(&mut state));
    send_import(&mut state, ModelImportIntent::Create);
    let design = editor(&mut state);
    assert_eq!(revision(design), before + 1);
    design.prepare();
    assert_eq!(selected_in_the_tree(design), ["Package : meteo"]);
    let refused: Vec<_> = (problems(design).into_iter())
        .filter(|problem| problem.severity == crate::Severity::Error)
        .collect();
    assert_eq!(refused, []);
    let store = design
        .app
        .as_ref()
        .expect("opened")
        .context
        .document()
        .store();
    let written = to_model_file(store, models_of(store)[0]);
    let deduced = import_json(&test_data().join("reseau-meteo").join(NETWORK)).expect("deduced");
    assert_eq!(written.packages, [deduced.package("meteo", "Reseau")]);
    assert_eq!(file_names(&folder), [NETWORK]);

    let (_, app) = edited(&state);
    assert_eq!(app["model"]["root"], "Reseau");
    assert_eq!(
        app["sources"],
        json!([{ "_type_": "File", "id": "reseau-exemple", "target": "/", "format": "json",
            "file": NETWORK }])
    );
    let labels = app["labels"]["items"].as_array().expect("labels");
    let altitude = labels
        .iter()
        .find(|label| label["element"] == "Station.altitude");
    assert_eq!(
        altitude.expect("a label")["texts"],
        json!([{ "lang": "fr", "text": "altitude" }])
    );

    assert_eq!(reasons(&mut state), [""; 0]);
    let document = state.app.as_ref().expect("opened").context.document();
    assert_eq!(document.store().descendants(document.root()).len(), 43);
}

/// Scenario "Libellés créés", with two languages, and "Modèle existant gardé".
#[test]
fn package_added_to_a_model() {
    let (_dir, mut state) = directory();
    let (model, app) = edited(&state);
    answer(
        &mut state,
        Some(test_data().join("reseau-meteo").join(NETWORK)),
    );
    name(&mut state, "meteo", "Reseau");
    send_import(&mut state, ModelImportIntent::Create);
    let (after, app_after) = edited(&state);
    assert_eq!(after["packages"][0], model["packages"][0]);
    assert_eq!(after["packages"][1]["name"], "meteo");
    assert_eq!(app_after["sources"], app["sources"]);
    assert_eq!(app_after["model"], app["model"]);
    let labels = app_after["labels"]["items"].as_array().expect("labels");
    let altitude = labels
        .iter()
        .find(|label| label["element"] == "Station.altitude");
    assert_eq!(
        altitude.expect("a label")["texts"],
        json!([{ "lang": "fr", "text": "altitude" }, { "lang": "en", "text": "altitude" }])
    );
    assert_eq!(reasons(&mut state), [""; 0]);
}

/// Scenario "Fichier qui contient une liste".
#[test]
fn file_of_a_list() {
    let text = test_file("annuaire/personnes.json");
    let (_dir, _folder, mut state) = opened_on("personnes.json", &text);
    assert_eq!(dialog(&mut state).root_class().value, "Racine");
    send_import(&mut state, ModelImportIntent::Create);
    assert_eq!(reasons(&mut state), [""; 0]);
    assert_eq!(edited(&state).1["sources"][0]["target"], "/personnes");
    let document = state.app.as_ref().expect("opened").context.document();
    let root = document.root();
    let class = document.model().class(document.store().class_of(root));
    let list = class.reference("personnes").expect("the list");
    assert_eq!(document.store().children(root, list).len(), 10);
}

/// Without a model named by the configuration, only the model is created.
#[test]
fn configuration_without_model() {
    let (_dir, folder) = stock();
    fs::write(folder.join("a.json"), r#"{ "nom": "a" }"#).expect("written");
    let app = r#"{ "formatVersion": "0.44", "id": "essai", "name": "Essai", "presentations": {}, "icons": {}, "actions": {},
        "labels": { "languages": [ { "code": "fr" } ] }, "window": {} }"#;
    fs::write(folder.join("app.json"), app).expect("written");
    let mut state = AppState::open(&folder.join("app.json"));
    state.dispatch(Intent::ToggleDesign);
    answer(&mut state, Some(folder.join("a.json")));
    let link = dialog(&mut state).link_text();
    assert!(link.starts_with("La configuration ne déclare pas de modèle"));
    send_import(&mut state, ModelImportIntent::Create);
    let (model, app) = edited(&state);
    assert_eq!(model["packages"][0]["classes"][0]["name"], "A");
    assert!(app.get("sources").is_none());
}

/// A root class without any source: nothing is linked.
#[test]
fn root_declared_already() {
    let (_dir, folder) = stock();
    fs::write(folder.join("a.json"), r#"{ "nom": "a" }"#).expect("written");
    let mut state = begin(&folder);
    remodel(&mut state, |json| {
        json["packages"] = json!([{ "name": "p", "classes": [{ "name": "C" }] }]);
    });
    super::configuration::configure(&mut state, |json| json["model"]["root"] = json!("C"));
    answer(&mut state, Some(folder.join("a.json")));
    let link = dialog(&mut state).link_text();
    assert!(link.starts_with("La configuration a déjà"), "{link}");
    send_import(&mut state, ModelImportIntent::Create);
    assert_eq!(edited(&state).1["model"]["root"], "C");
}

/// A file of the application itself does not become its source.
#[test]
fn own_file() {
    let (_dir, folder) = stock();
    let mut state = begin(&folder);
    remodel(&mut state, |json| {
        json["packages"] = json!([{ "name": "p", "classes": [{ "name": "C" }] }]);
    });
    save_design(&mut state);
    answer(&mut state, Some(folder.join("stock.model.json")));
    let link = dialog(&mut state).link_text();
    assert!(link.starts_with("Ce fichier fait partie"), "{link}");
    send_import(&mut state, ModelImportIntent::Create);
    assert!(edited(&state).1.get("sources").is_none());
}

/// A class named by `_type_` that the model has already: the file could not be read.
#[test]
fn type_name_taken() {
    let (_dir, folder) = stock();
    fs::copy(
        test_data().join("reseau-meteo").join(NETWORK),
        folder.join(NETWORK),
    )
    .expect("copied");
    let mut state = begin(&folder);
    remodel(&mut state, |json| {
        json["packages"] = json!([{ "name": "p", "classes": [{ "name": "Camera" }] }]);
    });
    answer(&mut state, Some(folder.join(NETWORK)));
    let link = dialog(&mut state).link_text();
    assert!(
        link.starts_with("Le modèle a déjà une classe Camera"),
        "{link}"
    );
    send_import(&mut state, ModelImportIntent::Create);
    assert!(edited(&state).1.get("sources").is_none());
}

/// A label that waits for an element is not doubled.
#[test]
fn label_waiting() {
    let (_dir, folder) = stock();
    fs::write(folder.join("a.json"), r#"{ "zones": [{ "nom": "a" }] }"#).expect("written");
    let mut state = begin(&folder);
    super::configuration::configure(&mut state, |json| {
        json["labels"]["items"] = json!([{ "_type_": "ElementLabel", "element": "Zone.nom",
            "texts": [{ "lang": "fr", "text": "Nom de la zone" }] }]);
    });
    answer(&mut state, Some(folder.join("a.json")));
    send_import(&mut state, ModelImportIntent::Create);
    let (_, app) = edited(&state);
    let labels = app["labels"]["items"].as_array().expect("labels");
    let of_name: Vec<_> = (labels.iter())
        .filter(|label| label["element"] == "Zone.nom")
        .collect();
    assert_eq!(of_name.len(), 1);
    assert_eq!(of_name[0]["texts"][0]["text"], "Nom de la zone");
    assert_eq!(reasons(&mut state), [""; 0]);
}

/// Scenario "De bout en bout".
#[test]
fn from_a_file_to_a_table() {
    let (_dir, folder, mut state) = network();
    name(&mut state, "meteo", "Reseau");
    send_import(&mut state, ModelImportIntent::Create);
    let add = state.first_view_button().expect("a button").intent;
    state.dispatch(add);
    send(
        &mut state,
        "vue-1",
        ViewConfigIntent::Data("/stations".into()),
    );
    apply_view(&mut state, "vue-1");
    state.prepare();
    assert_eq!(rows(&state, "stations"), 2);
    save_design(&mut state);
    assert_eq!(
        file_names(&folder),
        ["app.json", NETWORK, "stock.model.json"]
    );
    let network = test_file("reseau-meteo/reseau-exemple.json");
    assert_eq!(
        fs::read_to_string(folder.join(NETWORK)).expect("read"),
        network
    );

    let mut state = AppState::open(&folder.join("app.json"));
    state.prepare();
    assert_eq!(state.open_errors(), [""; 0]);
    assert!(state.dialog().is_none() && state.warnings.is_empty());
    assert_eq!(rows(&state, "stations"), 2);
}
