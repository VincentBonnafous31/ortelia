//! Tests of the table that gathers the lists of several objects, and of the columns that show the
//! container of a row (specification `table-view`), on a network whose stations hold the works done
//! on them.

use serde_json::{Value as Json, json};
use tempfile::TempDir;

use crate::format::Cell;
use crate::intent::LinkFate;
use crate::test_support::{
    click, click_with, folder, headers, name_of, open_dir, open_with_session, selected_names,
    send_to_table, table_view, widget_of,
};
use crate::tests::links::confirm;
use crate::tree::selection_tests::click_tree;
use crate::{AppState, FilterContent, FilterIntent, Intent, MenuNode, TableIntent};

const TABLE: &str = "travaux";

const MODEL: &str = r#"{ "formatVersion": "0.13", "packages": [ { "name": "r", "classes": [
    { "name": "Reseau", "references": [
        { "name": "stations", "type": "Station", "upperBound": -1 } ] },
    { "name": "Lieu", "abstract": true, "attributes": [
        { "name": "nom", "type": "String" },
        { "name": "altitude", "type": "Int", "unit": "m" } ] },
    { "name": "Station", "superClass": "Lieu", "references": [
        { "name": "travaux", "type": "Travail", "upperBound": -1 } ] },
    { "name": "Travail", "abstract": true, "attributes": [
        { "name": "nom", "type": "String" }, { "name": "cout", "type": "Int" } ] },
    { "name": "Panne", "superClass": "Travail" },
    { "name": "Visite", "superClass": "Travail" } ] } ] }"#;

/// The network, opened: the tree `arbre`, unfolded, and the table `travaux` of the works of every
/// station, which share the channel `c`; the application changed by `edit`.
pub(super) fn open(edit: impl FnOnce(&mut Json)) -> (TempDir, AppState) {
    let action = |id: &str| json!([ { "_type_": "Item", "action": id } ]);
    let label = |element: &str, fr: &str, en: &str| {
        json!({ "_type_": "ElementLabel", "element": element, "texts": [
            { "lang": "fr", "text": fr }, { "lang": "en", "text": en } ] })
    };
    let mut app = json!({ "formatVersion": "0.70", "id": "r", "name": "R",
        "styles": {}, "icons": { "items": [] }, "channels": [ { "id": "c" } ],
        "actions": { "items": [
            { "_type_": "Create", "id": "creer", "owner": "Station", "reference": "travaux",
              "class": "Panne", "label": "a" },
            { "_type_": "Delete", "id": "supprimer", "label": "a" } ] },
        "labels": { "languages": [ { "code": "fr" }, { "code": "en" } ], "items": [
            { "_type_": "TextLabel", "key": "a", "texts": [
                { "lang": "fr", "text": "a" }, { "lang": "en", "text": "a" } ] },
            { "_type_": "TextLabel", "key": "station", "texts": [
                { "lang": "fr", "text": "{nom} ({altitude})" },
                { "lang": "en", "text": "{nom}, {altitude}" } ] },
            label("Station", "Station", "Site"), label("Lieu", "Lieu", "Place"), label("Lieu.nom", "Nom", "Name"),
            label("Lieu.altitude", "Altitude", "Height"), label("Travail.nom", "Nom", "Name"),
            label("Travail.cout", "Coût", "Cost") ] },
        "model": { "file": "m.model.json", "root": "Reseau" },
        "sources": [ { "_type_": "File", "id": "r", "format": "json", "file": "r.json", "target": "/" } ],
        "presentations": { "items": [
            { "class": "Station", "label": { "text": "station" } },
            { "class": "Travail", "label": { "path": "nom" },
              "table": { "filter": true, "columnFilter": true, "columns": [
                { "path": "nom" }, { "of": "Station" }, { "of": "Lieu", "path": "nom" },
                { "of": "Station", "path": "altitude" }, { "path": "cout" } ] } } ] },
        "window": { "content": { "_type_": "Split", "id": "s", "direction": "horizontal", "children": [
            { "_type_": "View", "id": "arbre", "widget": { "_type_": "Tree", "data": "/",
                "expandLevels": 3, "send": "c", "contextMenu": action("supprimer") } },
            { "_type_": "View", "id": TABLE, "widget": { "_type_": "Table",
                "data": "/stations/travaux", "send": "c", "receive": ["c"],
                "toolbar": action("creer") } } ] } } });
    edit(&mut app);
    let work =
        |class: &str, nom: &str, cout: i64| json!({ "_type_": class, "nom": nom, "cout": cout });
    let station = |nom: &str, altitude: i64, travaux: &[Json]| json!({ "nom": nom, "altitude": altitude, "travaux": travaux });
    let data = json!({ "stations": [
        station("Mende", 730, &[work("Panne", "m1", 40), work("Visite", "m2", 10)]),
        station("Florac", 550, &[]),
        station("Aigoual", 1567, &[work("Panne", "a1", 20)]) ] });
    let dir = folder(&[
        ("app.json", &app.to_string()),
        ("m.model.json", MODEL),
        ("r.json", &data.to_string()),
    ]);
    let state = open_dir(&dir);
    assert!(state.app.is_some(), "{:?}", state.dialog());
    (dir, state)
}

