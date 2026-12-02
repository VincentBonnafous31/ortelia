//! Tests of the values shown by a text (specification `class-presentations`, and the texts of
//! the values described of `labels`): in the cells of the table, sorted and filtered, in the
//! current language, and the missing texts. On copies of the annuaire in temporary folders; the
//! fields of the form are tested with the edition (`form/tests/editing.rs`), the labels of the
//! objects with them (`object_label/tests.rs`).

use ortelia_config::ConfigWarning;
use serde_json::json;
use tempfile::TempDir;

use super::*;
use crate::test_support::{
    capture_log, describe_children, directory_edited, lock_log_tests, open_dir, presentation_of,
    row_of, table,
};

const TABLE: &str = "personnes";

/// A copy of the annuaire whose `nombre_enfants` is described, opened and prepared.
fn open_described() -> (TempDir, AppState) {
    let dir = directory_edited(|app| describe_children(app, true));
    let state = open_dir(&dir);
    (dir, state)
}

/// The index of the column of header `header` in the table.
fn column(state: &AppState, header: &str) -> usize {
    table(state)
        .columns()
        .iter()
        .position(|c| c.header() == header)
        .unwrap_or_else(|| panic!("no column {header}"))
}

/// The cell of the column `header` of the person `name` in the table.
fn cell_of(state: &AppState, name: &str, header: &str) -> Cell {
    table(state).cell(row_of(state, TABLE, name), column(state, header))
}

/// The cells of the column `header`, in the order shown.
fn cells(state: &AppState, header: &str) -> Vec<Cell> {
    let table = table(state);
    let column = column(state, header);
    (0..table.row_count())
        .map(|row| table.cell(row, column))
        .collect()
}

fn text(text: &str) -> Cell {
    Cell::Text(text.to_owned())
}

fn table_intent(state: &mut AppState, intent: TableIntent) {
    state.dispatch(Intent::table(TABLE, intent));
    state.prepare();
}

fn missing_labels(state: &AppState) -> Vec<String> {
    state.app.as_ref().expect("app").missing_labels.clone()
}

/// Scenario "Cellule de table" (`class-presentations`).
#[test]
fn table_cell() {
    let (_dir, state) = open_described();
    assert_eq!(cell_of(&state, "Martin", "Enfants"), text("Aucun"));
    assert_eq!(cell_of(&state, "Dupont", "Enfants"), text("2"));
}

/// Scenario "Tri sur la valeur stockée".
#[test]
fn sort_on_the_stored_value() {
    let (_dir, mut state) = open_described();
    let column = column(&state, "Enfants");
    table_intent(&mut state, TableIntent::SortBy { column, add: false });
    let shown = cells(&state, "Enfants");
    // Persons without children come first: `Aucun`, then `1`, `2`… (Moreau has no value, and
    // an absent value comes first.)
    let first_number = shown
        .iter()
        .position(|c| c == &text("1"))
        .expect("a person with 1 child");
    assert!(
        shown[..first_number]
            .iter()
            .all(|c| c == &text("Aucun") || c == &Cell::Empty),
        "{shown:?}"
    );
    assert_eq!(
        shown.iter().filter(|c| **c == text("Aucun")).count(),
        4,
        "{shown:?}"
    );
}

/// Scenario "Filtre sur le texte montré".
#[test]
fn filter_on_the_text_shown() {
    let (_dir, mut state) = open_described();
    table_intent(&mut state, TableIntent::SetFilter("aucun".into()));
    let shown = cells(&state, "Enfants");
    assert_eq!(shown, vec![text("Aucun"); 4]);
}

/// Scenario "Texte dans la langue courante".
#[test]
fn text_in_the_current_language() {
    let (_dir, mut state) = open_described();
    state.dispatch(Intent::SetLanguage("en".into()));
    state.prepare();
    assert_eq!(cell_of(&state, "Martin", "Children"), text("None"));
    assert_eq!(cell_of(&state, "Dupont", "Children"), text("2"));
}

/// Scenario "Clé libre du texte d'une valeur" (`labels`).
#[test]
fn free_key_of_the_text_of_a_value() {
    let (_dir, state) = open_described();
    let app = state.app.as_ref().expect("app");
    assert!(
        !app.context.app().warnings.iter().any(|w| matches!(
            w,
            ConfigWarning::UnknownLabelKey { key, .. } if key == "enfants.aucun"
        )),
        "{:?}",
        app.context.app().warnings
    );
    assert_eq!(cell_of(&state, "Martin", "Enfants"), text("Aucun"));
}

/// Scenario "Texte d'une valeur manquant": one warning, though the table and the form show the
/// attribute.
#[test]
fn text_of_a_value_missing() {
    let _lock = lock_log_tests();
    let dir = directory_edited(|app| describe_children(app, false));
    let (state, log) = capture_log(|| open_dir(&dir));
    assert_eq!(missing_labels(&state), ["enfants.aucun"]);
    assert_eq!(
        log.lines()
            .filter(|l| l.contains(" WARN ") && l.contains("enfants.aucun"))
            .count(),
        1,
        "{log}"
    );
    assert_eq!(
        cell_of(&state, "Martin", "Enfants"),
        text("#enfants.aucun#")
    );
}

/// Scenario "Texte d'une valeur d'un libellé": a window of the tree alone, so that no table nor
/// form shows `nombre_enfants`.
#[test]
fn text_of_a_value_of_a_label() {
    let _lock = lock_log_tests();
    let dir = directory_edited(|app| {
        describe_children(app, false);
        presentation_of(app, "Personne")["label"] = json!({ "path": "nombre_enfants" });
        let tree = app["window"]["content"]["children"][0].take();
        app["window"]["content"] = tree;
    });
    let (state, log) = capture_log(|| open_dir(&dir));
    assert_eq!(missing_labels(&state), ["enfants.aucun"]);
    assert!(
        log.lines().any(|l| l.contains(" WARN ")
            && l.contains("missing label")
            && l.contains("enfants.aucun")
            && l.contains("fr")),
        "{log}"
    );
}
