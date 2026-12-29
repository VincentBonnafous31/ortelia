//! Tests of what a table view draws around its rows, on the directory whose window is its table
//! alone (specification `table-view`): its band, its headers and the icons of its objects.

use egui::accesskit::Role;
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::{Harness, Node};
use ortelia_presentation::{AppState, Intent, TableIntent};
use serde_json::{Value as Json, json};

use crate::icon::ICON_SIZE;
use crate::layout::tests::{designed, right_click_at};
use crate::rows::ICON_COLUMN;
use crate::tests::table_icon::{app_with_table, equal};
use crate::tests::{
    Recorder, assert_near, cell, directory_copy, directory_with, dispatcher_of, drag, edited,
    filter_fields, lock_app_tests, recorder_of, table_intents, test_file,
};

/// The table of the persons, sorted by their name, its only column, which declares `options`.
fn persons(options: &Json) -> Harness<'static, Recorder> {
    let mut harness = recorder_of(Harness::builder(), state(options));
    harness.run();
    harness
}

/// The same, the intents being applied.
fn live(options: &Json) -> Harness<'static, Recorder> {
    let mut harness = dispatcher_of(Harness::builder(), state(options));
    harness.run();
    harness
}

/// The `app.json` of the directory whose window is this table.
fn app(options: &Json) -> Json {
    let mut table = json!({ "columns": [ { "path": "nom" } ], "sort": [ { "path": "nom" } ] });
    for (key, value) in options.as_object().expect("options") {
        table[key] = value.clone();
    }
    app_with_table(table)
}

fn opened(app: &Json) -> AppState {
    directory_with(&app.to_string(), &test_file("annuaire/personnes.json"))
}

fn state(options: &Json) -> AppState {
    opened(&app(options))
}

/// The top of the header of the names.
fn header_top(harness: &Harness<'_, Recorder>) -> f32 {
    let header = harness.get_by_role_and_label(Role::ColumnHeader, "Nom");
    header.rect().top()
}

/// Scenarios "Table sans bandeau" and "Nombre d'éléments seul".
#[test]
fn band() {
    let without = persons(&json!({}));
    assert_eq!(filter_fields(&without).count(), 0);
    assert!(without.query_by_label("10").is_none());

    let counted = persons(&json!({ "counter": true }));
    counted.get_by_label("10");
    assert_eq!(filter_fields(&counted).count(), 0);
    assert!(header_top(&counted) > header_top(&without) + 10.0);

    // Without band, the headers take its place.
    let both = persons(&json!({ "counter": true, "filter": true }));
    both.get_by_label("10 / 10");
    let filter = filter_fields(&both).next().expect("a filter").rect();
    assert!(filter.top() >= header_top(&without) - 4.0);
}

/// Two prepared filters of the persons, under texts of the directory.
fn prepared() -> Json {
    let filter = |name: &str, label: &str, value: &str| json!({ "name": name, "label": label, "when": equal("situation", value) });
    json!([
        filter("maries", "personne-identite", "MARIE"),
        filter("seuls", "annuaire-titre", "CELIBATAIRE")
    ])
}

/// The list of the prepared filters.
fn filter_list<'h>(harness: &'h Harness<'_, Recorder>) -> Node<'h> {
    harness.get_by_role_and_label(Role::ComboBox, "Filtre préparé")
}

/// What the list of the prepared filters shows, if there is one.
fn chosen_filter(harness: &Harness<'_, Recorder>) -> Option<String> {
    let list = harness.query_by_role_and_label(Role::ComboBox, "Filtre préparé")?;
    list.accesskit_node().value()
}

/// Scenarios "Choix dans la liste" and "Table sans filtre préparé".
#[test]
fn prepared_filter_chosen() {
    assert_eq!(chosen_filter(&live(&json!({ "filter": true }))), None);

    let mut harness =
        live(&json!({ "filter": true, "counter": true, "preparedFilters": prepared() }));
    assert_eq!(
        chosen_filter(&harness).as_deref(),
        Some("Toutes les lignes")
    );
    let filter = filter_fields(&harness).next().expect("a filter").rect();
    let list = filter_list(&harness);
    assert!(list.rect().right() < filter.left(), "before the filter");
    list.click();
    harness.run();
    harness.get_by_label("Toutes les lignes");
    harness.get_by_label("Identité").click();
    harness.run();
    assert_eq!(
        table_intents(&harness),
        [TableIntent::ChooseFilter(Some(0))]
    );
    assert_eq!(chosen_filter(&harness).as_deref(), Some("Identité"));
    harness.get_by_label("3 / 10");
    let every_row = harness.query_by_label("Toutes les lignes");
    assert!(every_row.is_none(), "the list is closed");
}

const LONG: &str = "Personnes mariées et joignables par téléphone";