/// The names of the rows.
fn rows(state: &AppState) -> Vec<String> {
    let table = table_view(state, TABLE);
    let store = state
        .app
        .as_ref()
        .expect("opened")
        .context
        .document()
        .store();
    (0..table.row_count())
        .map(|row| name_of(store, table.object(row).expect("an object")))
        .collect()
}

/// The texts of the column at `column`.
fn texts(state: &AppState, column: usize) -> Vec<String> {
    let table = table_view(state, TABLE);
    (0..table.row_count())
        .map(|row| match table.cell(row, column).value {
            Cell::Empty => String::new(),
            cell => cell.text().expect("a text").to_owned(),
        })
        .collect()
}

fn sort(state: &mut AppState, column: usize) {
    send_to_table(state, TABLE, TableIntent::SortBy { column, add: false });
}

/// Scenarios "Interventions de toutes les stations" and "Station déplacée".
#[test]
fn objects_of_every_list() {
    let (_dir, mut state) = open(|_| ());
    assert_eq!(rows(&state), ["m1", "m2", "a1"]);
    assert_eq!(table_view(&state, TABLE).total_count(), 3);
    let work = table_view(&state, TABLE).object(2).expect("a1");
    let document = state.app.as_mut().expect("opened").context.document_mut();
    let (station, _) = document.store().container(work).expect("Aigoual");
    let (network, stations) = document.store().container(station).expect("the network");
    assert!(document.edit().move_to(station, network, stations, 0));
    state.prepare();
    assert_eq!(rows(&state), ["a1", "m1", "m2"]);
}

/// Scenario "Station supprimée".
#[test]
fn holder_deleted() {
    let (_dir, mut state) = open(|_| ());
    click(&mut state, TABLE, "m2");
    let work = table_view(&state, TABLE).object(1).expect("m2");
    let document = state.app.as_mut().expect("opened").context.document_mut();
    let (station, _) = document.store().container(work).expect("Mende");
    document.edit().delete(station).expect("deletion");
    state.prepare();
    assert_eq!(rows(&state), ["a1"]);
    assert!(selected_names(&state, TABLE).is_empty());
}

/// Scenario "Intervention reçue".
#[test]
fn object_of_a_list_received() {
    let (_dir, mut state) = open(|_| ());
    click_tree(&mut state, "a1", false, false);
    assert_eq!(selected_names(&state, TABLE), ["a1"]);
    click_tree(&mut state, "Mende (730)", false, false);
    assert_eq!(rows(&state), ["m1", "m2", "a1"]);
}

/// Scenario "Listes rassemblées de l'objet reçu": a work, or the network itself, gives the start.
#[test]
fn lists_of_the_object_received() {
    let (_dir, mut state) = open(|app| widget_of(app, TABLE)["from"] = json!("Reseau"));
    assert!(rows(&state).is_empty());
    click_tree(&mut state, "a1", false, false);
    assert_eq!(rows(&state), ["m1", "m2", "a1"]);
    assert_eq!(selected_names(&state, TABLE), ["a1"]);
    click_tree(&mut state, "Mende (730)", false, false);
    assert!(rows(&state).is_empty());
}

