//! Tests of the buttons of a list drawn as icons in a column at its left (key `buttons`,
//! specification `form-contents`, requirement « Boutons en colonne », and that of `content-tree`).

use egui::{Rect, Role};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable};
use serde_json::{Value as Json, json};

use super::content::fields;
use super::row_form::{names, opened_on, select};
use super::split::table;
use super::tree::shown;
use super::{form, rect, widget};
use crate::tests::{Recorder, type_text};

/// The items have an order, the notes have none and are of two classes.
const MODEL: &str = r#"{ "formatVersion": "0.13", "packages": [ { "name": "p", "classes": [
    { "name": "Root", "attributes": [ { "name": "after", "type": "String" } ], "references": [
        { "name": "items", "type": "Item", "upperBound": -1 },
        { "name": "notes", "type": "Note", "upperBound": -1, "ordered": false } ] },
    { "name": "Item", "attributes": [ { "name": "name", "type": "String" } ] },
    { "name": "Note", "abstract": true, "attributes": [ { "name": "text", "type": "String" } ] },
    { "name": "Memo", "superClass": "Note" },
    { "name": "Alert", "superClass": "Note" } ] } ] }"#;

const TABLE_BUTTONS: [&str; 4] = ["Ajouter", "Supprimer", "Monter", "Descendre"];

/// The form of the root shows `count` items and `count` notes, by the elements `elements`.
fn opened(count: usize, elements: &Json) -> Harness<'static, Recorder> {
    opened_with(count, elements, |_| {})
}

/// The same, the application changed by `edit`.
fn opened_with(
    count: usize,
    elements: &Json,
    edit: impl FnOnce(&mut Json),
) -> Harness<'static, Recorder> {
    let items: Json = (0..count)
        .map(|i| json!({ "name": format!("I{i:03}") }))
        .collect();
    let notes: Json = (0..count)
        .map(|i| json!({ "_type_": "Memo", "text": format!("N{i}") }))
        .collect();
    let data = json!({ "after": "suite", "items": items, "notes": notes });
    opened_on(MODEL, &data, |app| {
        app["presentations"]["items"][0]["form"]["elements"] = elements.clone();
        edit(app);
    })
}

/// The element that shows `path` in a list of `viewer`, whose buttons are at the left.
fn list(path: &str, viewer: &str) -> Json {
    json!({ "_type_": "Field", "path": path,
        "widget": { "_type_": viewer, "buttons": "left" } })
}

/// The same, with the form of the object selected on the side `side`.
fn list_with_form(path: &str, viewer: &str, side: &str) -> Json {
    json!({ "_type_": "Field", "path": path, "widget": { "_type_": "ContentWithForm", "side": side,
        "viewer": { "_type_": viewer, "buttons": "left" } } })
}

/// The buttons of the form drawn, but those of its bottom: the name, the place, and `true` for an
/// active one, from top to bottom.
fn buttons(harness: &Harness<'_, Recorder>) -> Vec<(String, Rect, bool)> {
    let mut found: Vec<_> = (form(harness).query_all_by_role(Role::Button))
        .map(|node| {
            let shown = node.accesskit_node();
            (
                shown.label().unwrap_or_default(),
                node.rect(),
                !shown.is_disabled(),
            )
        })
        .collect();
    found.sort_by(|a, b| a.1.top().total_cmp(&b.1.top()));
    found
}

/// Checks that the buttons `names`, and no other, are under one another at the left of `list`.
fn assert_column(harness: &Harness<'_, Recorder>, names: &[&str], list: Rect) {
    let shown = buttons(harness);
    let found: Vec<&str> = shown.iter().map(|(name, ..)| name.as_str()).collect();
    assert_eq!(found, names);
    for (above, below) in shown.iter().zip(&shown[1..]) {
        assert!(above.1.bottom() <= below.1.top(), "{shown:?}");
        assert_eq!(above.1.x_range(), below.1.x_range(), "{shown:?}");
    }
    let (first, last) = (shown[0].1, shown[shown.len() - 1].1);
    assert!(first.right() <= list.left(), "{first:?} {list:?}");
    assert!(first.top() >= list.top() - 1.0 && last.bottom() <= list.bottom() + 1.0);
}

fn click(harness: &mut Harness<'_, Recorder>, name: &str) {
    widget(harness, Role::Button, name).click();
    harness.run();
}

/// The number of objects of the list of the form.
fn count(harness: &Harness<'_, Recorder>) -> usize {
    let (form, list) = shown(harness);
    form.table_rows(list).len()
}

/// Scenario "Colonne d'une table ordonnée".
#[test]
fn column_of_an_ordered_table() {
    let harness = opened(3, &json!([list("items", "ContentTable")]));
    assert_column(&harness, &TABLE_BUTTONS, table(&harness));
    let active: Vec<bool> = buttons(&harness).iter().map(|shown| shown.2).collect();
    assert_eq!(active, [true, false, false, false]);
}

