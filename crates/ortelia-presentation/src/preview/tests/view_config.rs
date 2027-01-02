//! Tests of the configuration of a view in its place, in design mode (specification
//! `view-configuration`, deltas of `window-layout` and `file-chooser`).

use serde_json::{Value as Json, json};

use super::arrange::{add, content, menu, remove, set_language, shown};
use super::configuration::{configure, configured, reasons, revision, selected_in_the_tree};
use super::start::{begin, remodel, rows, save_design, stock};
use super::*;
use crate::actions::TableList;
use crate::layout::ViewContent;
use crate::test_support::{click, name_of, widget_of};
use crate::{
    ArrangeIntent, DataFile, FileMode, FileSetting, SharedWith, Side, ViewButton, ViewConfigIntent,
    ViewKind, ViewRef, ViewSettings,
};
use ortelia_model::store::Position;

pub(super) fn send(state: &mut AppState, view: &str, intent: ViewConfigIntent) {
    editor(state).prepare();
    state.dispatch(Intent::view_config(view, intent));
}

pub(super) fn flip(state: &mut AppState, view: &str) {
    send(state, view, ViewConfigIntent::Flip);
}

pub(super) fn choose(state: &mut AppState, view: &str, kind: ViewKind) {
    send(state, view, ViewConfigIntent::Kind(kind));
}

pub(super) fn type_id(state: &mut AppState, view: &str, id: &str) {
    send(state, view, ViewConfigIntent::Id(id.into()));
}

pub(super) fn share(state: &mut AppState, view: &str, with: SharedWith) {
    send(state, view, ViewConfigIntent::Selection(with));
}

/// Applies the settings, which must be accepted: the configuration stays without error.
pub(super) fn apply(state: &mut AppState, view: &str) {
    let config = state.view_config(view).expect("the configuration");
    assert_eq!(config.refusal, None);
    assert!(config.can_apply);
    send(state, view, ViewConfigIntent::Apply);
    assert_eq!(reasons(state), [""; 0]);
}

pub(super) fn settings<'a>(state: &'a AppState, view: &str) -> &'a ViewSettings {
    let config = state.view_config(view);
    config
        .unwrap_or_else(|| panic!("{view} not turned over"))
        .settings
}

pub(super) fn title(state: &AppState, view: &str) -> String {
    state.view_band(view).expect("a band").title
}

/// The reason why Apply is refused.
pub(super) fn refusal(state: &AppState, view: &str) -> String {
    let config = state.view_config(view).expect("the configuration");
    assert!(!config.can_apply);
    config.refusal.unwrap_or_default().to_owned()
}

/// The kinds: the one chosen in brackets, those greyed out with their reason.
fn kinds(state: &AppState, view: &str) -> Vec<String> {
    let kind = &settings(state, view).kind;
    (kind.choices.iter())
        .map(|choice| match &choice.refused {
            Some(reason) => format!("{} ({reason})", choice.label),
            None if choice.value == kind.selected => format!("[{}]", choice.label),
            None => choice.label.clone(),
        })
        .collect()
}

/// The data proposed, and those chosen.
fn data(state: &AppState, view: &str) -> (Vec<String>, String) {
    let data = settings(state, view).data.as_ref().expect("data");
    let labels = data.choices.iter().map(|c| c.label.clone()).collect();
    (labels, data.selected.path.clone())
}

fn selections(state: &AppState, view: &str) -> (Vec<String>, String) {
    let selection = settings(state, view)
        .selection
        .as_ref()
        .expect("a selection");
    let labels = selection.choices.iter().map(|c| c.label.clone()).collect();
    (labels, selection.selected_label.clone())
}

/// The file: `source`, or the answer chosen and the name of a new file.
fn file(state: &AppState, view: &str) -> String {
    match &settings(state, view).file {
        None => String::new(),
        Some(FileSetting::Filled(source)) => source.clone(),
        Some(FileSetting::Asked { kind, name, chosen }) => match kind.selected {
            DataFile::New => format!("new {name}"),
            DataFile::Existing => format!("existing {chosen}"),
            DataFile::None => "none".to_owned(),
        },
    }
}

/// The view `id` of the configuration edited.
fn declared(state: &AppState, id: &str) -> Json {
    fn find(content: &Json, id: &str) -> Option<Json> {
        if content["id"] == id {
            return Some(content.clone());
        }
        let children = content["children"].as_array()?;
        children.iter().find_map(|child| find(child, id))
    }
    find(&content(state), id).unwrap_or_else(|| panic!("no view {id}"))
}

pub(super) fn widget(state: &AppState, id: &str) -> Json {
    declared(state, id)["widget"].clone()
}

/// Gives the class `Annuaire` a second list, `services`.
pub(super) fn add_services(state: &mut AppState) {
    remodel(state, |json| {
        let classes = json["packages"][0]["classes"]
            .as_array_mut()
            .expect("classes");
        let directory = classes.iter_mut().find(|c| c["name"] == "Annuaire");
        let references = &mut directory.expect("Annuaire")["references"];
        let services = json!({ "name": "services", "type": "Service", "upperBound": -1 });
        references
            .as_array_mut()
            .expect("references")
            .push(services);
        classes.push(json!({ "name": "Service",
            "attributes": [{ "name": "nom", "type": "String" }] }));
    });
    assert_eq!(reasons(state), [""; 0]);
}

/// Answers the file asked with `path`.
fn choose_file(state: &mut AppState, view: &str, path: &Path) {
    send(state, view, ViewConfigIntent::ChooseFile);
    let id = state.file_request().expect("a request").id;
    let path = Some(path.to_owned());
    state.dispatch(Intent::FileChosen { id, path });
}

/// Clicks on the person `name` in the tree.
pub(super) fn click_in_the_tree(state: &mut AppState, name: &str) {
    state.prepare();
    let Some(ViewRef::Tree(tree)) = state.view("arbre") else {
        panic!("no tree")
    };
    let row = (0..tree.row_count()).find(|&row| tree.label(row) == name);
    let click = TreeIntent::ClickRow {
        row: row.unwrap_or_else(|| panic!("no {name}")),
        toggle: false,
        range: false,
    };
    state.dispatch(Intent::tree("arbre", click));
}

// --- The band ---

/// Scenarios "Entrée et sortie du mode design" and "Vue retournée".
#[test]
fn band_of_a_view() {
    let (_dir, mut state) = directory();
    for view in ["arbre", "personnes", "proprietes"] {
        let band = state.view_band(view).expect("a band");
        assert_eq!((band.title.as_str(), band.is_flipped), (view, false));
        assert_eq!(band.button, "Configurer la vue");
        assert!(state.view_config(view).is_none());
    }
    flip(&mut state, "personnes");
    let band = state.view_band("personnes").expect("a band");
    assert!(band.is_flipped);
    assert_eq!(band.button, "Montrer la vue");
    assert!(state.view_config("personnes").is_some());
    assert!(state.view_config("arbre").is_none());
    state.dispatch(Intent::ToggleDesign);
    assert!(state.design().is_none());
    assert_eq!(state.view_band("personnes"), None);
    assert!(state.view_config("personnes").is_none());
}

