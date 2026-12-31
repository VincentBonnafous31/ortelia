//! Tests of the filter of a tree view (specification `tree-view`), on a network whose stations
//! hold sensors, under intermediate nodes.

use ortelia_model::value::Value;
use serde_json::{Value as Json, json};
use tempfile::TempDir;

use super::TreeIntent;
use super::selection_tests::{click_tree, highlighted};
use super::tests::{labels, row, selected, toggle, tree, tree_intent, tree_view};
use crate::intent::LinkFate;
use crate::test_support::{
    add_label, directory_edited, folder, open_dir, presentation_of, widget_of,
};
use crate::tests::saving::apply_first_name;
use crate::{AppState, Intent};

const MODEL: &str = r#"{ "formatVersion": "0.13", "packages": [ { "name": "p", "classes": [
    { "name": "Reseau", "references": [
        { "name": "stations", "type": "Station", "upperBound": -1 },
        { "name": "zones", "type": "Zone", "upperBound": -1 } ] },
    { "name": "Station", "attributes": [ { "name": "code", "type": "String" } ],
      "references": [ { "name": "capteurs", "type": "Capteur", "upperBound": -1 } ] },
    { "name": "Capteur", "attributes": [ { "name": "code", "type": "String" } ] },
    { "name": "Zone", "attributes": [ { "name": "code", "type": "String" } ] } ] } ] }"#;

/// The network, its tree `arbre` alone, opened and prepared: `Stations` (S1 with T1 and P1, S2
/// with T2) and `Zones`, folded.
fn open() -> (TempDir, AppState) {
    open_with(|_| ())
}

/// The same, its `app.json` changed by `edit`.
pub(super) fn open_with(edit: impl FnOnce(&mut Json)) -> (TempDir, AppState) {
    let label = |element: &str, fr: &str, en: &str| {
        json!({ "_type_": "ElementLabel", "element": element, "texts": [
            { "lang": "fr", "text": fr }, { "lang": "en", "text": en } ] })
    };
    let action = |id: &str| json!({ "_type_": "Item", "action": id });
    let by_code = |class: &str| json!({ "class": class, "label": { "path": "code" } });
    let mut app = json!({ "formatVersion": "0.72", "id": "r", "name": "R",
        "styles": {}, "icons": { "items": [] }, "channels": [],
        "actions": { "items": [
            { "_type_": "Create", "id": "station", "owner": "Reseau", "reference": "stations", "label": "a" },
            { "_type_": "Delete", "id": "supprimer", "label": "a" } ] },
        "labels": { "languages": [ { "code": "fr" }, { "code": "en" } ], "items": [
            label("Reseau", "Réseau", "Network"),
            label("Reseau.stations", "Stations", "Stations"),
            label("Reseau.zones", "Zones", "Zones"),
            { "_type_": "TextLabel", "key": "a", "texts": [
                { "lang": "fr", "text": "a" }, { "lang": "en", "text": "a" } ] } ] },
        "model": { "file": "m.model.json", "root": "Reseau" },
        "sources": [ { "_type_": "File", "id": "r", "format": "json", "file": "r.json", "target": "/" } ],
        "presentations": { "items": [
            { "class": "Reseau", "tree": { "children": [
                { "path": "stations", "group": true }, { "path": "zones", "group": true } ] } },
            by_code("Station"), by_code("Capteur"), by_code("Zone") ] },
        "window": { "content": { "_type_": "View", "id": "arbre", "widget": {
            "_type_": "Tree", "data": "/", "expandLevels": 1, "filter": true,
            "contextMenu": [ action("station"), action("supprimer") ] } } } });
    edit(&mut app);
    let data: Json = json!({
        "stations": [
            { "code": "S1", "capteurs": [ { "code": "T1" }, { "code": "P1" } ] },
            { "code": "S2", "capteurs": [ { "code": "T2 été" } ] } ],
        "zones": [ { "code": "Z1" } ] });
    let dir = folder(&[
        ("app.json", &app.to_string()),
        ("m.model.json", MODEL),
        ("r.json", &data.to_string()),
    ]);
    let state = open_dir(&dir);
    assert!(state.app.is_some(), "{:?}", state.dialog());
    (dir, state)
}

