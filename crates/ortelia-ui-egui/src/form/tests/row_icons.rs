//! Tests of the drawing of the icons of the rows of a content in a table (specification
//! `form-contents`, requirement « Dessin de l'icône d'une ligne »).

use egui::accesskit::Role;
use egui::{Key, Rect};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use serde_json::json;

use super::content::{column, fields, focused_field, type_at};
use super::form;
use super::row_form::items_with;
use crate::icon::ICON_SIZE;
use crate::tests::Recorder;

/// Two items in a table with the icons of the rows; the second alone has one.
fn two_items(icons: bool) -> Harness<'static, Recorder> {
    items_with(2, |app| {
        app["icons"] = json!({ "items": [ { "id": "x", "file": "x.svg" } ] });
        let presentations = app["presentations"]["items"]
            .as_array_mut()
            .expect("presentations");
        presentations[0]["form"]["elements"][0]["widget"]["viewer"]["objectIcon"] = json!(icons);
        presentations.push(json!({ "class": "Item", "icon": { "rules": [ {
            "when": { "_type_": "Compare", "path": "name", "op": "EQ", "value": "I001" },
            "icon": "x" } ] } }));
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
    let harness = two_items(true);
    let names = fields(&harness, "name");
    let [first, second] = names.as_slice() else {
        panic!("{names:?}")
    };
    let icons_drawn = icons(&harness);
    let [icon] = icons_drawn.as_slice() else {
        panic!("{icons_drawn:?}")
    };
    assert_eq!(icon.size(), egui::Vec2::splat(ICON_SIZE));
    assert!(icon.right() <= second.1.left(), "{icon:?} {second:?}");
    assert!(second.1.y_range().contains(icon.center().y));
    assert_eq!(first.1.x_range(), second.1.x_range());
    let (header, _) = column(&harness, "name");
    assert!(header.x_range().contains(first.1.left()) && header.left() >= icon.right());

    let harness = two_items(false);
    assert!(icons(&harness).is_empty());
    assert!(fields(&harness, "name")[0].1.left() < first.1.left());
}

/// Scenario "Clic sur une icône": the detail is that of its row. Tab then goes from cell to cell,
/// without a stop on the icons.
#[test]
fn row_selected_by_its_icon() {
    let mut harness = two_items(true);
    let icon = icons(&harness)[0];
    assert!(fields(&harness, "code").is_empty());
    type_at(&mut harness, icon, "");
    assert_eq!(fields(&harness, "code")[0].0, "P001");

    let first = fields(&harness, "name")[0].1;
    type_at(&mut harness, first, "");
    assert_eq!(fields(&harness, "code")[0].0, "P000");
    harness.key_press(Key::Tab);
    harness.run();
    let (focused, _) = focused_field(&harness).expect("the focus");
    assert_eq!(focused, "I001");
    assert_eq!(fields(&harness, "code")[0].0, "P001");
}