/// Scenarios "Aller et retour", "Annuler" and "Sortie du mode design".
#[test]
fn settings_in_progress() {
    let (_dir, mut state) = directory();
    let before = content(&state);
    flip(&mut state, "personnes");
    choose(&mut state, "personnes", ViewKind::Tree);
    flip(&mut state, "personnes");
    assert_eq!(title(&state, "personnes"), "personnes *");
    assert!(state.view_config("personnes").is_none());
    flip(&mut state, "personnes");
    assert_eq!(kinds(&state, "personnes")[1], "[Arbre]");

    // Put back by hand, then given up.
    choose(&mut state, "personnes", ViewKind::Table);
    assert_eq!(title(&state, "personnes"), "personnes");
    choose(&mut state, "personnes", ViewKind::Tree);
    send(&mut state, "personnes", ViewConfigIntent::Cancel);
    assert!(state.view_config("personnes").is_none());
    assert_eq!(title(&state, "personnes"), "personnes");
    flip(&mut state, "personnes");
    assert_eq!(kinds(&state, "personnes")[0], "[Table]");
    assert_eq!(content(&state), before);

    choose(&mut state, "personnes", ViewKind::Tree);
    state.dispatch(Intent::ToggleDesign);
    state.dispatch(Intent::ToggleDesign);
    assert_eq!(title(&state, "personnes"), "personnes");
    assert!(state.view_config("personnes").is_none());
    flip(&mut state, "personnes");
    assert_eq!(kinds(&state, "personnes")[0], "[Table]");
}

/// Scenarios "Deux vues" and "Sélection suivie"; a view turned over proposes no action.
#[test]
fn views_turned_over() {
    let (_dir, mut state) = directory();
    assert!(!state.toolbar("personnes").is_empty());
    assert!(!state.shortcuts("personnes").is_empty());
    let entries = menu(&state, "personnes").len();
    flip(&mut state, "personnes");
    assert!(state.toolbar("personnes").is_empty());
    assert!(state.shortcuts("personnes").is_empty());
    assert!(menu(&state, "personnes").len() < entries);
    assert!(menu(&state, "personnes")[0].starts_with("Vue : personnes"));
    let count = rows(&state, "personnes");
    let action = "ajouter-personne".to_owned();
    let view = "personnes".to_owned();
    state.dispatch(Intent::Action { view, action });
    assert_eq!(rows(&state, "personnes"), count);

    click_in_the_tree(&mut state, "Dupont");
    flip(&mut state, "personnes");
    assert_eq!(selected_names(&state, "personnes"), ["Dupont"]);

    flip(&mut state, "arbre");
    type_id(&mut state, "arbre", "plan");
    flip(&mut state, "personnes");
    type_id(&mut state, "personnes", "gens");
    apply(&mut state, "personnes");
    assert!(state.view_config("gens").is_none());
    assert_eq!(title(&state, "arbre"), "arbre *");
    assert_eq!(settings(&state, "arbre").id, "plan");
}

// --- The view added ---

/// Scenarios "Vue ajoutée", "Vue ajoutée à un groupe", "Identifiant qui suit le genre" and
/// "Identifiant tapé".
#[test]
fn view_added() {
    let (_dir, mut state) = directory();
    add(&mut state, "proprietes", Side::Right);
    assert_eq!(widget(&state, "vue-1"), json!({ "_type_": "Empty" }));
    assert_eq!(title(&state, "vue-1"), "vue-1");
    assert_eq!(
        kinds(&state, "vue-1"),
        ["[Table]", "Arbre", "Formulaire", "Courbe", "Vide"]
    );
    assert_eq!(data(&state, "vue-1").1, "/annuaire/personnes");
    assert_eq!(
        selections(&state, "vue-1"),
        (
            vec![
                "À part".to_owned(),
                "Partagée avec arbre, personnes, proprietes".to_owned()
            ],
            "Partagée avec arbre, personnes, proprietes".to_owned()
        )
    );
    assert_eq!(settings(&state, "vue-1").id, "personnes-2");
    assert_eq!(settings(&state, "vue-1").lost, [""; 0]);
    choose(&mut state, "vue-1", ViewKind::Form);
    assert_eq!(settings(&state, "vue-1").id, "formulaire");
    assert_eq!(title(&state, "vue-1"), "vue-1 *");
    choose(&mut state, "vue-1", ViewKind::Tree);
    assert_eq!(settings(&state, "vue-1").id, "arbre-2");
    // Nothing is lost by an empty view.
    assert_eq!(settings(&state, "vue-1").lost, [""; 0]);
    type_id(&mut state, "vue-1", "detail");
    choose(&mut state, "vue-1", ViewKind::Form);
    assert_eq!(settings(&state, "vue-1").id, "detail");
}

/// Scenario "Première vue", with a view given up that stays empty.
#[test]
fn first_view() {
    let (_dir, folder) = stock();
    let mut state = begin(&folder);
    let intent = state.first_view_button(None).expect("a button").intent;
    state.dispatch(intent);
    assert_eq!(shown(&state), "vue-1");
    // Scenario "Sans classe racine".
    let reason = "Choisissez d'abord la classe racine dans la fenêtre de design";
    assert_eq!(
        kinds(&state, "vue-1"),
        [
            format!("Table ({reason})"),
            format!("Arbre ({reason})"),
            "Formulaire".into(),
            format!("Courbe ({reason})"),
            "[Vide]".into()
        ]
    );
    assert_eq!(refusal(&state, "vue-1"), "");
    choose(&mut state, "vue-1", ViewKind::Tree);
    assert_eq!(refusal(&state, "vue-1"), reason);
    send(&mut state, "vue-1", ViewConfigIntent::Cancel);
    assert_eq!(shown(&state), "vue-1");
    assert!(state.view_config("vue-1").is_none());
}

/// No list from the root, but one in a class that it does not reach: only a tree.
#[test]
fn no_list() {
    let (_dir, folder) = stock();
    let mut state = begin(&folder);
    remodel(&mut state, |json| {
        json["packages"] = json!([ { "name": "p", "classes": [ { "name": "Seul" },
            { "name": "Autre", "references": [
                { "name": "seuls", "type": "Seul", "upperBound": -1 } ] } ] } ]);
    });
    configure(&mut state, |json| json["model"]["root"] = json!("Seul"));
    let intent = state.first_view_button(None).expect("a button").intent;
    state.dispatch(intent);
    assert_eq!(
        kinds(&state, "vue-1"),
        [
            "Table (Aucune liste n'est accessible depuis la classe racine)",
            "Arbre",
            "Formulaire",
            "Courbe (Aucune liste n'a à la fois une date et un nombre à montrer)",
            "[Vide]"
        ]
    );
}

