//! Tests of the model editor, the application of design built into Ortelia (specification
//! `model-editor`): its opening in each language, its tree, its form, its menus, and the model
//! saved. Opened without session state; the tests that save work on a copy of `test-data` in a
//! temporary folder.

mod choosers;
mod constraints;
mod data_types;
mod defaults;
mod deletion;
mod forms;
mod menus;
mod opening;
mod references;
mod saving;
mod tree;
mod validation;

use std::path::{Path, PathBuf};

use ortelia_model::metamodel::{Model, ModelFile};
use ortelia_service::app::SourceStatus;
use tempfile::TempDir;

use crate::chooser::tests as chooser_tests;
use crate::test_support::{
    cell_labelled, declared, entry_intent, form, layout, outline, shown_labels, test_data,
};
use crate::tree::tests::{labels, row, select_row, toggle, tree, tree_intent};
use crate::*;

pub(crate) const TREE: &str = "arbre";

pub(crate) const FORM: &str = "proprietes";

/// The model editor (the application of design) opened on the model of the directory, and
/// prepared.
pub(crate) fn open_editor() -> AppState {
    let mut state = AppState::open_design_on(&test_data().join("annuaire/annuaire.model.json"));
    state.prepare();
    state
}

pub(crate) fn open_editor_at(app: &Path) -> AppState {
    let mut state = AppState::open(app);
    state.prepare();
    state
}

/// A copy of the editor and of the model it edits, in a temporary folder that keeps the places
/// of `test-data`: `model-editor/` and `annuaire/annuaire.model.json`.
pub(crate) fn test_data_copy() -> TempDir {
    let dir = tempfile::tempdir().expect("temporary folder");
    ortelia_service::test_apps::copy_model_editor(dir.path());
    dir
}

/// A copy of the test editor (the model editor with the actions of its source: new, open,
/// save as) and of the model it edits, in the places of [`test_data_copy`].
pub(crate) fn test_editor_copy() -> TempDir {
    let dir = tempfile::tempdir().expect("temporary folder");
    ortelia_service::test_apps::copy_test_editor(dir.path());
    dir
}

/// The model file edited in a copy of `test-data`.
pub(crate) fn model_file(dir: &TempDir) -> PathBuf {
    dir.path().join("annuaire/annuaire.model.json")
}

/// The row of the node `label` of the tree, if it is shown; a class is also found without its super
/// class, the part of its label in italics.
fn shown_row(state: &AppState, label: &str) -> Option<usize> {
    let tree = tree(state);
    (0..tree.row_count()).find(|row| {
        let shown = tree.node(*row).expect("a node").label;
        shown.text() == label || (shown.has_italics() && shown.parts()[0].0.trim_end() == label)
    })
}

/// The row of the node `label` of the tree: if it is not shown, the packages, the presentations and
/// the window, folded at the opening, are unfolded first.
fn node_row(state: &mut AppState, label: &str) -> usize {
    if shown_row(state, label).is_none() {
        unfold_third_level(state);
    }
    shown_row(state, label).unwrap_or_else(|| panic!("no row {label} in {:?}", labels(state)))
}

/// Unfolds the nodes of the third level of the tree: the packages with their classes, the
/// presentations, the window.
pub(crate) fn unfold_third_level(state: &mut AppState) {
    // From the last one: the rows before it do not move.
    for row in (0..tree(state).row_count()).rev() {
        let shown = tree(state);
        if shown.depth(row) == 2 && shown.expandable(row) && !shown.expanded(row) {
            tree_intent(state, TreeIntent::Toggle { row });
        }
    }
}

/// Unfolds the node `label` of the tree.
pub(crate) fn unfold(state: &mut AppState, label: &str) {
    let row = node_row(state, label);
    assert!(!tree(state).expanded(row), "{label} already unfolded");
    tree_intent(state, TreeIntent::Toggle { row });
}

/// Clicks on the node `label` of the tree: the form shows its object.
///
/// An action, `Action : ajouter-personne`, has no node: its row is selected in the table of the node
/// of the actions.
pub(crate) fn select(state: &mut AppState, label: &str) {
    let action = ["Action : ", "Action: "].map(|prefix| label.strip_prefix(prefix));
    if let Some(action) = action.into_iter().flatten().next() {
        let node = row(state, "Actions");
        select_row(state, node);
        crate::test_support::select_named_row(state, action);
        return;
    }
    let row = node_row(state, label);
    select_row(state, row);
}

/// The labels of the fields of the form, groups excluded (the deduced forms have none), each
/// followed by its widget.
fn fields(grid: &FormGrid) -> Vec<(&str, &FieldCell)> {
    grid.cells
        .windows(2)
        .filter_map(|pair| match pair {
            [FormCell::Label(label), FormCell::Widget(field)] => Some((label.as_str(), field)),
            _ => None,
        })
        .collect()
}

