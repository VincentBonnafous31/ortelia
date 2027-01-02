//! Tests of the table that shows the list of the object received, and of the following of the
//! selection (specification `table-view`), on a network of sensors that hold measures.

use serde_json::{Value as Json, json};
use tempfile::TempDir;

use crate::broker::Event;
use crate::intent::LinkFate;
use crate::layout::{ViewContent, WindowLayout};
use crate::test_support::{
    click, click_with, folder, layout, name_of, open_dir, open_with_session, selected_names,
    send_to_table, table_view, widget_of,
};
use crate::tests::links::confirm;
use crate::tree::selection_tests::click_tree;
use crate::{AppState, Intent, MenuNode, TableIntent, TableView};

const MODEL: &str = r#"{ "formatVersion": "0.13", "packages": [ { "name": "r", "classes": [
    { "name": "Reseau", "references": [
        { "name": "stations", "type": "Station", "upperBound": -1 } ] },
    { "name": "Station", "attributes": [ { "name": "nom", "type": "String" } ],
      "references": [ { "name": "capteurs", "type": "Capteur", "upperBound": -1 } ] },
    { "name": "Capteur", "abstract": true, "attributes": [ { "name": "nom", "type": "String" } ],
      "references": [ { "name": "mesures", "type": "Mesure", "upperBound": -1 } ] },
    { "name": "Thermometre", "superClass": "Capteur" },
    { "name": "Mesure", "attributes": [
        { "name": "nom", "type": "String" }, { "name": "valeur", "type": "Int" } ] } ] } ] }"#;

/// The network, opened: the tree `arbre`, unfolded, which sends on `c`; the table `mesures` of the
/// sensor received, which sends and receives `c`; the table `autres`, which receives it; and the
/// application changed by `edit`.
fn open(edit: impl FnOnce(&mut Json)) -> (TempDir, AppState) {
    let table = |id: &str| {
        json!({ "_type_": "View", "id": id, "widget": { "_type_": "Table", "from": "Capteur",
            "data": "/mesures", "receive": ["c"] } })
    };
    let by_name = |class: &str| json!({ "class": class, "label": { "path": "nom" } });
    let action = |id: &str| json!([ { "_type_": "Item", "action": id } ]);
    let mut app = json!({ "formatVersion": "0.73", "id": "r", "name": "R",
        "styles": {}, "icons": { "items": [] }, "channels": [ { "id": "c" } ],
        "actions": { "items": [
            { "_type_": "Create", "id": "creer", "owner": "Capteur", "reference": "mesures", "label": "a" },
            { "_type_": "Delete", "id": "supprimer", "label": "a" } ] },
        "labels": { "languages": [ { "code": "fr" } ], "items": [
            { "_type_": "TextLabel", "key": "a", "texts": [ { "lang": "fr", "text": "a" } ] } ] },
        "model": { "file": "m.model.json", "root": "Reseau" },
        "sources": [ { "_type_": "File", "id": "r", "format": "json", "file": "r.json", "target": "/" } ],
        "presentations": { "items": [ by_name("Station"), by_name("Capteur"), by_name("Mesure") ] },
        "window": { "content": { "_type_": "Split", "id": "s", "direction": "horizontal", "children": [
            { "_type_": "View", "id": "arbre", "widget": { "_type_": "Tree", "data": "/",
                "expandLevels": 3, "send": "c", "contextMenu": action("supprimer") } },
            table("mesures"), table("autres") ] } } });
    let mesures = widget_of(&mut app, "mesures");
    mesures["send"] = json!("c");
    mesures["toolbar"] = action("creer");
    edit(&mut app);
    let sensor = |nom: &str, mesures: &[(&str, i64)]| {
        let mesures: Vec<Json> = (mesures.iter())
            .map(|(nom, valeur)| json!({ "nom": nom, "valeur": valeur }))
            .collect();
        json!({ "_type_": "Thermometre", "nom": nom, "mesures": mesures })
    };
    let data = json!({ "stations": [
        { "nom": "S1", "capteurs": [ sensor("T1", &[("a1", 3), ("a2", 1), ("a3", 2)]) ] },
        { "nom": "S2", "capteurs": [ sensor("T2", &[("b1", 5), ("b2", 6)]) ] } ] });
    let dir = folder(&[
        ("app.json", &app.to_string()),
        ("m.model.json", MODEL),
        ("r.json", &data.to_string()),
    ]);
    let state = open_dir(&dir);
    assert!(state.app.is_some(), "{:?}", state.dialog());
    (dir, state)
}