/// Scenarios "Vue ajoutée puis appliquée" and "Données non enregistrées gardées".
#[test]
fn view_added_then_applied() {
    let (_dir, mut state) = directory();
    set_value(&mut state, "Dupont", "prenom", "Zoé");
    let sources = configured(&state)["sources"].clone();
    add(&mut state, "proprietes", Side::Right);
    let before = revision(&state);
    apply(&mut state, "vue-1");
    assert_eq!(revision(&state), before);
    assert!(state.view_config("personnes-2").is_none());
    assert_eq!(rows(&state, "personnes-2"), 10);
    assert_eq!(configured(&state)["sources"], sources);
    assert_eq!(value(&state, "Dupont", "prenom").as_deref(), Some("Zoé"));
    assert!(state.is_modified());
    state.prepare();
    click(&mut state, "personnes-2", "Durand");
    assert_eq!(selected_names(&state, "personnes"), ["Durand"]);
    assert_eq!(selected_in_the_tree(&state), ["Durand"]);
}

// --- The settings of a view of the directory ---

/// Scenarios "Annuaire", "Données de l'annuaire", "Données déjà remplies", "Données remplies en
/// partie", "Groupe de l'annuaire", "Rien de changé" and "Table changée en arbre".
#[test]
fn table_of_the_directory() {
    let (_dir, mut state) = directory();
    flip(&mut state, "personnes");
    assert_eq!(
        kinds(&state, "personnes"),
        ["[Table]", "Arbre", "Formulaire", "Courbe", "Vide"]
    );
    let persons = "/annuaire/personnes";
    assert_eq!(
        data(&state, "personnes"),
        (vec![format!("{persons} (Personne)")], persons.to_owned())
    );
    assert_eq!(file(&state, "personnes"), "Source « personnes »");
    let group = "Partagée avec arbre, proprietes";
    assert_eq!(
        selections(&state, "personnes"),
        (vec!["À part".into(), group.into()], group.to_owned())
    );
    assert_eq!(refusal(&state, "personnes"), "");
    assert_eq!(settings(&state, "personnes").lost, [""; 0]);

    choose(&mut state, "personnes", ViewKind::Tree);
    assert_eq!(
        data(&state, "personnes").0,
        ["/ (Racine)", "/annuaire (Annuaire)"]
    );
    // The tree of the directory shows the root already.
    assert_eq!(data(&state, "personnes").1, "/annuaire");
    send(&mut state, "personnes", ViewConfigIntent::Data("/".into()));
    assert_eq!(file(&state, "personnes"), "");
    assert_eq!(
        settings(&state, "personnes").lost,
        ["Appliquer supprimera de cette vue : bandeau d'actions, menu contextuel"]
    );
    apply(&mut state, "personnes");
    assert_eq!(
        widget(&state, "personnes"),
        json!({ "_type_": "Tree", "data": "/", "send": "personne", "receive": ["personne"] })
    );
}

/// Scenario "Réglage changé seul"; the place and the weight stay.
#[test]
fn identifier_alone() {
    let (_dir, mut state) = directory();
    let mut before = declared(&state, "personnes");
    flip(&mut state, "personnes");
    type_id(&mut state, "personnes", " gens ");
    apply(&mut state, "personnes");
    before["id"] = json!("gens");
    assert_eq!(declared(&state, "gens"), before);
    assert!(shown(&state).contains("principal h(gens 650, proprietes 350)"));
}

/// Scenario "Identifiant déjà pris", and an identifier left empty.
#[test]
fn identifier_refused() {
    let (_dir, mut state) = directory();
    flip(&mut state, "personnes");
    type_id(&mut state, "personnes", "principal");
    assert_eq!(
        refusal(&state, "personnes"),
        "L'identifiant principal est déjà pris"
    );
    type_id(&mut state, "personnes", " ");
    assert_eq!(
        refusal(&state, "personnes"),
        "Donnez un identifiant à la vue"
    );
    send(&mut state, "personnes", ViewConfigIntent::Apply);
    assert!(state.view_config("personnes").is_some());
    type_id(&mut state, "personnes", "personnes");
    assert_eq!(refusal(&state, "personnes"), "");
    assert_eq!(title(&state, "personnes"), "personnes");
}

/// Scenarios "Liste pas encore montrée" and "Action qui ne convient plus".
#[test]
fn second_list() {
    let (_dir, mut state) = directory();
    add_services(&mut state);
    add(&mut state, "proprietes", Side::Right);
    let services = "/annuaire/services";
    assert_eq!(
        data(&state, "vue-1"),
        (
            vec![
                "/annuaire/personnes (Personne)".into(),
                "/annuaire/services (Service)".into()
            ],
            services.to_owned()
        )
    );
    assert_eq!(file(&state, "vue-1"), "new services.json");
    send(&mut state, "vue-1", ViewConfigIntent::Cancel);

    flip(&mut state, "personnes");
    let intent = ViewConfigIntent::Data(services.into());
    send(&mut state, "personnes", intent);
    assert_eq!(
        settings(&state, "personnes").lost,
        [
            "Appliquer retirera ces actions, qui ne conviennent plus : Ajouter une personne, \
             Supprimer"
        ]
    );
    apply(&mut state, "personnes");
    let table = widget(&state, "personnes");
    assert_eq!(table["data"], services);
    assert_eq!(
        (&table["toolbar"], &table["contextMenu"]),
        (&Json::Null, &Json::Null)
    );
}

/// Scenario "Données qui n'existent plus".
#[test]
fn data_gone() {
    let (_dir, mut state) = directory();
    let before = edited_model(&state);
    add_services(&mut state);
    flip(&mut state, "personnes");
    let services = "/annuaire/services";
    send(
        &mut state,
        "personnes",
        ViewConfigIntent::Data(services.into()),
    );
    remodel(&mut state, |json| *json = before);
    assert_eq!(reasons(&mut state), [""; 0]);
    assert_eq!(data(&state, "personnes").1, services);
    assert_eq!(refusal(&state, "personnes"), "Ces données n'existent plus");
}

