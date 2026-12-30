//! Tests of the drawing of the icons of the rows of a content in a table (specification
//! `form-contents`, requirement « Dessin de l'icône d'une ligne »).

use egui::accesskit::Role;
use egui::{Key, Rect};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use serde_json::json;

use super::content::{column, fields, focused_field, type_at};
use super::form;
use super::row_form::{in_place, items_with, names};
use crate::icon::ICON_SIZE;
use crate::rows::HEADER_HEIGHT;
use crate::tests::{Recorder, drag};

/// Two items in a table with the icons of the rows; the second alone has one. `edited`: in place.
fn two_items(icons: bool, edited: bool) -> Harness<'static, Recorder> {
    items_with(2, |app| {
        if edited {
            in_place(app);
        }
        app["icons"] = json!({ "items": [ { "id": "x", "file": "x.svg" } ] });
        let presentations = app["presentations"]["items"]
            .as_array_mut()
            .expect("presentations");
        presentations.push(
            json!({ "class": "Item", "table": { "objectIcon": icons }, "icon": { "rules": [ {
            "when": { "_type_": "Compare", "path": "name", "op": "EQ", "value": "I001" },
            "icon": "x" } ] } }),
        );
    })
}

/// The icons drawn in the table.
fn icons(harness: &Harness<'_, Recorder>) -> Vec<Rect> {
    let table = form(harness).get_by_role(Role::Table);
    (table.query_all_by_role(Role::Image))
        .map(|node| node.rect())
        .collect()
}

/// Scenario "Colonnes alignées"; the table without the option keeps no room for the icons.
#[test]
fn cells_aligned() {
    let harness = two_items(true, false);
    let texts = names(&harness);
    let [first, second] = texts.as_slice() else {
        panic!("{texts:?}")
    };
    let icons_drawn = icons(&harness);
    let [icon] = icons_drawn.as_slice() else {
        panic!("{icons_drawn:?}")
    };
    assert_eq!(icon.size(), egui::Vec2::splat(ICON_SIZE));
    assert!(icon.right() <= second.1.left(), "{icon:?} {second:?}");
    assert!(second.1.y_range().contains(icon.center().y));
    assert_eq!(first.1.left(), second.1.left());
    let (header, _) = column(&harness, "name");
    assert!(header.x_range().contains(first.1.left()) && header.left() >= icon.right());

    let harness = two_items(false, false);
    assert!(icons(&harness).is_empty());
    assert!(names(&harness)[0].1.left() < first.1.left());
}

/// Scenario "Clic sur une icône": the detail is that of its row, whether the cells are texts or not.
#[test]
fn row_selected_by_its_icon() {
    for edited in [false, true] {
        let mut harness = two_items(true, edited);
        let icon = icons(&harness)[0];
        assert!(fields(&harness, "code").is_empty());
        type_at(&mut harness, icon, "");
        assert_eq!(fields(&harness, "code")[0].0, "P001", "{edited}");
    }
}

/// Tab goes from cell to cell, without a stop on the icons.
#[test]
fn no_stop_on_the_icons() {
    let mut harness = two_items(true, true);

    let first = fields(&harness, "name")[0].1;
    type_at(&mut harness, first, "");
    assert_eq!(fields(&harness, "code")[0].0, "P000");
    harness.key_press(Key::Tab);
    harness.run();
    let (focused, _) = focused_field(&harness).expect("the focus");
    assert_eq!(focused, "I001");
    assert_eq!(fields(&harness, "code")[0].0, "P001");
}

/// Scenario "Contenu sans en-tête" (`form-contents`): the cells keep the name of their column.
#[test]
fn table_without_header() {
    let with_header = |header: bool| {
        items_with(2, |app| {
            in_place(app);
            let presentations = app["presentations"]["items"].as_array_mut();
            let item = json!({ "class": "Item", "table": { "header": header } });
            presentations.expect("presentations").push(item);
        })
    };
    let (shown, hidden) = (with_header(true), with_header(false));
    let top = |harness: &Harness<'_, Recorder>| {
        let table = form(harness).get_by_role(Role::Table).rect();
        let (name, first) = fields(harness, "name").remove(0);
        assert_eq!(name, "I000");
        first.top() - table.top()
    };
    assert!(top(&shown) > HEADER_HEIGHT);
    assert!(top(&hidden) < 8.0, "{}", top(&hidden));
    assert_eq!(fields(&hidden, "name").len(), 2);
}

/// Scenario "Largeurs fixes" (`form-contents`): the edge of a header does not move.
#[test]
fn columns_not_resizable() {
    let widened = |resizable: bool| {
        let mut harness = items_with(2, |app| {
            let presentations = app["presentations"]["items"].as_array_mut();
            let item = json!({ "class": "Item", "table": { "resizable": resizable } });
            presentations.expect("presentations").push(item);
        });
        let (before, _) = column(&harness, "name");
        let edge = egui::pos2(before.right() + 4.0, before.center().y);
        drag(&mut harness, edge, edge - egui::vec2(40.0, 0.0));
        column(&harness, "name").0.width() - before.width()
    };
    assert!(widened(true) < -20.0);
    assert!(widened(false).abs() < 0.5);
}