/// The names of the rows of the table `id`.
fn rows(state: &AppState, id: &str) -> Vec<String> {
    let table = table_view(state, id);
    let app = state.app.as_ref().expect("the application");
    let store = app.context.document().store();
    (0..table.row_count())
        .map(|row| name_of(store, table.object(row).expect("an object")))
        .collect()
}

/// Clicks on the row `label` of the tree.
fn choose(state: &mut AppState, label: &str) {
    click_tree(state, label, false, false);
}

fn run(state: &mut AppState, view: &str, action: &str) {
    state.dispatch(Intent::action(view, action));
    state.prepare();
}

/// Scenarios "Capteur sélectionné" and "Autre objet sélectionné"; the table is empty before the
/// first event.
#[test]
fn list_of_the_object_selected() {
    let (_dir, mut state) = open(|_| ());
    assert!(rows(&state, "mesures").is_empty());
    choose(&mut state, "T1");
    assert_eq!(rows(&state, "mesures"), ["a1", "a2", "a3"]);
    choose(&mut state, "T2");
    assert_eq!(rows(&state, "mesures"), ["b1", "b2"]);
    assert!(selected_names(&state, "mesures").is_empty());
    choose(&mut state, "S1");
    assert!(rows(&state, "mesures").is_empty());
    assert_eq!(table_view(&state, "mesures").total_count(), 0);
}

/// Scenarios "Mesure reçue" and "Mesure sélectionnée dans la table": the table that sends keeps
/// its list, the other one shows the same.
#[test]
fn object_of_the_list_received() {
    let (_dir, mut state) = open(|_| ());
    choose(&mut state, "a2");
    for id in ["mesures", "autres"] {
        assert_eq!(rows(&state, id), ["a1", "a2", "a3"]);
        assert_eq!(selected_names(&state, id), ["a2"]);
    }
    click(&mut state, "mesures", "a3");
    for id in ["mesures", "autres"] {
        assert_eq!(rows(&state, id), ["a1", "a2", "a3"]);
        assert_eq!(selected_names(&state, id), ["a3"]);
    }
    click_with(&mut state, "mesures", "a1", true, false);
    assert_eq!(selected_names(&state, "autres"), ["a1", "a3"]);
}

/// Scenario "Capteurs différents".
#[test]
fn objects_of_two_lists() {
    let (_dir, mut state) = open(|_| ());
    for (first, second) in [("T1", "T2"), ("a1", "b1"), ("T1", "S1")] {
        choose(&mut state, first);
        assert_eq!(rows(&state, "mesures"), ["a1", "a2", "a3"]);
        click_tree(&mut state, second, true, false);
        assert!(rows(&state, "mesures").is_empty(), "{first} {second}");
    }
    // A sensor and one of its measures: the same list.
    choose(&mut state, "T1");
    click_tree(&mut state, "a1", true, false);
    assert_eq!(rows(&state, "mesures"), ["a1", "a2", "a3"]);
    assert_eq!(selected_names(&state, "mesures"), ["a1"]);
}

/// Scenario "Sélection vidée": the list stays, and no tab comes to the front.
#[test]
fn selection_emptied() {
    let (_dir, mut state) = open(|app| {
        let views = app["window"]["content"]["children"].as_array_mut();
        let views = views.expect("the views");
        let others = views.pop();
        let stations = json!({ "_type_": "View", "id": "stations", "widget": {
            "_type_": "Table", "data": "/stations" } });
        views.push(
            json!({ "_type_": "TabStack", "id": "pile", "followSelection": true,
            "children": [ stations, others ] }),
        );
    });
    let show = |state: &mut AppState, tab: &str| {
        let (stack, tab) = ("pile".into(), tab.into());
        state.dispatch(Intent::ShowTab { stack, tab });
        state.prepare();
    };
    choose(&mut state, "T1");
    click(&mut state, "mesures", "a2");
    show(&mut state, "stations");
    click_with(&mut state, "mesures", "a2", true, false);
    let stack = layout(&state).tab_stack("pile").expect("the stack");
    assert_eq!(stack.current(), 0);
    show(&mut state, "autres");
    for id in ["mesures", "autres"] {
        assert_eq!(rows(&state, id), ["a1", "a2", "a3"]);
        assert!(selected_names(&state, id).is_empty());
    }
}

/// Scenario "Sélection vidée ailleurs": the tree shows no list of a sensor.
#[test]
fn selection_emptied_in_the_tree() {
    let (_dir, mut state) = open(|_| ());
    choose(&mut state, "T1");
    click_tree(&mut state, "T1", true, false);
    assert!(rows(&state, "mesures").is_empty());
}

