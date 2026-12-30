//! Tests of the look of the rows (specifications `table-view`, requirements « Hauteur des lignes »,
//! « Texte d'une cellule sur plusieurs lignes » and « Fond alterné », and `tree-view`), by the
//! shapes painted, on the directory whose window is the table of its persons.

use std::sync::Arc;

use egui::{Align, Color32, Galley, Rect, Shape, Theme};
use egui_kittest::kittest::Queryable as _;
use egui_kittest::{Harness, HarnessBuilder};
use ortelia_presentation::AppState;
use serde_json::{Value as Json, json};

use crate::cell_style::tests::{drawn, middle, painted, shapes};
use crate::look::{STRIPE_DARK, STRIPE_LIGHT};
use crate::tests::table_icon::app_with_table;
use crate::tests::{
    Recorder, WINDOW, assert_near, directory, directory_with, dispatcher_of, test_file,
};

/// The width of the column of the names, 120 in `app.json`.
const WIDTH: f32 = 120.0;

/// The persons by name, in a table that declares `options`; the first person of the file has the
/// name `name`, if there is one.
fn persons(options: &Json, name: Option<&str>) -> AppState {
    let mut table = json!({ "sort": [ { "path": "nom" } ],
        "columns": [ { "path": "nom", "width": 120 }, { "path": "prenom" } ] });
    for (key, value) in options.as_object().expect("options") {
        table[key] = value.clone();
    }
    let mut persons: Json =
        serde_json::from_str(&test_file("annuaire/personnes.json")).expect("JSON");
    if let Some(name) = name {
        persons[0]["nom"] = json!(name);
    }
    let mut state = directory_with(&app_with_table(table).to_string(), &persons.to_string());
    assert!(state.open_errors().is_empty(), "{:?}", state.open_errors());
    state.prepare();
    state
}

/// Scenario "Quatre hauteurs".
#[test]
fn four_heights() {
    for (height, points) in [
        ("compact", 16.0),
        ("normal", 20.0),
        ("medium", 28.0),
        ("large", 36.0),
    ] {
        let harness = drawn(persons(&json!({ "rowHeight": height }), None));
        let pitch = middle(&harness, "Dupont") - middle(&harness, "Bernard");
        let gap = harness.ctx.global_style().spacing.item_spacing.y;
        assert_near(pitch - gap, points);
    }
}

/// The only text painted whose whole value is `text`, and where.
fn text_painted(harness: &Harness<'_, Recorder>, text: &str) -> (Rect, Arc<Galley>) {
    let mut found = shapes(harness)
        .into_iter()
        .filter_map(|(_, shape)| match shape {
            Shape::Text(shape) if shape.galley.text() == text => Some((
                shape.galley.rect.translate(shape.pos.to_vec2()),
                shape.galley,
            )),
            _ => None,
        });
    let first = found.next().expect("the text");
    assert!(found.next().is_none(), "painted twice");
    first
}

/// The text `word` repeated until it is wider than the column `times` times.
fn wide(harness: &Harness<'_, Recorder>, times: f32) -> String {
    let width = text_painted(harness, "Dupont").0.width() + 4.0;
    // Below 100: exact.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let count = (times * WIDTH / width).ceil() as usize;
    vec!["Dupont"; count].join(" ")
}

/// Scenarios "Commentaire dans une grande ligne", "Texte plus long que deux lignes" and "Ligne
/// normale".
#[test]
fn text_on_two_lines() {
    let short = drawn(persons(&json!({}), None));
    for (height, times, lines, cut) in [
        ("large", 1.5, 2, false),
        ("large", 5.0, 2, true),
        ("medium", 1.5, 1, true),
        ("normal", 1.5, 1, true),
        ("compact", 1.5, 1, true),
    ] {
        let name = wide(&short, times);
        let harness = drawn(persons(&json!({ "rowHeight": height }), Some(&name)));
        let (place, galley) = text_painted(&harness, &name);
        assert_eq!(
            (galley.rows.len(), galley.elided),
            (lines, cut),
            "{height}, {times}"
        );
        // Centred in the height of its row.
        let row = middle(&harness, &name);
        assert!((place.center().y - row).abs() < 2.0, "{place:?}, {row}");
        assert!(place.width() <= WIDTH, "{place:?}");
    }
}

