//! Tests of what a table view draws around its rows, on the directory whose window is its table
//! alone (specification `table-view`): its band, its headers and the icons of its objects.

use egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use ortelia_presentation::TableIntent;
use serde_json::{Value as Json, json};

use crate::icon::ICON_SIZE;
use crate::rows::ICON_COLUMN;
use crate::tests::table_icon::app_with_table;
use crate::tests::{
    Recorder, assert_near, cell, directory_with, filter_fields, recorder_of, table_intents,
    test_file,
};

/// The table of the persons, sorted by their name, its only column, which declares `options`.
fn persons(options: &Json) -> Harness<'static, Recorder> {
    let mut table = json!({ "columns": [ { "path": "nom" } ], "sort": [ { "path": "nom" } ] });
    for (key, value) in options.as_object().expect("options") {
        table[key] = value.clone();
    }
    let app = app_with_table(table);
    let state = directory_with(&app.to_string(), &test_file("annuaire/personnes.json"));
    let mut harness = recorder_of(Harness::builder(), state);
    harness.run();
    harness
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
