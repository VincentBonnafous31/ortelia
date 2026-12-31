//! Tests of the intermediate nodes of a tree view (specification `tree-view`), on a small network
//! whose stations and zones are each under a node.

use ortelia_model::validation::Severity;
use serde_json::{Value as Json, json};
use tempfile::TempDir;

use super::TreeIntent;
use super::selection_tests::{click_tree, highlighted};
use super::tests::{labels, row, row_icons, select_row, toggle, tree, tree_intent, tree_view};
use crate::intent::LinkFate;
use crate::test_support::{folder, open_dir};
use crate::{AppState, Intent, MenuNode};

const MODEL: &str = r#"{ "formatVersion": "0.12", "packages": [ { "name": "p", "classes": [
    { "name": "Reseau", "references": [
        { "name": "stations", "type": "Station", "upperBound": -1 },
        { "name": "zones", "type": "Zone", "upperBound": -1 } ] },
    { "name": "Station", "attributes": [
        { "name": "code", "type": "String" }, { "name": "nom", "type": "String", "lowerBound": 1 } ] },
    { "name": "Zone", "attributes": [
        { "name": "code", "type": "String" }, { "name": "nom", "type": "String", "lowerBound": 1 } ] }
    ] } ] }"#;

/// The network `data`: its tree `arbre` on the left, with `widget` added, the table `stations` on
/// the right, on the same channel; opened and prepared.
fn network(data: &Json, widget: &Json) -> (TempDir, AppState) {
    let mut tree = json!({ "_type_": "Tree", "data": "/", "expandLevels": 1,
        "send": "c", "receive": ["c"], "contextMenu": [
            { "_type_": "Item", "action": "station" },
            { "_type_": "Item", "action": "zone" },
            { "_type_": "Item", "action": "supprimer" } ] });
    for (key, value) in widget.as_object().expect("an object") {
        tree[key] = value.clone();
    }
    let element = |element: &str, fr: &str, en: &str| {
        json!({ "_type_": "ElementLabel", "element": element, "texts": [
            { "lang": "fr", "text": fr }, { "lang": "en", "text": en } ] })
    };
    let text = |key: &str| {
        json!({ "_type_": "TextLabel", "key": key, "texts": [
            { "lang": "fr", "text": key }, { "lang": "en", "text": key } ] })
    };
    let app = json!({ "formatVersion": "0.67", "id": "r", "name": "R",
        "styles": {}, "icons": { "items": [ { "id": "station", "file": "station.svg" } ] },
        "actions": { "items": [
            { "_type_": "Create", "id": "station", "owner": "Reseau", "reference": "stations", "label": "ajouter-station" },
            { "_type_": "Create", "id": "zone", "owner": "Reseau", "reference": "zones", "label": "ajouter-zone" },
            { "_type_": "Delete", "id": "supprimer", "label": "supprimer" } ] },
        "labels": { "languages": [ { "code": "fr" }, { "code": "en" } ], "items": [
            element("Reseau", "Réseau", "Network"),
            element("Reseau.stations", "Stations", "Stations of the network"),
            element("Reseau.zones", "Zones d'alerte", "Alert zones"),
            text("ajouter-station"), text("ajouter-zone"), text("supprimer") ] },
        "model": { "file": "m.model.json", "root": "Reseau" },
        "sources": [ { "_type_": "File", "id": "r", "format": "json", "file": "r.json", "target": "/" } ],
        "presentations": { "items": [
            { "class": "Reseau", "tree": { "children": [
                { "path": "stations", "group": true, "icon": "station" },
                { "path": "zones", "group": true } ] } },
            { "class": "Station", "label": { "path": "code" } },
            { "class": "Zone", "label": { "path": "code" } } ] },
        "channels": [ { "id": "c" } ],
        "window": { "content": { "_type_": "Split", "id": "s", "direction": "horizontal", "children": [
            { "_type_": "View", "id": "arbre", "widget": tree },
            { "_type_": "View", "id": "stations", "widget": {
                "_type_": "Table", "data": "/stations", "send": "c", "receive": ["c"] } } ] } } });
    let dir = folder(&[
        ("app.json", &app.to_string()),
        ("m.model.json", MODEL),
        ("r.json", &data.to_string()),
        (
            "station.svg",
            "<svg xmlns='http://www.w3.org/2000/svg' width='16' height='16'/>",
        ),
    ]);
    let state = open_dir(&dir);
    assert!(state.app.is_some(), "{:?}", state.dialog());
    (dir, state)
}

/// Two stations and a zone, without error.
fn data() -> Json {
    json!({ "stations": [ { "code": "S1", "nom": "a" }, { "code": "S2", "nom": "b" } ],
        "zones": [ { "code": "Z1", "nom": "c" } ] })
}

