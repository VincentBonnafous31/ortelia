//! Tests of the drawing of the units read in the data (specifications `units` and `unit-field`):
//! the label of a field, the list of the units, and the bounds of a filter.

use egui::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable};
use serde_json::{Value as Json, json};

use super::row_form::opened_on;
use crate::tests::Recorder;

const MODEL: &str = r#"{ "formatVersion": "0.12", "packages": [ { "name": "p", "classes": [
    { "name": "Root",
      "attributes": [ { "name": "unit", "type": "String" } ],
      "references": [ { "name": "main", "type": "Main" },
          { "name": "items", "type": "Item", "upperBound": -1 } ] },
    { "name": "Main", "attributes": [
        { "name": "size", "type": "Float", "unitFrom": { "of": "Root", "path": "unit" } } ] },
    { "name": "Item", "attributes": [ { "name": "unit", "type": "String" } ],
      "references": [ { "name": "parts", "type": "Part", "upperBound": -1 } ] },
    { "name": "Part", "attributes": [
        { "name": "size", "type": "Float", "unitFrom": { "of": "Item", "path": "unit" } } ] }
    ] } ] }"#;

/// The form of a root of the unit `degC`, and the table of the sizes of two items, of the units
/// `units`.
fn drawn(units: [&str; 2]) -> Harness<'static, Recorder> {
    let item = |unit: &str| json!({ "unit": unit, "parts": [ { "size": 20 } ] });
    let data = json!({ "unit": "degC", "main": { "size": 5 }, "items": units.map(item) });
    opened_on(MODEL, &data, |app: &mut Json| {
        app["presentations"]["items"] = json!([
            { "class": "Root", "form": { "elements": [
                { "_type_": "Field", "path": "unit", "widget": { "_type_": "UnitField" } },
                { "_type_": "Field", "path": "main", "widget": { "_type_": "ContentForm" } } ] } },
            { "class": "Part", "table": { "columnFilter": true } } ]);
        let views = app["window"]["content"]["children"].as_array_mut();
        views
            .expect("the views")
            .push(json!({ "_type_": "View", "id": "table",
            "widget": { "_type_": "Table", "data": "/items/parts" } }));
    })
}

fn click(harness: &mut Harness<'_, Recorder>, role: Role, label: &str) {
    harness.get_by_role_and_label(role, label).click();
    harness.run();
    harness.run();
}

/// Scenarios "Liste ouverte" and "Unité choisie": the quantities are titles, which are not chosen.
#[test]
fn unit_chosen_in_the_list() {
    let mut harness = drawn(["degC", "K"]);
    harness.get_by_label("#Main.size# (°C)");
    let list = harness.get_by_role_and_label(Role::ComboBox, "#Root.unit#");
    assert_eq!(list.value().as_deref(), Some("°C"));
    click(&mut harness, Role::ComboBox, "#Root.unit#");
    for title in ["Distance", "Température", "Vitesse"] {
        let title = harness.get_by_label(title);
        assert_eq!(title.accesskit_node().role(), Role::Label);
    }
    let top = |label: &str| harness.get_by_label(label).rect().top();
    assert!(top("Durée") > top("Température"));
    // The list is longer than its popup.
    harness.get_by_label("K").scroll_to_me();
    harness.run();
    click(&mut harness, Role::Button, "K");
    harness.get_by_label("#Main.size# (K)");
}

/// Scenarios "Grandeurs mêlées" and "Températures seules".
#[test]
fn bounds_with_their_unit() {
    const INVITATION: &str =
        "Plusieurs grandeurs : filtrez d'abord les lignes pour n'en garder qu'une.";
    let mut harness = drawn(["degC", "m/s"]);
    click(&mut harness, Role::Button, "Filtrer la colonne");
    harness.get_by_label(INVITATION);
    assert!(
        harness
            .query_by_role_and_label(Role::TextInput, "De")
            .is_none()
    );

    let mut harness = drawn(["degC", "K"]);
    click(&mut harness, Role::Button, "Filtrer la colonne");
    assert!(harness.query_by_label(INVITATION).is_none());
    let symbols: Vec<_> = harness.query_all_by_label("°C").collect();
    assert_eq!(symbols.len(), 2, "one after each bound");
    let fields = harness.query_all_by_role(Role::TextInput);
    let right = fields.map(|field| field.rect().right()).fold(0.0, f32::max);
    assert!(symbols.iter().all(|symbol| symbol.rect().left() >= right));
}
