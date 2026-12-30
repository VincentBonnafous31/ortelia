//! Tests of the drawing of the form of the row selected of a content in a table (specification
//! `form-contents`, requirement « Place de la fiche »): under the table, or on its right. The cells
//! of the table are texts, unless the application changed by [`in_place`].

use egui::{Rect, Role};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use ortelia_presentation::AppState;
use serde_json::{Value as Json, json};

use super::content::{fields, type_at, view, wide_driver};
use super::form;
use crate::tests::Recorder;

const INVITE: &str = "Sélectionnez une ligne pour voir ses propriétés";

const MODEL: &str = r#"{ "formatVersion": "0.10", "packages": [ { "name": "p", "classes": [
    { "name": "Root", "references": [ { "name": "items", "type": "Item", "upperBound": -1 },
        { "name": "main", "type": "Item" }, { "name": "shape", "type": "Shape" } ] },
    { "name": "Shape", "abstract": true },
    { "name": "Circle", "superClass": "Shape",
      "attributes": [ { "name": "radius", "type": "Int" } ] },
    { "name": "Square", "superClass": "Shape",
      "attributes": [ { "name": "side", "type": "Int" } ] },
    { "name": "Item", "attributes": [ { "name": "name", "type": "String" } ], "references": [
        { "name": "parts", "type": "Part", "upperBound": -1 } ] },
    { "name": "Part", "attributes": [ { "name": "code", "type": "String" } ], "references": [
        { "name": "bolts", "type": "Bolt", "upperBound": -1 },
        { "name": "nuts", "type": "Bolt", "upperBound": -1 } ] },
    { "name": "Bolt", "attributes": [ { "name": "size", "type": "String" } ] } ] } ] }"#;

/// `count` items of one part each, in a table; the root is shown.
fn items(count: usize) -> Harness<'static, Recorder> {
    items_with(count, |_| {})
}

/// The same, the application changed by `edit` before; the file `x.svg` is an image.
pub(super) fn items_with(count: usize, edit: impl FnOnce(&mut Json)) -> Harness<'static, Recorder> {
    let item = |i: usize| json!({ "name": format!("I{i:03}"), "parts": [ { "code": format!("P{i:03}") } ] });
    let data = json!({ "items": (0..count).map(item).collect::<Json>() });
    opened_on(MODEL, &data, edit)
}

/// The items of the table of `app` are edited in its cells.
pub(super) fn in_place(app: &mut Json) {
    app["presentations"]["items"][0]["form"]["elements"][0]["widget"]["editInTable"] = json!(true);
}

/// The names of the items drawn in the first table of the form, from top to bottom, with their
/// places.
pub(super) fn names(harness: &Harness<'_, Recorder>) -> Vec<(String, Rect)> {
    let form = form(harness);
    let first = (form.query_all_by_role(Role::Table)).min_by(|a, b| {
        let top = |node: &egui_kittest::Node<'_>| node.rect().top();
        top(a).total_cmp(&top(b))
    });
    let mut names: Vec<(String, Rect)> = (first.expect("a table").query_all_by_role(Role::Label))
        .filter_map(|node| Some((node.value()?, node.rect())))
        .filter(|(text, _)| text.starts_with('I'))
        .collect();
    names.sort_by(|a, b| a.1.top().total_cmp(&b.1.top()));
    names
}

/// Clicks in the row of rank `row` among those drawn.
pub(super) fn select(harness: &mut Harness<'_, Recorder>, row: usize) {
    let place = names(harness)[row].1;
    type_at(harness, place, "");
}

/// An application of the model `model` and of the data `data`, changed by `edit` before; its root,
/// of the class `Root`, is shown in a form.
pub(super) fn opened_on(
    model: &str,
    data: &Json,
    edit: impl FnOnce(&mut Json),
) -> Harness<'static, Recorder> {
    let elements = [
        "Root",
        "Root.items",
        "Root.main",
        "Root.shape",
        "Item.name",
        "Item.parts",
        "Part.code",
        "Part.bolts",
        "Part.nuts",
        "Bolt.size",
    ];
    let labels = elements.map(|element| {
        let text = element.rsplit('.').next();
        json!({ "_type_": "ElementLabel", "element": element,
            "texts": [ { "lang": "fr", "text": text } ] })
    });
    let mut app = json!({ "formatVersion": "0.59", "id": "t", "name": "T", "icons": {}, "styles": {}, "actions": {},
        "labels": { "languages": [ { "code": "fr" } ], "items": labels },
        "model": { "file": "t.model.json", "root": "Root" },
        "sources": [ { "_type_": "File", "id": "s", "format": "json", "file": "s.json",
            "target": "/" } ],
        "presentations": { "items": [ { "class": "Root", "form": { "elements": [
            { "_type_": "Field", "path": "items",
              "widget": { "_type_": "ContentWithForm",
                  "viewer": { "_type_": "ContentTable" } } } ] } } ] },
        "channels": [ { "id": "sel" } ],
        "window": { "content": { "_type_": "Split", "id": "sp", "direction": "horizontal",
            "children": [
                { "_type_": "View", "id": "arbre", "widget": { "_type_": "Tree", "data": "/",
                    "send": "sel" } },
                { "_type_": "View", "id": "proprietes",
                  "widget": { "_type_": "Form", "receive": ["sel"] } } ] } } });
    edit(&mut app);
    let dir = tempfile::tempdir().expect("temporary folder");
    for (name, content) in [
        ("app.json", app.to_string()),
        ("t.model.json", model.to_owned()),
        ("s.json", data.to_string()),
        ("x.svg", ortelia_service::test_apps::svg("red")),
    ] {
        std::fs::write(dir.path().join(name), content).expect("write");
    }
    // Everything is read at the opening: the folder can go.
    let mut state = AppState::open(&dir.path().join("app.json"));
    assert!(state.open_errors().is_empty(), "{:?}", state.open_errors());
    state.prepare();
    super::content::click_node(&mut state, 0);
    wide_driver(state)
}