/// Gives the persons a list, `adresses`, that no path from the root reaches.
fn add_addresses(state: &mut AppState) {
    remodel(state, |json| {
        let classes = json["packages"][0]["classes"].as_array_mut();
        let classes = classes.expect("classes");
        let person = classes.iter_mut().find(|c| c["name"] == "Personne");
        person.expect("Personne")["references"] =
            json!([ { "name": "adresses", "type": "Adresse", "upperBound": -1 } ]);
        classes.push(json!({ "name": "Adresse", "attributes": [
            { "name": "ville", "type": "String" } ] }));
    });
    assert_eq!(reasons(state), [""; 0]);
}

/// Scenarios "Mesures proposées", "Mesures choisies", "Sélection à part" and "Retour à un chemin
/// depuis la racine", on the addresses of the persons.
#[test]
fn list_of_the_object_selected() {
    let (_dir, mut state) = directory();
    add_addresses(&mut state);
    add(&mut state, "proprietes", Side::Right);
    let (labels, selected) = data(&state, "vue-1");
    assert_eq!(
        labels,
        [
            "/annuaire/personnes (Personne)",
            "/annuaire/personnes/adresses (Adresse)",
            "Personne de la sélection : /adresses (Adresse)"
        ]
    );
    // Shown already by another table, but still before the list of an object selected.
    assert_eq!(selected, "/annuaire/personnes");
    let choices = settings(&state, "vue-1").data.as_ref().expect("data");
    let addresses = choices.choices[2].value.clone();
    send(&mut state, "vue-1", ViewConfigIntent::Data(addresses));
    assert_eq!(settings(&state, "vue-1").id, "adresses");
    assert_eq!(file(&state, "vue-1"), "");
    let shared = settings(&state, "vue-1").selection.as_ref();
    let shared = shared.expect("a selection").selected.clone();
    assert_ne!(shared, SharedWith::Nobody);
    share(&mut state, "vue-1", SharedWith::Nobody);
    assert_eq!(
        refusal(&state, "vue-1"),
        "Ces données sont celles de la sélection : partagez celle de cette vue avec une vue qui \
         envoie la sienne"
    );
    share(&mut state, "vue-1", shared);
    click(&mut state, "personnes", "Dupont");
    apply(&mut state, "vue-1");
    // The list of the person already selected.
    let app = state.app.as_ref().expect("the application");
    let ViewContent::Table(table) = &app.layout.view("adresses").expect("a view").content else {
        panic!("a table")
    };
    let store = app.context.document().store();
    let TableList::Only(list) = table.creation_list() else {
        panic!("a table of a single list")
    };
    let holder = list.map(|(person, _)| name_of(store, person));
    assert_eq!(holder.as_deref(), Some("Dupont"));
    let written = widget(&state, "adresses");
    assert_eq!(
        (&written["from"], &written["data"]),
        (&json!("Personne"), &json!("/adresses"))
    );

    // The data declared are those chosen.
    flip(&mut state, "adresses");
    assert_eq!(data(&state, "adresses").0, labels);
    assert_eq!(data(&state, "adresses").1, "/adresses");
    assert_eq!(refusal(&state, "adresses"), "");
    let persons = ViewConfigIntent::Data("/annuaire/personnes".into());
    send(&mut state, "adresses", persons);
    apply(&mut state, "adresses");
    let written = widget(&state, "adresses");
    assert_eq!(
        (&written["from"], &written["data"]),
        (&Json::Null, &json!("/annuaire/personnes"))
    );
}

/// Scenario "Interventions de toutes les stations", on the addresses of the persons: no file is
/// asked, since the source of the persons holds them.
#[test]
fn lists_gathered() {
    let (_dir, mut state) = directory();
    add_addresses(&mut state);
    add(&mut state, "proprietes", Side::Right);
    let addresses = "/annuaire/personnes/adresses";
    send(
        &mut state,
        "vue-1",
        ViewConfigIntent::Data(addresses.into()),
    );
    let shown = settings(&state, "vue-1");
    assert_eq!(shown.id, "adresses");
    let actions: Vec<&str> = shown
        .actions
        .iter()
        .map(|line| line.label.as_str())
        .collect();
    assert_eq!(actions[..2], ["Ajouter : Adresse", "Supprimer"]);
    apply(&mut state, "vue-1");
    let written = widget(&state, "adresses");
    assert_eq!(
        (&written["from"], &written["data"]),
        (&Json::Null, &json!(addresses))
    );
    flip(&mut state, "adresses");
    assert_eq!(data(&state, "adresses").1, addresses);
}

/// The model edited, as it would be written.
fn edited_model(state: &AppState) -> Json {
    super::configuration::edited_source(state, ortelia_service::builtin::DESIGN_MODEL_SOURCE).1
}

/// Scenario "Table des problèmes".
#[test]
fn table_of_the_problems() {
    let (_dir, mut state) = directory();
    configure(&mut state, |json| {
        *widget_of(json, "personnes") =
            json!({ "_type_": "Table", "document": "ortelia:problems", "data": "/problems" });
    });
    assert_eq!(reasons(&mut state), [""; 0]);
    flip(&mut state, "personnes");
    let shown = settings(&state, "personnes");
    assert_eq!(shown.fixed_data.as_deref(), Some("Problèmes de validation"));
    assert_eq!((&shown.data, &shown.file), (&None, &None));
    assert_eq!(selections(&state, "personnes").1, "À part");
    share(
        &mut state,
        "personnes",
        SharedWith::Channel("personne".into()),
    );
    apply(&mut state, "personnes");
    assert_eq!(
        widget(&state, "personnes"),
        json!({ "_type_": "Table", "document": "ortelia:problems", "data": "/problems", "send": "personne" })
    );
    flip(&mut state, "personnes");
    choose(&mut state, "personnes", ViewKind::Tree);
    assert_eq!(
        settings(&state, "personnes").lost,
        ["Appliquer supprimera de cette vue : table des problèmes"]
    );
}

// --- The file of the data ---

fn without_source(state: &mut AppState) {
    configure(state, |json| {
        json.as_object_mut().expect("an object").remove("sources");
    });
    assert_eq!(reasons(state), [""; 0]);
}

