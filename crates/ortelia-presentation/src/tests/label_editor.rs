//! Tests of the editor of the languages and of the labels (specifications `label-editor` and
//! `form-contents`), in the window of design of a copy of the directory.

use std::fs;
use std::path::Path;

use ortelia_model::message::MessageArg;
use ortelia_model::metamodel::RefId;
use ortelia_model::store::{LinkRef, ObjectId, Position, Store};
use ortelia_model::validation::{ProblemKind, Severity};
use ortelia_model::value::Value;
use serde_json::{Value as Json, json};
use tempfile::TempDir;

use crate::form::{
    ContentCell, FieldValue, FormCell, FormIntent, FormRef, RowLine, TableCell, TableColumn,
};
use crate::table::TableIntent;
use crate::test_support::{form, remove_labels, select_named_row, shown_labels, table};
use crate::tests::config_paths::{self, apply, content, design, directory_with, follow};
use crate::tests::content::run;
use crate::tests::design_config::APPLICATION;
use crate::tests::model_editor::{FORM, form_intent, problems, select, shown};
use crate::tree::tests::{labels, row, tree};
use crate::{AppState, Intent};

const LABELS: &str = "Libellés";

/// The first column of the labels: the element, or the key.
const NAME: &str = "Libellé";

// --- Helpers ---

/// The window of design of a copy of the directory, its `app.json` changed by `edit` before; the
/// node of the labels selected.
pub(crate) fn editor_with(edit: impl FnOnce(&mut Json)) -> (TempDir, AppState) {
    let (dir, mut state) = both_windows(edit);
    let mut state = state.design.take().expect("design mode").state;
    state.prepare();
    select(&mut state, LABELS);
    (dir, state)
}

fn editor() -> (TempDir, AppState) {
    editor_with(|_| {})
}

/// The directory of a copy in design mode, its `app.json` changed by `edit` before.
pub(crate) fn both_windows(edit: impl FnOnce(&mut Json)) -> (TempDir, AppState) {
    directory_with(|dir| edit_json(&dir.join("app.json"), edit))
}

pub(crate) fn edit_json(path: &Path, edit: impl FnOnce(&mut Json)) {
    let mut json = read(path);
    edit(&mut json);
    fs::write(path, json.to_string()).expect("write");
}

fn read(path: &Path) -> Json {
    serde_json::from_str(&fs::read_to_string(path).expect("read")).expect("JSON")
}

/// The configuration of the copy, as it is in its file.
pub(crate) fn saved(dir: &TempDir) -> Json {
    read(&dir.path().join("annuaire/app.json"))
}

/// The languages that the problems of the labels cite, all of them texts to translate.
pub(crate) fn to_translate(state: &AppState) -> Vec<String> {
    (problems(state).into_iter())
        .map(|problem| {
            assert_eq!(problem.severity, Severity::Info);
            let ProblemKind::Configuration(message) = problem.kind else {
                panic!("{problem:?}")
            };
            assert_eq!(message.id, "config-text-to-translate");
            match &message.args[1].1 {
                MessageArg::List(languages) => languages.join(","),
                other => panic!("{other:?}"),
            }
        })
        .collect()
}

/// The label of the element or of the key `name` in `json`.
pub(crate) fn label<'a>(json: &'a mut Json, name: &str) -> &'a mut Json {
    let items = json["labels"]["items"].as_array_mut().expect("labels");
    (items.iter_mut())
        .find(|l| l["element"] == name || l["key"] == name)
        .unwrap_or_else(|| panic!("no label {name}"))
}

/// Removes the English text of the label `Personne.nom`.
fn without_english_name(json: &mut Json) {
    remove_labels(json, "en", &["Personne.nom"]);
}

fn content_rows(state: &AppState, name: &str) -> (ContentCell, Vec<RowLine>) {
    let cell = content(state, name);
    let rows = form(state, FORM).table_rows(&cell);
    let rows = rows.into_iter().cloned().collect();
    (cell, rows)
}

/// The cell of the labels, and the rows shown; those of the icons, whose list has the same name,
/// when their node is selected. So do the helpers that read or type in a cell.
pub(crate) fn label_rows(state: &AppState) -> (ContentCell, Vec<RowLine>) {
    content_rows(state, "items")
}

pub(crate) fn label_columns(state: &AppState) -> Vec<TableColumn> {
    let form = form(state, FORM);
    let columns = form.content_columns(&content(state, "items"));
    columns.expect("a table").to_vec()
}

pub(crate) fn headers(state: &AppState) -> Vec<String> {
    let columns = label_columns(state).into_iter();
    columns.map(|column| column.label).collect()
}

/// Reads the cell of `row` in the column `header`.
pub(crate) fn cell<R>(
    state: &AppState,
    row: &RowLine,
    header: &str,
    read: impl FnOnce(FormRef<'_>, Option<&TableCell<'_>>) -> R,
) -> R {
    let form = form(state, FORM);
    let columns = label_columns(state);
    let column = columns.iter().find(|c| c.label == header);
    let column = column.unwrap_or_else(|| panic!("no column {header}"));
    let shown = form.table_cell(&content(state, "items"), row, column);
    read(form, shown.as_ref())
}

/// The text of a cell; `None` for a cell without field.
pub(crate) fn text(state: &AppState, row: &RowLine, header: &str) -> Option<String> {
    cell(state, row, header, |_, shown| {
        let shown = shown?;
        Some(match shown.cell {
            FormCell::Widget(field) => match shown.form.value(field) {
                FieldValue::Text(text) => text,
                other => panic!("{other:?}"),
            },
            FormCell::Link(link) => shown.form.link_choice(link).text,
            other => panic!("{other:?}"),
        })
    })
}

/// The names of the labels shown, from top to bottom.
fn names(state: &AppState) -> Vec<String> {
    column_texts(state, NAME)
}

/// The row of the label `name`, among those shown.
pub(crate) fn row_of(state: &AppState, name: &str) -> RowLine {
    row_with(state, NAME, name)
}

