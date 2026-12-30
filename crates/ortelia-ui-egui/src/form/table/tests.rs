//! Tests of the module `table`.

use egui::{FontFamily, FontId, RichText};
use egui_kittest::Harness;
use ortelia_presentation::{AppState, ViewRef};
use serde_json::{Value, json};

use super::*;
use crate::cell_style::bold_family;
use crate::cell_style::tests::{form_of, styled_app};
use crate::tests::{assert_near, presentation_of};

/// The width of the column of the notes in the tests of the height.
const NOTES: f32 = 220.0;

/// The persons in a table of a form, with their names and their notes, in the style `style`.
fn persons_in(style: Option<&str>) -> AppState {
    let mut app = styled_app();
    let person = presentation_of(&mut app, "Personne");
    // A section left empty is an error: none without style.
    person["style"] = style.map_or(Value::Null, |style| json!({ "default": style }));
    person["table"] = json!({ "columns": [ { "path": "nom" }, { "path": "notes" } ] });
    // Longer than the least width of a field.
    let persons = json!([ { "nom": "Dupont de la Rochefoucauld",
        "notes": "Préfère être contacté le soir, par téléphone. ".repeat(6) } ]);
    form_of(app, &persons.to_string())
}

/// What `measure` gives of the table of the form of `state`, in `ui`, under the same identifier for
/// every state.
fn with_table<R>(
    ui: &mut egui::Ui,
    state: &AppState,
    measure: impl FnOnce(&mut egui::Ui, Table<'_>) -> R,
) -> R {
    let Some(ViewRef::Form(form)) = state.view("proprietes") else {
        panic!("the form view");
    };
    let cells = &form.form().expect("a form").cells;
    let cell = (cells.iter()).find_map(|cell| match cell {
        FormCell::Content(cell) => Some(cell),
        _ => None,
    });
    let cell = cell.expect("a content");
    let rows = form.table_rows(cell);
    let table = Table {
        id: egui::Id::unique("a table"),
        form,
        cell,
        columns: form.content_columns(cell).expect("a table"),
        rows: &rows,
    };
    measure(ui, table)
}

/// The size of the largest text of the column at `place` of `table`, written in `family` and
/// wrapped in the width `room`.
fn largest(
    ui: &egui::Ui,
    table: Table<'_>,
    place: usize,
    family: &FontFamily,
    room: f32,
) -> egui::Vec2 {
    let size = TextStyle::Body.resolve(ui.style()).size;
    let sizes = table.rows.iter().filter_map(|row| {
        let shown = (table.form).table_cell(table.cell, row, &table.columns[place])?;
        let FormCell::Widget(field) = shown.cell else {
            return None;
        };
        let FieldValue::Text(text) = shown.form.value(field) else {
            return None;
        };
        let text = RichText::new(text).font(FontId::new(size, family.clone()));
        let text = egui::WidgetText::from(text);
        let galley = text.into_galley(ui, Some(TextWrapMode::Wrap), room, TextStyle::Body);
        Some(galley.size())
    });
    sizes.fold(egui::Vec2::ZERO, egui::Vec2::max)
}

/// Scenario "Texte large dans un formulaire": a column and the rows leave to a text the room that it
/// takes in the font of its style, and not in that of the table.
#[test]
fn texts_measured_in_their_font() {
    let states = [
        (persons_in(None), FontFamily::Proportional),
        (persons_in(Some("gras")), bold_family()),
        (persons_in(Some("chasse")), FontFamily::Monospace),
    ];
    let mut measured = Vec::new();
    let mut harness = Harness::new_ui(|ui| {
        cell_style::install_font(ui.ctx());
        measured = (states.iter())
            .map(|(state, family)| {
                with_table(ui, state, |ui, table| {
                    let margins =
                        2.0 * (ui.spacing().button_padding + egui::Vec2::splat(CELL_MARGIN));
                    let name = largest(ui, table, 0, family, f32::INFINITY).x;
                    let note = largest(ui, table, 1, family, NOTES - margins.x).y;
                    let styles = &mut table.form.row_styles(table.cell);
                    let height = table.row_height(ui, &[NOTES, NOTES], styles) - margins.y;
                    (table.measured(ui, styles).0[0] - name, name, height, note)
                })
            })
            .collect();
    });
    harness.run();
    drop(harness);
    let [plain, bold, fixed] = measured.as_slice() else {
        panic!("{measured:?}");
    };
    assert!(plain.1 < bold.1 && bold.1 < fixed.1, "{measured:?}");
    assert!(plain.3 < fixed.3, "{measured:?}");
    for (around, _, height, note) in [bold, fixed] {
        assert_near(*around, plain.0);
        assert_near(*height, *note);
    }
}

/// A style changed in design mode: the application is built again, and the columns measured again
/// for the same object.
#[test]
fn columns_measured_again_after_a_change_of_style() {
    let states = [persons_in(None), persons_in(Some("chasse"))];
    let mut measured = Vec::new();
    let mut harness = Harness::new_ui(|ui| {
        cell_style::install_font(ui.ctx());
        let again = |ui: &mut egui::Ui, state| {
            with_table(ui, state, |ui, table| {
                let styles = &mut table.form.row_styles(table.cell);
                table.column_widths(ui, styles).1
            })
        };
        let [before, after] = &states;
        measured = vec![again(ui, before), again(ui, before), again(ui, after)];
    });
    harness.run();
    drop(harness);
    assert_eq!(measured, [true, false, true]);
}

/// Scenario "Colonnes dans la largeur".
#[test]
fn widths_fitted_to_the_width_available() {
    let (natural, least) = ([300.0, 100.0, 200.0], [80.0, 100.0, 60.0]);
    // Enough room, up to the limit of a column.
    assert_eq!(fit(&natural, &least, 600.0), natural);
    assert_eq!(fit(&natural, &least, 5000.0), [WIDE; 3]);
    let widened = fit(&natural, &least, 800.0);
    assert!((widened.iter().sum::<f32>() - 800.0).abs() < 0.01);
    // Each one narrowed in proportion of what it can give, never below its least width.
    let narrowed = fit(&natural, &least, 420.0);
    assert!((narrowed.iter().sum::<f32>() - 420.0).abs() < 0.01);
    assert_eq!(narrowed[1], 100.0);
    assert!(narrowed[0] < 300.0 && narrowed[2] < 200.0);
    assert_eq!(fit(&natural, &least, 10.0), least);
    // A column wider than the limit, by the user, is not narrowed when there is room.
    assert_eq!(fit(&[500.0], &[80.0], 900.0), [500.0]);
}