/// Scenario "Ajout par l'icône": as by a button with a text, the user types in the row added.
#[test]
fn row_added_by_the_icon() {
    let mut harness = opened(3, &json!([list("items", "ContentTable")]));
    click(&mut harness, "Ajouter");
    type_text(&mut harness, "neuf");
    let names: Vec<String> = fields(&harness, "name").into_iter().map(|f| f.0).collect();
    assert_eq!(names, ["I000", "I001", "I002", "neuf"]);
    let active: Vec<bool> = buttons(&harness).iter().map(|shown| shown.2).collect();
    assert_eq!(
        active,
        [true, true, true, false],
        "the last row is selected"
    );
}

/// Scenarios "Plusieurs classes" and "Liste sans ordre".
#[test]
fn menu_of_the_classes() {
    let mut harness = opened(1, &json!([list("notes", "ContentTable")]));
    assert_column(&harness, &["Ajouter", "Supprimer"], table(&harness));
    click(&mut harness, "Ajouter");
    assert_eq!(count(&harness), 1, "a menu first");
    harness.get_by_role_and_label(Role::Button, "Memo");
    harness.get_by_role_and_label(Role::Button, "Alert").click();
    harness.run();
    assert_eq!(count(&harness), 2);
}

/// Scenario "Liste basse": the list is as high as its buttons, above the next field.
#[test]
fn low_list() {
    let after = json!({ "_type_": "Field", "path": "after" });
    for viewer in ["ContentTable", "ContentTree"] {
        let harness = opened(0, &json!([list("items", viewer), after]));
        let last = buttons(&harness).pop().expect("a button").1;
        let next = rect(&harness, Role::TextInput, "#Root.after#");
        assert!(last.bottom() <= next.top(), "{viewer} {last:?}");
        let role = match viewer {
            "ContentTree" => Role::Tree,
            _ => Role::Table,
        };
        let list = form(&harness).get_by_role(role).rect();
        assert!(
            last.bottom() <= list.bottom() + 1.0,
            "{viewer} {last:?} {list:?}"
        );
    }
}

/// Scenario "Fiche au-dessous", and one on the right: the form follows the list, as wide as it is
/// without the column.
#[test]
fn form_of_the_row() {
    let elements = |side| json!([list_with_form("items", "ContentTable", side)]);
    let mut harness = opened(3, &elements("below"));
    select(&mut harness, 1);
    let left = buttons(&harness)[0].1.left();
    let list = table(&harness);
    let field = fields(&harness, "name")[0].1;
    assert!(field.top() > list.bottom());
    let label = rect(&harness, Role::Label, "name");
    assert!((label.left() - left).abs() < 12.0, "{label:?} {left}");

    let mut harness = opened(3, &elements("right"));
    select(&mut harness, 1);
    assert_column(&harness, &TABLE_BUTTONS, table(&harness));
    let field = fields(&harness, "name")[0].1;
    assert!(field.left() > table(&harness).right());
}

/// Scenario "Lecture seule": no column, and the rows have the whole width.
#[test]
fn read_only_source() {
    let elements = json!([list_with_form("items", "ContentTable", "below")]);
    let harness = opened_with(3, &elements, |app| {
        app["sources"][0]["readOnly"] = json!(true);
    });
    assert!(buttons(&harness).is_empty());
    let label = rect(&harness, Role::Label, "items");
    assert_eq!(table(&harness).left(), label.left());
    assert_eq!(names(&harness).len(), 3);
}

/// Scenario "Boutons à gauche" of the tree: its six buttons, and the one that fills it above it.
#[test]
fn column_of_a_tree() {
    let mut widget = list("items", "ContentTree");
    widget["widget"]["fill"] =
        json!({ "label": "manquants", "class": "Item", "attribute": "name", "chooser": "noms" });
    let harness = opened_with(3, &json!([widget]), |app| {
        app["choosers"] = json!([ { "_type_": "TreeChooser", "id": "noms", "source": ".",
            "result": "Path", "selectable": [ { "class": "Item" } ] } ]);
        app["labels"]["items"]
            .as_array_mut()
            .expect("labels")
            .push(json!({
            "_type_": "TextLabel", "key": "manquants",
            "texts": [ { "lang": "fr", "text": "Tout ajouter" } ] }));
    });
    let list = form(&harness).get_by_role(Role::Tree).rect();
    let fill = rect(&harness, Role::Button, "Tout ajouter");
    assert!(fill.bottom() <= list.top());
    let shown = buttons(&harness);
    let names: Vec<&str> = shown[1..].iter().map(|(name, ..)| name.as_str()).collect();
    let expected = [
        "Ajouter",
        "Supprimer",
        "Monter",
        "Descendre",
        "Entrer",
        "Sortir",
    ];
    assert_eq!(names, expected);
    assert!(
        shown[1..]
            .iter()
            .all(|(_, place, _)| place.right() <= list.left())
    );
    assert!(shown[6].1.bottom() <= list.bottom() + 1.0);
}
