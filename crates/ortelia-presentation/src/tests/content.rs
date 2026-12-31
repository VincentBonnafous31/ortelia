//! Tests of the content fields of a form in the presentation (specification `form-contents`,
//! deltas of `validation` and `default-values`): the rows of the condition of a constraint in
//! the model editor, and a small application whose groups hold members and rules.

mod apply;
mod groups;
mod reading;
mod structure;
mod table;
mod typed;

use ortelia_model::analysis;
use ortelia_model::condition::ConditionDef;
use ortelia_model::metamodel::ClassId;
use ortelia_model::store::ObjectId;
use ortelia_model::validation::{ProblemKind, Severity};
use ortelia_model::value::Value;
use serde_json::json;
use tempfile::TempDir;

use crate::form::{
    ContentCell, ContentLine, FieldKind, FieldValue, FormCell, FormRef, RowLine, Slot,
};
use crate::test_support::{cells_of, folder, form, open_dir};
use crate::tests::model_editor::{
    FORM, create_in, form_intent, metamodel_in_the_editor, problems, select, shown, unfold,
};
use crate::tree::tests::{row as tree_row, tree_intent};
use crate::{AppState, FormIntent, Intent, TreeIntent};

/// The first content of the view `view` shown in rows or in a table, but one with a row per object,
/// with the form that shows it: that of the view, or of an object that it contains.
pub(crate) fn content_in<'a>(state: &'a AppState, view: &str) -> (FormRef<'a>, &'a ContentCell) {
    (cells_of(form(state, view)).into_iter())
        .find_map(|(form, cell)| match cell {
            FormCell::Content(content) if !content.is_form() && content.row_per().is_none() => {
                Some((form, content))
            }
            _ => None,
        })
        .expect("a content field")
}

pub(crate) fn content_cell_of(state: &AppState, view: &str) -> ContentCell {
    content_in(state, view).1.clone()
}

pub(crate) fn content_cell(state: &AppState) -> ContentCell {
    content_cell_of(state, FORM)
}

fn lines_of(state: &AppState, view: &str) -> Vec<ContentLine> {
    let (form, cell) = content_in(state, view);
    form.content_lines(cell).into_owned()
}

fn lines(state: &AppState) -> Vec<ContentLine> {
    lines_of(state, FORM)
}

/// The rows of the content of the form of `view`, as its table shows them if it is one.
pub(crate) fn rows_of(state: &AppState, view: &str) -> Vec<RowLine> {
    let (form, cell) = content_in(state, view);
    if cell.is_table() {
        let rows = form.table_rows(cell);
        return rows.into_iter().cloned().collect();
    }
    let lines = lines_of(state, view);
    lines
        .iter()
        .filter_map(|line| line.row().cloned())
        .collect()
}

pub(crate) fn rows(state: &AppState) -> Vec<RowLine> {
    rows_of(state, FORM)
}

/// The label of the class of a row, in the list of its classes.
fn class_text(state: &AppState, row: &RowLine) -> String {
    form(state, FORM)
        .content_classes(row.reference)
        .iter()
        .find(|(class, _)| *class == row.class)
        .map(|(_, text)| text.clone())
        .expect("the class of the row among its classes")
}

/// The rows, as `(class, depth)`.
fn outline(state: &AppState) -> Vec<(String, usize)> {
    rows(state)
        .iter()
        .map(|row| (class_text(state, row), row.depth))
        .collect()
}

/// The `n`-th row (from 0) whose class has the label `class`.
pub(crate) fn nth_row(state: &AppState, class: &str, n: usize) -> RowLine {
    rows(state)
        .into_iter()
        .filter(|row| class_text(state, row) == class)
        .nth(n)
        .unwrap_or_else(|| panic!("no row {class} {n}"))
}

/// The fields shown by `row`, as `(label, value)`.
pub(crate) fn row_values_of(state: &AppState, view: &str, row: &RowLine) -> Vec<(String, String)> {
    let (shown, cell) = content_in(state, view);
    let scoped = shown.row(cell, row);
    let row_form = shown.row_form(row.class).expect("a row form");
    row.fields
        .iter()
        .map(|&index| {
            let field = &row_form.fields[index];
            let value = match &field.cell {
                FormCell::Widget(widget) => match scoped.value(widget) {
                    FieldValue::Text(text) | FieldValue::Choice { text, .. } => text,
                    FieldValue::Check(check) => format!("{check:?}"),
                },
                FormCell::Link(link) if link.list() => scoped.link_choice(link).text,
                FormCell::Link(link) => scoped.link_text(link),
                other => panic!("{other:?} in a row"),
            };
            (field.label.clone(), value)
        })
        .collect()
}

fn row_values(state: &AppState, row: &RowLine) -> Vec<(String, String)> {
    row_values_of(state, FORM, row)
}

fn pairs(values: &[(&str, &str)]) -> Vec<(String, String)> {
    values
        .iter()
        .map(|(label, value)| ((*label).to_owned(), (*value).to_owned()))
        .collect()
}