/// Scenarios "Données sans source", "Nom déjà pris", "Fichier qui existe" and "Rien d'écrit
/// avant Enregistrer".
#[test]
fn new_file() {
    let (dir, mut state) = directory();
    fs::remove_file(dir.path().join("personnes.json")).expect("removed");
    without_source(&mut state);
    add(&mut state, "proprietes", Side::Right);
    assert_eq!(file(&state, "vue-1"), "new personnes.json");
    // The views that already show these data ask for nothing.
    flip(&mut state, "personnes");
    assert_eq!(file(&state, "personnes"), "none");
    flip(&mut state, "personnes");

    fs::write(dir.path().join("personnes.json"), "[]").expect("written");
    let name = |name: &str| ViewConfigIntent::FileName(name.into());
    send(&mut state, "vue-1", ViewConfigIntent::File(DataFile::New));
    assert_eq!(file(&state, "vue-1"), "new personnes-2.json");
    for (typed, reason) in [
        ("personnes", "Le fichier personnes.json existe déjà"),
        ("", "Donnez un nom au fichier"),
        ("a/b", "Ce nom de fichier n'est pas valide"),
        ("app", "L'application utilise déjà le fichier app.json"),
        (
            "app.session",
            "L'application utilise déjà le fichier app.session.json",
        ),
    ] {
        send(&mut state, "vue-1", name(typed));
        assert_eq!(refusal(&state, "vue-1"), reason);
    }
    send(&mut state, "vue-1", name("gens"));
    apply(&mut state, "vue-1");
    let source = json!([{ "_type_": "File", "id": "personnes", "format": "json",
        "file": "gens.json", "target": "/annuaire/personnes" }]);
    assert_eq!(configured(&state)["sources"], source);
    assert_eq!(rows(&state, "personnes-2"), 0);
    let gens = dir.path().join("gens.json");
    assert!(!gens.exists());
    save_design(&mut state);
    assert!(gens.exists());
}

/// Scenarios "Données montrées aussitôt" and "Fichier d'un sous-dossier"; deltas of
/// `file-chooser`: the request, and a dialog cancelled.
#[test]
fn existing_file() {
    let (dir, mut state) = directory();
    without_source(&mut state);
    assert_eq!(rows(&state, "personnes"), 0);
    flip(&mut state, "personnes");
    let existing = ViewConfigIntent::File(DataFile::Existing);
    send(&mut state, "personnes", existing);
    assert_eq!(file(&state, "personnes"), "existing aucun fichier choisi");
    assert_eq!(refusal(&state, "personnes"), "Choisissez un fichier");

    send(&mut state, "personnes", ViewConfigIntent::ChooseFile);
    let request = state.file_request().expect("a request").clone();
    assert_eq!(request.mode, FileMode::Open);
    assert_eq!(request.folder, dir.path());
    assert_eq!(request.filter.expect("a filter").extension, "json");
    let id = request.id;
    state.dispatch(Intent::FileChosen { id, path: None });
    assert_eq!(refusal(&state, "personnes"), "Choisissez un fichier");

    let app_file = dir.path().join("app.json");
    choose_file(&mut state, "personnes", &app_file);
    assert_eq!(
        refusal(&state, "personnes"),
        "L'application utilise déjà le fichier app.json"
    );
    let folder = dir.path().join("donnees");
    fs::create_dir(&folder).expect("created");
    fs::copy(dir.path().join("personnes.json"), folder.join("gens.json")).expect("copied");
    choose_file(&mut state, "personnes", &folder.join("gens.json"));
    assert_eq!(file(&state, "personnes"), "existing donnees/gens.json");
    // The next request begins where the last file was.
    send(&mut state, "personnes", ViewConfigIntent::ChooseFile);
    let request = state.file_request().expect("a request");
    assert_eq!(request.folder, folder);
    let (id, path) = (request.id, Some(dir.path().join("personnes.json")));
    state.dispatch(Intent::FileChosen { id, path });
    apply(&mut state, "personnes");
    assert_eq!(rows(&state, "personnes"), 10);
    assert_eq!(configured(&state)["sources"][0]["file"], "personnes.json");
}

/// Objects entered in data without file are announced as lost when a file is given to them; while
/// a file is asked, nothing else changes, nor is the request replaced.
#[test]
fn objects_without_file() {
    let (dir, mut state) = directory();
    without_source(&mut state);
    flip(&mut state, "personnes");
    let new = ViewConfigIntent::File(DataFile::New);
    send(&mut state, "personnes", new.clone());
    assert_eq!(settings(&state, "personnes").lost, [""; 0]);
    send(&mut state, "personnes", ViewConfigIntent::Cancel);
    // Without source, there is no directory to add a person to.
    state.change_document(|document| {
        let model = document.model().clone();
        let mut holder = document.root();
        let mut edit = document.edit();
        for name in ["annuaire", "personnes"] {
            let class = model.class(edit.store().class_of(holder));
            let reference = class.reference(name).expect("a reference");
            let class = model.reference(reference).target();
            let created = edit.create_child(holder, reference, Position::End, class);
            holder = created.expect("created");
        }
    });
    state.dispatch(Intent::CloseDialog);
    state.prepare();
    assert_eq!(rows(&state, "personnes"), 1);
    flip(&mut state, "personnes");
    assert_eq!(settings(&state, "personnes").lost, [""; 0]);
    send(&mut state, "personnes", new);
    assert_eq!(
        settings(&state, "personnes").lost,
        [
            "Appliquer effacera les objets déjà saisis dans ces données, qui ne sont dans aucun \
             fichier"
        ]
    );

    send(&mut state, "personnes", ViewConfigIntent::ChooseFile);
    let id = state.file_request().expect("a request").id;
    send(&mut state, "personnes", ViewConfigIntent::ChooseFile);
    choose(&mut state, "personnes", ViewKind::Form);
    assert_eq!(state.file_request().expect("the same").id, id);
    let path = Some(dir.path().join("personnes.json"));
    state.dispatch(Intent::FileChosen { id, path });
    assert_eq!(file(&state, "personnes"), "existing personnes.json");
}

/// The path of a file in the folder of the tests, whose application is opened by `app.json` alone.
#[test]
fn file_of_the_current_folder() {
    let here = std::env::current_dir().expect("a folder");
    let written = |folder: &Path| crate::sources::written_path(&here.join("Cargo.toml"), folder);
    assert_eq!(written(Path::new("")), "Cargo.toml");
    assert_eq!(written(&here), "Cargo.toml");
    let elsewhere = here.join("src");
    assert_eq!(
        written(&elsewhere),
        here.join("Cargo.toml").to_string_lossy()
    );
}

/// A file outside the folder of the application is written whole.
#[test]
fn file_elsewhere() {
    let (dir, mut state) = directory();
    without_source(&mut state);
    let elsewhere = tempfile::tempdir().expect("a folder");
    let path = elsewhere.path().join("gens.json");
    fs::copy(dir.path().join("personnes.json"), &path).expect("copied");
    flip(&mut state, "personnes");
    choose_file(&mut state, "personnes", &path);
    apply(&mut state, "personnes");
    assert_eq!(
        configured(&state)["sources"][0]["file"],
        path.to_string_lossy().as_ref()
    );
    assert_eq!(rows(&state, "personnes"), 10);
}

// --- The selection shared ---

/// The channels of the widget `id`.
fn channels(state: &AppState, id: &str) -> (Json, Json) {
    let widget = widget(state, id);
    (widget["send"].clone(), widget["receive"].clone())
}