const FOLDED: [&str; 3] = ["Réseau", "Stations", "Zones"];

pub(super) fn filter(state: &mut AppState, text: &str) {
    tree_intent(state, TreeIntent::SetFilter(text.into()));
}

/// Scenarios "Filtre d'un arbre" and "Nœud d'une source modifiée" (`object-labels`).
#[test]
fn labels_with_a_part_in_italics() {
    let dir = directory_edited(|app| {
        presentation_of(app, "Personne")["label"] = json!({ "text": "libelle-personne" });
        presentation_of(app, "Annuaire")["label"] = json!({ "text": "libelle-annuaire" });
        for lang in ["fr", "en"] {
            add_label(app, lang, "libelle-personne", "{nom} <i><- {prenom}</i>");
            add_label(app, lang, "libelle-annuaire", "Annuaire <i>(contacts)</i>");
        }
        widget_of(app, "arbre")["filter"] = json!(true);
    });
    let mut state = open_dir(&dir);
    filter(&mut state, "marie");
    assert_eq!(
        labels(&state),
        ["Racine", "Annuaire (contacts)", "Dupont <- Marie"]
    );

    filter(&mut state, "");
    apply_first_name(&mut state);
    let label = tree(&state).node(1).expect("a node").label;
    assert_eq!(
        label.parts(),
        [("* Annuaire ", false), ("(contacts)", true)]
    );
    assert_eq!(labels(&state)[2], "Dupont <- Anne");
}

/// Scenarios "Station trouvée", "Contenu d'un objet trouvé" and "Rien de trouvé".
#[test]
fn objects_found() {
    let (_dir, mut state) = open();
    assert_eq!(tree(&state).filter(), Some(""));
    filter(&mut state, "s2");
    assert_eq!(labels(&state), ["Réseau", "Stations", "S2"]);
    toggle(&mut state, "S2");
    assert_eq!(labels(&state), ["Réseau", "Stations", "S2", "T2 été"]);

    // Words folded, in any order, in a node of any level; what leads to it unfolds.
    filter(&mut state, "ETE t");
    assert_eq!(labels(&state), ["Réseau", "Stations", "S2", "T2 été"]);
    filter(&mut state, "1");
    let ones = ["Réseau", "Stations", "S1", "T1", "P1", "Zones", "Z1"];
    assert_eq!(labels(&state), ones);

    // Neither the start object nor the intermediate nodes are searched.
    for text in ["xyz", "stations", "réseau"] {
        filter(&mut state, text);
        assert_eq!(labels(&state), [""; 0], "{text}");
        assert_eq!(tree(&state).filter(), Some(text));
    }
    filter(&mut state, "  ");
    assert_eq!(labels(&state), FOLDED);
    assert_eq!(tree(&state).filter(), Some("  "));
}

/// Scenarios "Filtre effacé" and "Objet choisi pendant le filtre".
#[test]
fn filter_cleared() {
    let (_dir, mut state) = open();
    filter(&mut state, "s2");
    filter(&mut state, "");
    assert_eq!(labels(&state), FOLDED);

    filter(&mut state, "s2");
    click_tree(&mut state, "S2", false, false);
    let moves = tree(&state).cursor_moves();
    filter(&mut state, "");
    assert_eq!(labels(&state), ["Réseau", "Stations", "S1", "S2", "Zones"]);
    assert_eq!(highlighted(&state), ["S2"]);
    assert_eq!(tree(&state).cursor_moves(), moves + 1);
}

/// Scenario "Tout replier pendant le filtre"; unfolding everything keeps to what is found.
#[test]
fn folding_while_filtered() {
    let (_dir, mut state) = open();
    filter(&mut state, "s2");
    toggle(&mut state, "Stations");
    assert_eq!(labels(&state), ["Réseau", "Stations"]);
    tree_intent(&mut state, TreeIntent::CollapseAll);
    assert_eq!(labels(&state), ["Réseau", "Stations", "S2"]);
    tree_intent(&mut state, TreeIntent::ExpandAll);
    assert_eq!(labels(&state), ["Réseau", "Stations", "S2", "T2 été"]);
    filter(&mut state, "");
    assert_eq!(labels(&state), FOLDED);
}

