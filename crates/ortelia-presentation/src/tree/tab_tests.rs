//! Tests of the tab shown for the object selected (specification `tab-stacks`), on the network of
//! `filter_tests`: a tree beside a tab stack that follows the selection.

use serde_json::{Value as Json, json};
use tempfile::TempDir;

use super::filter_tests::open_with;
use super::selection_tests::{click_tree, highlighted};
use super::tests::toggle;
use crate::intent::LinkFate;
use crate::test_support::{click, layout, selected_names};
use crate::tests::links::confirm;
use crate::{AppState, Intent, ViewRef};

/// A table of `data`, which sends and receives the channel `c`.
fn table(id: &str, data: &str) -> Json {
    json!({ "_type_": "View", "id": id, "widget": {
        "_type_": "Table", "data": data, "send": "c", "receive": ["c"] } })
}

fn stack(id: &str, tabs: &[Json]) -> Json {
    json!({ "_type_": "TabStack", "id": id, "followSelection": true, "children": tabs })
}

/// The tables `stations` and `zones` in the tabs of `pile`.
fn stations_and_zones() -> Json {
    stack(
        "pile",
        &[table("stations", "/stations"), table("zones", "/zones")],
    )
}

/// The network with its tree, its two lists unfolded, beside `content`.
fn open(content: Json) -> (TempDir, AppState) {
    let (dir, mut state) = open_with(|app| {
        app["channels"] = json!([ { "id": "c" } ]);
        let mut tree = app["window"]["content"].take();
        tree["widget"]["send"] = json!("c");
        tree["widget"]["receive"] = json!(["c"]);
        app["window"]["content"] = json!({ "_type_": "Split", "id": "s", "direction": "horizontal",
            "children": [ tree, content ] });
    });
    toggle(&mut state, "Stations");
    toggle(&mut state, "Zones");
    (dir, state)
}

/// Clicks on the row `label` of the tree.
fn choose(state: &mut AppState, label: &str) {
    click_tree(state, label, false, false);
}

/// The child shown by the stack `id`.
fn current<'a>(state: &'a AppState, id: &str) -> &'a str {
    let stack = layout(state).tab_stack(id).expect("a stack");
    stack.children()[stack.current()].id()
}

/// How many times the table `id` scrolled to its current row.
fn scrolls(state: &AppState, id: &str) -> u64 {
    let Some(ViewRef::Table(table)) = state.view(id) else {
        panic!("no table {id}")
    };
    table.cursor_moves()
}

/// Scenario "Objet d'un autre onglet"; the table shown scrolls to its row, once.
#[test]
fn object_of_another_tab() {
    let (_dir, mut state) = open(stations_and_zones());
    assert_eq!(current(&state, "pile"), "stations");
    choose(&mut state, "Z1");
    assert_eq!(current(&state, "pile"), "zones");
    assert_eq!(selected_names(&state, "zones"), ["Z1"]);
    assert_eq!(
        (scrolls(&state, "zones"), scrolls(&state, "stations")),
        (1, 0)
    );
    choose(&mut state, "S1");
    assert_eq!(current(&state, "pile"), "stations");
    // Already shown: the table does not scroll.
    choose(&mut state, "S2");
    assert_eq!(selected_names(&state, "stations"), ["S2"]);
    assert_eq!(scrolls(&state, "stations"), 1);
}

/// Scenario "Pile sans l'option".
#[test]
fn stack_without_the_option() {
    let mut content = stations_and_zones();
    content["followSelection"] = json!(false);
    let (_dir, mut state) = open(content);
    choose(&mut state, "Z1");
    assert_eq!(current(&state, "pile"), "stations");
    show(&mut state, "zones");
    state.prepare();
    assert_eq!(selected_names(&state, "zones"), ["Z1"]);
}

/// Shows the tab `tab` of the stack `pile`, as a click on its title does.
fn show(state: &mut AppState, tab: &str) {
    let (stack, tab) = ("pile".into(), tab.into());
    state.dispatch(Intent::ShowTab { stack, tab });
}