/// Scenario "Canal choisi" (`configuration-editor`), in the form of the view in the window of design.
#[test]
fn channel_of_a_form_chosen() {
    let (_dir, mut state) = directory();
    assert_eq!(channels(&state, "proprietes").0, Json::Null);
    editor(&mut state).prepare();
    crate::tests::config_paths::select_view(editor(&mut state), "proprietes");
    crate::tests::model_editor::choose(editor(&mut state), "Canal envoyé", "Canal : personne");
    crate::tests::config_paths::applied(&mut state);
    assert_eq!(reasons(&mut state), [""; 0]);
    assert_eq!(channels(&state, "proprietes").0, json!("personne"));
}

/// Scenario "Sens unique gardé".
#[test]
fn other_channels_kept() {
    let (_dir, mut state) = directory();
    configure(&mut state, |json| {
        let tree = widget_of(json, "arbre").as_object_mut();
        tree.expect("an object").remove("receive");
    });
    let before = channels(&state, "arbre");
    flip(&mut state, "arbre");
    assert_eq!(selections(&state, "arbre").1, "Réglage actuel");
    type_id(&mut state, "arbre", "plan");
    apply(&mut state, "arbre");
    assert_eq!(channels(&state, "plan"), before);
}

/// Scenarios "Canal créé", "Canal retiré", "Arbre à part" and "Deux formulaires".
#[test]
fn channel_created_then_removed() {
    let (_dir, mut state) = directory();
    configure(&mut state, |json| {
        json.as_object_mut().expect("an object").remove("channels");
        json["window"]["content"] = json!({ "_type_": "Split", "id": "s",
            "direction": "horizontal", "children": [
                { "_type_": "View", "id": "arbre", "widget": { "_type_": "Tree", "data": "/" } },
                { "_type_": "View", "id": "autre", "widget": { "_type_": "Empty" } } ] });
    });
    assert_eq!(reasons(&mut state), [""; 0]);
    flip(&mut state, "autre");
    // Not a name given by Ortelia: kept.
    assert_eq!(settings(&state, "autre").id, "autre");
    assert_eq!(selections(&state, "autre").1, "Partagée avec arbre");
    apply(&mut state, "autre");
    let shared = (json!("selection"), json!(["selection"]));
    assert_eq!(
        configured(&state)["channels"],
        json!([{ "id": "selection" }])
    );
    assert_eq!(channels(&state, "arbre"), shared);
    assert_eq!(channels(&state, "autre"), shared);

    configure(&mut state, |json| {
        widget_of(json, "arbre")["followSelection"] = json!(true);
    });
    flip(&mut state, "arbre");
    share(&mut state, "arbre", SharedWith::Nobody);
    assert_eq!(
        settings(&state, "arbre").lost,
        ["Appliquer supprimera de cette vue : suivi de la sélection"]
    );
    apply(&mut state, "arbre");
    assert_eq!(
        widget(&state, "arbre"),
        json!({ "_type_": "Tree", "data": "/" })
    );
    assert_eq!(
        configured(&state)["channels"],
        json!([{ "id": "selection" }])
    );
    flip(&mut state, "autre");
    assert_eq!(selections(&state, "autre").1, "Réglage actuel");
    share(&mut state, "autre", SharedWith::Nobody);
    apply(&mut state, "autre");
    assert_eq!(channels(&state, "autre"), (Json::Null, Json::Null));
    assert_eq!(configured(&state)["channels"], Json::Null);

    for view in ["arbre", "autre"] {
        flip(&mut state, view);
        choose(&mut state, view, ViewKind::Form);
        apply(&mut state, view);
    }
    flip(&mut state, "arbre");
    assert_eq!(selections(&state, "arbre").0, ["À part"]);
}

/// Scenario "Formulaire partagé" (`view-configuration`): a form without channel only receives the
/// selection that a table shares with it.
#[test]
fn form_shared_with_a_table() {
    let (_dir, mut state) = directory();
    configure(&mut state, |json| {
        json.as_object_mut().expect("an object").remove("channels");
        for view in ["arbre", "personnes", "proprietes"] {
            let widget = widget_of(json, view).as_object_mut().expect("an object");
            widget.remove("send");
            widget.remove("receive");
        }
    });
    flip(&mut state, "personnes");
    let form = SharedWith::View("proprietes".into());
    share(&mut state, "personnes", form);
    apply(&mut state, "personnes");
    let receive = json!(["selection"]);
    assert_eq!(
        channels(&state, "personnes"),
        (json!("selection"), receive.clone())
    );
    assert_eq!(channels(&state, "proprietes"), (Json::Null, receive));
}

/// Scenario "Formulaire qui envoie" (`view-configuration`): it still sends, on the channel chosen.
#[test]
fn form_that_sends_configured() {
    let (_dir, mut state) = directory();
    configure(&mut state, |json| {
        json["channels"] = json!([{ "id": "personne" }, { "id": "autre" }]);
        widget_of(json, "arbre")["send"] = json!("autre");
        widget_of(json, "arbre")["receive"] = json!(["autre"]);
        widget_of(json, "proprietes")["send"] = json!("personne");
    });
    assert_eq!(reasons(&mut state), [""; 0]);
    flip(&mut state, "proprietes");
    assert_eq!(
        selections(&state, "proprietes").1,
        "Partagée avec personnes"
    );
    type_id(&mut state, "proprietes", "fiche");
    apply(&mut state, "proprietes");
    let on = |channel: &str| (json!(channel), json!([channel]));
    assert_eq!(channels(&state, "fiche"), on("personne"));
    flip(&mut state, "fiche");
    share(&mut state, "fiche", SharedWith::Channel("autre".into()));
    apply(&mut state, "fiche");
    assert_eq!(channels(&state, "fiche"), on("autre"));
}

/// A selection in progress that the new kind does not propose is chosen again; one whose view
/// disappears is refused.
#[test]
fn selection_no_longer_possible() {
    let (_dir, mut state) = directory();
    configure(&mut state, |json| {
        json.as_object_mut().expect("an object").remove("channels");
        for view in ["arbre", "personnes", "proprietes"] {
            let widget = widget_of(json, view).as_object_mut().expect("an object");
            widget.remove("send");
            widget.remove("receive");
        }
    });
    flip(&mut state, "personnes");
    let form = || SharedWith::View("proprietes".into());
    share(&mut state, "personnes", form());
    assert_eq!(
        selections(&state, "personnes").1,
        "Partagée avec proprietes"
    );
    choose(&mut state, "personnes", ViewKind::Form);
    assert_eq!(selections(&state, "personnes").1, "À part");
    choose(&mut state, "personnes", ViewKind::Table);
    share(&mut state, "personnes", form());
    remove(&mut state, "proprietes");
    assert_eq!(
        refusal(&state, "personnes"),
        "Cette sélection ne peut plus être partagée"
    );
}

