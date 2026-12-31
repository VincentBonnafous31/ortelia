//! Tests of a colour field: its swatch, its palette and its other colours (specification
//! `color-field`), on a root with one attribute.

use egui::{Key, Popup, Role};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable};
use ortelia_presentation::{FormIntent, Intent};
use serde_json::{Value as Json, json};

use super::content::fields;
use super::row_form::opened_on;
use crate::tests::{Recorder, take_intents};

const MODEL: &str = r#"{ "formatVersion": "0.13", "packages": [ { "name": "p", "classes": [
    { "name": "Root", "attributes": [ { "name": "tint", "type": "String" } ] } ] } ] }"#;
const LABEL: &str = "#Root.tint#";

/// The form of a root of the tint `tint`; `editable`: that of its attribute.
fn tinted(tint: Option<&str>, editable: bool) -> Harness<'static, Recorder> {
    let data = tint.map_or(json!({}), |tint| json!({ "tint": tint }));
    opened_on(MODEL, &data, |app: &mut Json| {
        let root = &mut app["presentations"]["items"][0];
        root["features"] = json!([ { "path": "tint", "editable": editable } ]);
        root["form"]["elements"][0] =
            json!({ "_type_": "Field", "path": "tint", "widget": { "_type_": "ColorField" } });
    })
}

fn text(harness: &Harness<'_, Recorder>) -> String {
    fields(harness, LABEL)[0].0.clone()
}

fn click(harness: &mut Harness<'_, Recorder>, role: Role, label: &str) {
    harness.get_by_role_and_label(role, label).click();
    harness.run();
    harness.run();
}

fn open(harness: &mut Harness<'_, Recorder>) {
    click(harness, Role::Button, "Palette");
}

/// Clicks at `x` and `y`, from 0 to 1, of the widget `label` of the other colours.
fn click_in(harness: &mut Harness<'_, Recorder>, label: &str, x: f32, y: f32) {
    let place = harness
        .get_by_label(label)
        .rect()
        .shrink(0.01)
        .lerp_inside([x, y]);
    harness.hover_at(place);
    harness.run();
    harness.drag_at(place);
    harness.run();
    harness.drop_at(place);
    harness.run();
}

fn is_open(harness: &Harness<'_, Recorder>) -> bool {
    Popup::is_any_open(&harness.ctx)
}

/// The number of the changes of the form that the interface asked since the last call.
fn changes(harness: &mut Harness<'_, Recorder>) -> usize {
    let set = |intent: &&Intent| matches!(intent, Intent::Form { intent, .. } if matches!(intent, FormIntent::Set { .. }));
    take_intents(harness).iter().filter(set).count()
}

/// The numbers of the texts typed and of the fields left, asked since the last call; no other change.
fn kinds(harness: &mut Harness<'_, Recorder>) -> (usize, usize) {
    let (mut typed, mut left) = (0, 0);
    for intent in take_intents(harness) {
        if let Intent::Form { intent, .. } = intent {
            match intent {
                FormIntent::Type { .. } => typed += 1,
                FormIntent::Commit { .. } => left += 1,
                other => panic!("{other:?}"),
            }
        }
    }
    (typed, left)
}

/// Scenario "Couleur de la palette".
#[test]
fn color_of_the_palette() {
    let mut harness = tinted(None, true);
    open(&mut harness);
    assert!(is_open(&harness));
    let none = harness.get_by_role_and_label(Role::Button, "Aucune");
    assert!(none.accesskit_node().is_disabled());
    click(&mut harness, Role::RadioButton, "bleu");
    assert_eq!(text(&harness), "#2f7fd6");
    assert!(!is_open(&harness));

    // Opened again, it shows the colour chosen.
    open(&mut harness);
    let chosen: Vec<String> = (harness.query_all_by_role(Role::RadioButton))
        .filter(|node| {
            node.accesskit_node().toggled() == Some(egui::accesskit::Toggled::True)
                || node.accesskit_node().is_selected() == Some(true)
        })
        .filter_map(|node| node.accesskit_node().label())
        .collect();
    assert_eq!(chosen, ["bleu"]);
}