/// The row whose cell in the column `header` has the text `name`, among those shown.
pub(crate) fn row_with(state: &AppState, header: &str, name: &str) -> RowLine {
    let (_, rows) = label_rows(state);
    (rows.into_iter())
        .find(|row| text(state, row, header).as_deref() == Some(name))
        .unwrap_or_else(|| panic!("no row {name} in {:?}", column_texts(state, header)))
}

/// Types `value` in the cell of `row` in the column `header`, without leaving it.
pub(crate) fn type_only(state: &mut AppState, row: &RowLine, header: &str, value: &str) {
    let intent = cell(state, row, header, |_, shown| match shown {
        Some(TableCell {
            form,
            cell: FormCell::Widget(field),
            ..
        }) => form.type_intent(field, value.to_owned()),
        _ => panic!("no field in {header}"),
    });
    run(state, intent);
}

/// Types `value` in the cell of `row` in the column `header`, and leaves it.
pub(crate) fn type_label(state: &mut AppState, row: RowLine, header: &str, value: &str) {
    type_only(state, &row, header, value);
    let intent = cell(state, &row, header, |_, shown| match shown {
        Some(TableCell {
            form,
            cell: FormCell::Widget(field),
            ..
        }) => form.commit_intent(field),
        _ => panic!("no field in {header}"),
    });
    run(state, intent);
}

/// Adds an object of the class `class` to the labels or to the languages.
fn add(state: &mut AppState, name: &str, class: &str) {
    config_paths::add(state, name, 0, class);
}

/// Selects the labels and adds one of the class `class`: its row, the last one.
pub(crate) fn add_label(state: &mut AppState, class: &str) -> RowLine {
    select(state, LABELS);
    add(state, "items", class);
    label_rows(state).1.pop().expect("a row")
}

/// Gives the code `code` to the language of the row `index`, without applying.
pub(crate) fn type_code(state: &mut AppState, index: usize, code: &str) {
    let intents = {
        let (cell, rows) = content_rows(state, "languages");
        let form = form(state, FORM);
        let columns = form.content_columns(&cell).expect("a table");
        let shown = (form.table_cell(&cell, &rows[index], &columns[0])).expect("a cell");
        let FormCell::Widget(field) = shown.cell else {
            panic!("a text field")
        };
        [
            shown.form.type_intent(field, code.to_owned()),
            shown.form.commit_intent(field),
        ]
    };
    for intent in intents {
        run(state, intent);
    }
}

/// Removes the row `index` of the languages, without applying.
fn remove_language(state: &mut AppState, index: usize) {
    let (cell, rows) = content_rows(state, "languages");
    let intent = form(state, FORM).remove_intent(&cell, &rows[index]);
    run(state, intent);
}

pub(crate) fn remove_label(state: &mut AppState, name: &str) {
    remove_row(state, &row_of(state, name));
}

pub(crate) fn remove_row(state: &mut AppState, row: &RowLine) {
    let intent = form(state, FORM).remove_intent(&content(state, "items"), row);
    run(state, intent);
}

pub(crate) fn filter(state: &mut AppState, text: &str) {
    let intent = form(state, FORM).filter_intent(&content(state, "items"), text.to_owned());
    run(state, intent);
}

fn filter_text(state: &AppState) -> String {
    let filter = form(state, FORM).content_filter(&content(state, "items"));
    filter.expect("a filter").to_owned()
}

/// The name of the label whose row is selected.
fn selected(state: &AppState) -> Option<String> {
    selected_text(state, NAME)
}

/// The text, in the column `header`, of the row selected.
pub(crate) fn selected_text(state: &AppState, header: &str) -> Option<String> {
    let line = form(state, FORM).selected_row(&content(state, "items"))?;
    let (_, rows) = label_rows(state);
    text(state, &rows[line], header)
}

/// A click on the row of the label `name`.
fn select_label(state: &mut AppState, name: &str) {
    let row = row_of(state, name);
    let intent = form(state, FORM).select_intent(&content(state, "items"), &row);
    run(state, intent);
}

/// A click on the header `header` of the table of the labels.
fn sort(state: &mut AppState, header: &str) {
    let column = (headers(state).iter().position(|h| h == header)).expect("a column");
    let intent = form(state, FORM).sort_intent(&content(state, "items"), column);
    run(state, intent.expect("a list without order"));
}

/// The texts of the column `header`, from top to bottom.
pub(crate) fn column_texts(state: &AppState, header: &str) -> Vec<String> {
    let (_, rows) = label_rows(state);
    (rows.iter())
        .map(|row| text(state, row, header).unwrap_or_default())
        .collect()
}

/// The buttons above the table of the content `name`: their texts, those that act on the row
/// selected by what they do, with `true` for the ones enabled.
fn buttons(state: &AppState, name: &str) -> Vec<(String, bool)> {
    let form = form(state, FORM);
    let Some(buttons) = form.table_buttons(&content(state, name)) else {
        return Vec::new();
    };
    let mut shown: Vec<(String, bool)> = (buttons.add.iter())
        .map(|add| (add.class.unwrap_or("+").to_owned(), add.intent.is_some()))
        .collect();
    if let Some(remove) = &buttons.remove {
        shown.push(("remove".to_owned(), remove.is_some()));
    }
    if let Some([up, down]) = &buttons.moves {
        shown.push(("up".to_owned(), up.is_some()));
        shown.push(("down".to_owned(), down.is_some()));
    }
    shown
}

fn enabled(texts: &[(&str, bool)]) -> Vec<(String, bool)> {
    texts.iter().map(|&(t, on)| (t.to_owned(), on)).collect()
}

/// A click on the button that removes the row selected of the labels.
fn remove_selected(state: &mut AppState) {
    let buttons = form(state, FORM).table_buttons(&content(state, "items"));
    run(
        state,
        buttons.expect("buttons").remove.flatten().expect("enabled"),
    );
}