// --- What changes elsewhere ---

/// Scenario "Vue renommée dans la fenêtre de design", and a view deleted.
#[test]
fn view_changed_in_the_window_of_design() {
    let (_dir, mut state) = directory();
    flip(&mut state, "personnes");
    choose(&mut state, "personnes", ViewKind::Tree);
    let obj = element_of_view(&state, "personnes");
    edit_model(&mut state, |document| {
        let id = document
            .store()
            .model()
            .class(document.store().class_of(obj));
        let id = id.attribute("id").expect("id");
        document
            .edit()
            .set(obj, id, Value::Str("gens"))
            .expect("set");
    });
    assert_eq!(settings(&state, "gens").id, "gens");
    assert_eq!(kinds(&state, "gens")[1], "[Arbre]");
    assert_eq!(title(&state, "gens"), "gens *");
    remove(&mut state, "gens");
    assert_eq!(state.design.as_ref().expect("design").views.len(), 0);
}

/// The object of the view `id` in the configuration edited.
fn element_of_view(state: &AppState, id: &str) -> ObjectId {
    let views = &state.design.as_ref().expect("design").views;
    let known = views.keys().copied().collect::<Vec<_>>();
    assert_eq!(known.len(), 1, "{id}");
    known[0]
}

/// Scenario "Aperçu figé"; an unapplied input of the main window waits too.
#[test]
fn apply_impossible() {
    let (_dir, mut state) = directory();
    flip(&mut state, "personnes");
    type_id(&mut state, "personnes", "gens");
    add_attribute(&mut state, None);
    assert_eq!(refusal(&state, "personnes"), "Aperçu non à jour");
    assert_eq!(settings(&state, "personnes").id, "gens");

    let (_dir, mut state) = directory();
    click(&mut state, "personnes", "Dupont");
    flip(&mut state, "personnes");
    type_id(&mut state, "personnes", "gens");
    type_first_name(&mut state, "proprietes", "Zoé");
    assert_eq!(
        refusal(&state, "personnes"),
        "Terminez d'abord la saisie ou la boîte ouverte"
    );
    assert!(
        !state
            .view_config("personnes")
            .expect("shown")
            .can_configure_all
    );
    state.dispatch(Intent::form("proprietes", FormIntent::Apply));
    apply(&mut state, "personnes");
}

/// Scenario "Vue montrée dans la fenêtre de design": the settings in progress stay.
#[test]
fn all_configured_in_the_window_of_design() {
    let (_dir, mut state) = directory();
    flip(&mut state, "personnes");
    choose(&mut state, "personnes", ViewKind::Tree);
    let questions = state.design_questions();
    send(&mut state, "personnes", ViewConfigIntent::ConfigureAll);
    assert!(state.design_questions() > questions);
    assert_eq!(kinds(&state, "personnes")[1], "[Arbre]");
    let editor = editor(&mut state);
    editor.prepare();
    let Some(ViewRef::Form(form)) = editor.view("proprietes") else {
        panic!("a form")
    };
    assert_eq!(
        form.banner().expect("a banner").label.as_deref(),
        Some("Vue : personnes")
    );
}

/// Scenario "Configuration en anglais" (texts of the presentation).
#[test]
fn in_english() {
    let (_dir, mut state) = directory();
    flip(&mut state, "personnes");
    set_language(&mut state, "en");
    assert_eq!(
        kinds(&state, "personnes"),
        ["[Table]", "Tree", "Form", "Chart", "Empty"]
    );
    assert_eq!(state.texts().view_config.configure_all, "Configure all…");
    choose(&mut state, "personnes", ViewKind::Form);
    assert_eq!(settings(&state, "personnes").id, "personnes");
}

// --- The criterion of the change ---

/// Scenario "Fenêtre de l'annuaire refaite": from an application without content, with a new
/// file, then with that of the directory.
#[test]
fn window_of_the_directory_from_nothing() {
    let source = directory_copy();
    let (_dir, folder) = stock();
    let model = fs::read(source.path().join("annuaire.model.json")).expect("read");
    fs::write(folder.join("annuaire.model.json"), model).expect("written");
    let mut app: Json = serde_json::from_str(&read(&source, "app.json")).expect("JSON");
    // The presentations and their icons stay: the tree needs them.
    let icons = folder.join("icons");
    fs::create_dir(&icons).expect("created");
    for icon in fs::read_dir(source.path().join("icons")).expect("icons") {
        let icon = icon.expect("an icon");
        fs::copy(icon.path(), icons.join(icon.file_name())).expect("copied");
    }
    let parts = app.as_object_mut().expect("an object");
    parts.retain(|key, _| !["sources", "channels"].contains(&key.as_str()));
    parts.insert("actions".into(), json!({}));
    parts.insert("window".into(), json!({}));
    fs::write(folder.join("app.json"), app.to_string()).expect("written");

    let mut state = AppState::open(&folder.join("app.json"));
    assert!(state.dialog().is_none(), "{:?}", state.open_errors());
    state.prepare();
    state.dispatch(Intent::ToggleDesign);
    let first = state.first_view_button(None).expect("a button").intent;
    state.dispatch(first);
    choose(&mut state, "vue-1", ViewKind::Tree);
    assert_eq!(data(&state, "vue-1").1, "/");
    assert_eq!(file(&state, "vue-1"), "none");
    apply(&mut state, "vue-1");
    add(&mut state, "arbre", Side::Right);
    assert_eq!(file(&state, "vue-1"), "new personnes.json");
    apply(&mut state, "vue-1");
    add(&mut state, "personnes", Side::Right);
    choose(&mut state, "vue-1", ViewKind::Form);
    assert_eq!(
        selections(&state, "vue-1").1,
        "Partagée avec arbre, personnes"
    );
    apply(&mut state, "vue-1");
    let layout = "split-1 h(arbre 500, split-2 h(personnes 500, formulaire 500) 500)";
    assert_eq!(shown(&state), layout);
    save_design(&mut state);

    let persons = folder.join("personnes.json");
    assert!(persons.exists());
    fs::copy(source.path().join("personnes.json"), &persons).expect("copied");
    let mut again = AppState::open(&folder.join("app.json"));
    again.prepare();
    assert!(again.dialog().is_none(), "{:?}", again.open_errors());
    assert_eq!(shown(&again), layout);
    assert_eq!(rows(&again, "personnes"), 10);
    let Some(ViewRef::Tree(tree)) = again.view("arbre") else {
        panic!("a tree")
    };
    assert_eq!(tree.row_count(), 2);
    again.dispatch(Intent::tree("arbre", TreeIntent::Toggle { row: 1 }));
    click_in_the_tree(&mut again, "Durand");
    assert_eq!(selected_names(&again, "personnes"), ["Durand"]);
    let durand = person(&again, "Durand");
    assert_eq!(form(&again, "formulaire").object(), Some(durand));
}