/// Scenario "Objet sélectionné caché par le filtre".
#[test]
fn selected_object_filtered_out() {
    let (_dir, mut state) = open();
    toggle(&mut state, "Stations");
    click_tree(&mut state, "S1", false, false);
    let sent = tree_view(&state).sent.len();
    filter(&mut state, "s2");
    assert_eq!(highlighted(&state), [""; 0]);
    assert_eq!(selected(&state), ["S1"]);
    filter(&mut state, "");
    assert_eq!(highlighted(&state), ["S1"]);
    assert_eq!(tree_view(&state).sent.len(), sent);
}

/// Runs the action `action` of the context menu of the row `label`.
fn run(state: &mut AppState, label: &str, action: &str) {
    let row = row(state, label);
    tree_intent(state, TreeIntent::ContextClick { row });
    state.dispatch(Intent::action("arbre", action));
    state.prepare();
}

/// Scenario "Station créée pendant le filtre".
#[test]
fn station_created_while_filtered() {
    let (_dir, mut state) = open();
    filter(&mut state, "s2");
    run(&mut state, "Stations", "station");
    assert_eq!(tree(&state).filter(), Some(""));
    assert_eq!(labels(&state).len(), 6, "{:?}", labels(&state));
    assert_eq!(highlighted(&state).len(), 1);
}

/// A deletion selects an object that the filter shows, and the filter stays.
#[test]
fn object_deleted_while_filtered() {
    let (_dir, mut state) = open();
    filter(&mut state, "s2");
    run(&mut state, "S2", "supprimer");
    state.dispatch(Intent::ConfirmDelete(LinkFate::Keep));
    state.prepare();
    assert_eq!(tree(&state).filter(), Some("s2"));
    // The network holds the source, now modified; its asterisk is not searched.
    assert_eq!(selected(&state), ["Réseau"]);
    assert_eq!(labels(&state), [""; 0]);
    filter(&mut state, "");
    toggle(&mut state, "Stations");
    assert_eq!(labels(&state)[1..], ["Stations", "S1", "Zones"]);
}

/// A selected object that the filter hides is deleted: a sibling kept takes its place.
#[test]
fn hidden_object_deleted() {
    let (_dir, mut state) = open();
    toggle(&mut state, "Stations");
    click_tree(&mut state, "S1", false, false);
    filter(&mut state, "s2");
    state.dispatch(Intent::action("arbre", "supprimer"));
    state.dispatch(Intent::ConfirmDelete(LinkFate::Keep));
    state.prepare();
    assert_eq!(highlighted(&state), ["S2"]);
}

/// The current row that the filter hides stays the current row after a fold.
#[test]
fn hidden_current_row_after_a_fold() {
    let (_dir, mut state) = open();
    toggle(&mut state, "Stations");
    click_tree(&mut state, "S1", false, false);
    filter(&mut state, "s2");
    toggle(&mut state, "Stations");
    filter(&mut state, "");
    tree_intent(&mut state, TreeIntent::SelectNext);
    assert_eq!(highlighted(&state), ["S2"]);
}

/// Scenario "Libellé modifié pendant le filtre"; and the filter stays with another language.
#[test]
fn labels_changed_while_filtered() {
    let (_dir, mut state) = open();
    filter(&mut state, "s2");
    // The first station, right after its node.
    filter(&mut state, "s1");
    let station = tree(&state).object(2).expect("a station");
    filter(&mut state, "s2");
    let app = state.app.as_mut().expect("open");
    let store = app.context.document().store();
    let code = (store.model().class(store.class_of(station))).attribute("code");
    (app.context.document_mut().edit())
        .set(station, code.expect("code"), Value::Str("S2"))
        .expect("set");
    state.prepare();
    assert_eq!(labels(&state), ["Réseau", "Stations", "S2", "S2"]);
    state.dispatch(Intent::SetLanguage("en".into()));
    state.prepare();
    assert_eq!(labels(&state)[1..], ["Stations", "S2", "S2"]);
    filter(&mut state, "");
    assert_eq!(labels(&state)[1..], ["Stations", "Zones"]);
}