/// The name of the label whose row is to show.
fn revealed(state: &AppState) -> Option<String> {
    revealed_text(state, NAME)
}

/// The text, in the column `header`, of the row to show.
pub(crate) fn revealed_text(state: &AppState, header: &str) -> Option<String> {
    let cell = content(state, "items");
    let line = form(state, FORM).revealed_row(&cell)?.row;
    let (_, rows) = label_rows(state);
    text(state, &rows[line?], header)
}

fn revision(state: &AppState) -> u64 {
    let context = &state.app.as_ref().expect("app").context;
    context.document().revision()
}

/// The object that the single reference `reference` of `obj` designates.
fn target(store: &Store, obj: ObjectId, reference: RefId) -> Option<ObjectId> {
    match store.link(obj, reference)? {
        LinkRef::Object(target) => Some(target),
        LinkRef::Unresolved(_) => None,
    }
}

/// The number of texts of the labels of the document that designate each language, by its code.
fn texts_by_language(state: &AppState) -> Vec<(String, usize)> {
    let store = state.app.as_ref().expect("app").context.document().store();
    let model = store.model();
    let class = |name: &str| model.class(model.class_id(name).expect("class"));
    let lang = class("LabelText").reference("lang").expect("lang");
    let code = class("Language").attribute("code").expect("code");
    let all = store.descendants(store.root().expect("root"));
    let of_class = |name: &str| {
        let id = class(name).id();
        let kept = all
            .iter()
            .copied()
            .filter(move |&o| store.class_of(o) == id);
        kept.collect::<Vec<ObjectId>>()
    };
    let texts = of_class("LabelText");
    (of_class("Language").into_iter())
        .map(|language| {
            let count = (texts.iter())
                .filter(|&&text| target(store, text, lang) == Some(language))
                .count();
            let Value::Str(code) = store.get(language, code) else {
                panic!("a language without code")
            };
            (code.to_owned(), count)
        })
        .collect()
}

/// The two labels cited by nothing or by one element, to test the problems.
fn unused_text() -> Json {
    json!({ "_type_": "TextLabel", "key": "essai",
        "texts": [ { "lang": "fr", "text": "Essai" } ] })
}

// --- The node and its form ---

/// Scenario "Nœud de l'annuaire".
#[test]
fn one_node_for_the_labels() {
    let (_dir, mut state) = editor();
    let shown = labels(&state);
    assert_eq!(shown.iter().filter(|l| *l == LABELS).count(), 1);
    assert!(!tree(&state).expandable(row(&state, LABELS)));
    let of_label = |l: &&String| l.starts_with("Texte : ") || l.starts_with("Libellé : ");
    assert_eq!(shown.iter().find(of_label), None);
    run(&mut state, Intent::SetLanguage("en".into()));
    assert!(labels(&state).contains(&"Labels".to_owned()));
}

/// Scenarios "Libellés de l'annuaire" and "Colonne partagée".
#[test]
fn labels_of_the_directory() {
    let (_dir, state) = editor();
    let (cell, languages) = content_rows(&state, "languages");
    assert_eq!(languages.len(), 2);
    assert_eq!(form(&state, FORM).content_filter(&cell), None);
    // Scenario "Table sans contenu" (`form-contents`).
    assert!(form(&state, FORM).row_detail(&cell).is_none());
    assert_eq!(label_rows(&state).1.len(), 21);
    assert_eq!(headers(&state), [NAME, "fr", "en"]);
    let name = row_of(&state, "Personne.nom");
    assert_eq!(text(&state, &name, "fr").as_deref(), Some("Nom"));
    assert_eq!(text(&state, &name, "en").as_deref(), Some("Last name"));
    // The class of a label of an element is a setting of its row, which a text has not.
    let mut state = state;
    let has_class =
        |state: &AppState| shown_labels(&form(state, FORM)).contains(&"Classe".to_owned());
    select_named_row(&mut state, "Personne.nom");
    assert!(has_class(&state));
    select_named_row(&mut state, "annuaire-titre");
    assert!(!has_class(&state));
}

// --- Texts ---

/// Scenario "Libellé traduit": the header of the main window follows.
#[test]
fn text_changed() {
    let (_dir, mut state) = both_windows(|_| {});
    let header = |state: &AppState| table(state).columns()[0].header().to_owned();
    assert_eq!(header(&state), "Nom");
    select(design(&mut state), LABELS);
    let name = row_of(design(&mut state), "Personne.nom");
    type_label(design(&mut state), name, "fr", "Nom de famille");
    assert_eq!(header(&state), "Nom");
    apply(design(&mut state));
    follow(&mut state);
    assert_eq!(header(&state), "Nom de famille");
}

/// Scenarios "Une colonne par langue", "Cellule vide remplie" and "Texte manquant donné".
#[test]
fn missing_text_given() {
    let (dir, mut state) = editor_with(without_english_name);
    let name = row_of(&state, "Personne.nom");
    assert_eq!(text(&state, &name, "fr").as_deref(), Some("Nom"));
    assert_eq!(text(&state, &name, "en").as_deref(), Some(""));
    let before = revision(&state);

    // Shown from the first key, and kept once the cell is left.
    type_only(&mut state, &name, "en", "Sur");
    assert_eq!(text(&state, &name, "en").as_deref(), Some("Sur"));
    assert!(form(&state, FORM).modified());
    type_label(&mut state, name.clone(), "en", "Surname");
    assert_eq!(text(&state, &name, "en").as_deref(), Some("Surname"));
    assert_eq!(revision(&state), before);
    assert!(form(&state, FORM).modified());

    apply(&mut state);
    assert_eq!(revision(&state), before + 1);
    assert_eq!(problems(&state), []);
    run(&mut state, Intent::Save);
    assert!(state.dialog().is_none(), "{:?}", state.dialog());
    assert_eq!(
        label(&mut saved(&dir), "Personne.nom")["texts"],
        json!([ { "lang": "fr", "text": "Nom" }, { "lang": "en", "text": "Surname" } ])
    );
}

