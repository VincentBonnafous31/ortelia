//! Tests of the creation of a model from a file (specifications `model-from-file` and
//! `file-chooser`): from the entry of the menu of the tree of design to the data shown by the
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
use crate::test_support::{
    click, entry_intent, file_names, outline, table_view, test_data, widget_of,
};
use crate::tests::content::revision;
use crate::tests::model_editor::{TREE, attr, menu, problems, select, type_and_leave};
use crate::tree::tests::{labels, row};
use crate::{FileMode, FileRequest, ModelImportIntent, ModelImportRef, ViewConfigIntent};

const ENTRY: &str = "Nouveau package depuis un fichier JSON ou JSON Schema…";
/// The node of the tree that proposes the entry.
const MODEL: &str = "Modèle";
const IMPORT: &str = "importer-modele";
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

/// Right-clicks on the model, then clicks on the entry; gives the request of the file.
fn ask(state: &mut AppState) -> FileRequest {
    let design = editor(state);
    design.prepare();
    // The mark of a model modified.
    let modified = format!("* {MODEL}");
    let is_modified = labels(design).contains(&modified);
    let model = if is_modified { &modified } else { MODEL };
    select(design, model);
    let intent = entry_intent(&design.context_menu(TREE, Some(row(design, model))), ENTRY);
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

// --- The request of the file ---

/// Scenarios "Fichier demandé" and "Demande annulée" (`file-chooser`).
#[test]
fn file_request() {
    let (dir, mut state) = directory();
    let before = edited(&state);
    let request = ask(&mut state);
    assert_eq!(request.mode, FileMode::Open);
    let filter = request.filter.as_ref().expect("a filter");
    assert_eq!(
        (&filter.name[..], &filter.extension[..]),
        ("Fichiers JSON", "json")
    );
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
        (
            r#"{ "$schema": "http://json-schema.org/draft-07/schema#", "type": "string" }"#,
            "bad.json : le schéma ne décrit ni un objet, ni une liste d'objets",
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
    widget_of(&mut app, "personnes")["toolbar"] =
        json!([{ "_type_": "Item", "action": "importer" }]);
    fs::write(dir.path().join("app.json"), app.to_string()).expect("written");
    let mut state = open_dir(&dir);
    state.prepare();
    let off = [format!("{ENTRY} [off]")];
    assert_eq!(outline(&state.toolbar("personnes")), off);
    click(&mut state, "personnes", "Dupont");
    assert_eq!(outline(&state.toolbar("personnes")), off);
    state.dispatch(Intent::action("personnes", "importer"));
    assert!(state.file_request().is_none());
}

/// Scenario "Formulaire à appliquer": the dialog of the unapplied changes comes first, as for any
/// selection.
#[test]
fn form_to_apply() {
    let (_dir, mut state) = directory();
    let design = editor(&mut state);
    design.prepare();
    select(design, "Classe : Personne");
    let attr = attr(design, "Class", "name");
    type_and_leave(design, attr, "Individu");
    select(design, MODEL);
    assert!(design.dialog().is_some());
    design.dispatch(Intent::action(TREE, IMPORT));
    assert!(design.file_request().is_none());
}

/// Scenarios "Autre nœud de l'arbre" and "Menu Fichier".
#[test]
fn only_on_the_model() {
    let (_dir, mut state) = directory();
    let design = editor(&mut state);
    design.prepare();
    crate::tests::model_editor::unfold(design, "Package : annuaire");
    let on = |label: &str| menu(design, label).iter().any(|line| line == ENTRY);
    assert!(on(MODEL));
    for label in [
        "Package : annuaire",
        "Classe : Personne",
        "Application : Annuaire des personnes",
        "Types de base",
    ] {
        assert!(!on(label), "{label}");
    }
    let bar = outline(&design.menu_bar().expect("menu"));
    assert_eq!(bar[..2], ["Fichier", "  Recharger le modèle"]);
    // Asked on another selection: nothing.
    select(design, "Classe : Personne");
    design.dispatch(Intent::action(TREE, IMPORT));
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
    assert_eq!(
        shown.file(),
        "D'après le fichier de données reseau-exemple.json"
    );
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
    assert!(!titles.contains(&"Contenu non repris".to_owned()));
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
    let text = r#"{ "stations": [ { "code": "A", "wind-speed": 2, "contour": [[1]], "seuils": [null],
                                   "tags": ["x"], "vides": [] } ] }"#;
    let (_dir, _folder, mut state) = opened_on("reseau.json", text);
    let lines = lines(&mut state);
    let from = lines.iter().position(|line| line == "Contenu non repris");
    assert_eq!(
        lines[from.expect("the part")..],
        [
            "Contenu non repris",
            "stations.wind-speed : cette clé ne peut pas être un nom dans un modèle",
            "stations.contour : liste de listes",
            "stations.seuils : liste dont un élément est `null`",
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
    let taken = "Une classe, un énuméré ou un type de donnée a déjà ce nom";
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
    design.dispatch(Intent::action(TREE, IMPORT));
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

/// Scenarios "Libellés créés", with two languages, "Présentations créées" and "Modèle existant
/// gardé".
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
    let presentations = |app: &Json| app["presentations"]["items"].as_array().cloned();
    let before = presentations(&app).expect("presentations");
    let shown = presentations(&app_after).expect("presentations");
    assert_eq!(shown[..before.len()], before);
    let created = &shown[before.len()..];
    assert_eq!(created.len(), 21);
    let empty = |p: &Json| p["class"].is_string() && p.as_object().is_some_and(|p| p.len() == 1);
    assert!(created.iter().all(empty), "{created:?}");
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
    let app = r#"{ "formatVersion": "0.73", "id": "essai", "name": "Essai", "presentations": {}, "icons": {}, "styles": {}, "actions": {},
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

/// Adds a view of the two stations of the data, saves, and opens the application again.
fn show_the_stations(mut state: AppState, folder: &Path) -> AppState {
    let add = state.first_view_button(None).expect("a button").intent;
    state.dispatch(add);
    send(
        &mut state,
        "vue-1",
        ViewConfigIntent::Data("/stations".into()),
    );
    apply_view(&mut state, "vue-1");
    state.prepare();
    assert_eq!(reasons(&mut state), [""; 0]);
    assert_eq!(rows(&state, "stations"), 2);
    save_design(&mut state);

    let mut state = AppState::open(&folder.join("app.json"));
    state.prepare();
    assert_eq!(state.open_errors(), [""; 0]);
    assert!(state.dialog().is_none() && state.warnings.is_empty());
    assert_eq!(rows(&state, "stations"), 2);
    state
}

/// Scenario "De bout en bout".
#[test]
fn from_a_file_to_a_table() {
    let (_dir, folder, mut state) = network();
    name(&mut state, "meteo", "Reseau");
    send_import(&mut state, ModelImportIntent::Create);
    show_the_stations(state, &folder);
    assert_eq!(
        file_names(&folder),
        ["app.json", NETWORK, "stock.model.json"]
    );
    let network = test_file("reseau-meteo/reseau-exemple.json");
    assert_eq!(
        fs::read_to_string(folder.join(NETWORK)).expect("read"),
        network
    );
}

/// Scenario "Listes de valeurs": the lists are shown, filtered, then written as they were read.
#[test]
fn lists_of_values_from_a_file_to_a_table() {
    let text = r#"{ "nom": "Bretagne", "stations": [
        { "nom": "Brest", "tags": ["cote", "vent"], "seuils": [1.5, 2.25], "niveaux": ["JAUNE", "ORANGE"] },
        { "nom": "Ouessant", "tags": ["vent"], "seuils": [], "niveaux": ["ORANGE"] } ] }"#;
    let (_dir, folder, mut state) = opened_on("bretagne.json", text);
    assert!(!lines(&mut state).join(" ").contains("liste"));
    send_import(&mut state, ModelImportIntent::Create);
    let mut state = show_the_stations(state, &folder);
    let file: Json = serde_json::from_str(text).expect("JSON");
    let column = |state: &AppState, name: &str| {
        let table = table_view(state, "stations");
        let found = (table.columns().iter()).position(|column| column.header().contains(name));
        let found = found.unwrap_or_else(|| panic!("no column {name}"));
        let cells = (0..table.row_count()).map(|row| table.cell(row, found).value);
        cells
            .map(|cell| cell.text().unwrap_or_default().to_owned())
            .collect::<Vec<_>>()
    };
    assert_eq!(column(&state, "ags"), ["cote, vent", "vent"]);
    assert_eq!(column(&state, "euils"), ["1,5; 2,25", ""]);
    assert_eq!(column(&state, "iveaux"), ["JAUNE, ORANGE", "ORANGE"]);
    let search = TableIntent::SetFilter("cote".into());
    state.dispatch(Intent::table("stations", search));
    state.prepare();
    assert_eq!(column(&state, "om"), ["Brest"]);

    state.change_document(|document| {
        let model = document.model().clone();
        let station = model.class(model.class_id("Station").expect("Station"));
        let name = station.attribute("nom").expect("nom");
        let objects = document.store().descendants(document.root());
        let brest = (objects.into_iter())
            .find(|&obj| document.store().class_of(obj) == station.id())
            .expect("a station");
        (document.edit())
            .set(brest, name, Value::Str("Guipavas"))
            .expect("set");
    });
    // Any intent takes note of the change, as an Appliquer does.
    state.dispatch(Intent::CloseDialog);
    assert!(state.is_modified());
    state.dispatch(Intent::Save);
    assert!(!state.is_modified());
    let written = fs::read_to_string(folder.join("bretagne.json")).expect("read");
    let written: Json = serde_json::from_str(&written).expect("JSON");
    let mut expected = file;
    expected["stations"][0]["nom"] = json!("Guipavas");
    // A list without value is not written.
    let second = expected["stations"][1].as_object_mut().expect("a station");
    second.remove("seuils");
    assert_eq!(written, expected);
}