/// The class of label `label` among those of the reference of `cell`, or of `reference`.
fn class_named(
    state: &AppState,
    reference: ortelia_model::metamodel::RefId,
    label: &str,
) -> ClassId {
    form(state, FORM)
        .content_classes(reference)
        .iter()
        .find(|(_, text)| text == label)
        .map(|(class, _)| *class)
        .unwrap_or_else(|| panic!("no class {label}"))
}

pub(crate) fn run(state: &mut AppState, intent: Intent) {
    state.dispatch(intent);
    state.prepare();
}

pub(crate) fn revision(state: &AppState) -> u64 {
    state
        .app
        .as_ref()
        .expect("app")
        .context
        .document()
        .revision()
}

/// Chooses the class `class` (`None`: the empty entry) in the list of `row`.
fn choose_class(state: &mut AppState, row: &RowLine, class: Option<&str>) {
    let class = class.map(|label| class_named(state, row.reference, label));
    let intent =
        form(state, FORM).class_intent(&content_cell(state), Slot::Object(row.object), class);
    run(state, intent);
}

/// Chooses the class `class` in the list of the first empty single reference.
fn choose_empty(state: &mut AppState, class: &str) {
    let (parent, reference) = lines(state)
        .into_iter()
        .find_map(|line| match line {
            ContentLine::Empty {
                parent, reference, ..
            } => Some((parent, reference)),
            _ => None,
        })
        .expect("an empty reference");
    let class = class_named(state, reference, class);
    let slot = Slot::Empty { parent, reference };
    let intent = form(state, FORM).class_intent(&content_cell(state), slot, Some(class));
    run(state, intent);
}

/// Clicks on the `n`-th button that adds, with the class `class`.
fn add(state: &mut AppState, n: usize, class: &str) {
    let line = lines(state)
        .into_iter()
        .filter_map(|line| match line {
            ContentLine::Add(add) => Some(add),
            _ => None,
        })
        .nth(n)
        .expect("a button that adds");
    let class = class_named(state, line.reference, class);
    let intent = form(state, FORM).add_intent(&content_cell(state), &line, class);
    run(state, intent);
}

/// Types `text` in the field of label `label` of `row`, then leaves the field.
pub(crate) fn type_in_row(state: &mut AppState, row: &RowLine, label: &str, text: &str) {
    let intents = {
        let (shown, cell) = content_in(state, FORM);
        let scoped = shown.row(cell, row);
        let row_form = shown.row_form(row.class).expect("a row form");
        let field = row_form
            .fields
            .iter()
            .find_map(|f| match &f.cell {
                FormCell::Widget(widget) if f.label == label => Some(widget),
                _ => None,
            })
            .unwrap_or_else(|| panic!("no field {label}"));
        [
            scoped.type_intent(field, text.to_owned()),
            scoped.commit_intent(field),
        ]
    };
    for intent in intents {
        run(state, intent);
    }
}

/// Gives the path `text` to the field `label` of `row`, as its choice dialog would: a path
/// cannot be typed in the editor.
fn choose_path(state: &mut AppState, row: &RowLine, label: &str, text: &str) {
    let intent = {
        let shown = form(state, FORM);
        let cell = content_cell(state);
        let scoped = shown.row(&cell, row);
        let row_form = shown.row_form(row.class).expect("a row form");
        let field = row_form
            .fields
            .iter()
            .find_map(|f| match &f.cell {
                FormCell::Widget(widget) if f.label == label => Some(widget),
                _ => None,
            })
            .unwrap_or_else(|| panic!("no field {label}"));
        scoped.chosen_intent(field, text.to_owned())
    };
    run(state, intent);
}

/// The editor on the metamodel, with the constraint `bornes` of `Feature` selected.
fn bornes() -> (TempDir, AppState) {
    let (dir, mut state) = metamodel_in_the_editor();
    unfold(&mut state, "Classe : Feature");
    select(&mut state, "Contrainte : bornes");
    (dir, state)
}

/// The editor on the metamodel, with the constraint `cycleHeritage` of `Class` selected.
fn cycle() -> (TempDir, AppState) {
    let (dir, mut state) = metamodel_in_the_editor();
    unfold(&mut state, "Classe : Class");
    select(&mut state, "Contrainte : cycleHeritage");
    (dir, state)
}

/// The editor on a copy of `test-data`, with a constraint just created in `Personne`, whose
/// condition is of class `class`.
fn new_constraint(class: &str) -> (TempDir, AppState) {
    let dir = crate::tests::model_editor::test_data_copy();
    let app = dir.path().join("model-editor/app.json");
    let mut state = crate::tests::model_editor::open_editor_at(&app);
    create_in(&mut state, "Classe : Personne", "nouvelle-contrainte");
    choose_empty(&mut state, class);
    (dir, state)
}

fn modified(state: &AppState) -> bool {
    form(state, FORM).modified()
}