/// An empty cell visited without typing, or typed then emptied, changes nothing.
#[test]
fn empty_cell_left_empty() {
    let (_dir, mut state) = editor_with(without_english_name);
    let name = row_of(&state, "Personne.nom");
    type_label(&mut state, name.clone(), "en", "");
    assert!(!form(&state, FORM).modified());
    type_only(&mut state, &name, "en", "S");
    type_label(&mut state, name, "en", "");
    let before = texts_by_language(&state);
    apply(&mut state);
    assert_eq!(texts_by_language(&state), before);
    assert_eq!(to_translate(&state), ["en"]);
}

/// Scenario "Cellule vidée".
#[test]
fn emptied_cell() {
    let (_dir, mut state) = editor();
    let [(_, french), (_, english)] = texts_by_language(&state)[..] else {
        panic!("two languages")
    };
    let name = row_of(&state, "Personne.nom");
    type_label(&mut state, name.clone(), "en", "");
    assert_eq!(text(&state, &name, "en").as_deref(), Some(""));
    // Emptied, but not left before Apply.
    let first = row_of(&state, "Personne.prenom");
    type_only(&mut state, &first, "en", "");
    apply(&mut state);
    assert_eq!(to_translate(&state), ["en", "en"]);
    assert_eq!(
        texts_by_language(&state),
        [("fr".to_owned(), french), ("en".to_owned(), english - 2)]
    );
}

/// Scenario "Langue répétée dans un libellé".
#[test]
fn language_repeated_in_a_label() {
    let (_dir, mut state) = both_windows(|_| {});
    let state = design(&mut state);
    select(state, LABELS);
    // The file would not open: the second text is given to the document, as a paste would.
    {
        let store = state.app.as_ref().expect("app").context.document().store();
        let model = store.model();
        let class = |name: &str| model.class(model.class_id(name).expect("class"));
        let element = class("ElementLabel").reference("element").expect("element");
        let texts = class("ElementLabel").reference("texts").expect("texts");
        let lang = class("LabelText").reference("lang").expect("lang");
        let value = class("LabelText").attribute("text").expect("text");
        let (label_class, text_class) = (class("ElementLabel").id(), class("LabelText").id());
        let class_of_target = model.reference(element).target();
        let label = (store.descendants(store.root().expect("root")).into_iter())
            .filter(|&obj| store.class_of(obj) == label_class)
            .find(|&obj| {
                let named = target(store, obj, element);
                let name = named.and_then(|t| store.designations().written(class_of_target, t));
                name.as_deref() == Some("Personne.nom")
            })
            .expect("the label");
        let french = target(store, store.children(label, texts)[0], lang);
        let document = state.app.as_mut().expect("app").context.document_mut();
        let mut edit = document.edit();
        let added = (edit.create_child(label, texts, Position::End, text_class)).expect("create");
        edit.set_link(added, lang, french).expect("link");
        edit.set(added, value, Value::Str("Bis")).expect("set");
    }
    state.prepare();
    let row = row_of(state, "Personne.nom");
    assert_eq!(text(state, &row, "fr").as_deref(), Some("Nom"));
    let form = form(state, FORM);
    let set = form.problem_set();
    let cell = content(state, "items");
    let found = set.table_row(&cell, &row).expect("the problem of the row");
    assert_eq!(found.severity, Severity::Error);
    assert_eq!(found.lines.len(), 1, "{:?}", found.lines);
    let other = row_of(state, "Personne.prenom");
    assert!(set.table_row(&cell, &other).is_none());
}

// --- Labels added or removed ---

/// Scenario "Texte ajouté".
#[test]
fn text_added() {
    let (_dir, mut state) = editor();
    let added = add_label(&mut state, "TextLabel");
    type_label(&mut state, added.clone(), NAME, "essai");
    type_label(&mut state, added, "fr", "Essai");
    apply(&mut state);
    let found: Vec<Severity> = problems(&state).iter().map(|p| p.severity).collect();
    assert_eq!(found, [Severity::Info, Severity::Warning]);
    let row = row_of(&state, "essai");
    assert_eq!(text(&state, &row, "fr").as_deref(), Some("Essai"));
}

/// Scenario "Libellé d'élément ajouté".
#[test]
fn label_of_an_element_added() {
    let (_dir, mut state) = editor();
    let added = add_label(&mut state, "ElementLabel");
    let intent = cell(&state, &added, NAME, |_, shown| {
        let Some(TableCell {
            form,
            cell: FormCell::Link(link),
            ..
        }) = shown
        else {
            panic!("a list")
        };
        let entries = form.link_candidates(link);
        let entry = entries.iter().find(|e| e.text == "Annuaire.personnes");
        form.link_intent(link, entry.expect("the reference").target)
            .expect("an intent")
    });
    run(&mut state, intent);
    type_label(&mut state, added, "fr", "Personnes");
    apply(&mut state);
    assert_eq!(to_translate(&state), ["en"]);
    let row = row_of(&state, "Annuaire.personnes");
    assert_eq!(text(&state, &row, "fr").as_deref(), Some("Personnes"));
}

/// Scenarios "Texte utilisé retiré" and "Objet désigné retiré".
#[test]
fn text_in_use_removed() {
    let (_dir, mut state) = editor();
    remove_label(&mut state, "action-ajouter-personne");
    apply(&mut state);
    assert_eq!(label_rows(&state).1.len(), 20);
    select(&mut state, "Action : ajouter-personne");
    let lines = field_link_problems(&state, "Libellé");
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(lines[0].contains("action-ajouter-personne"), "{lines:?}");
}

/// The lines of the problems of the list of the column `label` in the row selected.
fn field_link_problems(state: &AppState, label: &str) -> Vec<String> {
    let cell = crate::tests::model_editor::link_cell(state, label);
    let form = form(state, FORM);
    let table = content(state, "items");
    let row = form.table_rows(&table)[form.selected_row(&table).expect("a row")];
    (form.problem_set().row(&table, row).link(cell))
        .map(|p| p.lines)
        .unwrap_or_default()
}

