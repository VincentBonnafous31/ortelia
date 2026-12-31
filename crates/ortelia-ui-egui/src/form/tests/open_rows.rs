//! Tests of a double click on a row of a content table whose rows open (specification
//! `form-contents`, requirement « Objet d'une ligne ouvert »).

use egui::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use ortelia_presentation::{FormIntent, Intent};
use serde_json::{Value as Json, json};

use super::form;
use super::row_form::opened_on;
use crate::tests::{Recorder, double_click, places_in, take_intents};

const MODEL: &str = r#"{ "formatVersion": "0.11", "packages": [ { "name": "p", "classes": [
    { "name": "Root", "references": [
        { "name": "themes", "type": "Theme", "upperBound": -1 },
        { "name": "notes", "type": "Note", "upperBound": -1, "ordered": false } ] },
    { "name": "Theme", "attributes": [
        { "name": "name", "type": "String", "identifier": true } ] },
    { "name": "Note", "attributes": [ { "name": "done", "type": "Boolean" } ], "references": [
        { "name": "about", "type": "Theme", "containment": false } ] } ] } ] }"#;

/// Two themes, each with its row: its name, a text, then a box.
fn notes(open_rows: bool) -> Harness<'static, Recorder> {
    let theme = |name: &str| json!({ "name": name });
    let note = |about: &str| json!({ "about": about, "done": false });
    let data = json!({ "themes": [theme("t1"), theme("t2")], "notes": [note("t1"), note("t2")] });
    opened_on(MODEL, &data, |app: &mut Json| {
        let table = json!({ "_type_": "ContentTable", "rowPer": "about", "openRows": open_rows });
        app["window"]["content"]["children"][1]["widget"]["send"] = json!("sel");
        app["presentations"]["items"][0]["form"]["elements"][0] =
            json!({ "_type_": "Field", "path": "notes", "widget": table });
    })
}

/// The place of the name of the first row, under the last header.
fn first_name(harness: &Harness<'_, Recorder>) -> egui::Pos2 {
    let table = form(harness).get_by_role(Role::Table);
    let boxes = places_in(&table, Role::CheckBox);
    let headers = places_in(&table, Role::ColumnHeader);
    let name = headers.iter().max_by(|a, b| a.left().total_cmp(&b.left()));
    egui::pos2(name.expect("two columns").center().x, boxes[0].center().y)
}

/// The number of rows that the interface asked to open since the last call.
fn opened(harness: &mut Harness<'_, Recorder>) -> usize {
    let intents = take_intents(harness);
    let open = |intent: &&Intent| {
        matches!(intent, Intent::Form { intent, .. }
            if matches!(intent, FormIntent::ContentOpen { .. }))
    };
    intents.iter().filter(open).count()
}

/// Scenario "Double-clic traduit en intention": on a text, then on a box, which takes two clicks.
#[test]
fn double_click_on_a_row() {
    let mut harness = notes(true);
    let boxes = places_in(&form(&harness).get_by_role(Role::Table), Role::CheckBox);
    assert_eq!(boxes.len(), 2);
    let name = first_name(&harness);
    opened(&mut harness);
    double_click(&mut harness, name);
    assert_eq!(opened(&mut harness), 1);
    double_click(&mut harness, boxes[1].center());
    assert_eq!(opened(&mut harness), 0);
}

/// Scenario "Table dont les lignes ne s'ouvrent pas".
#[test]
fn rows_that_do_not_open() {
    let mut harness = notes(false);
    let name = first_name(&harness);
    double_click(&mut harness, name);
    assert_eq!(opened(&mut harness), 0);
}