/// The menu of a view turned over arranges it still.
#[test]
fn view_turned_over_arranged() {
    let (_dir, mut state) = directory();
    flip(&mut state, "personnes");
    type_id(&mut state, "personnes", "gens");
    let split = "principal".to_owned();
    state.dispatch(Intent::Arrange(ArrangeIntent::Reverse { split }));
    assert_eq!(settings(&state, "personnes").id, "gens");
    apply(&mut state, "personnes");
    assert!(shown(&state).contains("principal h(proprietes 350, gens 650)"));
}

/// The buttons of the tree `view`: the labels checked, and those greyed out with their reason.
fn buttons(state: &AppState, view: &str) -> (Vec<String>, Vec<String>) {
    let shown = &settings(state, view).buttons;
    let checked = shown.iter().filter(|b| b.is_checked);
    let refused = shown.iter().filter_map(|b| b.refused.clone());
    (
        checked.map(|b| b.label.clone()).collect(),
        refused.collect(),
    )
}

fn check_button(state: &mut AppState, button: ViewButton, is_checked: bool) {
    check_button_of(state, "arbre", button, is_checked);
}

fn check_button_of(state: &mut AppState, view: &str, button: ViewButton, is_checked: bool) {
    let intent = ViewConfigIntent::Button { button, is_checked };
    send(state, view, intent);
}

/// Scenario "Suivi coché" of a table; another kind takes the button away, and says so.
#[test]
fn table_that_follows() {
    let (_dir, mut state) = directory();
    flip(&mut state, "personnes");
    check_button_of(&mut state, "personnes", ViewButton::Follow, true);
    apply(&mut state, "personnes");
    assert_eq!(widget(&state, "personnes")["followSelection"], json!(true));
    let Some(ViewRef::Table(table)) = state.view("personnes") else {
        panic!("a table")
    };
    assert_eq!(table.follow(), Some(true));
    flip(&mut state, "personnes");
    choose(&mut state, "personnes", ViewKind::Form);
    let lost = &settings(&state, "personnes").lost;
    assert!(lost[0].contains("suivi de la sélection"), "{lost:?}");
}

/// Scenarios "Boutons cochés", "Bouton décoché", "Case remise" and "Autre genre".
#[test]
fn buttons_of_a_tree() {
    let (_dir, mut state) = directory();
    flip(&mut state, "arbre");
    assert_eq!(settings(&state, "arbre").buttons.len(), 4);
    assert_eq!(buttons(&state, "arbre"), (vec![], vec![]));
    check_button(&mut state, ViewButton::ExpandAll, true);
    assert_eq!(title(&state, "arbre"), "arbre *");
    check_button(&mut state, ViewButton::ExpandAll, false);
    assert_eq!(title(&state, "arbre"), "arbre");
    assert_eq!(refusal(&state, "arbre"), "");

    for button in [
        ViewButton::ExpandAll,
        ViewButton::CollapseAll,
        ViewButton::Filter,
        ViewButton::Follow,
    ] {
        check_button(&mut state, button, true);
    }
    apply(&mut state, "arbre");
    let written = widget(&state, "arbre");
    for key in ["expandAll", "collapseAll", "filter", "followSelection"] {
        assert_eq!(written[key], json!(true), "{key}");
    }
    let Some(ViewRef::Tree(tree)) = state.view("arbre") else {
        panic!("a tree")
    };
    assert!(tree.has_expand_all() && tree.has_collapse_all());
    assert_eq!(tree.filter(), Some(""));
    assert_eq!(tree.follow(), Some(true));

    configure(&mut state, |json| {
        widget_of(json, "arbre")["followSelection"] = json!(false);
    });
    flip(&mut state, "arbre");
    let all = [
        "Tout déplier",
        "Tout replier",
        "Filtrer",
        "Suivre la sélection",
    ];
    assert_eq!(buttons(&state, "arbre").0, all);
    check_button(&mut state, ViewButton::Follow, false);
    apply(&mut state, "arbre");
    assert_eq!(widget(&state, "arbre")["followSelection"], Json::Null);

    flip(&mut state, "personnes");
    let of_table = &settings(&state, "personnes").buttons;
    assert_eq!(of_table.len(), 1);
    assert_eq!(of_table[0].button, ViewButton::Follow);
    // Another kind takes the buttons away, and says so.
    flip(&mut state, "arbre");
    choose(&mut state, "arbre", ViewKind::Form);
    assert_eq!(settings(&state, "arbre").buttons, []);
    let lost = &settings(&state, "arbre").lost;
    assert!(lost[0].contains("boutons et filtre"), "{lost:?}");
}

/// Scenario "Sélection à part" of the buttons.
#[test]
fn follow_needs_a_shared_selection() {
    let (_dir, mut state) = directory();
    flip(&mut state, "arbre");
    let shared = settings(&state, "arbre").selection.as_ref();
    let shared = shared.expect("a selection").selected.clone();
    check_button(&mut state, ViewButton::Follow, true);
    share(&mut state, "arbre", SharedWith::Nobody);
    let (checked, refused) = buttons(&state, "arbre");
    assert_eq!(checked, [""; 0]);
    assert_eq!(refused.len(), 1, "{refused:?}");
    share(&mut state, "arbre", shared);
    let (checked, refused) = buttons(&state, "arbre");
    assert_eq!(
        (checked, refused),
        (vec!["Suivre la sélection".into()], vec![])
    );
}

/// A box that changes nothing leaves no mark: greyed out, or whose button was declared elsewhere.
#[test]
fn button_without_effect_not_marked() {
    let (_dir, mut state) = directory();
    flip(&mut state, "arbre");
    let shared = settings(&state, "arbre").selection.as_ref();
    let shared = shared.expect("a selection").selected.clone();
    share(&mut state, "arbre", SharedWith::Nobody);
    apply(&mut state, "arbre");
    flip(&mut state, "arbre");
    share(&mut state, "arbre", shared);
    check_button(&mut state, ViewButton::Follow, true);
    assert_eq!(title(&state, "arbre"), "arbre *");
    share(&mut state, "arbre", SharedWith::Nobody);
    assert_eq!(title(&state, "arbre"), "arbre");

    check_button(&mut state, ViewButton::ExpandAll, true);
    assert_eq!(title(&state, "arbre"), "arbre *");
    configure(&mut state, |json| {
        widget_of(json, "arbre")["expandAll"] = json!(true);
    });
    assert_eq!(title(&state, "arbre"), "arbre");
}