// --- From a JSON Schema ---

const SCHEMA: &str = "reseau.schema.json";

/// The schema of a small network, with a list of distinct values, and a rule and a list that a model
/// does not have.
const NETWORK_SCHEMA: &str = r##"{
  "$schema": "http://json-schema.org/draft-07/schema#",
  "title": "Réseau de stations",
  "type": "object",
  "required": ["nom"],
  "properties": {
    "nom": { "type": "string" },
    "stations": { "type": "array", "items": { "$ref": "#/definitions/Station" } }
  },
  "definitions": {
    "Station": {
      "type": "object",
      "required": ["code", "sommets"],
      "properties": {
        "code": { "type": "string", "pattern": "^[A-Z]{3}$" },
        "altitude": { "type": "integer", "title": "Altitude du capteur" },
        "active": { "type": "boolean", "default": true },
        "statut": { "enum": ["ouverte", "en-panne"] },
        "pas": { "type": "number", "multipleOf": 0.5 },
        "tags": { "type": "array", "items": { "type": "string" }, "maxItems": 4, "uniqueItems": true },
        "sommets": { "type": "array", "minItems": 1, "items": { "$ref": "#/definitions/Point" } },
        "equipements": { "type": "array", "items": { "oneOf": [
          { "$ref": "#/definitions/Camera" }, { "$ref": "#/definitions/Thermometre" }] } }
      }
    },
    "Point": { "type": "object", "properties": { "x": { "type": "number" }, "y": { "type": "number" } } },
    "Camera": { "type": "object", "required": ["_type_"], "properties": {
      "_type_": { "const": "Camera" }, "serie": { "type": "string" } } },
    "Thermometre": { "type": "object", "required": ["_type_"], "properties": {
      "_type_": { "const": "Thermometre" }, "serie": { "type": "string" }, "precision": { "type": "number" } } }
  }
}"##;