// --- Languages ---

/// Scenarios "Espagnol ajouté" and "Colonnes du document".
#[test]
fn language_added() {
    let (_dir, mut state) = both_windows(|_| {});
    let codes = |state: &AppState| -> Vec<String> {
        let context = &state.app.as_ref().expect("app").context;
        context
            .app()
            .languages
            .iter()
            .map(|l| l.to_string())
            .collect()
    };
    select(design(&mut state), LABELS);
    add(design(&mut state), "languages", "Language");
    type_code(design(&mut state), 2, "es");
    assert_eq!(headers(design(&mut state)), [NAME, "fr", "en"]);
    apply(design(&mut state));
    let editor = design(&mut state);
    assert_eq!(headers(editor), [NAME, "fr", "en", "es"]);
    let (_, rows) = label_rows(editor);
    assert!((rows.iter()).all(|row| text(editor, row, "es").as_deref() == Some("")));
    follow(&mut state);
    assert_eq!(codes(&state), ["fr", "en", "es"]);
}

/// Scenario "Langue par défaut".
#[test]
fn default_language() {
    let (dir, mut state) = editor();
    let (cell, rows) = content_rows(&state, "languages");
    let intent = form(&state, FORM).move_intent(&cell, &rows[1], true);
    run(&mut state, intent);
    apply(&mut state);
    run(&mut state, Intent::Save);
    assert!(state.dialog().is_none(), "{:?}", state.dialog());
    let reopened = AppState::open(&dir.path().join("annuaire/app.json"));
    assert!(reopened.open_errors().is_empty());
    assert_eq!(reopened.language(), Some("en"));
}

/// Scenarios "Anglais retiré" and "Colonne retirée sans autre changement".
#[test]
fn language_removed() {
    let (_dir, mut state) = editor();
    let french = texts_by_language(&state)[0].clone();
    let before = revision(&state);
    remove_language(&mut state, 1);
    // The column goes with the language, at Apply.
    assert_eq!(headers(&state).len(), 3);
    apply(&mut state);
    assert_eq!(revision(&state), before + 1);
    assert_eq!(headers(&state), [NAME, "fr"]);
    assert_eq!(texts_by_language(&state), [french]);
    assert_eq!(problems(&state), []);
}

/// A draft given up, its content changed elsewhere, leaves the other one and its filter: a row
/// changed under it stays shown.
#[test]
fn draft_of_another_content_given_up() {
    let (_dir, mut state) = editor();
    filter(&mut state, "last name");
    let name = row_of(&state, "Personne.nom");
    type_label(&mut state, name, "en", "Surname");
    type_code(&mut state, 1, "en-GB");
    {
        let document = state.app.as_mut().expect("app").context.document_mut();
        let model = document.model();
        let labels = model.class(model.class_id("Labels").expect("Labels"));
        let languages = labels.reference("languages").expect("languages");
        let language = model.class_id("Language").expect("Language");
        let store = document.store();
        let holder = (store.descendants(store.root().expect("root")).into_iter())
            .find(|&obj| store.class_of(obj) == labels.id())
            .expect("the labels");
        let mut edit = document.edit();
        edit.create_child(holder, languages, Position::End, language)
            .expect("create");
    }
    state.prepare();
    // The code typed is lost, with its draft; the text of the label and its row are not.
    assert_eq!(content_rows(&state, "languages").1.len(), 3);
    assert_eq!(headers(&state), [NAME, "fr", "en"]);
    let name = row_of(&state, "Personne.nom");
    assert_eq!(text(&state, &name, "en").as_deref(), Some("Surname"));
    assert_eq!(label_rows(&state).1.len(), 1);
}

/// Scenario "Langue retirée puis remise": its texts stay, with the labels copied or not.
#[test]
fn language_removed_then_added_again() {
    for changed in [false, true] {
        let (_dir, mut state) = editor();
        let before = texts_by_language(&state);
        if changed {
            let name = row_of(&state, "Personne.nom");
            type_label(&mut state, name, "en", "Surname");
        }
        remove_language(&mut state, 1);
        add(&mut state, "languages", "Language");
        type_code(&mut state, 1, "en");
        apply(&mut state);
        assert_eq!(texts_by_language(&state), before, "{changed}");
        assert_eq!(headers(&state), [NAME, "fr", "en"]);
        assert_eq!(problems(&state), []);
    }
}

/// Scenarios "Langue sans code" and "Identifiant effacé": no column, and the texts keep their
/// language, even when another text is changed meanwhile.
#[test]
fn language_without_code() {
    let (_dir, mut state) = editor();
    let before = texts_by_language(&state);
    type_code(&mut state, 1, "");
    apply(&mut state);
    assert_eq!(headers(&state), [NAME, "fr"]);
    let name = row_of(&state, "Personne.nom");
    type_label(&mut state, name, "fr", "Nom de famille");
    apply(&mut state);
    type_code(&mut state, 1, "en");
    apply(&mut state);
    assert_eq!(headers(&state), [NAME, "fr", "en"]);
    assert_eq!(texts_by_language(&state), before);
    let name = row_of(&state, "Personne.nom");
    assert_eq!(text(&state, &name, "en").as_deref(), Some("Last name"));
    assert_eq!(problems(&state), []);
}

/// Scenario "Code en double": neither language has a column until the code is corrected.
#[test]
fn language_of_the_same_code() {
    let (_dir, mut state) = editor();
    let before = texts_by_language(&state);
    add(&mut state, "languages", "Language");
    type_code(&mut state, 2, "fr");
    apply(&mut state);
    assert_eq!(headers(&state), [NAME, "en"]);
    let name = row_of(&state, "Personne.nom");
    type_label(&mut state, name, "en", "Surname");
    apply(&mut state);
    type_code(&mut state, 2, "es");
    apply(&mut state);
    assert_eq!(headers(&state), [NAME, "fr", "en", "es"]);
    assert_eq!(texts_by_language(&state)[..2], before);
    assert_eq!(to_translate(&state), ["es"; 21]);
}

