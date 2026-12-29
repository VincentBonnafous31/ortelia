//! Tests of the drawing of a content in the form of its object (widget `ContentForm`,
//! specification `form-contents`), without a screen: the box that creates and removes it, the
//! list of its classes, and its fields in the frame.

use egui::Role;
use egui::accesskit::Toggled;
use egui_kittest::kittest::{NodeT as _, Queryable};
use egui_kittest::{Harness, Node};
use ortelia_presentation::{ContentCell, FormCell, FormRef, ViewRef};
use serde_json::{Value as Json, json};

use super::row_form::items_with;
use super::{is_enabled, take_intents, widget};
use crate::tests::Recorder;

fn field(path: &str) -> Json {
    json!({ "_type_": "Field", "path": path })
}

/// The root shown, its contents `paths` each in the form of their object, then its items in a
/// table.
fn root_with(paths: &[&str], read_only: bool) -> Harness<'static, Recorder> {
    items_with(3, |app| {
        let contained = |path: &&str| json!({ "_type_": "Field", "path": path, "widget": { "_type_": "ContentForm" } });
        let mut elements: Vec<Json> = paths.iter().map(contained).collect();
        let table = || json!({ "_type_": "ContentTable" });
        elements.push(json!({ "_type_": "Field", "path": "items", "widget": table() }));
        app["presentations"]["items"][0]["form"]["elements"] = elements.into();
        app["presentations"]["items"]
            .as_array_mut()
            .expect("list")
            .push(json!({ "class": "Item",
            "form": { "elements": [ field("name"),
                { "_type_": "Field", "path": "parts", "widget": table() } ] } }));
        if read_only {
            app["sources"][0]["readOnly"] = json!(true);
        }
    })
}

fn shown<'a>(harness: &'a Harness<'_, Recorder>) -> FormRef<'a> {
    let Some(ViewRef::Form(form)) = harness.state().state.view("proprietes") else {
        panic!("no form")
    };
    form
}

/// The first content of the form.
fn first_content<'a>(harness: &'a Harness<'_, Recorder>) -> &'a ContentCell {
    let grid = shown(harness).form().expect("a form");
    (grid.cells.iter())
        .find_map(|cell| match cell {
            FormCell::Content(content) => Some(content),
            _ => None,
        })
        .expect("a content")
}

fn is_checked(node: &Node<'_>) -> bool {
    node.accesskit_node().toggled() == Some(Toggled::True)
}

/// Scenario "Clic sur la case": the intent that creates the object, and nothing else; then its
/// form in the frame, under the box, and the box unchecked takes it away.
#[test]
fn click_on_the_box() {
    let mut harness = root_with(&["main"], false);
    let alone = widget(&harness, Role::CheckBox, "main").rect();
    assert!(!is_checked(&widget(&harness, Role::CheckBox, "main")));
    take_intents(&mut harness);
    let expected = shown(&harness).content_form(first_content(&harness)).toggle;
    widget(&harness, Role::CheckBox, "main").click();
    harness.run();
    assert_eq!(Some(take_intents(&mut harness)), expected.map(|i| vec![i]));

    let check = widget(&harness, Role::CheckBox, "main");
    assert!(is_checked(&check));
    // It did not move: its frame grows under it.
    assert_eq!(check.rect(), alone);
    let table = widget(&harness, Role::Table, "parts").rect();
    let name = super::form(&harness)
        .query_all_by_label("name")
        .filter(|node| node.accesskit_node().role() == Role::TextInput)
        .map(|node| node.rect())
        .min_by(|a, b| a.top().total_cmp(&b.top()))
        .expect("the name");
    assert!(name.top() >= alone.bottom() && table.top() >= name.bottom());
    // The table of the items, after it, is under the frame.
    let items = widget(&harness, Role::Table, "items").rect();
    assert!(items.top() >= table.bottom(), "{items:?} {table:?}");

    widget(&harness, Role::CheckBox, "main").click();
    harness.run();
    assert!(!is_checked(&widget(&harness, Role::CheckBox, "main")));
    assert!(super::form(&harness).query_by_label("parts").is_none());
}

/// A box of a source in read-only mode is disabled.
#[test]
fn box_disabled() {
    let mut harness = root_with(&["main"], true);
    let check = widget(&harness, Role::CheckBox, "main");
    assert!(!is_enabled(&check));
    check.click();
    take_intents(&mut harness);
    harness.run();
    assert_eq!(take_intents(&mut harness), []);
}

/// Scenario "Autre classe", in the interface: the list of the classes instead of the box.
#[test]
fn list_of_the_classes() {
    let mut harness = root_with(&["shape"], false);
    assert!(
        super::form(&harness)
            .query_by_role(Role::CheckBox)
            .is_none()
    );
    super::form(&harness).get_by_label("shape");
    for (class, attribute, other) in [("Circle", "radius", "side"), ("Square", "side", "radius")] {
        widget(&harness, Role::ComboBox, "Classe").click();
        harness.run();
        harness.get_by_label(class).click();
        harness.run();
        let label = |name: &str| format!("#{class}.{name}#");
        let form = super::form(&harness);
        assert!(form.query_by_label(&label(attribute)).is_some(), "{class}");
        assert!(form.query_by_label(&label(other)).is_none(), "{class}");
    }
}