const MODEL: &str = r#"{ "formatVersion": "0.12", "packages": [ { "name": "p", "classes": [
    { "name": "Root", "references": [
        { "name": "groups", "type": "Group", "upperBound": -1 },
        { "name": "fixed", "type": "Group", "upperBound": -1 } ] },
    { "name": "Group",
      "attributes": [ { "name": "name", "type": "String", "identifier": true } ],
      "references": [
        { "name": "members", "type": "Member", "upperBound": 2 },
        { "name": "rules", "type": "Regle", "upperBound": -1, "ordered": false } ] },
    { "name": "Member", "attributes": [ { "name": "name", "type": "String" } ] },
    { "name": "Regle", "attributes": [
        { "name": "text", "type": "String" },
        { "name": "actif", "type": "Boolean", "defaultValue": "true" } ] } ] } ] }"#;

const GROUPS: &str = r#"[ { "name": "g",
    "members": [ { "name": "m1" }, { "name": "m2" } ],
    "rules": [ { "text": "r1" }, { "text": "r2" } ] } ]"#;

const FIXED: &str = r#"[ { "name": "f", "members": [ { "name": "a" }, { "name": "b" } ] } ]"#;

/// The application: the tree `arbre` from the root, and the form `proprietes` of `Group`, whose
/// declared form shows the content field `field`.
fn groups_app(field: &str) -> TempDir {
    let app = json!({ "formatVersion": "0.68", "id": "t", "name": "T", "icons": {}, "styles": {}, "actions": {}, "labels": { "languages": [{ "code": "fr" }] },
        "model": { "file": "t.model.json", "root": "Root" },
        "sources": [
            { "_type_": "File", "id": "groups", "format": "json", "file": "groups.json",
              "target": "/groups" },
            { "_type_": "File", "id": "fixed", "format": "json", "file": "fixed.json",
              "target": "/fixed", "readOnly": true } ],
        "channels": [ { "id": "sel" } ],
        "presentations": { "items": [
            { "class": "Group", "label": { "path": "name" },
              "tree": { "children": [] },
              "form": { "elements": [
                  { "_type_": "Field", "path": "name" },
                  { "_type_": "Field", "path": field } ] } } ] },
        "window": { "content": { "_type_": "Split", "id": "s", "direction": "horizontal",
            "children": [
                { "_type_": "View", "id": "arbre", "widget": { "_type_": "Tree", "data": "/",
                    "expandLevels": 2, "send": "sel", "receive": ["sel"] } },
                { "_type_": "View", "id": "groupe",
                  "widget": { "_type_": "Form", "class": "Group", "receive": ["sel"] } } ] } } });
    folder(&[
        ("app.json", &app.to_string()),
        ("t.model.json", MODEL),
        ("groups.json", GROUPS),
        ("fixed.json", FIXED),
    ])
}

const GROUP: &str = "groupe";

/// The application, with the group `name` selected in the tree.
fn group_selected(field: &str, name: &str) -> (TempDir, AppState) {
    let dir = groups_app(field);
    let mut state = open_dir(&dir);
    let row = tree_row(&state, name);
    tree_intent(
        &mut state,
        TreeIntent::ClickRow {
            row,
            toggle: false,
            range: false,
        },
    );
    (dir, state)
}

/// The button that adds of the content of the view `groupe`.
fn add_line(state: &AppState) -> Option<crate::form::AddLine> {
    lines_of(state, GROUP)
        .into_iter()
        .find_map(|line| match line {
            ContentLine::Add(add) => Some(add),
            _ => None,
        })
}

/// Chooses the literal of label `literal` in the list `label` of `row`.
fn choose_in_row(state: &mut AppState, row: &RowLine, label: &str, literal: &str) {
    let intent = {
        let shown = form(state, FORM);
        let cell = content_cell(state);
        let scoped = shown.row(&cell, row);
        let row_form = shown.row_form(row.class).expect("a row form");
        let field = row_form
            .fields
            .iter()
            .find_map(|f| match &f.cell {
                FormCell::Widget(widget) if f.label == label => Some(widget),
                _ => None,
            })
            .unwrap_or_else(|| panic!("no field {label}"));
        let field = scoped.shown_field(field);
        let index = field.choices().iter().position(|c| c == literal);
        assert!(index.is_some(), "no literal {literal}");
        scoped.choose_intent(field, index)
    };
    run(state, intent);
}

/// The last row whose class has the label `class`.
fn last_row(state: &AppState, class: &str) -> RowLine {
    rows(state)
        .into_iter()
        .rev()
        .find(|row| class_text(state, row) == class)
        .unwrap_or_else(|| panic!("no row {class}"))
}

/// The condition of the constraint `name` of the model edited, as the model file would write
/// it.
fn condition_named(state: &AppState, name: &str) -> ConditionDef {
    let store = state.app.as_ref().expect("app").context.document().store();
    let [model] = analysis::models_of(store)[..] else {
        panic!("one model");
    };
    analysis::to_model_file(store, model)
        .packages
        .into_iter()
        .flat_map(|package| package.classes)
        .flat_map(|class| class.constraints)
        .find(|constraint| constraint.name == name)
        .unwrap_or_else(|| panic!("{name}, whole"))
        .condition
}