/// Scenario "Retrait annulé".
#[test]
fn removal_of_a_language_cancelled() {
    let (_dir, mut state) = editor();
    let before = texts_by_language(&state);
    remove_language(&mut state, 1);
    form_intent(&mut state, FormIntent::Cancel);
    assert_eq!(content_rows(&state, "languages").1.len(), 2);
    assert_eq!(texts_by_language(&state), before);
    let name = row_of(&state, "Personne.nom");
    assert_eq!(text(&state, &name, "en").as_deref(), Some("Last name"));
}

/// Scenario "Textes modifiés et langue retirée ensemble".
#[test]
fn text_changed_and_language_removed() {
    let (_dir, mut state) = editor();
    let french = texts_by_language(&state)[0].clone();
    let before = revision(&state);
    let name = row_of(&state, "Personne.nom");
    type_label(&mut state, name, "fr", "Nom de famille");
    remove_language(&mut state, 1);
    apply(&mut state);
    assert_eq!(revision(&state), before + 1);
    let name = row_of(&state, "Personne.nom");
    assert_eq!(text(&state, &name, "fr").as_deref(), Some("Nom de famille"));
    assert_eq!(texts_by_language(&state), [french]);
    assert_eq!(problems(&state), []);
}

/// Scenarios "Code d'une langue", "Objet désigné renommé" and "Objet désigné par un autre
/// contenu modifié".
#[test]
fn language_renamed() {
    for with_text in [false, true] {
        let (_dir, mut state) = editor();
        let english = texts_by_language(&state)[1].1;
        if with_text {
            let name = row_of(&state, "Personne.nom");
            type_label(&mut state, name, "en", "Surname");
        }
        type_code(&mut state, 1, "en-GB");
        apply(&mut state);
        assert_eq!(headers(&state), [NAME, "fr", "en-GB"]);
        assert_eq!(texts_by_language(&state)[1], ("en-GB".to_owned(), english));
        assert_eq!(problems(&state), []);
        let name = row_of(&state, "Personne.nom");
        let expected = if with_text { "Surname" } else { "Last name" };
        assert_eq!(text(&state, &name, "en-GB").as_deref(), Some(expected));
    }
}

/// Scenario "Clé d'un texte".
#[test]
fn key_renamed() {
    let (dir, mut state) = editor();
    let row = row_of(&state, "action-ajouter-personne");
    type_label(&mut state, row, NAME, "action-ajouter");
    apply(&mut state);
    assert_eq!(problems(&state), []);
    run(&mut state, Intent::Save);
    assert!(state.dialog().is_none(), "{:?}", state.dialog());
    let json = saved(&dir);
    let actions = json["actions"]["items"].as_array().expect("actions");
    let action = actions.iter().find(|a| a["id"] == "ajouter-personne");
    assert_eq!(action.expect("the action")["label"], "action-ajouter");
}

// --- Filter ---

/// Scenarios "Filtre" and "Deux mots".
#[test]
fn filter_of_the_labels() {
    let (_dir, mut state) = editor();
    filter(&mut state, "last");
    assert_eq!(names(&state), ["Personne.nom"]);
    assert!(!form(&state, FORM).modified());
    filter(&mut state, "personne pre");
    assert_eq!(names(&state), ["Personne.prenom"]);
    filter(&mut state, "  ");
    assert_eq!(names(&state).len(), 21);
    filter(&mut state, "");
    assert_eq!(names(&state).len(), 21);
}

/// Scenario "Ligne modifiée", until the next change of the filter, even after Apply.
#[test]
fn row_changed_under_a_filter() {
    let (_dir, mut state) = editor();
    filter(&mut state, "last");
    let name = row_of(&state, "Personne.nom");
    type_label(&mut state, name, "en", "Surname");
    assert_eq!(names(&state), ["Personne.nom"]);
    apply(&mut state);
    assert_eq!(names(&state), ["Personne.nom"]);
    assert_eq!(filter_text(&state), "last");
    filter(&mut state, "last n");
    assert_eq!(names(&state), [""; 0]);
    filter(&mut state, "surn");
    assert_eq!(names(&state), ["Personne.nom"]);
}

/// Scenarios "Ligne ajoutée" and "Autre objet montré".
#[test]
fn filter_cleared() {
    let (_dir, mut state) = editor();
    filter(&mut state, "last");
    add(&mut state, "items", "TextLabel");
    assert_eq!(filter_text(&state), "");
    assert_eq!(names(&state).len(), 22);
    assert_eq!(revealed(&state).as_deref(), Some(""));
    form_intent(&mut state, FormIntent::Cancel);

    filter(&mut state, "last");
    select(&mut state, APPLICATION);
    select(&mut state, LABELS);
    assert_eq!(filter_text(&state), "");
    assert_eq!(names(&state).len(), 21);
}

/// The counter of the rows, beside the filter.
#[test]
fn rows_counted() {
    let (_dir, mut state) = editor();
    let counter = |state: &AppState| form(state, FORM).content_counter(&content(state, "items"));
    assert_eq!(counter(&state).as_deref(), Some("21 / 21"));
    filter(&mut state, "personne pre");
    assert_eq!(counter(&state).as_deref(), Some("1 / 21"));
}

// --- Row selected and buttons ---

/// Scenarios "Clic dans une cellule", for the copy, and "Sélection gardée".
#[test]
fn row_selected() {
    let (_dir, mut state) = editor();
    assert_eq!(selected(&state), None);
    select_label(&mut state, "Personne.nom");
    assert_eq!(selected(&state).as_deref(), Some("Personne.nom"));
    assert!(!form(&state, FORM).modified());

    let row = row_of(&state, "Personne.nom");
    type_label(&mut state, row, "fr", "Nom de famille");
    assert_eq!(selected(&state).as_deref(), Some("Personne.nom"));
    apply(&mut state);
    assert_eq!(selected(&state).as_deref(), Some("Personne.nom"));

    select(&mut state, &format!("* {APPLICATION}"));
    select(&mut state, LABELS);
    assert_eq!(selected(&state), None);
}