/// Scenario "Sélection vidée dans une liste rassemblée": the table of the station gathers the list
/// of the sensor; not the contrary.
#[test]
fn selection_emptied_in_a_part() {
    let (_dir, mut state) = open(|app| {
        let others = widget_of(app, "autres");
        (others["from"], others["data"]) = (json!("Station"), json!("/capteurs/mesures"));
        others["send"] = json!("c");
    });
    choose(&mut state, "T1");
    for (sender, kept) in [("mesures", 3), ("autres", 0)] {
        click(&mut state, sender, "a2");
        state.prepare();
        click_with(&mut state, sender, "a2", true, false);
        state.prepare();
        let other = ["autres", "mesures"][usize::from(sender == "autres")];
        assert_eq!(rows(&state, other).len(), kept, "{sender}");
    }
}

/// Scenario "Tri gardé".
#[test]
fn sort_and_filter_kept() {
    let (_dir, mut state) = open(|_| ());
    choose(&mut state, "T1");
    let (column, add) = (1, false);
    send_to_table(&mut state, "mesures", TableIntent::SortBy { column, add });
    send_to_table(&mut state, "mesures", TableIntent::SortBy { column, add });
    assert_eq!(rows(&state, "mesures"), ["a1", "a3", "a2"]);
    choose(&mut state, "T2");
    assert_eq!(rows(&state, "mesures"), ["b2", "b1"]);
    send_to_table(&mut state, "mesures", TableIntent::SetFilter("3".into()));
    assert!(rows(&state, "mesures").is_empty());
    choose(&mut state, "T1");
    assert_eq!(rows(&state, "mesures"), ["a1", "a3"]);
}

/// Scenario "Capteur supprimé".
#[test]
fn start_object_deleted() {
    let (_dir, mut state) = open(|_| ());
    choose(&mut state, "T1");
    run(&mut state, "arbre", "supprimer");
    confirm(&mut state, LinkFate::Keep);
    state.prepare();
    assert!(rows(&state, "mesures").is_empty());
    choose(&mut state, "T2");
    assert_eq!(rows(&state, "mesures"), ["b1", "b2"]);
}

/// The widget of the view `id`.
fn widget<'a>(layout: &'a mut WindowLayout, id: &str) -> &'a mut TableView {
    match &mut layout.view_mut(id).expect("the view").content {
        ViewContent::Table(table) => table,
        _ => panic!("no table {id}"),
    }
}

/// A table whose data now start from the root forgets the object received before: it does not
/// show the list of every object selected.
#[test]
fn start_forgotten_without_the_key() {
    let (_dir, mut old) = open(|_| ());
    choose(&mut old, "T1");
    let (_dir, mut state) = open(|app| {
        *widget_of(app, "autres") = json!({ "_type_": "Table", "data": "/stations" });
    });
    let zone = table_view(&old, "mesures").object(0).expect("a1");
    let old = &mut old.app.as_mut().expect("the application").layout;
    let app = state.app.as_mut().expect("the application");
    let store = app.context.document().store();
    widget(&mut app.layout, "autres").carry(widget(old, "autres"), store, &Some);
    let event = Event::select(vec![zone]);
    assert!(!app.layout.receive("autres", &event, store));
}

/// The new selection that a removal leaves is sent while the frame is prepared: the list that it
/// gives to a table is ready in the same frame. `T1` and `T2` are selected in the tree, then `T2`
/// is deleted elsewhere.
#[test]
fn list_given_by_a_removal() {
    let (_dir, mut state) = open(|_| ());
    choose(&mut state, "T2");
    let measure = table_view(&state, "mesures").object(0).expect("b1");
    choose(&mut state, "T1");
    click_tree(&mut state, "T2", true, false);
    assert!(rows(&state, "mesures").is_empty());
    let document = state.app.as_mut().expect("app").context.document_mut();
    let (sensor, _) = document.store().container(measure).expect("T2");
    document.edit().delete(sensor).expect("deletion");
    state.prepare();
    assert_eq!(rows(&state, "mesures"), ["a1", "a2", "a3"]);
}