/// Scenarios "Ligne changée dans une table cachée" and "Défilement gardé".
#[test]
fn row_changed_in_a_hidden_tab() {
    let mut content = stations_and_zones();
    content["followSelection"] = json!(false);
    let (_dir, mut state) = open(content);
    choose(&mut state, "S1");
    choose(&mut state, "Z1");
    show(&mut state, "zones");
    assert_eq!(scrolls(&state, "zones"), 1);
    // The row changed while the table was shown: the scroll of the user stays.
    show(&mut state, "stations");
    show(&mut state, "zones");
    assert_eq!(scrolls(&state, "zones"), 1);
    assert_eq!(scrolls(&state, "stations"), 0);
}

/// Scenario "Ligne courante inchangée": the tab shown for the selection scrolls, even to the row
/// that was already the current one.
#[test]
fn current_row_unchanged() {
    let (_dir, mut state) = open(stations_and_zones());
    choose(&mut state, "S1");
    show(&mut state, "zones");
    let before = scrolls(&state, "stations");
    click_tree(&mut state, "S2", true, false);
    assert_eq!(current(&state, "pile"), "stations");
    assert_eq!(selected_names(&state, "stations"), ["S1", "S2"]);
    assert_eq!(scrolls(&state, "stations"), before + 1);
}

/// Scenario "Objet déjà montré".
#[test]
fn object_already_shown() {
    let mut content = stations_and_zones();
    content["children"][1] = table("autres", "/stations");
    let (_dir, mut state) = open(content);
    show(&mut state, "autres");
    choose(&mut state, "S1");
    assert_eq!(current(&state, "pile"), "autres");
}

/// Scenario "Objet qu'aucun onglet ne montre".
#[test]
fn object_of_no_tab() {
    let (_dir, mut state) = open(stations_and_zones());
    choose(&mut state, "Z1");
    choose(&mut state, "Réseau");
    assert_eq!(current(&state, "pile"), "zones");
    // An intermediate node is no object: the event is empty.
    choose(&mut state, "Stations");
    assert_eq!(current(&state, "pile"), "zones");
}

/// Scenario "Pile dans un onglet".
#[test]
fn stack_in_a_tab() {
    let inner = stack(
        "interne",
        &[table("autres", "/stations"), table("zones", "/zones")],
    );
    let content = stack("pile", &[table("stations", "/stations"), inner]);
    let (_dir, mut state) = open(content);
    choose(&mut state, "Z1");
    assert_eq!(current(&state, "pile"), "interne");
    assert_eq!(current(&state, "interne"), "zones");
    // Each stack decides alone: the inner one, hidden, follows too.
    choose(&mut state, "S1");
    assert_eq!(current(&state, "interne"), "autres");
    assert_eq!(current(&state, "pile"), "interne");
}

/// Scenario "Formulaire dans un onglet".
#[test]
fn form_in_a_tab() {
    let mut content = stations_and_zones();
    content["children"][1] = json!({ "_type_": "View", "id": "fiche", "widget": {
        "_type_": "Form", "class": "Zone", "receive": ["c"] } });
    let (_dir, mut state) = open(content);
    choose(&mut state, "Z1");
    assert_eq!(current(&state, "pile"), "fiche");
    choose(&mut state, "S1");
    assert_eq!(current(&state, "pile"), "stations");
}

/// Scenario "Sélection venue de l'onglet courant": the list clicked stays, although another tab
/// receives the object and shows it.
#[test]
fn selection_sent_by_the_current_tab() {
    let mut content = stations_and_zones();
    content["children"][1] = table("autres", "/stations");
    let (_dir, mut state) = open(content);
    click(&mut state, "stations", "S1");
    assert_eq!(current(&state, "pile"), "stations");
    show(&mut state, "autres");
    state.prepare();
    assert_eq!(selected_names(&state, "autres"), ["S1"]);
}

/// Scenario "Objet retiré de la sélection": the objects left are not a choice of the user.
#[test]
fn selection_that_lost_an_object() {
    let mut content = stations_and_zones();
    let stations = &mut content["children"][0]["widget"];
    stations.as_object_mut().expect("a widget").remove("send");
    stations["contextMenu"] = json!([ { "_type_": "Item", "action": "supprimer" } ]);
    let (_dir, mut state) = open(content);
    choose(&mut state, "S1");
    click_tree(&mut state, "Z1", true, false);
    assert_eq!(current(&state, "pile"), "stations");
    state.dispatch(Intent::action("stations", "supprimer"));
    confirm(&mut state, LinkFate::Keep);
    assert_eq!(highlighted(&state), ["Z1"]);
    assert_eq!(current(&state, "pile"), "stations");
}