/// Scenario "Ligne sélectionnée cachée".
#[test]
fn row_selected_hidden_by_the_filter() {
    let (_dir, mut state) = editor();
    select_label(&mut state, "Personne.nom");
    filter(&mut state, "prenom");
    assert_eq!(selected(&state), None);
    let classes = [("Élément", true), ("Texte", true)];
    let with_remove = |on| enabled(&[classes[0], classes[1], ("remove", on)]);
    assert_eq!(buttons(&state, "items"), with_remove(false));
    filter(&mut state, "");
    assert_eq!(selected(&state).as_deref(), Some("Personne.nom"));
    assert_eq!(buttons(&state, "items"), with_remove(true));
}

/// Scenarios "Liste ordonnée d'une classe" and "Première ligne".
#[test]
fn buttons_of_an_ordered_list() {
    let (_dir, mut state) = editor();
    let shown = |state: &AppState| buttons(state, "languages");
    let with =
        |remove, up, down| enabled(&[("+", true), ("remove", remove), ("up", up), ("down", down)]);
    assert_eq!(shown(&state), with(false, false, false));
    let click = |state: &mut AppState, index: usize| {
        let (cell, rows) = content_rows(state, "languages");
        let intent = form(state, FORM).select_intent(&cell, &rows[index]);
        run(state, intent);
    };
    click(&mut state, 0);
    assert_eq!(shown(&state), with(true, false, true));

    // The row moved stays the one selected.
    let cell = content(&state, "languages");
    let moves = (form(&state, FORM).table_buttons(&cell)).and_then(|buttons| buttons.moves);
    let [_, down] = moves.expect("an ordered list");
    run(&mut state, down.expect("enabled"));
    assert_eq!(form(&state, FORM).selected_row(&cell), Some(1));
    assert_eq!(shown(&state), with(true, true, false));
    // Not sorted by its header (scenario "Liste ordonnée").
    assert!(form(&state, FORM).sort_intent(&cell, 0).is_none());
    let path = form(&state, FORM).content_path(&cell);
    form_intent(&mut state, FormIntent::ContentSort { path, column: 0 });
    let column = &form(&state, FORM).content_columns(&cell).expect("a table")[0];
    assert_eq!(form(&state, FORM).sort_indicator(&cell, column), None);
}

/// Scenario "Ligne supprimée", then the last row, then the only one.
#[test]
fn row_removed_by_the_button() {
    let (_dir, mut state) = editor();
    let before = revision(&state);
    filter(&mut state, "personne.");
    let shown = names(&state);
    let [first, .., previous, last] = &shown[..] else {
        panic!("three rows at least: {shown:?}")
    };
    select_label(&mut state, first);
    remove_selected(&mut state);
    assert_eq!(selected(&state).as_deref(), Some(shown[1].as_str()));
    select_label(&mut state, last);
    remove_selected(&mut state);
    assert_eq!(selected(&state).as_deref(), Some(previous.as_str()));
    while selected(&state).is_some() {
        remove_selected(&mut state);
    }
    assert_eq!(names(&state), [""; 0]);
    assert_eq!(revision(&state), before);

    // Given up: the rows are back, with none selected that was there no more.
    form_intent(&mut state, FormIntent::Cancel);
    assert_eq!(names(&state), shown);
}

/// A row removed by another way than the button does not move the selection.
#[test]
fn another_row_removed() {
    let (_dir, mut state) = editor();
    select_label(&mut state, "Personne.nom");
    remove_label(&mut state, "Personne.prenom");
    assert_eq!(selected(&state).as_deref(), Some("Personne.nom"));
}

/// Scenario "Ligne ajoutée": the row added is selected, until it is given up.
#[test]
fn row_added_selected() {
    let (_dir, mut state) = editor();
    sort(&mut state, "fr");
    add(&mut state, "items", "TextLabel");
    assert_eq!(selected(&state).as_deref(), Some(""));
    let cell = content(&state, "items");
    let shown = form(&state, FORM).revealed_row(&cell).expect("a row");
    assert_eq!((shown.row, shown.added), (Some(21), true));
    form_intent(&mut state, FormIntent::Cancel);
    assert_eq!(selected(&state), None);
}

// --- Sort ---

/// Scenarios "Tri croissant puis décroissant" and "Ordre du document retrouvé".
#[test]
fn labels_sorted() {
    let (_dir, mut state) = editor_with(|json| {
        let items = json["labels"]["items"].as_array_mut().expect("labels");
        // Without French text, first of the document; and a text with an accent.
        items.insert(
            0,
            json!({ "_type_": "TextLabel", "key": "vide", "texts": [] }),
        );
        items.insert(1, unused_text());
        items[1]["texts"][0]["text"] = json!("écran");
    });
    let document = column_texts(&state, "fr");
    let indicator = |state: &AppState| {
        let cell = content(state, "items");
        let form = form(state, FORM);
        let columns = form.content_columns(&cell).expect("a table");
        let of = |column| form.sort_indicator(&cell, column).unwrap_or_default();
        columns.iter().map(of).collect::<Vec<_>>()
    };
    assert_eq!(indicator(&state), [""; 3]);

    sort(&mut state, "fr");
    let rising = column_texts(&state, "fr");
    let folded: Vec<String> = rising.iter().map(|text| crate::fold::fold(text)).collect();
    let (last, texts) = folded.split_last().expect("rows");
    assert!(texts.is_sorted(), "{texts:?}");
    assert_eq!(last, "");
    assert_eq!(indicator(&state), ["", "⏶", ""]);

    sort(&mut state, "fr");
    let falling = column_texts(&state, "fr");
    let folded: Vec<String> = falling.iter().map(|text| crate::fold::fold(text)).collect();
    let (last, texts) = folded.split_last().expect("rows");
    assert!(texts.is_sorted_by(|a, b| a >= b), "{texts:?}");
    assert_eq!(last, "");
    assert_eq!(indicator(&state), ["", "⏷", ""]);

    sort(&mut state, "fr");
    assert_eq!(column_texts(&state, "fr"), document);
    assert_eq!(indicator(&state), [""; 3]);
    assert!(!form(&state, FORM).modified());
    // Another column takes the sort over.
    sort(&mut state, "fr");
    sort(&mut state, NAME);
    assert_eq!(indicator(&state), ["⏶", "", ""]);
}