/// Scenario "Création dans la liste de l'objet reçu" (`actions`): greyed out without object.
#[test]
fn creation_in_the_list_of_the_object() {
    let (_dir, mut state) = open(|_| ());
    let applies = |state: &AppState| match &state.toolbar("mesures")[..] {
        [MenuNode::Item { enabled, .. }] => *enabled,
        nodes => panic!("{nodes:?}"),
    };
    assert!(!applies(&state));
    choose(&mut state, "S1");
    assert!(!applies(&state));
    choose(&mut state, "T2");
    assert!(applies(&state));
    run(&mut state, "mesures", "creer");
    assert_eq!(table_view(&state, "mesures").total_count(), 3);
    assert_eq!(table_view(&state, "autres").total_count(), 3);
    choose(&mut state, "T1");
    assert_eq!(table_view(&state, "mesures").total_count(), 3);
}

/// Scenario "Liste de l'objet dans un onglet" (`tab-stacks`).
#[test]
fn list_of_the_object_in_a_tab() {
    let (_dir, mut state) = open(|app| {
        let children = app["window"]["content"]["children"].as_array_mut();
        let children = children.expect("the views");
        let mesures = children.remove(1);
        let stations = json!({ "_type_": "View", "id": "stations", "widget": { "_type_": "Table",
            "data": "/stations", "receive": ["c"] } });
        children.push(
            json!({ "_type_": "TabStack", "id": "pile", "followSelection": true,
            "children": [ stations, mesures ] }),
        );
    });
    let current = |state: &AppState| {
        let stack = layout(state).tab_stack("pile").expect("the stack");
        stack.children()[stack.current()].id().to_owned()
    };
    choose(&mut state, "T1");
    assert_eq!(current(&state), "mesures");
    choose(&mut state, "S1");
    assert_eq!(current(&state), "stations");
    choose(&mut state, "b1");
    assert_eq!(current(&state), "mesures");
    assert_eq!(selected_names(&state, "mesures"), ["b1"]);
}

/// Scenarios "Ligne reçue montrée", "Suivi inactif" and "Personne cachée par le filtre": the
/// interface scrolls when the number of the moves changes.
#[test]
fn selection_followed() {
    let (_dir, mut state) = open(|app| {
        widget_of(app, "autres")["followSelection"] = json!(true);
    });
    assert_eq!(table_view(&state, "mesures").follow(), None);
    assert_eq!(table_view(&state, "autres").follow(), Some(true));
    choose(&mut state, "a3");
    assert_eq!(table_view(&state, "autres").cursor_moves(), 1);
    assert_eq!(table_view(&state, "autres").cursor_row(), Some(2));
    assert_eq!(table_view(&state, "mesures").cursor_moves(), 0);
    send_to_table(&mut state, "autres", TableIntent::SetFilter("a1".into()));
    choose(&mut state, "a2");
    assert_eq!(rows(&state, "autres"), ["a1"]);
    assert_eq!(table_view(&state, "autres").cursor_row(), None);
    // Selected, although hidden.
    send_to_table(&mut state, "autres", TableIntent::SetFilter(String::new()));
    assert_eq!(selected_names(&state, "autres"), ["a2"]);
    send_to_table(&mut state, "autres", TableIntent::ToggleFollow);
    assert_eq!(table_view(&state, "autres").follow(), Some(false));
    let moves = table_view(&state, "autres").cursor_moves();
    choose(&mut state, "a1");
    assert_eq!(table_view(&state, "autres").cursor_moves(), moves);
    // Without the button, the intent changes nothing.
    send_to_table(&mut state, "mesures", TableIntent::ToggleFollow);
    assert_eq!(table_view(&state, "mesures").follow(), None);
}

/// Scenarios "Suivi d'une table rouvert" and "Clé retirée de app.json" (`session-state`).
#[test]
fn following_kept_in_the_session() {
    let (dir, _) = open(|app| {
        widget_of(app, "autres")["followSelection"] = json!(true);
    });
    let reopen = || open_with_session(&dir.path().join("app.json"));
    let mut state = reopen();
    let warnings = state.warnings.len();
    send_to_table(&mut state, "autres", TableIntent::ToggleFollow);
    choose(&mut state, "T1");
    state.save_session();
    let state = reopen();
    assert_eq!(table_view(&state, "autres").follow(), Some(false));
    assert_eq!(table_view(&state, "mesures").follow(), None);
    assert!(rows(&state, "autres").is_empty());
    let app = std::fs::read_to_string(dir.path().join("app.json")).expect("app.json");
    let without = app.replacen(",\"followSelection\":true", "", 1);
    assert_ne!(without, app);
    std::fs::write(dir.path().join("app.json"), without).expect("app.json");
    let state = reopen();
    assert!(state.dialog().is_none());
    assert_eq!(state.warnings.len(), warnings);
    assert_eq!(table_view(&state, "autres").follow(), None);
}
