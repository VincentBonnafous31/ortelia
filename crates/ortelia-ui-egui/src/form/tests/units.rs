//! Tests of the drawing of the units read in the data (specifications `units` and `unit-field`):
//! the label of a field, the list of the units, and the bounds of a filter.

use egui::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable};
use serde_json::{Value as Json, json};

use super::content::type_at;
use super::row_form::opened_on;
use crate::tests::Recorder;

const MODEL: &str = r#"{ "formatVersion": "0.14", "packages": [ { "name": "p", "classes": [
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

/// The form of a root whose altitude, in the unit of the model `m`, has the options `options`.
fn altitude(options: &Json) -> Harness<'static, Recorder> {
    let model = MODEL.replace(
        r#"{ "name": "unit", "type": "String" } ],
      "references": [ { "name": "main""#,
        r#"{ "name": "unit", "type": "String" }, { "name": "altitude", "type": "Int", "unit": "m" } ],
      "references": [ { "name": "main""#,
    );
    assert_ne!(model, MODEL);
    let mut widget = options.clone();
    widget["_type_"] = json!("NumberField");
    opened_on(&model, &json!({ "altitude": 1234 }), |app| {
        app["presentations"]["items"][0]["form"]["elements"] =
            json!([ { "_type_": "Field", "path": "altitude", "widget": widget } ]);
    })
}

const ALTITUDE: &str = "#Root.altitude#";

fn text(harness: &Harness<'_, Recorder>) -> Option<String> {
    harness
        .get_by_role_and_label(Role::TextInput, ALTITUDE)
        .value()
}

/// Scenario "Unité après la valeur": on its line, on the right.
#[test]
fn unit_after_the_field() {
    let harness = altitude(&json!({ "unitPlace": "after" }));
    let field = harness.get_by_role_and_label(Role::TextInput, ALTITUDE);
    let unit = harness.get_by_label("m");
    assert_eq!(unit.accesskit_node().role(), Role::Label);
    assert!(unit.rect().left() >= field.rect().right());
    assert!((unit.rect().center().y - field.rect().center().y).abs() < 1.0);
}

/// Scenarios "Un seul champ change" and "Retour à l'unité par défaut", in the list; choosing a unit
/// moves nothing.
#[test]
fn unit_chosen_after_the_field() {
    let mut harness = altitude(&json!({ "unitPlace": "list" }));
    let list = |harness: &Harness<'_, Recorder>| {
        let list = harness.get_by_role_and_label(Role::ComboBox, "Unité");
        (list.value(), list.rect())
    };
    let (symbol, place) = list(&harness);
    assert_eq!(symbol.as_deref(), Some("m"));
    assert_eq!(text(&harness).as_deref(), Some("1234"));
    click(&mut harness, Role::ComboBox, "Unité");
    click(&mut harness, Role::Button, "km");
    assert_eq!(list(&harness), (Some("km".to_owned()), place));
    assert_eq!(text(&harness).as_deref(), Some("1,234"));
    click(&mut harness, Role::ComboBox, "Unité");
    click(&mut harness, Role::Button, "Unité par défaut");
    assert_eq!(text(&harness).as_deref(), Some("1234"));
}

/// Scenario "Entrer et sortir": the complete number while the field has the focus.
#[test]
fn complete_number_with_the_focus() {
    let mut harness = altitude(&json!({ "unit": "km", "decimals": 2 }));
    let label = "#Root.altitude# (km)";
    let text = |harness: &Harness<'_, Recorder>| {
        let field = harness.get_by_role_and_label(Role::TextInput, label);
        field.value()
    };
    assert_eq!(text(&harness).as_deref(), Some("1,23"));
    (harness.get_by_role_and_label(Role::TextInput, label)).focus();
    harness.run();
    harness.run();
    assert_eq!(text(&harness).as_deref(), Some("1,234"));
    harness.key_press(egui::Key::Tab);
    harness.run();
    harness.run();
    assert_eq!(text(&harness).as_deref(), Some("1,23"));
}

/// Scenario "Valeur convertie et arrondie": in a tooltip.
#[test]
fn number_of_the_model_under_the_pointer() {
    let mut harness = altitude(&json!({ "unit": "km", "decimals": 2 }));
    (harness.get_by_role_and_label(Role::TextInput, "#Root.altitude# (km)")).hover();
    harness.run_steps(60);
    harness.get_by_label("1,234 km (1234 m)");
}

/// Scenario "Latitude et longitude" (`form-view`): both fields and both lists change, and Ctrl+Z
/// does not give back a number in degrees in the field that was typed before.
#[test]
fn coordinates_changed_together() {
    let model = MODEL.replace(
        r#""classes": [
    { "name": "Root",
      "attributes": [ "#,
        r#""dataTypes": [
        { "name": "Lat", "baseType": "Float", "unit": "deg", "coordinate": "latitude" },
        { "name": "Lon", "baseType": "Float", "unit": "deg", "coordinate": "longitude" } ],
    "classes": [
    { "name": "Root",
      "attributes": [ { "name": "lat", "type": "Lat" }, { "name": "lon", "type": "Lon" }, "#,
    );
    assert_ne!(model, MODEL);
    let data = json!({ "lat": 48.4442, "lon": -4.4122 });
    let mut harness = opened_on(&model, &data, |app| {
        let field = |path: &str| {
            json!({ "_type_": "Field", "path": path,
                "widget": { "_type_": "NumberField", "unitPlace": "list" } })
        };
        app["presentations"]["items"][0]["form"]["elements"] = json!([field("lat"), field("lon")]);
    });
    let text = |harness: &Harness<'_, Recorder>, label: &str| {
        let field = harness.get_by_role_and_label(Role::TextInput, label);
        field.value().unwrap_or_default()
    };
    let lists = |harness: &Harness<'_, Recorder>| -> Vec<String> {
        let lists = harness.query_all_by_role_and_label(Role::ComboBox, "Unité");
        lists.filter_map(|list| list.value()).collect()
    };
    assert_eq!(lists(&harness), ["°", "°"]);
    let place = (harness.get_by_role_and_label(Role::TextInput, "#Root.lat#")).rect();
    type_at(&mut harness, place, "");
    harness.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    harness.run();
    type_at_cursor(&mut harness, "45,5");
    let longitude = harness
        .query_all_by_role_and_label(Role::ComboBox, "Unité")
        .last();
    longitude.expect("a list").click();
    harness.run();
    harness.run();
    click(&mut harness, Role::Button, "DMS");
    assert_eq!(lists(&harness), ["DMS", "DMS"]);
    assert_eq!(text(&harness, "#Root.lat#"), "45°30'00\" N");
    assert_eq!(text(&harness, "#Root.lon#"), "4°24'43,92\" W");
    let place = (harness.get_by_role_and_label(Role::TextInput, "#Root.lat#")).rect();
    type_at(&mut harness, place, "");
    harness.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    harness.run();
    assert_eq!(text(&harness, "#Root.lat#"), "45°30'00\" N");
}

fn type_at_cursor(harness: &mut Harness<'_, Recorder>, text: &str) {
    harness.event(egui::Event::Text(text.to_owned()));
    harness.run();
}

/// Ctrl+Z after another unit was chosen: it never gives back a number of the former unit.
#[test]
fn undo_after_a_choice_of_unit() {
    let mut harness = altitude(&json!({ "unitPlace": "list" }));
    let field = |harness: &Harness<'_, Recorder>| {
        harness
            .get_by_role_and_label(Role::TextInput, ALTITUDE)
            .rect()
    };
    let place = field(&harness);
    type_at(&mut harness, place, "");
    harness.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    harness.run();
    type_at_cursor(&mut harness, "1300");
    assert_eq!(text(&harness).as_deref(), Some("1300"));
    click(&mut harness, Role::ComboBox, "Unité");
    click(&mut harness, Role::Button, "km");
    assert_eq!(text(&harness).as_deref(), Some("1,3"));
    let place = field(&harness);
    type_at(&mut harness, place, "");
    harness.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    harness.run();
    assert_eq!(text(&harness).as_deref(), Some("1,3"));
}