/// Scenarios "Ligne modifiée dans une table triée" and "Fichier après un tri".
#[test]
fn row_changed_in_a_sorted_table() {
    let (dir, mut state) = editor();
    let order = names(&state);
    sort(&mut state, "fr");
    let sorted = names(&state);
    assert_ne!(sorted, order);
    let row = row_of(&state, "Personne.nom");
    type_label(&mut state, row, "fr", "Zone");
    assert_eq!(names(&state), sorted);
    // The order goes through Apply, with a column made again for each language.
    apply(&mut state);
    assert_eq!(names(&state), sorted);
    run(&mut state, Intent::Save);
    assert!(state.dialog().is_none(), "{:?}", state.dialog());
    let json = saved(&dir);
    let items = json["labels"]["items"].as_array().expect("labels");
    let written: Vec<&str> = (items.iter())
        .filter_map(|item| item["key"].as_str().or(item["element"].as_str()))
        .collect();
    let keys: Vec<&str> = (order.iter())
        .map(|name| name.rsplit(['.', ' ']).next().expect("a name"))
        .collect();
    let written: Vec<&str> = (written.iter())
        .map(|name| name.rsplit('.').next().expect("a name"))
        .collect();
    assert_eq!(written, keys);

    // Two clicks: the sort was still ascending.
    sort(&mut state, "fr");
    assert_eq!(names(&state)[0], "Personne.nom");
}

/// A sort with a filter; and the sort given up with the language of its column.
#[test]
fn sort_with_a_filter_and_without_its_column() {
    let (_dir, mut state) = editor();
    let order = names(&state);
    sort(&mut state, "en");
    filter(&mut state, "personne.");
    let texts = column_texts(&state, "en");
    assert!(texts.len() > 2 && texts.len() < 21);
    assert!(texts.is_sorted(), "{texts:?}");
    filter(&mut state, "");
    remove_language(&mut state, 1);
    apply(&mut state);
    assert_eq!(headers(&state), [NAME, "fr"]);
    assert_eq!(names(&state), order);
}

// --- Object received ---

/// Clicks on the first row of the table of the problems.
pub(crate) fn click_problem(state: &mut AppState) {
    let click = TableIntent::ClickRow {
        row: 0,
        toggle: false,
        range: false,
    };
    run(state, Intent::table("problemes", click));
}

/// Scenario "Aller à un texte inutilisé".
#[test]
fn from_a_problem_to_its_row() {
    let (_dir, mut state) = editor_with(|json| {
        let items = json["labels"]["items"].as_array_mut();
        items.expect("labels").push(unused_text());
    });
    assert_eq!(revealed(&state), None);
    let object = shown(&state);
    select(&mut state, APPLICATION);
    click_problem(&mut state);
    assert_eq!(shown(&state), object);
    let tree = tree(&state);
    assert!(tree.is_selected(row(&state, LABELS)));
    assert_eq!(revealed(&state).as_deref(), Some("essai"));
    assert_eq!(selected(&state).as_deref(), Some("essai"));
}

/// Scenario "Ligne cachée par le filtre".
#[test]
fn received_object_hidden_by_the_filter() {
    let (_dir, mut state) = editor_with(|json| {
        let items = json["labels"]["items"].as_array_mut();
        items.expect("labels").push(unused_text());
    });
    filter(&mut state, "last");
    click_problem(&mut state);
    assert_eq!(filter_text(&state), "");
    assert_eq!(revealed(&state).as_deref(), Some("essai"));
}

// --- End to end ---

/// A label translated, a text and a language added, saved and opened again: what was given is
/// there; then the language is removed.
#[test]
fn saved_and_opened_again() {
    let (dir, mut state) = editor();
    let name = row_of(&state, "Personne.nom");
    type_label(&mut state, name, "fr", "Nom de famille");
    let added = add_label(&mut state, "TextLabel");
    type_label(&mut state, added.clone(), NAME, "essai");
    type_label(&mut state, added, "en", "Trial");
    add(&mut state, "languages", "Language");
    type_code(&mut state, 2, "es");
    apply(&mut state);
    let name = row_of(&state, "Personne.nom");
    type_label(&mut state, name, "es", "Apellido");
    apply(&mut state);
    run(&mut state, Intent::Save);
    assert!(state.dialog().is_none(), "{:?}", state.dialog());

    let mut opened = AppState::open(&dir.path().join("annuaire/app.json"));
    assert!(
        opened.open_errors().is_empty(),
        "{:?}",
        opened.open_errors()
    );
    opened.prepare();
    let header = |state: &AppState| table(state).columns()[0].header().to_owned();
    assert_eq!(header(&opened), "Nom de famille");
    run(&mut opened, Intent::SetLanguage("es".into()));
    assert_eq!(header(&opened), "Apellido");
    let mut json = saved(&dir);
    assert_eq!(
        *label(&mut json, "essai"),
        json!({ "_type_": "TextLabel", "key": "essai",
            "texts": [ { "lang": "en", "text": "Trial" } ] })
    );

    remove_language(&mut state, 2);
    apply(&mut state);
    run(&mut state, Intent::Save);
    let json = saved(&dir);
    assert_eq!(
        json["labels"]["languages"],
        json!([ { "code": "fr" }, { "code": "en" } ])
    );
    assert!(!json["labels"]["items"].to_string().contains("\"es\""));
}