/// A file that respects this schema.
const CONFORMING: &str = r#"{ "nom": "Cévennes", "stations": [
  { "code": "AIG", "altitude": 1567, "statut": "en-panne", "pas": 0.5, "tags": ["cote"], "sommets": [{ "x": 1.5, "y": 2 }],
    "equipements": [{ "_type_": "Camera", "serie": "C1" }] },
  { "code": "MIL", "sommets": [{}] }] }"#;

/// Scenarios "Schéma" and "Nom d'un schéma".
#[test]
fn dialog_of_a_schema() {
    let (_dir, _folder, mut state) = opened_on(SCHEMA, NETWORK_SCHEMA);
    let shown = dialog(&mut state);
    assert_eq!(shown.file(), "D'après le JSON Schema reseau.schema.json");
    assert_eq!(
        (shown.package().value, shown.root_class().value),
        ("reseau", "Reseau")
    );
    let link = shown.link_text();
    assert!(
        link.starts_with("La configuration recevra la classe racine. Un schéma"),
        "{link}"
    );
    assert_eq!(
        lines(&mut state),
        [
            "6 classes",
            "Reseau : 2 propriétés",
            "Station : 8 propriétés",
            "Point : 2 propriétés",
            "Equipement : 1 propriété",
            "Camera, sous-classe de Equipement : 0 propriété",
            "Thermometre, sous-classe de Equipement : 1 propriété",
            "1 énuméré",
            "Statut : ouverte, en-panne",
            "1 type de donnée",
            "Code : String",
            "Règles du schéma non reprises",
            "stations.pas : multipleOf",
        ]
    );
}

