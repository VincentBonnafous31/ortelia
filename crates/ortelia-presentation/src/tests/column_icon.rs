//! Tests of the icon of a column made in design mode, in the detail of the table of the columns
//! (specification `configuration-editor`, requirement « Formulaire d'une table »), on a copy of
//! the directory.

use std::path::Path;

use serde_json::json;
use tempfile::TempDir;

use crate::chooser::tests::model;
use crate::configuration::tests::reopened;
use crate::form::{ContentLine, FormCell, FormRef, Slot, TableDetail};
use crate::test_support::{column_of, icon_name, presentation_of, table};
use crate::tests::config_paths::{
    At, add, apply, choose_row, content, design, directory_with, entries, field, follow, holder,
    no_problem, open, text, texts,
};
use crate::tests::content::run;
use crate::tests::design_config::{PERSON, TABLE, show_presentation};
use crate::tests::image_chooser as images;
use crate::tests::label_editor::edit_json;
use crate::tests::model_editor::{rename, unfold};
use crate::{AppState, Intent};

const COLUMNS: &str = "columns";

/// The directory in design mode, changed by `edit` before, the table of `Personne` shown in the
/// form.
fn columns(edit: impl FnOnce(&Path)) -> (TempDir, AppState) {
    let (dir, mut state) = directory_with(edit);
    show_presentation(design(&mut state), PERSON, TABLE);
    (dir, state)
}

/// The place of the column of path `path` in the table of the columns.
fn place(state: &AppState, path: &str) -> usize {
    let at = |n| At::Row(COLUMNS, "Column", n);
    let rows = holder(state, COLUMNS)
        .table_rows(&content(state, COLUMNS))
        .len();
    let found = (0..rows).find(|&n| text(state, at(n), "Chemin") == path);
    found.unwrap_or_else(|| panic!("no column {path}"))
}

/// Selects the column `path`: the window of design shows its detail.
fn select_column(state: &mut AppState, path: &str) {
    let place = place(state, path);
    let cell = content(state, COLUMNS);
    let shown = holder(state, COLUMNS);
    let intent = shown.select_intent(&cell, shown.table_rows(&cell)[place]);
    run(state, intent);
}

/// Gives the class `class` to the first empty reference of the detail of the column selected.
fn fill_detail(state: &mut AppState, class: &str) {
    let cell = content(state, COLUMNS);
    let class = model(state).class_id(class).expect("class");
    let form = holder(state, COLUMNS);
    let Some(TableDetail::Contents(contents)) = form.table_detail(&cell) else {
        panic!("no column selected")
    };
    let mut lines = contents.iter().flat_map(|content| content.lines.iter());
    let empty = lines.find_map(|line| match *line {
        ContentLine::Empty {
            parent, reference, ..
        } => Some(Slot::Empty { parent, reference }),
        _ => None,
    });
    let intent = form.class_intent(&cell, empty.expect("an empty reference"), Some(class));
    run(state, intent);
}

/// Changes the field `label` of the object at `at` by the intent that `act` makes.
pub(crate) fn change(
    state: &mut AppState,
    at: At<'_>,
    label: &str,
    act: impl Fn(&FormRef, &crate::FieldCell) -> Intent,
) {
    let intent = field(state, at, label, |form, cell| match cell {
        FormCell::Widget(widget) => act(form, form.shown_field(widget)),
        other => panic!("{other:?}"),
    });
    run(state, intent);
}

/// The contents of the detail: their labels, and the texts of the buttons that add.
fn detail(state: &AppState) -> Vec<(String, Vec<String>)> {
    match holder(state, COLUMNS).table_detail(&content(state, COLUMNS)) {
        Some(TableDetail::Contents(contents)) => (contents.iter())
            .map(|content| {
                let buttons = content.lines.iter().filter_map(|line| match line {
                    ContentLine::Add(add) => Some(add.label.clone().unwrap_or_default()),
                    _ => None,
                });
                (content.label.to_owned(), buttons.collect())
            })
            .collect(),
        other => panic!("{other:?}"),
    }
}

/// The icon of each cell of the column of header `header` in the main window, with the text of its
/// value when it is hidden.
fn cells(state: &AppState, header: &str) -> Vec<(Option<String>, Option<String>)> {
    let shown = table(state);
    let column = column_of(state, header);
    (0..shown.row_count())
        .map(|row| {
            let cell = shown.cell(row, column);
            let icon = cell.icon.and_then(|icon| icon.icon);
            (icon.map(|image| icon_name(state, image)), cell.hidden)
        })
        .collect()
}

/// Applies in the window of design: no problem, and the main window follows.
fn applied(state: &mut AppState) {
    apply(design(state));
    no_problem(design(state));
    follow(state);
    assert_eq!(state.preview_stale(), None);
}

