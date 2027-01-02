//! Tests of a content in a table whose cells are texts, beside the form of its row (specification
//! `form-contents`, requirements « Table en textes », « Clavier d'une table en textes » and « Ligne
//! ajoutée à une table en textes »).

use egui::{Key, Role};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable};
use serde_json::{Value as Json, json};

use super::content::{column, fields, focused_field, is_enabled, type_at};
use super::form;
use super::row_form::opened_on;
use super::split::table;
use crate::cell_style::tests::painted;
use crate::tests::selection::press;
use crate::tests::{Recorder, assert_near, type_text};

const MODEL: &str = r#"{ "formatVersion": "0.14", "packages": [ { "name": "p",
    "enums": [ { "name": "State", "literals": [ { "name": "NEW" }, { "name": "OLD" } ] } ],
    "classes": [
    { "name": "Root", "references": [ { "name": "items", "type": "Item", "upperBound": -1 } ] },
    { "name": "Item", "attributes": [ { "name": "name", "type": "String", "lowerBound": 1 },
        { "name": "state", "type": "State" }, { "name": "urgent", "type": "Boolean" } ] } ] } ] }"#;

/// The application of `count` items, whose table has the columns `columns` and beside it the form of
/// its row; `edit` changes the widget of the table.
fn items(
    count: usize,
    columns: &[&str],
    edit: impl FnOnce(&mut Json),
) -> Harness<'static, Recorder> {
    opened(count, columns, |app| {
        edit(&mut app["presentations"]["items"][0]["form"]["elements"][0]["widget"]);
    })
}

/// The same, `edit` changing the whole application.
fn opened(
    count: usize,
    columns: &[&str],
    edit: impl FnOnce(&mut Json),
) -> Harness<'static, Recorder> {
    let item = |i: usize| json!({ "name": format!("I{i:03}"), "state": "NEW", "urgent": i == 0 });
    let data = json!({ "items": (0..count).map(item).collect::<Json>() });
    let columns: Json = columns.iter().map(|path| json!({ "path": path })).collect();
    opened_on(MODEL, &data, |app| {
        let item = json!({ "class": "Item", "table": { "columns": columns } });
        let presentations = app["presentations"]["items"].as_array_mut();
        presentations.expect("a list").push(item);
        edit(app);
    })
}

/// The cells of the table that show `text`, from top to bottom.
fn cells(harness: &Harness<'_, Recorder>, text: &str) -> Vec<egui::Rect> {
    let table = form(harness).get_by_role(Role::Table);
    let mut found: Vec<egui::Rect> = (table.children_recursive())
        .filter(|node| {
            let node = node.accesskit_node();
            node.value().as_deref() == Some(text) || node.label().as_deref() == Some(text)
        })
        .map(|node| node.rect())
        .collect();
    found.sort_by(|a, b| a.top().total_cmp(&b.top()));
    found
}

fn click(harness: &mut Harness<'_, Recorder>, place: egui::Pos2) {
    harness.hover_at(place);
    harness.run();
    harness.drag_at(place);
    harness.drop_at(place);
    harness.run();
}

/// The name in the form of the row selected.
fn name_in_the_form(harness: &Harness<'_, Recorder>) -> String {
    let names = fields(harness, "name");
    assert_eq!(names.len(), 1, "{names:?}");
    names[0].0.clone()
}

/// Scenario "Clic dans une liste de choix".
#[test]
fn click_opens_nothing() {
    let mut harness = items(3, &["state"], |_| {});
    let states = cells(&harness, "#State.NEW#");
    assert_eq!(states.len(), 3, "{states:?}");
    click(&mut harness, states[1].center());
    assert!(!egui::Popup::is_any_open(&harness.ctx));
    assert_eq!(name_in_the_form(&harness), "I001");
    for button in ["Appliquer", "Annuler"] {
        let button = harness.get_by_role_and_label(Role::Button, button);
        assert!(button.accesskit_node().is_disabled(), "{button:?}");
    }
}

/// A box is that of a table of the window: a click selects its row, and leaves it as it is.
#[test]
fn box_not_editable() {
    let mut harness = items(2, &["urgent"], |_| {});
    let boxes = |harness: &Harness<'_, Recorder>| -> Vec<(egui::Rect, bool, bool)> {
        let table = form(harness).get_by_role(Role::Table);
        (table.query_all_by_role(Role::CheckBox))
            .map(|node| {
                let shown = node.accesskit_node();
                let on = shown.toggled() == Some(egui::accesskit::Toggled::True);
                (node.rect(), on, shown.is_disabled())
            })
            .collect()
    };
    let before = boxes(&harness);
    assert_eq!(before.len(), 2);
    assert!(before[0].1 && !before[1].1 && before.iter().all(|shown| shown.2));
    click(&mut harness, before[1].0.center());
    assert_eq!(name_in_the_form(&harness), "I001");
    assert_eq!(boxes(&harness), before);
}

/// Scenario "Table modifiable sur place".
#[test]
fn edited_in_place() {
    let mut harness = items(3, &["name"], |widget| widget["editInTable"] = json!(true));
    let names = fields(&harness, "name");
    assert_eq!(names.len(), 3);
    type_at(&mut harness, names[1].1, "x");
    let (focused, place) = focused_field(&harness).expect("the focus");
    assert_eq!((focused.len(), place.top()), (5, names[1].1.top()));
    assert!(is_enabled(&harness, "Supprimer"));
}