fn open() -> (TempDir, AppState) {
    network(&data(), &json!({}))
}

const ROWS: [&str; 6] = ["Réseau", "Stations", "S1", "S2", "Zones d'alerte", "Z1"];

/// The number of objects of each event the tree sent.
fn sent(state: &AppState) -> Vec<usize> {
    let sent = tree_view(state).sent.iter();
    sent.map(|event| event.objects.len()).collect()
}

/// Scenario "Listes du réseau"; and the icons of the nodes.
#[test]
fn lists_of_the_network() {
    let (_dir, state) = open();
    assert_eq!(labels(&state), ["Réseau", "Stations", "Zones d'alerte"]);
    let (_dir, state) = network(&data(), &json!({ "expandLevels": 2 }));
    assert_eq!(labels(&state), ROWS);
    let tree = tree(&state);
    let depths: Vec<u32> = (0..6).map(|row| tree.depth(row)).collect();
    assert_eq!(depths, [0, 1, 2, 2, 1, 2]);
    assert_eq!(tree.object(1), None);
    let station = Some("station".to_owned());
    assert_eq!(row_icons(&state), [None, station, None, None, None, None]);
}

/// Scenario "Liste vide".
#[test]
fn empty_list() {
    let (_dir, state) = network(
        &json!({ "stations": [ { "code": "S1", "nom": "a" } ] }),
        &json!({}),
    );
    let zones = row(&state, "Zones d'alerte");
    assert!(!tree(&state).expandable(zones));
    assert!(tree(&state).expandable(row(&state, "Stations")));
}

/// Scenario "Langue changée".
#[test]
fn language_changed() {
    let (_dir, mut state) = open();
    toggle(&mut state, "Stations");
    state.dispatch(Intent::SetLanguage("en".into()));
    state.prepare();
    assert_eq!(
        labels(&state),
        [
            "Network",
            "Stations of the network",
            "S1",
            "S2",
            "Alert zones"
        ]
    );
}

/// Scenario "Clic sur un nœud intermédiaire".
#[test]
fn click_on_an_intermediate_node() {
    let (_dir, mut state) = network(&data(), &json!({ "expandLevels": 2 }));
    click_tree(&mut state, "S1", false, false);
    click_tree(&mut state, "Stations", true, false);
    assert_eq!(highlighted(&state), ["Stations"]);
    assert_eq!(sent(&state), [1, 0]);
    // Already empty: nothing is sent.
    click_tree(&mut state, "Zones d'alerte", false, false);
    assert_eq!(highlighted(&state), ["Zones d'alerte"]);
    assert_eq!(sent(&state), [1, 0]);
    // A range over a node holds the objects only.
    click_tree(&mut state, "S2", false, false);
    click_tree(&mut state, "Z1", false, true);
    assert_eq!(highlighted(&state), ["S2", "Z1"]);
    // The object removed from the selection: the node of before does not come back.
    click_tree(&mut state, "S1", false, false);
    click_tree(&mut state, "S1", true, false);
    assert_eq!(highlighted(&state), [""; 0]);
}

/// Scenario "Flèches"; and up, down, right.
#[test]
fn arrows() {
    let (_dir, mut state) = network(&data(), &json!({ "expandLevels": 2 }));
    click_tree(&mut state, "S1", false, false);
    let moves = tree(&state).cursor_moves();
    tree_intent(&mut state, TreeIntent::CollapseOrParent);
    assert_eq!(highlighted(&state), ["Stations"]);
    assert_eq!(tree(&state).cursor_row(), Some(1));
    assert_eq!(tree(&state).cursor_moves(), moves + 1);
    tree_intent(&mut state, TreeIntent::CollapseOrParent);
    assert_eq!(labels(&state).len(), 4);
    assert_eq!(highlighted(&state), ["Stations"]);
    for (intent, expected) in [
        (TreeIntent::CollapseOrParent, "Réseau"),
        (TreeIntent::SelectNext, "Stations"),
        (TreeIntent::SelectNext, "Zones d'alerte"),
        (TreeIntent::ExpandOrFirstChild, "Z1"),
        (TreeIntent::SelectPrevious, "Zones d'alerte"),
        (TreeIntent::SelectPrevious, "Stations"),
        // Unfolds, then the first station.
        (TreeIntent::ExpandOrFirstChild, "Stations"),
        (TreeIntent::ExpandOrFirstChild, "S1"),
    ] {
        tree_intent(&mut state, intent);
        assert_eq!(highlighted(&state), [expected]);
    }
}

