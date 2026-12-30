//! Tests of the drawing of the form of the row selected of a content in a table (specification
//! `form-contents`, requirement « Place de la fiche »): under the table, or on its right.

use egui::Role;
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
    let mut app = json!({ "formatVersion": "0.57", "id": "t", "name": "T", "icons": {}, "styles": {}, "actions": {},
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
    let item = |i: usize| json!({ "name": format!("I{i:03}"), "parts": [ { "code": format!("P{i:03}") } ] });
    let data = json!({ "items": (0..count).map(item).collect::<Json>() });
    let dir = tempfile::tempdir().expect("temporary folder");
    for (name, content) in [
        ("app.json", app.to_string()),
        ("t.model.json", MODEL.to_owned()),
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

/// Scenarios "Longue table au-dessus d'une fiche" and "Place laissée libre": the table fills the view
/// and scrolls alone, and gives way to the form of the row selected, both in sight.
#[test]
fn form_under_a_long_table_in_sight() {
    let mut harness = items(100);
    let view = view(&harness, Role::Label);
    let table = form(&harness).get_by_role(Role::Table).rect();
    let gap = view.bottom() - table.bottom();
    assert!((0.0..60.0).contains(&gap), "{table:?} {view:?}");
    assert!(form(&harness).get_by_label(INVITE).rect().top() >= table.bottom());
    assert!(fields(&harness, "code").is_empty());

    let first = fields(&harness, "name")[0].1;
    type_at(&mut harness, first, "");
    let parts = fields(&harness, "code");
    let texts: Vec<&str> = parts.iter().map(|(text, _)| text.as_str()).collect();
    assert_eq!(texts, ["P000"]);
    let bottom = form(&harness).get_by_role(Role::Table).rect().bottom();
    assert!(parts[0].1.top() >= bottom && view.contains_rect(parts[0].1));
    // The form did not scroll.
    let top = form(&harness).get_by_role(Role::Table).rect().top();
    assert_eq!(top, table.top());
    assert!(form(&harness).query_by_label(INVITE).is_none());

    let second = fields(&harness, "name")[1].1;
    type_at(&mut harness, second, "");
    assert_eq!(fields(&harness, "code")[0].0, "P001");
}

/// Scenario "Place laissée libre": a click in the last row wholly in sight, which the form then
/// covers, starts the typing there, and the row stays in sight.
#[test]
fn last_row_in_sight_selected() {
    let mut harness = items(100);
    let table =
        |harness: &Harness<'static, Recorder>| form(harness).get_by_role(Role::Table).rect();
    let full = table(&harness);
    let shown = fields(&harness, "name");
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
    harness.event(egui::Event::Text("x".to_owned()));
    harness.run_steps(12);
    let area = table(&harness);
    assert!(area.bottom() < full.bottom(), "{area:?} {full:?}");
    let shown = fields(&harness, "name");
    let typed = shown.iter().find(|(text, _)| text.len() == 5);
    let (text, rect) = typed.unwrap_or_else(|| panic!("{name} not typed in: {shown:?}"));
    assert_eq!(text.replace('x', ""), name);
    assert!(area.expand(1.0).contains_rect(*rect), "{area:?} {rect:?}");
}

/// A short table keeps the height of its rows, the form right under it.
#[test]
fn form_right_under_a_short_table() {
    let mut harness = items(2);
    let last = fields(&harness, "name")[1].1;
    type_at(&mut harness, last, "");
    let table = form(&harness).get_by_role(Role::Table).rect();
    let part = fields(&harness, "code")[0].1;
    assert!(
        part.top() - table.bottom() < part.height(),
        "{table:?} {part:?}"
    );
}

/// The two lists of a part have each their name on their button that adds, which is also its
/// accessible name; the list of the parts, alone, has its label before it and a plain button.
#[test]
fn buttons_named_by_their_list() {
    let mut harness = items(1);
    let place = fields(&harness, "name")[0].1;
    type_at(&mut harness, place, "");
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

/// Scenario "Fiche à droite": the table keeps the whole height, and the form is beside its top.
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

    let first = fields(&harness, "name")[0].1;
    type_at(&mut harness, first, "");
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