/// The labels of the fields of the form, those of the attributes and those of the references, in
/// their order.
fn field_labels(state: &AppState) -> Vec<String> {
    let shown = form(state, FORM);
    shown
        .form()
        .expect("a form")
        .cells
        .windows(2)
        .filter_map(|pair| match pair {
            [
                FormCell::Label(label),
                FormCell::Widget(_) | FormCell::Link(_),
            ] => Some(label.clone()),
            _ => None,
        })
        .collect()
}

/// The text of the field of the reference of label `label`: the identifier of its target in
/// the document.
pub(crate) fn link_value(state: &AppState, label: &str) -> String {
    let (form, link) = link_in(state, label);
    form.link_text(link)
}

/// The cell of the reference of label `label`, with the form that reads it: that of the object
/// shown, or of an object that it contains.
pub(crate) fn link_in<'a>(state: &'a AppState, label: &str) -> (FormRef<'a>, &'a LinkCell) {
    match cell_labelled(state, FORM, label) {
        (form, FormCell::Link(link)) => (form, link),
        (_, other) => panic!("{other:?}"),
    }
}

/// The cell of the reference of label `label`.
pub(crate) fn link_cell<'a>(state: &'a AppState, label: &str) -> &'a LinkCell {
    link_in(state, label).1
}

/// The value of the list of the reference of label `label`, closed.
fn list_value(state: &AppState, label: &str) -> LinkEntry {
    let (form, link) = link_in(state, label);
    form.link_choice(link)
}

/// The texts of the entries of the list of the reference of label `label`, open.
pub(crate) fn list_entries(state: &AppState, label: &str) -> Vec<String> {
    let (form, link) = link_in(state, label);
    let entries = form.link_candidates(link).into_iter();
    entries.map(|entry| entry.text).collect()
}

/// Chooses the entry of text `entry` in the list of the reference of label `label`.
pub(crate) fn choose(state: &mut AppState, label: &str, entry: &str) {
    let intent = {
        let (shown, cell) = link_in(state, label);
        let target = shown
            .link_candidates(cell)
            .into_iter()
            .find(|e| e.text == entry)
            .unwrap_or_else(|| panic!("no entry {entry}"))
            .target;
        shown.link_intent(cell, target).expect("intent")
    };
    state.dispatch(intent);
    state.prepare();
}

/// The name of the icon of an entry of a list.
fn icon_name(state: &AppState, entry: &LinkEntry) -> Option<String> {
    let icon = entry.icon.as_ref()?.icon.clone()?;
    Some(state.icons()[declared(icon).0].id.clone())
}

/// The field of label `label` of the form.
pub(crate) fn field<'a>(state: &'a AppState, label: &str) -> &'a FieldCell {
    let shown = form(state, FORM);
    fields(shown.form().expect("a form"))
        .into_iter()
        .find_map(|(l, field)| (l == label).then_some(field))
        .unwrap_or_else(|| panic!("no field {label}"))
}

/// The value shown by the field of label `label`.
pub(crate) fn value(state: &AppState, label: &str) -> FieldValue {
    form(state, FORM).value(field(state, label))
}

fn text(text: &str) -> FieldValue {
    FieldValue::Text(text.to_owned())
}

/// The attribute `name` of the class `class` of the metamodel, inherited ones included.
pub(crate) fn attr(state: &AppState, class: &str, name: &str) -> AttrId {
    let model = state.app.as_ref().expect("app").context.document().model();
    let class = model.class_id(class).expect(class);
    model.class(class).attribute(name).expect(name)
}

/// The reference `name` of the class `class` of the metamodel, inherited ones included.
fn reference(state: &AppState, class: &str, name: &str) -> RefId {
    let model = state.app.as_ref().expect("app").context.document().model();
    let class = model.class_id(class).expect(class);
    model.class(class).reference(name).expect(name)
}

pub(crate) fn form_intent(state: &mut AppState, intent: FormIntent) {
    state.dispatch(Intent::form(FORM, intent));
    state.prepare();
}

/// Types `text` in the field of the attribute `attr`, then leaves the field.
pub(crate) fn type_and_leave(state: &mut AppState, attr: AttrId, text: &str) {
    form_intent(
        state,
        FormIntent::Type {
            attr,
            text: text.to_owned(),
            format: None,
        },
    );
    form_intent(state, FormIntent::Commit { attr });
}

/// The context menu of a right click on the node `label`, as lines (see [`outline`]).
pub(crate) fn menu(state: &AppState, label: &str) -> Vec<String> {
    outline(&state.context_menu(TREE, Some(row(state, label))))
}

/// The six base types, as the tree shows them.
const BASE_TYPES: [&str; 6] = [
    "Type de base : String",
    "Type de base : Int",
    "Type de base : Float",
    "Type de base : Boolean",
    "Type de base : Date",
    "Type de base : DateTime",
];

/// The attributes of the class `class` in the model file `file`, as JSON.
fn attributes_in(file: &Path, class: &str) -> Vec<serde_json::Value> {
    features_in(file, class, "attributes")
}