/// The persons in a window of width `width`, whose table has the options `options` and a prepared
/// filter chosen, of label [`LONG`].
fn long_filter(width: f32, mut options: Json) -> Harness<'static, Recorder> {
    options["preparedFilters"] = prepared();
    options["preparedFilters"][0]["active"] = json!(true);
    let mut app = app(&options);
    let labels = app["labels"]["items"].as_array_mut().expect("labels");
    let mut labels = labels.iter_mut();
    let label = labels.find(|label| label["key"] == "personne-identite");
    label.expect("the label")["texts"][0]["text"] = json!(LONG);
    let builder = Harness::builder().with_size([width, 300.0]);
    let mut harness = dispatcher_of(builder, opened(&app));
    harness.run();
    harness
}

/// Requirement "Liste des filtres préparés": a label too long is cut, in a wide view as in one
/// narrower than the list, where the list starts the band all the same; it is whole under the
/// pointer.
#[test]
fn long_label_of_a_prepared_filter() {
    let short = live(&json!({ "preparedFilters": prepared() }));
    let short = filter_list(&short).rect();
    for width in [800.0, 120.0] {
        let mut harness = long_filter(width, json!({}));
        let list = filter_list(&harness).rect();
        assert!(list.right() <= width, "{list:?}");
        assert!(list.width() <= short.width() + 1.0, "{list:?}, {short:?}");
        assert_near(list.top(), short.top());
        assert!(harness.query_by_label(LONG).is_none());
        filter_list(&harness).hover();
        harness.run_steps(60);
        harness.get_by_label(LONG);
    }
}

/// Scenario "Bandeau étroit": the list, the filter and the counter are on one line if they fit
/// there, and none over another.
#[test]
fn list_filter_and_counter() {
    let options = json!({ "filter": true, "counter": true });
    for (width, one_line) in [(700.0, true), (420.0, true), (300.0, false), (180.0, false)] {
        let harness = long_filter(width, options.clone());
        let list = filter_list(&harness).rect();
        let filter = filter_fields(&harness).next().expect("a filter").rect();
        let counter = harness.get_by_label("3 / 10").rect();
        assert!(
            filter.right() <= counter.left(),
            "{width}: {filter:?}, {counter:?}"
        );
        assert!(counter.right() <= width, "{width}: {counter:?}");
        let apart = if one_line {
            list.right() <= filter.left()
        } else {
            list.bottom() <= filter.top()
        };
        assert!(apart, "{width}: {list:?}, {filter:?}");
    }
}

/// The list alone makes a band, and stays before the headers.
#[test]
fn band_of_the_prepared_filters_alone() {
    let without = header_top(&persons(&json!({})));
    let harness = persons(&json!({ "preparedFilters": prepared() }));
    assert!(chosen_filter(&harness).is_some());
    assert!(header_top(&harness) > without + 10.0);
}

/// Scenario "Table sans en-tête".
#[test]
fn table_without_header() {
    let top = header_top(&persons(&json!({})));
    let mut harness = persons(&json!({ "header": false }));
    assert!(harness.query_by_role(Role::ColumnHeader).is_none());
    let first = cell(&harness, "Bernard").rect();
    assert!(first.top() < top + 8.0, "{first:?}, {top}");
    assert!(cell(&harness, "Dupont").rect().top() > first.top());
    cell(&harness, "Bernard").click();
    harness.run();
    assert_eq!(
        table_intents(&harness),
        [TableIntent::ClickRow {
            row: 0,
            toggle: false,
            range: false
        }]
    );
}

/// The icon of the object of each row is before its first cell, and the first column gives it its
/// place.
#[test]
fn icons_of_the_objects() {
    let without = persons(&json!({}));
    let harness = persons(&json!({ "objectIcon": true }));
    let (before, name) = (
        cell(&without, "Dupont").rect(),
        cell(&harness, "Dupont").rect(),
    );
    assert_near(name.left() - before.left(), ICON_COLUMN + 8.0);
    let icons: Vec<egui::Rect> = (harness.query_all_by_role(Role::Image))
        .map(|node| node.rect())
        .filter(|rect| name.y_range().contains(rect.center().y))
        .collect();
    let [icon] = icons.as_slice() else {
        panic!("{icons:?}")
    };
    assert_near(icon.width(), ICON_SIZE);
    let header = harness.get_by_role_and_label(Role::ColumnHeader, "Nom");
    assert!(header.rect().left() >= icon.right());
}

/// The names, the first names and the sizes, hidden.
fn three_columns() -> Json {
    json!([ { "path": "nom" }, { "path": "prenom" }, { "path": "taille", "hidden": true } ])
}

/// The place of the header `label`; `None` if it is not shown.
fn header(harness: &Harness<'_, Recorder>, label: &str) -> Option<egui::Rect> {
    let header = harness.query_by_role_and_label(Role::ColumnHeader, label);
    header.map(|node| node.rect())
}

fn open_menu(harness: &mut Harness<'_, Recorder>, label: &str) {
    let place = header(harness, label).expect("a header").center();
    right_click_at(harness, place);
}

/// The boxes of the menu: their label, checked or not, active or not.
fn boxes(harness: &Harness<'_, Recorder>) -> Vec<(String, bool, bool)> {
    let boxes = harness.query_all_by_role(Role::CheckBox);
    boxes
        .filter_map(|node| {
            let node = node.accesskit_node();
            let checked = node.toggled() == Some(egui::accesskit::Toggled::True);
            Some((node.label()?, checked, !node.is_disabled()))
        })
        .collect()
}