/// Scenario "Longue table au-dessus d'une fiche": the table scrolls alone, and the form of the row
/// selected is in sight under it.
#[test]
fn form_under_a_long_table_in_sight() {
    let mut harness = items(100);
    let view = view(&harness, Role::Label);
    let table = form(&harness).get_by_role(Role::Table).rect();
    let share = table.height() / view.height();
    assert!((0.35..0.45).contains(&share), "{table:?} {view:?}");
    assert!(form(&harness).get_by_label(INVITE).rect().top() >= table.bottom());
    assert!(fields(&harness, "code").is_empty());

    select(&mut harness, 0);
    let parts = fields(&harness, "code");
    let texts: Vec<&str> = parts.iter().map(|(text, _)| text.as_str()).collect();
    assert_eq!(texts, ["P000"]);
    assert_eq!(form(&harness).get_by_role(Role::Table).rect(), table);
    assert!(parts[0].1.top() >= table.bottom() && view.contains_rect(parts[0].1));
    assert!(form(&harness).query_by_label(INVITE).is_none());

    select(&mut harness, 1);
    assert_eq!(fields(&harness, "code")[0].0, "P001");
}

/// Scenario "Place laissée libre": a click in the last row wholly in sight selects it, and the row
/// keeps its place.
#[test]
fn last_row_in_sight_selected() {
    let mut harness = items(100);
    let table =
        |harness: &Harness<'static, Recorder>| form(harness).get_by_role(Role::Table).rect();
    let full = table(&harness);
    let shown = names(&harness);
    let whole = shown.iter().rfind(|(_, rect)| full.contains_rect(*rect));
    let (name, rect) = whole.expect("a row").clone();
    let left = egui::pos2(rect.left() + 10.0, rect.center().y);
    harness.hover_at(left);
    harness.run();
    harness.drag_at(left);
    // Two frames of 0.25 s: a longer press is no longer a click.
    harness.run_steps(2);
    assert_eq!(table(&harness), full, "held while the button is down");
    harness.drop_at(left);
    harness.run_steps(12);
    assert_eq!(table(&harness), full);
    assert_eq!(names(&harness), shown);
    assert_eq!(fields(&harness, "name")[0].0, name);
}

/// The two lists of a part have each their name on their button that adds, which is also its
/// accessible name; the list of the parts, alone, has its label before it and a plain button.
#[test]
fn buttons_named_by_their_list() {
    let mut harness = items(1);
    select(&mut harness, 0);
    let button = |label| {
        form(&harness)
            .get_by_role_and_label(Role::Button, label)
            .rect()
    };
    let (bolts, nuts) = (button("+ bolts"), button("+ nuts"));
    assert!(bolts.bottom() <= nuts.top() && bolts.left() == nuts.left());
    assert!(button("Ajouter").top() >= nuts.bottom());

    form(&harness)
        .get_by_role_and_label(Role::Button, "+ nuts")
        .click();
    harness.run();
    let size = fields(&harness, "size");
    assert_eq!(size.len(), 1);
    let button = |label| {
        form(&harness)
            .get_by_role_and_label(Role::Button, label)
            .rect()
    };
    assert!(size[0].1.top() >= button("+ bolts").bottom() - 1.0);
    assert!(size[0].1.bottom() <= button("+ nuts").top() + 1.0);
}

/// Scenario "Fiche à droite": the table has the whole height and keeps its width, and the form is
/// beside its top.
#[test]
fn form_on_the_right() {
    let mut harness = items_with(100, |app| {
        app["presentations"]["items"][0]["form"]["elements"][0]["widget"]["side"] = json!("right");
    });
    let view = view(&harness, Role::Label);
    let table = form(&harness).get_by_role(Role::Table).rect();
    assert!(
        (view.bottom() - table.bottom()).abs() < 60.0,
        "{table:?} {view:?}"
    );
    let invite = form(&harness).get_by_label(INVITE).rect();
    assert!(invite.left() >= table.right() && invite.top() < table.center().y);

    select(&mut harness, 0);
    assert_eq!(form(&harness).get_by_role(Role::Table).rect(), table);
    let part = fields(&harness, "code")[0].1;
    assert!(
        part.left() >= table.right() && view.contains_rect(part),
        "{part:?} {table:?}"
    );
    assert!(part.top() - table.top() < 100.0, "{part:?} {table:?}");
}

/// Scenario "Table seule": nothing under the row selected, and the table keeps its height.
#[test]
fn table_without_form() {
    let mut harness = items_with(100, |app| {
        app["presentations"]["items"][0]["form"]["elements"][0]["widget"] =
            json!({ "_type_": "ContentTable" });
    });
    let table = form(&harness).get_by_role(Role::Table).rect();
    let first = fields(&harness, "name")[0].1;
    type_at(&mut harness, first, "");
    assert_eq!(form(&harness).get_by_role(Role::Table).rect(), table);
    assert!(fields(&harness, "code").is_empty());
    assert!(form(&harness).query_by_label(INVITE).is_none());
}