/// The list `key` (`attributes`, `references`) of the class `class` in the model file `file`.
fn features_in(file: &Path, class: &str, key: &str) -> Vec<serde_json::Value> {
    let text = std::fs::read_to_string(file).expect("read");
    let model: serde_json::Value = serde_json::from_str(&text).expect("JSON");
    model["packages"][0]["classes"]
        .as_array()
        .expect("classes")
        .iter()
        .find(|c| c["name"] == class)
        .unwrap_or_else(|| panic!("no class {class}"))[key]
        .as_array()
        .expect(key)
        .clone()
}

/// The reference `name` of the class `class` in the model file `file`, as JSON.
fn reference_in(file: &Path, class: &str, name: &str) -> serde_json::Value {
    let text = std::fs::read_to_string(file).expect("read");
    let model: serde_json::Value = serde_json::from_str(&text).expect("JSON");
    model["packages"][0]["classes"]
        .as_array()
        .expect("classes")
        .iter()
        .find(|c| c["name"] == class)
        .unwrap_or_else(|| panic!("no class {class}"))["references"]
        .as_array()
        .expect("references")
        .iter()
        .find(|r| r["name"] == name)
        .unwrap_or_else(|| panic!("no reference {name}"))
        .clone()
}

/// Selects `label`, gives its name `name`, applies.
pub(crate) fn rename(state: &mut AppState, label: &str, class: &str, name: &str) {
    select(state, label);
    let attr = attr(state, class, "name");
    type_and_leave(state, attr, name);
    form_intent(state, FormIntent::Apply);
}

/// Selects `label` in the tree and asks to delete it: the dialog opens.
pub(crate) fn ask_deletion(state: &mut AppState, label: &str) {
    select(state, label);
    state.dispatch(Intent::Action {
        view: TREE.into(),
        action: "supprimer".into(),
    });
    state.prepare();
}

/// The problems of the document, as the presentation keeps them.
pub(crate) fn problems(state: &AppState) -> Vec<ortelia_model::validation::Problem> {
    state
        .app
        .as_ref()
        .expect("app")
        .validation
        .problems()
        .to_vec()
}

/// The labels of the rows of the tree that carry the mark of an error.
pub(crate) fn marked(state: &AppState) -> Vec<String> {
    marked_with(state, Severity::Error)
}

/// The labels of the rows of the tree that carry the mark of `severity`.
fn marked_with(state: &AppState, severity: Severity) -> Vec<String> {
    let tree = tree(state);
    (0..tree.row_count())
        .filter(|&row| tree.marked(row) == Some(severity))
        .map(|row| tree.label(row))
        .collect()
}

/// The messages of the problems of the field of label `label` of the form.
pub(crate) fn field_problem_lines(state: &AppState, label: &str) -> Vec<String> {
    form(state, FORM)
        .field_problems(field(state, label))
        .map(|p| p.lines)
        .unwrap_or_default()
}

/// The problems of constraints of the document: the object, the name, the severity.
pub(crate) fn constraint_problems(state: &AppState) -> Vec<(ObjectId, String, Severity)> {
    problems(state)
        .into_iter()
        .filter_map(|p| match p.kind {
            ortelia_model::validation::ProblemKind::Constraint { name, .. } => {
                Some((p.object, name, p.severity))
            }
            _ => None,
        })
        .collect()
}

/// The object shown by the form.
pub(crate) fn shown(state: &AppState) -> ObjectId {
    form(state, FORM).object().expect("object shown")
}

/// The editor on a copy of `test-data` whose source `modele` reads the metamodel itself.
pub(crate) fn metamodel_in_the_editor() -> (TempDir, AppState) {
    let dir = test_data_copy();
    let app = dir.path().join("model-editor/app.json");
    let text = std::fs::read_to_string(&app).expect("read");
    let text = text.replace(
        "\"../annuaire/annuaire.model.json\"",
        "\"metamodel.model.json\"",
    );
    std::fs::write(&app, text).expect("write");
    let mut state = open_editor_at(&app);
    if state.status_bar().is_some() {
        state.dispatch(Intent::ShowWarnings);
        state.prepare();
        panic!("{:?}", state.dialog());
    }
    (dir, state)
}

/// The `app.json` of a copy of `test-data`, changed by `edit`.
pub(crate) fn edit_editor(dir: &TempDir, edit: impl FnOnce(&mut serde_json::Value)) -> PathBuf {
    let path = dir.path().join("model-editor/app.json");
    let mut app: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&path).expect("read")).expect("JSON");
    edit(&mut app);
    std::fs::write(&path, serde_json::to_string_pretty(&app).expect("JSON")).expect("write");
    path
}

/// Runs the action `action` of the tree on the node `label`; the form shows the object created.
pub(crate) fn create_in(state: &mut AppState, label: &str, action: &str) {
    select(state, label);
    state.dispatch(Intent::Action {
        view: TREE.into(),
        action: action.into(),
    });
    state.prepare();
}