/// Scenarios "Schéma dans un dossier vide" and "Libellés d'un schéma": the package written in the
/// model is the one that the schema describes.
#[test]
fn schema_in_an_empty_folder() {
    let (_dir, folder) = stock();
    fs::write(folder.join(SCHEMA), NETWORK_SCHEMA).expect("written");
    let deduced = import_json(&folder.join(SCHEMA)).expect("a model");
    let mut state = begin(&folder);
    super::configuration::configure(&mut state, |json| {
        json["labels"]["languages"] = json!([{ "code": "fr" }, { "code": "en" }]);
    });
    answer(&mut state, Some(folder.join(SCHEMA)));
    send_import(&mut state, ModelImportIntent::Create);
    let (_, app) = edited(&state);
    assert_eq!(app["model"]["root"], "Reseau");
    assert!(app.get("sources").is_none());
    let design = editor(&mut state);
    let context = &design.app.as_ref().expect("opened").context;
    let store = context.document().store();
    let written = to_model_file(store, models_of(store)[0]);
    assert_eq!(written.packages, [deduced.package("reseau", "Reseau")]);

    let labels = app["labels"]["items"].as_array().expect("labels");
    let texts = |element: &str| {
        let label = labels.iter().find(|label| label["element"] == element);
        label.unwrap_or_else(|| panic!("no label for {element}"))["texts"].clone()
    };
    let both = |text: &str| json!([{ "lang": "fr", "text": text }, { "lang": "en", "text": text }]);
    assert_eq!(texts("Station.altitude"), both("Altitude du capteur"));
    assert_eq!(texts("Station.active"), both("active"));
    assert_eq!(texts("Reseau"), both("Réseau de stations"));
    assert_eq!(texts("Statut.en_panne"), both("en-panne"));
}

/// Scenario "Application déjà reliée".
#[test]
fn schema_in_a_linked_application() {
    let (dir, mut state) = directory();
    let (_, app) = edited(&state);
    fs::write(dir.path().join(SCHEMA), NETWORK_SCHEMA).expect("written");
    answer(&mut state, Some(dir.path().join(SCHEMA)));
    let link = dialog(&mut state).link_text();
    assert!(link.starts_with("La configuration a déjà"), "{link}");
    send_import(&mut state, ModelImportIntent::Create);
    let (model, after) = edited(&state);
    assert_eq!(model["packages"][1]["name"], "reseau");
    assert_eq!(
        (&after["sources"], &after["model"]),
        (&app["sources"], &app["model"])
    );
    assert_eq!(reasons(&mut state), [""; 0]);
}

/// A root that is one of several classes: an application has no such root.
#[test]
fn abstract_root_of_a_schema() {
    let schema = r##"{ "$schema": "http://json-schema.org/draft-07/schema#", "oneOf": [
        { "type": "object", "required": ["_type_"], "properties": { "_type_": { "const": "A" } } },
        { "type": "object", "required": ["_type_"], "properties": { "_type_": { "const": "B" } } }] }"##;
    let (_dir, _folder, mut state) = opened_on(SCHEMA, schema);
    let link = dialog(&mut state).link_text();
    assert!(link.starts_with("La classe racine est abstraite"), "{link}");
    send_import(&mut state, ModelImportIntent::Create);
    assert!(edited(&state).1["model"].get("root").is_none());
    assert_eq!(reasons(&mut state), [""; 0]);
}

/// Scenario "Nom de classe déjà pris", for a schema.
#[test]
fn type_name_of_a_schema_taken() {
    let (_dir, folder) = stock();
    fs::write(folder.join(SCHEMA), NETWORK_SCHEMA).expect("written");
    let mut state = begin(&folder);
    remodel(&mut state, |json| {
        json["packages"] = json!([{ "name": "p", "classes": [{ "name": "Camera" }] }]);
    });
    answer(&mut state, Some(folder.join(SCHEMA)));
    let link = dialog(&mut state).link_text();
    assert!(
        link.starts_with("Le modèle a déjà une classe Camera"),
        "{link}"
    );
    send_import(&mut state, ModelImportIntent::Create);
    assert!(edited(&state).1["model"].get("root").is_none());
}

/// Scenario "Données conformes au schéma", saved then opened again.
#[test]
fn from_a_schema_to_a_table() {
    let (_dir, folder, mut state) = opened_on(SCHEMA, NETWORK_SCHEMA);
    fs::write(folder.join("cevennes.json"), CONFORMING).expect("written");
    send_import(&mut state, ModelImportIntent::Create);
    super::configuration::configure(&mut state, |json| {
        json["sources"] = json!([{ "_type_": "File", "id": "reseau", "target": "/",
            "format": "json", "file": "cevennes.json" }]);
    });
    let state = show_the_stations(state, &folder);
    let problems = ortelia_model::validation::validate(crate::chooser::tests::store(&state));
    assert_eq!(problems, []);
}