/// Scenarios "Nom de la station", "Libellé de la station" and "En-tête d'une colonne de
/// conteneur"; the columns `nom` of the station and of the work are two.
#[test]
fn columns_of_the_container() {
    let (_dir, mut state) = open(|_| ());
    assert_eq!(
        headers(table_view(&state, TABLE)),
        [
            "Nom",
            "Station",
            "Lieu : Nom",
            "Station : Altitude (m)",
            "Coût"
        ]
    );
    assert_eq!(texts(&state, 0), ["m1", "m2", "a1"]);
    assert_eq!(
        texts(&state, 1),
        ["Mende (730)", "Mende (730)", "Aigoual (1567)"]
    );
    assert_eq!(texts(&state, 2), ["Mende", "Mende", "Aigoual"]);
    let columns = table_view(&state, TABLE).columns();
    assert_eq!(columns[3].align(), columns[4].align());
    state.dispatch(Intent::SetLanguage("en".into()));
    state.prepare();
    let table = table_view(&state, TABLE);
    assert_eq!(
        headers(table)[1..4],
        ["Site", "Place: Name", "Site: Height (m)"]
    );
    assert_eq!(texts(&state, 1)[2], "Aigoual, 1567");
}

/// Scenario "Tri et filtre"; an altitude is compared as a number.
#[test]
fn sort_and_filter_by_the_container() {
    let (_dir, mut state) = open(|_| ());
    sort(&mut state, 1);
    assert_eq!(rows(&state), ["a1", "m1", "m2"]);
    sort(&mut state, 3);
    assert_eq!(rows(&state), ["m1", "m2", "a1"]);
    sort(&mut state, 0);
    assert_eq!(rows(&state), ["a1", "m1", "m2"]);
    let filter = |state: &mut AppState, intent| {
        send_to_table(state, TABLE, TableIntent::Filter(intent));
        state.prepare();
    };
    filter(&mut state, FilterIntent::Toggle { column: 1 });
    let open = table_view(&state, TABLE).open_filter().expect("a filter");
    let FilterContent::Values(values) = open.content() else {
        panic!("values")
    };
    assert_eq!(values.count(), 2);
    filter(&mut state, FilterIntent::KeepAll { kept: false });
    filter(
        &mut state,
        FilterIntent::Keep {
            value: 0,
            kept: true,
        },
    );
    assert_eq!(rows(&state), ["a1"]);
    filter(&mut state, FilterIntent::ClearAll);
    send_to_table(&mut state, TABLE, TableIntent::SetFilter("mende".into()));
    assert_eq!(rows(&state), ["m1", "m2"]);
}

/// The labels of the containers change with the language: so does the sort by them.
#[test]
fn sort_by_label_follows_the_language() {
    let (_dir, mut state) = open(|app| {
        app["labels"]["items"][1]["texts"][1]["text"] = json!("{altitude} {nom}");
    });
    sort(&mut state, 1);
    assert_eq!(rows(&state), ["a1", "m1", "m2"]);
    state.dispatch(Intent::SetLanguage("en".into()));
    state.prepare();
    assert_eq!(texts(&state, 1), ["1567 Aigoual", "730 Mende", "730 Mende"]);
    sort(&mut state, 1);
    assert_eq!(rows(&state), ["m1", "m2", "a1"]);
}