/// An object hidden by the fold of its intermediate node stays selected, and the node becomes the
/// current row (requirement "Sélection cachée par un nœud replié").
#[test]
fn selection_hidden_under_an_intermediate_node() {
    let (_dir, mut state) = network(&data(), &json!({ "expandLevels": 2 }));
    click_tree(&mut state, "S2", false, false);
    toggle(&mut state, "Stations");
    assert_eq!(highlighted(&state), [""; 0]);
    assert_eq!(sent(&state), [1]);
    toggle(&mut state, "Stations");
    assert_eq!(highlighted(&state), ["S2"]);
    toggle(&mut state, "Stations");
    tree_intent(&mut state, TreeIntent::SelectNext);
    assert_eq!(highlighted(&state), ["Zones d'alerte"]);
}

/// Scenario "Objet reçu sous un nœud intermédiaire replié".
#[test]
fn object_received_under_a_folded_node() {
    let (_dir, mut state) = network(&data(), &json!({ "followSelection": true }));
    click_tree(&mut state, "Zones d'alerte", false, false);
    crate::test_support::click(&mut state, "stations", "S2");
    state.prepare();
    assert_eq!(
        labels(&state),
        ["Réseau", "Stations", "S1", "S2", "Zones d'alerte"]
    );
    assert_eq!(highlighted(&state), ["S2"]);
}

/// The actions proposed by the context menu of the row `label`.
fn menu(state: &AppState, label: &str) -> Vec<String> {
    let entries = state.context_menu("arbre", Some(row(state, label)));
    let actions = entries.iter().map(|node| match node {
        MenuNode::Item { label, enabled, .. } => {
            assert!(enabled);
            (*label).to_owned()
        }
        _ => panic!("not an action"),
    });
    actions.collect()
}

/// Scenario "Menu d'un nœud intermédiaire"; and the menu of the network itself.
#[test]
fn menu_of_an_intermediate_node() {
    let (_dir, mut state) = open();
    assert_eq!(menu(&state, "Stations"), ["ajouter-station"]);
    assert_eq!(menu(&state, "Zones d'alerte"), ["ajouter-zone"]);
    let row = row(&state, "Stations");
    tree_intent(&mut state, TreeIntent::ContextClick { row });
    assert_eq!(highlighted(&state), ["Stations"]);
    state.dispatch(Intent::action("arbre", "station"));
    state.prepare();
    let shown = labels(&state);
    assert_eq!(shown.len(), 6, "{shown:?}");
    assert!(tree(&state).is_selected(4), "{:?}", highlighted(&state));
}

/// Scenario "Suppression du dernier objet".
#[test]
fn last_object_deleted() {
    let (_dir, mut state) = network(&data(), &json!({ "expandLevels": 2 }));
    click_tree(&mut state, "Z1", false, false);
    state.dispatch(Intent::action("arbre", "supprimer"));
    state.dispatch(Intent::ConfirmDelete(LinkFate::Keep));
    state.prepare();
    // The network holds the source, now modified.
    assert_eq!(labels(&state)[1..], ROWS[1..5]);
    assert_eq!(highlighted(&state), ["* Réseau"]);
}

/// Scenario "Zone en erreur".
#[test]
fn zone_with_an_error() {
    let mut data = data();
    data["zones"][0]["nom"].take();
    let (_dir, mut state) = network(&data, &json!({}));
    select_row(&mut state, 0);
    let marks: Vec<_> = (0..3).map(|row| tree(&state).marked(row)).collect();
    assert_eq!(marks, [Some(Severity::Error), None, Some(Severity::Error)]);
}

/// Scenarios "Réseau déplié", "Retour à l'ouverture" and "Nœud de départ replié à la main".
#[test]
fn everything_unfolded_then_folded() {
    let (_dir, mut state) = open();
    let opened = labels(&state);
    assert_eq!(opened, ["Réseau", "Stations", "Zones d'alerte"]);
    tree_intent(&mut state, TreeIntent::ExpandAll);
    assert_eq!(labels(&state), ROWS);
    tree_intent(&mut state, TreeIntent::CollapseAll);
    assert_eq!(labels(&state), opened);
    toggle(&mut state, "Réseau");
    assert_eq!(labels(&state), ["Réseau"]);
    tree_intent(&mut state, TreeIntent::CollapseAll);
    assert_eq!(labels(&state), opened);
    assert!(sent(&state).is_empty());
}

/// Scenario "Objet sélectionné caché".
#[test]
fn selected_object_hidden() {
    let (_dir, mut state) = open();
    tree_intent(&mut state, TreeIntent::ExpandAll);
    let s2 = row(&state, "S2");
    select_row(&mut state, s2);
    assert_eq!(sent(&state), [1]);
    tree_intent(&mut state, TreeIntent::CollapseAll);
    assert_eq!(sent(&state), [1]);
    assert_eq!(tree_view(&state).selection.selected().len(), 1);
    tree_intent(&mut state, TreeIntent::SelectNext);
    assert_eq!(highlighted(&state), ["Zones d'alerte"]);
}