/// Scenarios "Table en textes aux grandes lignes" and "Table modifiable": the height declared is the
/// least one of a row of fields.
#[test]
fn height_of_the_rows() {
    let height = |height: &str, in_place: bool| {
        let harness = opened(3, &["name"], |app| {
            let items = &mut app["presentations"]["items"];
            items[0]["form"]["elements"][0]["widget"]["editInTable"] = json!(in_place);
            items[1]["table"]["rowHeight"] = json!(height);
        });
        let tops = match in_place {
            true => fields(&harness, "name").iter().map(|f| f.1.top()).collect(),
            false => ["I000", "I001"]
                .map(|name| cells(&harness, name)[0].top())
                .to_vec(),
        };
        let gap = harness.ctx.global_style().spacing.item_spacing.y;
        let pitch: f32 = tops[1] - tops[0];
        pitch - gap
    };
    assert_near(height("normal", false), 20.0);
    assert_near(height("large", false), 36.0);
    // A field of 18 points and its margins.
    assert_near(height("normal", true), 22.0);
    assert_near(height("large", true), 36.0);
}

/// Scenario "Champs d'une grande ligne": the fields and the boxes are in the middle of their row, as
/// the icon of its object.
#[test]
fn fields_in_the_middle_of_a_large_row() {
    for height in ["normal", "large"] {
        let harness = opened(3, &["name", "urgent"], |app| {
            let items = &mut app["presentations"]["items"];
            items[0]["form"]["elements"][0]["widget"]["editInTable"] = json!(true);
            items[1]["table"]["rowHeight"] = json!(height);
        });
        // The third row, a tinted one: the space above the first one is cut.
        let field = fields(&harness, "name")[2].1;
        let stripe = harness.ctx.global_style().visuals.faint_bg_color;
        let band = painted(&harness, stripe, field.center().y)[0];
        assert!(
            (band.center().y - field.center().y).abs() < 1.0,
            "{height}: {band:?} {field:?}"
        );
        let boxes = form(&harness).get_by_role(Role::Table);
        let checked = boxes.query_all_by_role(Role::CheckBox).last();
        let checked = checked.expect("a box").rect();
        assert!(
            (band.center().y - checked.center().y).abs() < 1.0,
            "{height}: {checked:?}"
        );
    }
}

/// Scenario "Source en lecture seule": the texts are not greyed, a row is selected, and its form
/// is disabled.
#[test]
fn read_only_source() {
    let mut harness = opened(3, &["name"], |app| {
        app["sources"][0]["readOnly"] = json!(true);
    });
    let disabled = |harness: &Harness<'_, Recorder>, role: Role, text: &str| {
        let shown = form(harness);
        let node = (shown.query_all_by_role(role))
            .find(|node| node.value().as_deref() == Some(text))
            .expect("shown");
        node.accesskit_node().is_disabled()
    };
    assert!(!disabled(&harness, Role::Label, "I001"));
    let place = cells(&harness, "I001")[0].center();
    click(&mut harness, place);
    assert_eq!(name_in_the_form(&harness), "I001");
    assert!(disabled(&harness, Role::TextInput, "I001"));
}

/// Scenario "Flèche vers le bas"; the arrow up then comes back.
#[test]
fn arrows() {
    let mut harness = items(100, &["name"], |_| {});
    let place = cells(&harness, "I000")[0].center();
    click(&mut harness, place);
    let before = table(&harness);
    for _ in 0..30 {
        press(&mut harness, Key::ArrowDown);
    }
    assert_eq!(name_in_the_form(&harness), "I030");
    assert_eq!(table(&harness), before);
    let row = cells(&harness, "I030")[0];
    assert!(before.contains_rect(row), "{row:?} {before:?}");
    press(&mut harness, Key::ArrowUp);
    assert_eq!(name_in_the_form(&harness), "I029");
}

/// Scenario "De la table à la fiche"; Shift+Tab then comes back, and the arrows are again those of
/// the table.
#[test]
fn tab_to_the_form() {
    let mut harness = items(3, &["state", "name"], |_| {});
    let place = cells(&harness, "I001")[0].center();
    click(&mut harness, place);
    assert!(focused_field(&harness).is_none());
    press(&mut harness, Key::Tab);
    let (focused, _) = focused_field(&harness).expect("the focus");
    assert_eq!(focused, "I001");
    harness.key_press_modifiers(egui::Modifiers::SHIFT, Key::Tab);
    harness.run();
    press(&mut harness, Key::ArrowDown);
    assert_eq!(name_in_the_form(&harness), "I002");
}

/// Scenario "Saisie après un ajout": under the table, then on its right.
#[test]
fn typing_after_an_addition() {
    for side in ["below", "right"] {
        let mut harness = items(100, &["name"], |widget| widget["side"] = json!(side));
        form(&harness)
            .get_by_role_and_label(Role::Button, "+ Ajouter")
            .click();
        harness.run();
        type_text(&mut harness, "neuf");
        assert_eq!(name_in_the_form(&harness), "neuf", "{side}");
        let row = cells(&harness, "neuf");
        assert_eq!(row.len(), 1, "{side}");
        assert!(table(&harness).contains_rect(row[0]), "{side} {row:?}");
    }
}

/// The texts of a column are under its header, and those of the next one after them.
#[test]
fn columns_side_by_side() {
    let harness = items(2, &["name", "state"], |_| {});
    let shown = table(&harness);
    let (name, state) = (
        cells(&harness, "I000")[0],
        cells(&harness, "#State.NEW#")[0],
    );
    assert!(name.right() < state.left() && state.right() < shown.right());
    let (header, _) = column(&harness, "name");
    assert!(
        header.left() <= name.left() && name.right() <= header.right(),
        "{header:?} {name:?}"
    );
    assert!(header.right() <= state.left());
}