/// Scenario "Couleur retirée".
#[test]
fn color_removed() {
    let mut harness = tinted(Some("#ff0000"), true);
    open(&mut harness);
    click(&mut harness, Role::Button, "Aucune");
    assert_eq!(text(&harness), "");
    assert!(!is_open(&harness));
}

/// Scenario "Palette fermée sans choix".
#[test]
fn palette_closed_without_choice() {
    let mut harness = tinted(Some("#ff0000"), true);
    open(&mut harness);
    harness.key_press(Key::Escape);
    harness.run();
    harness.run();
    assert!(!is_open(&harness));
    assert_eq!(text(&harness), "#ff0000");
    assert_eq!(changes(&mut harness), 0);
}

/// Scenario "Champ non modifiable".
#[test]
fn field_not_editable() {
    let mut harness = tinted(Some("#ff0000"), false);
    let swatch = harness.get_by_role_and_label(Role::Button, "Palette");
    assert!(swatch.accesskit_node().is_disabled());
    let place = swatch.rect().center();
    harness.hover_at(place);
    harness.run();
    harness.drag_at(place);
    harness.drop_at(place);
    harness.run();
    assert!(!is_open(&harness));
    // Its text is greyed, not its colour.
    let red = egui::Color32::from_rgb(0xff, 0, 0);
    let shapes = harness.output().shapes.iter();
    let swatches = shapes.filter(|s| matches!(&s.shape, egui::Shape::Rect(r) if r.fill == red));
    assert_eq!(swatches.count(), 1);
}

/// Scenario "Teinte changée"; the other colours are folded again at the next opening.
#[test]
fn hue_changed() {
    let mut harness = tinted(Some("#ff0000"), true);
    open(&mut harness);
    assert!(harness.query_by_label("Teinte").is_none());
    click(&mut harness, Role::Button, "Autre couleur…");
    click_in(&mut harness, "Teinte", 0.5, 0.5);
    assert_eq!(text(&harness), "#00ffff");
    assert!(is_open(&harness));
    harness.key_press(Key::Escape);
    harness.run();
    harness.run();
    open(&mut harness);
    assert!(harness.query_by_label("Teinte").is_none());
}

/// Scenario "Teinte d'un champ vide".
#[test]
fn hue_of_an_empty_field() {
    for tint in [None, Some("#b32")] {
        let mut harness = tinted(tint, true);
        open(&mut harness);
        click(&mut harness, Role::Button, "Autre couleur…");
        click_in(&mut harness, "Teinte", 0.5, 0.5);
        assert_eq!(text(&harness), "#00ffff", "{tint:?}");
    }
}

/// Scenario "Curseur glissé": the form counts the change once, when the button is released, or when
/// the palette is closed before.
#[test]
fn change_counted_after_a_drag() {
    for released in [true, false] {
        let mut harness = tinted(Some("#ff0000"), true);
        open(&mut harness);
        click(&mut harness, Role::Button, "Autre couleur…");
        let bar = harness.get_by_label("Teinte").rect();
        take_intents(&mut harness);
        harness.hover_at(bar.lerp_inside([0.2, 0.5]));
        harness.run();
        harness.drag_at(bar.lerp_inside([0.2, 0.5]));
        harness.run();
        for x in [0.3, 0.4, 0.5] {
            harness.hover_at(bar.lerp_inside([x, 0.5]));
            harness.run();
        }
        assert_eq!(text(&harness), "#00ffff");
        assert_eq!(kinds(&mut harness), (4, 0));
        match released {
            true => harness.drop_at(bar.lerp_inside([0.5, 0.5])),
            false => harness.key_press(Key::Escape),
        }
        harness.run();
        harness.run();
        assert_eq!(kinds(&mut harness), (0, 1), "released: {released}");
        assert_eq!(text(&harness), "#00ffff");
    }
}

/// Scenario "Teinte gardée dans le noir".
#[test]
fn hue_kept_in_black() {
    let mut harness = tinted(Some("#0000ff"), true);
    open(&mut harness);
    click(&mut harness, Role::Button, "Autre couleur…");
    for (y, code) in [(1.0, "#000000"), (0.0, "#0000ff")] {
        click_in(&mut harness, "Saturation et luminosité", 1.0, y);
        assert_eq!(text(&harness), code);
    }
}
