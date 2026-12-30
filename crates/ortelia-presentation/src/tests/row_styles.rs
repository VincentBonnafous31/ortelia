//! Tests of the styles of the rows of a content in a table (specification `styles`), on the blocks
//! of `section_columns`: titles and notes.

use ortelia_model::value::OwnedValue;
use serde_json::{Value, json};
use tempfile::TempDir;

use crate::test_support::equal;
use crate::tests::config_paths::apply;
use crate::tests::content::{revision, run};
use crate::tests::label_editor::{type_label, type_only};
use crate::tests::section_columns::{
    application_with, choose_columns, presentation, row, select, table,
};
use crate::{AppState, CellStyle, Color, ContentId, FormIntent};

const RED: Color = Color([0xff, 0, 0]);

fn declare(app: &mut Value) {
    app["styles"]["items"] = json!([
        { "name": "urgent", "color": "#ff0000", "bold": true },
        { "name": "montant", "monospace": true }
    ]);
}

/// The style of the cell of the row `index` in the column of label `label`.
fn cell(state: &AppState, index: usize, label: &str) -> CellStyle {
    let (form, cell) = table(state);
    let columns = form.content_columns(cell).expect("columns");
    let column = columns.iter().find(|column| column.label == label);
    let (row, mut styles) = (row(state, index), form.row_styles(cell));
    let own = styles.row(&row);
    styles.cell(&row, column.expect("a column"), own)
}

/// The rows of the table in red.
fn red(state: &AppState) -> Vec<bool> {
    let (form, cell) = table(state);
    let mut styles = form.row_styles(cell);
    (form.table_rows(cell).into_iter())
        .map(|row| styles.row(row).style().color == Some(RED))
        .collect()
}

/// Scenarios "Même style que la vue table" and "Style avant Appliquer": the values of the copy.
#[test]
fn style_of_the_copy() {
    let (_dir, mut state) = application_with(|app, _| {
        declare(app);
        let rule = json!({ "when": equal("rang", "2"), "style": "urgent" });
        for class in ["Titre", "Note"] {
            presentation(app, class)["style"] = json!({ "rules": [ rule ] });
        }
    });
    assert_eq!(red(&state), [false, true, false]);
    let before = revision(&state);
    let line = row(&state, 2);
    type_label(&mut state, line, "Rang", "2");
    assert_eq!(red(&state), [false, true, true]);
    assert_eq!(revision(&state), before);
    apply(&mut state);
    assert_eq!(red(&state), [false, true, true]);
    let line = row(&state, 1);
    type_label(&mut state, line, "Rang", "4");
    assert_eq!(red(&state), [false, false, true]);
    run(
        &mut state,
        crate::Intent::form("proprietes", FormIntent::Cancel),
    );
    assert_eq!(red(&state), [false, true, true]);
}

/// Scenario "Style d'une colonne": for the class that declares it. The selection takes the colours
/// away, not the font.
#[test]
fn style_of_a_column() {
    let (_dir, mut state) = application_with(|app, _| {
        declare(app);
        choose_columns(app, "Note", &["rang", "nom"]);
        presentation(app, "Note")["table"]["columns"][0]["style"] = json!({ "default": "montant" });
        presentation(app, "Bloc")["style"] = json!({ "default": "urgent" });
    });
    let own = CellStyle {
        color: Some(RED),
        bold: true,
        ..CellStyle::default()
    };
    assert_eq!(cell(&state, 0, "Rang"), own);
    assert_eq!(cell(&state, 1, "Nom"), own);
    let amount = CellStyle {
        color: Some(RED),
        monospace: true,
        ..CellStyle::default()
    };
    assert_eq!(cell(&state, 1, "Rang"), amount);

    select(&mut state, 1);
    assert_eq!(
        cell(&state, 1, "Rang"),
        CellStyle {
            color: None,
            ..amount
        }
    );
    assert_eq!(cell(&state, 1, "Nom"), CellStyle { color: None, ..own });
    assert_eq!(cell(&state, 2, "Nom"), own);
}

/// The blocks, in red if another one has the same name.
fn with_duplicates() -> (TempDir, AppState) {
    application_with(|app, _| {
        declare(app);
        let unique = json!({ "_type_": "Unique", "path": "nom" });
        let twice = json!({ "_type_": "Not", "condition": unique });
        presentation(app, "Bloc")["style"] = json!({ "rules": [
            { "when": twice, "style": "urgent" } ] });
    })
}

/// How many times the neighbours were counted since the last change.
fn counted(state: &AppState) -> usize {
    table(state).0.answers_counted()
}

/// Scenario "Nom rendu double puis annulé": the neighbours of the copy.
#[test]
fn duplicates_of_the_copy() {
    let (_dir, mut state) = with_duplicates();
    assert_eq!(red(&state), [false; 3]);
    let line = row(&state, 2);
    type_label(&mut state, line, "Nom", "un");
    assert_eq!(red(&state), [true, false, true]);
    let line = row(&state, 1);
    type_only(&mut state, &line, "Nom", "un");
    assert_eq!(red(&state), [true; 3]);
    run(
        &mut state,
        crate::Intent::form("proprietes", FormIntent::Cancel),
    );
    assert_eq!(red(&state), [false; 3]);
}

/// Scenario "Images sans modification".
#[test]
fn neighbours_counted_once() {
    let (_dir, mut state) = with_duplicates();
    assert_eq!(counted(&state), 0);
    for _ in 0..3 {
        assert_eq!(red(&state), [false; 3]);
        state.prepare();
        assert_eq!(counted(&state), 1);
    }
    let (form, cell) = table(&state);
    let filter = form.filter_intent(cell, "un".into());
    run(&mut state, filter);
    assert_eq!(counted(&state), 1);
    // The form of a row beside the table: the contents are computed again, not the neighbours.
    select(&mut state, 0);
    assert_eq!(counted(&state), 1);
}

/// The same in a text being typed, from the first character, which makes the copy.
#[test]
fn neighbours_counted_once_while_typing() {
    let (_dir, mut state) = with_duplicates();
    let line = row(&state, 2);
    for (text, expected) in [("u", [false; 3]), ("un", [true, false, true])] {
        type_only(&mut state, &line, "Nom", text);
        for _ in 0..2 {
            assert_eq!(red(&state), expected);
            state.prepare();
            assert_eq!(counted(&state), 1, "{text}");
        }
    }
}

/// Scenario "Document modifié ailleurs".
#[test]
fn neighbours_of_the_document_changed() {
    let (_dir, mut state) = with_duplicates();
    assert_eq!(red(&state), [false; 3]);
    let objects = [0, 2].map(|index| match row(&state, index).object {
        ContentId::Document(obj) => obj,
        ContentId::Draft(_) => panic!("no copy yet"),
    });
    state.change_document(|document| {
        let store = document.store();
        let nom = |obj| store.model().class(store.class_of(obj)).attribute("nom");
        let [first, last] = objects.map(|obj| (obj, nom(obj).expect("nom")));
        let name = OwnedValue::from(store.get(first.0, first.1));
        let edited = document.edit().set(last.0, last.1, name.as_value());
        edited.expect("a name");
    });
    state.prepare();
    assert_eq!(red(&state), [true, false, true]);
}
