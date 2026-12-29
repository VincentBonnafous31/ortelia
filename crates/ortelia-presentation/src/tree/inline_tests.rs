//! Tests of the children of a tree view replaced by their own (`inline`, specification
//! `tree-view`), on the network of `filter_tests`: S1 with T1 and P1, S2 with T2.

use ortelia_model::store::ObjectId;
use serde_json::{Value as Json, json};
use tempfile::TempDir;

use super::TreeIntent;
use super::filter_tests::{filter, open_with};
use super::selection_tests::{click_tree, highlighted};
use super::tests::{labels, row, selected, toggle, tree, tree_intent};
use crate::intent::LinkFate;
use crate::tests::links::confirm;
use crate::{AppState, Intent};

/// The network whose stations are declared by `stations`, options of the child `stations`; its tree
/// follows the selection of the channel `c`.
fn open(stations: Json, sensors: Json) -> (TempDir, AppState) {
    open_with(|app| {
        let mut child = json!({ "path": "stations" });
        for (key, value) in stations.as_object().expect("an object") {
            child[key] = value.clone();
        }
        let presentations = &mut app["presentations"]["items"];
        presentations[0]["tree"]["children"][0] = child;
        presentations[1]["tree"] = json!({ "children": [ sensors ] });
        app["channels"] = json!([ { "id": "c" } ]);
        let tree = &mut app["window"]["content"]["widget"];
        tree["receive"] = json!(["c"]);
        tree["followSelection"] = json!(true);
        // A creation of a station would have no row.
        tree["contextMenu"] = json!([ { "_type_": "Item", "action": "supprimer" } ]);
    })
}

fn sensors() -> Json {
    json!({ "path": "capteurs" })
}

/// Sends `obj` to the tree, as a table would.
fn receive(state: &mut AppState, obj: ObjectId) {
    state.publish_on("c", &crate::Event::select(vec![obj]));
    state.prepare();
}

/// Deletes the object of the row `label`.
fn delete(state: &mut AppState, label: &str) {
    click_tree(state, label, false, false);
    state.dispatch(Intent::action("arbre", "supprimer"));
    confirm(state, LinkFate::Keep);
}

/// The object of the row `label`, and the one that contains it.
fn with_holder(state: &AppState, label: &str) -> (ObjectId, ObjectId) {
    let obj = tree(state).object(row(state, label)).expect("an object");
    let store = state.app.as_ref().expect("open").context.document();
    (obj, store.store().container(obj).expect("contained").0)
}

/// Scenario "Capteurs sans leur station"; a sensor leaf, the arrows and the filter.
#[test]
fn sensors_without_their_station() {
    let (_dir, mut state) = open(json!({ "inline": true }), sensors());
    let rows = ["Réseau", "T1", "P1", "T2 été", "Zones"];
    assert_eq!(labels(&state), rows);
    assert_eq!(tree(&state).depth(1), 1);
    click_tree(&mut state, "P1", false, false);
    tree_intent(&mut state, TreeIntent::CollapseOrParent);
    assert_eq!(highlighted(&state), ["Réseau"]);

    // A station has no row: it is not found.
    filter(&mut state, "s1");
    assert_eq!(labels(&state), [""; 0]);
    filter(&mut state, "p1");
    assert_eq!(labels(&state), ["Réseau", "P1"]);
}

/// Scenario "Capteurs sous un nœud intermédiaire".
#[test]
fn sensors_under_an_intermediate_node() {
    let (_dir, mut state) = open(json!({ "inline": true, "group": true }), sensors());
    assert_eq!(labels(&state), ["Réseau", "Stations", "Zones"]);
    toggle(&mut state, "Stations");
    let rows = ["Réseau", "Stations", "T1", "P1", "T2 été", "Zones"];
    assert_eq!(labels(&state), rows);
    click_tree(&mut state, "T2 été", false, false);
    tree_intent(&mut state, TreeIntent::CollapseOrParent);
    assert_eq!(highlighted(&state), ["Stations"]);
}

/// Scenario "Nœud intermédiaire d'un objet remplacé"; the node stays selected at a new revision.
#[test]
fn intermediate_node_of_an_object_without_row() {
    let group = json!({ "path": "capteurs", "group": true });
    let (_dir, mut state) = open(json!({ "inline": true }), group);
    let shown = labels(&state);
    assert_eq!(shown.len(), 4, "{shown:?}");
    assert_eq!(shown[1], shown[2]);
    let node = shown[1].clone();
    click_tree(&mut state, &node, false, false);
    tree_intent(&mut state, TreeIntent::CollapseOrParent);
    assert_eq!(highlighted(&state), ["Réseau"]);
    toggle(&mut state, &node);
    assert_eq!(labels(&state)[2..4], ["T1", "P1"]);
}

/// A fold during the filter: the row of the node folded becomes the current row, although the
/// station of the intermediate node has no row.
#[test]
fn fold_above_an_intermediate_node_during_the_filter() {
    let group = json!({ "path": "capteurs", "group": true });
    let (_dir, mut state) = open(json!({ "inline": true }), group);
    filter(&mut state, "p1");
    let shown = labels(&state);
    assert_eq!(shown.len(), 3, "{shown:?}");
    click_tree(&mut state, &shown[1], false, false);
    toggle(&mut state, "Réseau");
    assert_eq!(tree(&state).cursor_row(), Some(0));
}

/// Scenarios "Station reçue" and "Capteur reçu".
#[test]
fn objects_received() {
    let (_dir, mut state) = open(json!({ "inline": true }), sensors());
    let (sensor, station) = with_holder(&state, "T2 été");
    receive(&mut state, station);
    assert_eq!(highlighted(&state), ["Réseau"]);
    toggle(&mut state, "Réseau");
    assert_eq!(labels(&state), ["Réseau"]);
    receive(&mut state, sensor);
    assert_eq!(highlighted(&state), ["T2 été"]);
    // Not followed, a station is ignored.
    tree_intent(&mut state, TreeIntent::ToggleFollow);
    receive(&mut state, station);
    assert_eq!(selected(&state), [""; 0]);
}

/// Scenario "Dernier capteur supprimé".
#[test]
fn last_sensor_deleted() {
    let (_dir, mut state) = open_with_s2_alone();
    delete(&mut state, "T2 été");
    assert_eq!(selected(&state), ["Réseau"]);
}

/// The network without the sensors of S1.
fn open_with_s2_alone() -> (TempDir, AppState) {
    let (dir, mut state) = open(json!({ "inline": true }), sensors());
    for label in ["T1", "P1"] {
        delete(&mut state, label);
    }
    (dir, state)
}