/// Scenario "Filtre d'un libellé et langue": the texts that the filter keeps are those of the former
/// language; the filter of a value stays.
#[test]
fn filter_of_a_label_and_language() {
    let (_dir, mut state) = open(|_| ());
    let filter = |state: &mut AppState, intent| {
        send_to_table(state, TABLE, TableIntent::Filter(intent));
        state.prepare();
    };
    // The labels, then the names: only Mende is kept.
    for column in [1, 2] {
        filter(&mut state, FilterIntent::Toggle { column });
        filter(&mut state, FilterIntent::KeepAll { kept: false });
        let (value, kept) = (1, true);
        filter(&mut state, FilterIntent::Keep { value, kept });
        assert_eq!(rows(&state), ["m1", "m2"], "{column}");
        if column == 1 {
            state.dispatch(Intent::SetLanguage("en".into()));
            state.prepare();
            assert_eq!(rows(&state), ["m1", "m2", "a1"]);
        }
    }
    state.dispatch(Intent::SetLanguage("fr".into()));
    state.prepare();
    assert_eq!(rows(&state), ["m1", "m2"]);
}

/// Scenario "Station renommée": the label and the name.
#[test]
fn container_renamed() {
    let (_dir, mut state) = open(|_| ());
    sort(&mut state, 2);
    assert_eq!(rows(&state), ["a1", "m1", "m2"]);
    let work = table_view(&state, TABLE).object(0).expect("a1");
    let document = state.app.as_mut().expect("opened").context.document_mut();
    let (station, _) = document.store().container(work).expect("Aigoual");
    let class = document.store().class_of(station);
    let name = document.model().class(class).attribute("nom").expect("nom");
    let value = ortelia_model::value::Value::Str("Zénith");
    document.edit().set(station, name, value).expect("set");
    state.prepare();
    assert_eq!(rows(&state), ["m1", "m2", "a1"]);
    assert_eq!(texts(&state, 1)[2], "Zénith (1567)");
}

/// Scenarios "Intervention ajoutée à la station de la ligne" and "Aucune ligne, ou deux stations"
/// (`actions`): after the row selected.
#[test]
fn creation_beside_the_rows_selected() {
    let (_dir, mut state) = open(|_| ());
    let applies = |state: &AppState| match &state.toolbar(TABLE)[..] {
        [MenuNode::Item { enabled, .. }] => *enabled,
        nodes => panic!("{nodes:?}"),
    };
    assert!(!applies(&state));
    click(&mut state, TABLE, "m1");
    assert!(applies(&state));
    click_with(&mut state, TABLE, "a1", true, false);
    assert!(!applies(&state));
    click(&mut state, TABLE, "m1");
    click_with(&mut state, TABLE, "m2", true, false);
    assert!(applies(&state));
    click(&mut state, TABLE, "a1");
    state.dispatch(Intent::action(TABLE, "creer"));
    state.prepare();
    assert_eq!(texts(&state, 2), ["Mende", "Mende", "Aigoual", "Aigoual"]);
    assert!(table_view(&state, TABLE).is_selected(3));
}

/// A deletion acts on rows of several lists at once.
#[test]
fn rows_of_two_lists_deleted() {
    let (_dir, mut state) = open(|app| {
        widget_of(app, TABLE)["toolbar"] = json!([ { "_type_": "Item", "action": "supprimer" } ]);
    });
    click(&mut state, TABLE, "m1");
    click_with(&mut state, TABLE, "a1", true, false);
    state.dispatch(Intent::action(TABLE, "supprimer"));
    confirm(&mut state, LinkFate::Keep);
    state.prepare();
    assert_eq!(rows(&state), ["m2"]);
}

/// Scenario "Colonnes de même chemin" (`session-state`).
#[test]
fn columns_of_a_container_in_the_session() {
    let (dir, _) = open(|_| ());
    let reopen = || open_with_session(&dir.path().join("app.json"));
    let mut state = reopen();
    let column = 2;
    let own = table_view(&state, TABLE).columns()[0].width();
    send_to_table(
        &mut state,
        TABLE,
        TableIntent::ResizeColumn {
            column,
            width: 200.0,
        },
    );
    sort(&mut state, column);
    state.save_session();
    let state = reopen();
    let table = table_view(&state, TABLE);
    assert_eq!(table.columns()[column].width(), 200.0);
    assert_eq!(table.columns()[0].width(), own);
    assert!(table.sort_indicator(column).is_some());
    assert!(table.sort_indicator(0).is_none());
    assert_eq!(rows(&state), ["a1", "m1", "m2"]);
}