/// Scenario "Contenu d'une ligne serrée": a text, an icon and a check box are whole and in the
/// middle of the lowest row.
#[test]
fn content_of_a_compact_row() {
    let columns = json!([ { "path": "nom", "width": 120 }, { "path": "contact_autorise" } ]);
    let options = json!({ "rowHeight": "compact", "objectIcon": true, "columns": columns });
    let harness = drawn(persons(&options, None));
    let stripe = harness.ctx.global_style().visuals.faint_bg_color;
    // The third row, tinted: the space above the first one is cut.
    let band = painted(&harness, stripe, middle(&harness, "Durand"))[0];
    let gap = harness.ctx.global_style().spacing.item_spacing.y;
    assert_near(band.height(), 16.0 + gap);
    let text = text_painted(&harness, "Durand").0;
    assert!(text.height() <= 16.0, "{text:?}");
    let inside = |rects: Vec<Rect>| {
        let found = (rects.into_iter()).find(|rect| band.y_range().contains(rect.center().y));
        found.expect("in the row")
    };
    let rects = |role| {
        harness
            .query_all_by_role(role)
            .map(|node| node.rect())
            .collect()
    };
    for part in [
        text,
        inside(rects(egui::Role::CheckBox)),
        inside(rects(egui::Role::Image)),
    ] {
        assert!(
            (part.center().y - band.center().y).abs() <= 0.6,
            "{part:?}, {band:?}"
        );
    }
}

/// Scenario "Texte aligné à droite"; the same in the centre.
#[test]
fn text_aligned() {
    let name = wide(&drawn(persons(&json!({}), None)), 1.5);
    for (align, halign) in [("right", Align::Max), ("center", Align::Center)] {
        let columns = json!([ { "path": "nom", "width": 120, "align": align } ]);
        let options = json!({ "rowHeight": "large", "columns": columns });
        let harness = drawn(persons(&options, Some(&name)));
        let galley = text_painted(&harness, &name).1;
        assert_eq!((galley.rows.len(), galley.job.halign), (2, halign));
        let edge = |row: &egui::epaint::text::PlacedRow| match halign {
            Align::Max => row.rect().right(),
            _ => row.rect().center().x,
        };
        assert_near(edge(&galley.rows[0]), edge(&galley.rows[1]));
        // With the short names of the other rows.
        let other = text_painted(&harness, "Bernard").0;
        let long = text_painted(&harness, &name).0;
        match halign {
            Align::Max => assert_near(other.right(), long.right()),
            _ => assert_near(other.center().x, long.center().x),
        }
    }
}

/// The names of the persons, in their order.
const NAMES: [&str; 10] = [
    "Bernard", "Dupont", "Durand", "Garcia", "Lefebvre", "Martin", "Moreau", "Petit", "Richard",
    "Robert",
];

/// The rows that have the background `color`, by the number of cells that have it.
fn stripes(harness: &Harness<'_, Recorder>, color: Color32) -> [usize; 10] {
    NAMES.map(|name| painted(harness, color, middle(harness, name)).len())
}

fn in_theme(theme: Theme, state: AppState) -> Harness<'static, Recorder> {
    let builder = HarnessBuilder::default()
        .with_size(WINDOW)
        .with_theme(theme);
    let mut harness = dispatcher_of(builder, state);
    harness.run();
    harness
}

/// Scenarios "Une ligne sur deux" and "Table sans fond alterné".
#[test]
fn one_row_out_of_two() {
    for (theme, stripe) in [(Theme::Light, STRIPE_LIGHT), (Theme::Dark, STRIPE_DARK)] {
        let harness = in_theme(theme, persons(&json!({}), None));
        assert_eq!(stripes(&harness, stripe), [2, 0, 2, 0, 2, 0, 2, 0, 2, 0]);
        let window = harness.ctx.global_style().visuals.panel_fill;
        assert!(window.r().abs_diff(stripe.r()) >= 8, "{window:?}");
        // An unchecked box has no border: it is seen by its background alone, half as much when it
        // cannot be changed.
        let unchecked = harness.ctx.global_style().visuals.widgets.inactive.bg_fill;
        assert!(unchecked.r().abs_diff(stripe.r()) >= 20, "{unchecked:?}");

        let plain = in_theme(theme, persons(&json!({ "striped": false }), None));
        assert_eq!(stripes(&plain, stripe), [0; 10]);
    }
}

/// The first frame has the tint too: nothing asks for a second one.
#[test]
fn first_frame() {
    let builder = HarnessBuilder::default().with_size(WINDOW);
    let harness = dispatcher_of(builder.with_max_steps(1), persons(&json!({}), None));
    let stripe = harness.ctx.global_style().visuals.faint_bg_color;
    assert!([STRIPE_LIGHT, STRIPE_DARK].contains(&stripe), "{stripe:?}");
    assert_eq!(stripes(&harness, stripe)[0], 2);
}

/// Scenario "Arbre de l'annuaire" (`tree-view`): the rows of the directory of `test-data`, at the
/// left of its window.
#[test]
fn rows_of_a_tree() {
    let mut state = directory();
    state.prepare();
    let harness = in_theme(Theme::Light, state);
    let tree = harness.get_by_role(egui::Role::Tree);
    let rows: Vec<Rect> = (tree.query_all_by_role(egui::Role::Label))
        .map(|row| row.rect())
        .collect();
    let tinted = |row: &Rect| {
        let bands = painted(&harness, STRIPE_LIGHT, row.center().y);
        bands.iter().any(|band| band.contains(row.center()))
    };
    let rows: Vec<bool> = rows[..6].iter().map(tinted).collect();
    assert_eq!(rows, [true, false, true, false, true, false]);
}