/// Writes the files of the window of design, then opens the directory again.
fn opened_again(dir: &TempDir, mut state: AppState) -> AppState {
    state.dispatch(Intent::Design(Box::new(Intent::Save)));
    assert!(state.design().expect("design").dialog().is_none());
    reopened(dir)
}

/// Scenario "Icône de l'objet choisie".
#[test]
fn icon_of_the_object_chosen() {
    let (_dir, mut state) = columns(|_| {});
    let editor = design(&mut state);
    let invite = "Sélectionnez une ligne pour voir : Icône".to_owned();
    let shown = holder(editor, COLUMNS).table_detail(&content(editor, COLUMNS));
    assert_eq!(shown, Some(TableDetail::Invite(invite)));
    select_column(editor, "nom");
    assert_eq!(detail(editor), [("Icône".to_owned(), vec![])]);
    fill_detail(editor, "ObjectIcon");
    applied(&mut state);
    let cells = cells(&state, "Nom");
    assert_eq!(cells.len(), 10);
    assert!(
        cells
            .iter()
            .all(|cell| *cell == (Some("personne".into()), None)),
        "{cells:?}"
    );
}

/// Scenarios "Icônes de colonnes faites sans JSON" and "Deux listes d'un même objet"
/// (`form-contents`).
#[test]
fn icons_made_without_json() {
    let files = ["mariage.svg", "oui.svg"];
    let (dir, mut state) = columns(|dir| images::images(dir, "icons", &files));
    let editor = design(&mut state);
    select_column(editor, "situation");
    fill_detail(editor, "ConditionalIcon");
    let buttons = vec!["Règles".to_owned(), "Décorations".to_owned()];
    assert_eq!(detail(editor), [("Icône".to_owned(), buttons)]);
    add(editor, COLUMNS, 0, "IconRule");
    fill_detail(editor, "Compare");
    let condition = At::Row(COLUMNS, "Compare", 0);
    open(editor, condition, "Chemin");
    choose_row(editor, &["situation"]);
    let married = entries(editor, condition, "Valeur")
        .iter()
        .position(|v| v == "MARIE");
    change(editor, condition, "Valeur", |form, field| {
        form.choose_intent(field, married)
    });
    images::open(&mut state, At::Row(COLUMNS, "IconRule", 0), "Icône");
    images::choose(&mut state, "mariage");

    let editor = design(&mut state);
    select_column(editor, "contact_autorise");
    fill_detail(editor, "ConditionalIcon");
    let column = At::Row(COLUMNS, "Column", place(editor, "contact_autorise"));
    change(editor, column, "Valeur masquée", |form, field| {
        form.toggle_intent(field)
    });
    // The columns come in their order: `contact_autorise` is before `situation`.
    images::open(
        &mut state,
        At::Row(COLUMNS, "ConditionalIcon", 0),
        "Icône par défaut",
    );
    images::choose(&mut state, "oui");
    applied(&mut state);

    let check = |state: &AppState| {
        let situations = cells(state, "Situation");
        let married = situations
            .iter()
            .filter(|(icon, _)| icon.as_deref() == Some("mariage"));
        assert_eq!(married.count(), 3);
        assert_eq!(
            situations.iter().filter(|(icon, _)| icon.is_none()).count(),
            7
        );
        let contacts = cells(state, "Contact");
        assert!(
            contacts
                .iter()
                .all(|(icon, _)| icon.as_deref() == Some("oui"))
        );
        let hidden = |text| {
            contacts
                .iter()
                .filter(|(_, h)| h.as_deref() == Some(text))
                .count()
        };
        assert_eq!(hidden("faux"), 3);
    };
    check(&state);
    check(&opened_again(&dir, state));
}

/// Scenario "Attribut renommé".
#[test]
fn attribute_of_a_rule_renamed() {
    let (_dir, mut state) = columns(|dir| {
        edit_json(&dir.join("app.json"), |app| {
            let columns = &mut presentation_of(app, "Personne")["table"]["columns"];
            let mut columns = columns.as_array_mut().expect("columns").iter_mut();
            let column = columns
                .find(|c| c["path"] == "situation")
                .expect("the column");
            column["icon"] = json!({ "_type_": "ConditionalIcon", "rules": [ { "icon": "personne",
            "when": { "_type_": "Compare", "path": "situation", "op": "EQ", "value": "MARIE" } } ] });
        });
    });
    let editor = design(&mut state);
    unfold(editor, "Classe : Personne");
    rename(
        editor,
        "Attribut situation : SituationFamiliale",
        "Feature",
        "etat_civil",
    );
    assert_eq!(texts(editor, "Compare", "path"), ["etat_civil"]);
    let paths = texts(editor, "Column", "path");
    assert!(paths.contains(&"etat_civil".to_owned()), "{paths:?}");
    no_problem(editor);
    follow(&mut state);
    assert_eq!(state.preview_stale(), None);
    let icons = cells(&state, "Situation");
    assert_eq!(icons.iter().filter(|(icon, _)| icon.is_some()).count(), 3);
}