/// Scenarios "Case décochée" and "Colonnes rétablies par le menu".
#[test]
fn menu_of_the_columns() {
    let options = json!({ "columnChoice": true, "columns": three_columns() });
    let mut harness = live(&options);
    open_menu(&mut harness, "Nom");
    let shown = boxes(&harness);
    assert_eq!(shown.len(), 9);
    assert_eq!(shown[0], ("Nom".to_owned(), true, true));
    assert_eq!(shown[1], ("Prénom".to_owned(), true, true));
    assert!(!shown[2].1, "{shown:?}");

    harness.get_by_role_and_label(Role::CheckBox, "Nom").click();
    harness.run();
    let hide = TableIntent::ShowColumn {
        choice: 0,
        shown: false,
    };
    assert_eq!(table_intents(&harness), std::slice::from_ref(&hide));
    assert_eq!(header(&harness, "Nom"), None);
    // The menu stays, where the box of the only column shown is not active.
    let shown = boxes(&harness);
    assert_eq!(shown[0], ("Nom".to_owned(), false, true));
    assert_eq!(shown[1], ("Prénom".to_owned(), true, false));

    harness.get_by_label("Rétablir les colonnes").click();
    harness.run();
    assert_eq!(table_intents(&harness), [hide, TableIntent::ResetColumns]);
    assert!(header(&harness, "Nom").is_some());
    assert!(boxes(&harness).is_empty());
}

/// Scenario "Clic droit sans choix".
#[test]
fn no_menu_without_choice() {
    let mut harness = live(&json!({ "columns": three_columns() }));
    open_menu(&mut harness, "Nom");
    assert!(harness.query_by_label("Rétablir les colonnes").is_none());
    assert_eq!(table_intents(&harness), []);
}

/// Scenario "Colonnes fixes", and the other gestures refused: neither a click nor a drag on a
/// header or on its edge changes anything.
#[test]
fn gestures_refused() {
    let gestures = |allowed: bool| {
        let options = json!({ "columns": three_columns(),
            "sortable": allowed, "resizable": allowed, "movable": allowed });
        let mut harness = live(&options);
        let places = |harness: &Harness<'_, Recorder>| {
            ["Nom", "Prénom"].map(|label| header(harness, label).expect("a header"))
        };
        let before = places(&harness);
        let name = before[0];
        let edge = egui::pos2(name.right() + 4.0, name.center().y);
        drag(&mut harness, edge, edge + egui::vec2(60.0, 0.0));
        harness
            .get_by_role_and_label(Role::ColumnHeader, "Nom")
            .click();
        harness.run();
        let [to, from] = places(&harness).map(|header| header.center());
        drag(&mut harness, from, to);
        let resized = harness.state().intents.iter().any(|intent| {
            let resize = |intent: &TableIntent| matches!(intent, TableIntent::ResizeColumn { .. });
            matches!(intent, Intent::Table { intent, .. } if resize(intent))
        });
        let others = table_intents(&harness).len();
        (resized, others, places(&harness) == before)
    };
    assert_eq!(gestures(true), (true, 2, false));
    assert_eq!(gestures(false), (false, 0, true));
}

/// Scenario "Menu plus haut que la fenêtre": the boxes scroll, and the last entry stays in reach.
#[test]
fn menu_in_a_low_window() {
    let window = egui::vec2(600.0, 180.0);
    let state = state(&json!({ "columnChoice": true, "columns": three_columns() }));
    let mut harness = dispatcher_of(Harness::builder().with_size(window), state);
    harness.run();
    open_menu(&mut harness, "Nom");
    harness.run_steps(10);
    let reset = harness.get_by_label("Rétablir les colonnes").rect();
    assert!(reset.bottom() <= window.y, "{reset:?}");
}

/// Scenario "En-tête en mode design" (`layout-editor`): the header keeps its menu, and a row has
/// that of the layout.
#[test]
fn menu_of_the_columns_in_design_mode() {
    let _lock = lock_app_tests();
    let dir = directory_copy();
    edited(&dir, "app.json", |app| {
        let presentations = app["presentations"]["items"].as_array_mut();
        let mut presentations = presentations.expect("presentations").iter_mut();
        let person = presentations.find(|p| p["class"] == "Personne");
        person.expect("Personne")["table"]["columnChoice"] = json!(true);
    });
    let state = designed(AppState::open(&dir.path().join("app.json")));
    let mut harness = dispatcher_of(Harness::builder().with_size([1200.0, 800.0]), state);
    harness.run();
    let menus = |harness: &Harness<'_, Recorder>| {
        ["Rétablir les colonnes", "Fenêtre"].map(|label| harness.query_by_label(label).is_some())
    };
    open_menu(&mut harness, "Nom");
    assert_eq!(menus(&harness), [true, false]);
    let row = cell(&harness, "Dupont").rect().center();
    right_click_at(&mut harness, row);
    assert_eq!(menus(&harness), [false, true]);
}
