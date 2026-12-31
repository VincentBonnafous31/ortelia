//! Tests of the choice dialog (specification `object-chooser`, and the button of a field of
//! `form-view`): in the model editor, on a copy of `test-data` whose source `modele` reads the
//! metamodel, the dialogs of the paths of the conditions and of the classes.

use serde_json::{Value, json};
use tempfile::TempDir;

use super::*;
use crate::form::{ContentCell, ContentLine, FieldValue, FormCell, LinkTarget, RowLine};
use crate::test_support::form;
use crate::tests::model_editor::{
    FORM, form_intent, open_editor_at, select, shown, test_data_copy, unfold,
};
use crate::{AppState, FormIntent};

// --- Opening ---

/// The editor on a copy of `test-data` whose source `modele` reads `model` (a file of
/// `model-editor/`), its `app.json` changed by `edit`; it opens without warning.
pub(crate) fn editor_on(model: &str, edit: impl FnOnce(&mut Value)) -> (TempDir, AppState) {
    let dir = test_data_copy();
    let path = dir.path().join("model-editor/app.json");
    let text = std::fs::read_to_string(&path).expect("read");
    let mut app: Value = serde_json::from_str(&text).expect("JSON");
    app["sources"][0]["file"] = json!(model);
    edit(&mut app);
    std::fs::write(&path, app.to_string()).expect("write");
    let state = open_editor_at(&path);
    assert_eq!(state.status_bar(), None, "{:?}", state.warnings);
    (dir, state)
}

/// The editor on the metamodel, `app.json` changed by `edit`.
pub(crate) fn metamodel_editor(edit: impl FnOnce(&mut Value)) -> (TempDir, AppState) {
    editor_on("metamodel.model.json", edit)
}

/// The constraint `name` of the class `class` selected in the tree: the form shows it.
pub(crate) fn select_constraint(state: &mut AppState, class: &str, name: &str) {
    unfold(state, &format!("Classe : {class}"));
    select(state, &format!("Contrainte : {name}"));
}

/// Adds the chooser `chooser` (with the identifier `essai`) to `app`, and makes it that of the
/// path of a `Cycle`: the constraint `cycleHeritage` of `Class` opens it.
fn with_test_chooser(app: &mut Value, mut chooser: Value) {
    chooser["_type_"] = json!("TreeChooser");
    chooser["id"] = json!("essai");
    app["choosers"]
        .as_array_mut()
        .expect("choosers")
        .push(chooser);
    let cycle = app["presentations"]["items"]
        .as_array_mut()
        .expect("presentations")
        .iter_mut()
        .find(|p| p["class"] == "Cycle")
        .expect("Cycle");
    cycle["features"] = json!([ { "path": "path", "chooser": "essai" } ]);
}

/// The editor on the metamodel, with the dialog of the test chooser `chooser` open from the
/// path `superClass` of the row `Cycle` of the constraint `cycleHeritage` of `Class`.
fn class_dialog(chooser: Value) -> (TempDir, AppState) {
    let (dir, mut state) = metamodel_editor(|app| with_test_chooser(app, chooser));
    select_constraint(&mut state, "Class", "cycleHeritage");
    open_from_row(&mut state, "Cycle", 0, "Chemin");
    (dir, state)
}

/// The content field of the form and its rows.
fn content(state: &AppState) -> (ContentCell, Vec<RowLine>) {
    let shown = form(state, FORM);
    let cell = shown
        .form()
        .expect("a form")
        .cells
        .iter()
        .find_map(|cell| match cell {
            FormCell::Content(content) => Some(content.clone()),
            _ => None,
        })
        .expect("a content field");
    let rows = shown
        .content_lines(&cell)
        .iter()
        .filter_map(|line| match line {
            ContentLine::Row(row) => Some(row.clone()),
            _ => None,
        })
        .collect();
    (cell, rows)
}

/// The `n`-th row of the content whose object is of the class `class` (its name in the model).
fn row_of_class(state: &AppState, class: &str, n: usize) -> (ContentCell, RowLine) {
    let (cell, rows) = content(state);
    let model = model(state);
    let row = rows
        .into_iter()
        .filter(|row| model.class(row.class).name() == class)
        .nth(n)
        .unwrap_or_else(|| panic!("no row {class} {n}"));
    (cell, row)
}

/// The button of the field `label` of the `n`-th row of class `class`, and the intent of its
/// click.
fn row_button(
    state: &AppState,
    class: &str,
    n: usize,
    label: &str,
) -> Option<(ChooserButton, Intent)> {
    let (cell, row) = row_of_class(state, class, n);
    let shown = form(state, FORM);
    let scoped = shown.row(&cell, &row);
    let row_form = shown.row_form(row.class).expect("a row form");
    let field = row_form
        .fields
        .iter()
        .find(|f| f.label == label)
        .unwrap_or_else(|| panic!("no field {label}"));
    let button = match &field.cell {
        FormCell::Widget(widget) => scoped.chooser(widget),
        FormCell::Link(link) => scoped.link_chooser(link),
        other => panic!("{other:?}"),
    }?;
    Some((button, scoped.chooser_intent(&button)))
}

/// Opens the dialog of the field `label` of the `n`-th row of class `class`, by its button.
pub(crate) fn open_from_row(state: &mut AppState, class: &str, n: usize, label: &str) {
    let (button, intent) = row_button(state, class, n, label).expect("a chooser button");
    assert!(button.enabled, "{label}");
    state.dispatch(intent);
    state.prepare();
    assert!(state.chooser().is_some(), "no dialog open");
}

/// The text of the field `label` of the `n`-th row of class `class`, in the copy.
pub(crate) fn row_text(state: &AppState, class: &str, n: usize, label: &str) -> String {
    let (cell, row) = row_of_class(state, class, n);
    let shown = form(state, FORM);
    let scoped = shown.row(&cell, &row);
    let row_form = shown.row_form(row.class).expect("a row form");
    let field = row_form
        .fields
        .iter()
        .find(|f| f.label == label)
        .unwrap_or_else(|| panic!("no field {label}"));
    match &field.cell {
        FormCell::Widget(widget) => match scoped.value(widget) {
            FieldValue::Text(text) => text,
            other => panic!("{other:?}"),
        },
        other => panic!("{other:?}"),
    }
}

/// Types `text` in the field `label` of the `n`-th row of class `class`, then leaves it.
fn type_in_row(state: &mut AppState, class: &str, n: usize, label: &str, text: &str) {
    let intents = {
        let (cell, row) = row_of_class(state, class, n);
        let shown = form(state, FORM);
        let scoped = shown.row(&cell, &row);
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
        state.dispatch(intent);
        state.prepare();
    }
}

/// Gives the path `text` to the field `label` of the `n`-th row of class `class`, as its choice
/// dialog would: a path cannot be typed in the editor.
fn choose_path(state: &mut AppState, class: &str, n: usize, label: &str, text: &str) {
    let intent = {
        let (cell, row) = row_of_class(state, class, n);
        let shown = form(state, FORM);
        let scoped = shown.row(&cell, &row);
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
    state.dispatch(intent);
    state.prepare();
}

/// The list of the reference of label `label` in the form of the object shown.
pub(crate) fn link_cell<'a>(state: &'a AppState, label: &str) -> &'a crate::form::LinkCell {
    let shown = form(state, FORM);
    shown
        .form()
        .expect("a form")
        .cells
        .windows(2)
        .find_map(|pair| match pair {
            [FormCell::Label(l), FormCell::Link(link)] if l == label => Some(link),
            _ => None,
        })
        .unwrap_or_else(|| panic!("no reference field {label}"))
}

// --- Reading the dialog ---

pub(crate) fn model(state: &AppState) -> &Model {
    state.app.as_ref().expect("app").context.document().model()
}

pub(crate) fn store(state: &AppState) -> &Store {
    state.app.as_ref().expect("app").context.document().store()
}

pub(crate) fn dialog(state: &AppState) -> &ChooserState {
    state
        .app
        .as_ref()
        .expect("app")
        .chooser
        .as_ref()
        .expect("a dialog open")
}

/// The identifier of `obj`, or the literal that names it, or its class name between brackets.
fn name_of(state: &AppState, obj: ObjectId) -> String {
    let store = store(state);
    let class = model(state).class(store.class_of(obj));
    let literal = || {
        let name = class.attribute("name")?;
        match (
            model(state).attribute(name).attr_type(),
            store.get(obj, name),
        ) {
            (
                ortelia_model::metamodel::AttrType::Enum(names),
                ortelia_model::value::Value::Enum(index),
            ) => Some(model(state).enum_type(names).literals()[index as usize].as_str()),
            _ => None,
        }
    };
    let name = store.identifier_of(obj).or_else(literal);
    name.map_or_else(|| format!("[{}]", class.name()), str::to_owned)
}

/// The rows of the dialog: the identifier of their object, indented by two spaces per depth.
pub(crate) fn rows(state: &AppState) -> Vec<String> {
    dialog(state)
        .rows
        .iter()
        .map(|row| {
            let obj = *row.path.last().expect("a path");
            format!("{}{}", "  ".repeat(row.path.len() - 1), name_of(state, obj))
        })
        .collect()
}

/// The identifiers of the children rows of the row `row`, those just below it.
pub(crate) fn children_of(state: &AppState, row: usize) -> Vec<String> {
    let rows = &dialog(state).rows;
    let depth = rows[row].path.len();
    rows[row + 1..]
        .iter()
        .take_while(|r| r.path.len() > depth)
        .filter(|r| r.path.len() == depth + 1)
        .map(|r| name_of(state, *r.path.last().expect("a path")))
        .collect()
}

/// The index of the row reached from the source by the identifiers `path`.
pub(crate) fn row_at(state: &AppState, path: &[&str]) -> usize {
    dialog(state)
        .rows
        .iter()
        .position(|row| {
            row.path.len() == path.len() + 1
                && row.path[1..]
                    .iter()
                    .zip(path)
                    .all(|(&obj, name)| name_of(state, obj) == *name)
        })
        .unwrap_or_else(|| panic!("no row {path:?} in {:?}", rows(state)))
}

/// The identifiers of the selected row from the source; `None` without selection.
pub(crate) fn selected(state: &AppState) -> Option<Vec<String>> {
    let (path, _) = dialog(state).selected.as_ref()?;
    Some(path[1..].iter().map(|&obj| name_of(state, obj)).collect())
}

pub(crate) fn apply_intent(state: &mut AppState, intent: ChooserIntent) {
    state.dispatch(Intent::Chooser(intent));
    state.prepare();
}

/// Clicks on the row reached by `path`.
pub(crate) fn click(state: &mut AppState, path: &[&str]) {
    let row = row_at(state, path);
    apply_intent(state, ChooserIntent::Click { row });
}

/// Unfolds or folds the row reached by `path`.
pub(crate) fn toggle(state: &mut AppState, path: &[&str]) {
    let row = row_at(state, path);
    apply_intent(state, ChooserIntent::Toggle { row });
}

fn node(state: &AppState, path: &[&str]) -> NodeView {
    let row = row_at(state, path);
    state.chooser().expect("a dialog").node(row).expect("a row")
}

pub(crate) fn modified(state: &AppState) -> bool {
    form(state, FORM).modified()
}

/// The editor on the metamodel, the constraint `facetteMotif` of `DataType` selected and the
/// dialog of the path of its comparison open (chooser `chemin-attribut`).
pub(crate) fn pattern_dialog() -> (TempDir, AppState) {
    let (dir, mut state) = metamodel_editor(|_| {});
    select_constraint(&mut state, "DataType", "facetteMotif");
    open_from_row(&mut state, "Compare", 0, "Chemin");
    (dir, state)
}

// --- Rows ---

/// Scenario "Propriétés d'une classe": the attributes, then the references, of `Class`.
#[test]
fn properties_of_a_class() {
    let (_dir, state) = class_dialog(json!({ "presentations": "choix-propriete-directe",
        "source": "..", "selectable": [ { "class": "Reference" } ], "result": "Path" }));
    assert_eq!(rows(&state)[0], "Class");
    assert_eq!(
        children_of(&state, 0),
        [
            "name",
            "abstract",
            "qualified",
            "superClass",
            "attributes",
            "references",
            "constraints"
        ]
    );
}

/// Scenario "Cible d'une référence non contenante": the child `type` of a reference, not in
/// line, is the class it designates.
#[test]
fn target_of_a_non_containment_reference() {
    let (_dir, mut state) = metamodel_editor(|app| {
        app["presentationSets"].as_array_mut().expect("sets").push(
            json!({ "name": "cibles", "extends": "choix-propriete", "presentations": [
                { "class": "Reference", "tree": { "children": [ { "path": "type" } ] } } ] }),
        );
        with_test_chooser(
            app,
            json!({ "presentations": "cibles", "source": "..",
                "selectable": [ { "class": "Reference" } ], "result": "Path" }),
        );
    });
    select_constraint(&mut state, "Class", "cycleHeritage");
    open_from_row(&mut state, "Cycle", 0, "Chemin");
    // The current value `superClass` is found: the row is selected, not unfolded.
    toggle(&mut state, &["superClass"]);
    assert_eq!(
        children_of(&state, row_at(&state, &["superClass"])),
        ["Class"]
    );
}

/// Scenario "Référence multiple non dépliée", and "Référence simple": the type of a single
/// reference is put in line, a list of references is a leaf; only a single reference can be
/// chosen.
#[test]
fn single_references_unfolded() {
    let simple = json!({ "_type_": "Or", "conditions": [
        { "_type_": "Not", "condition": { "_type_": "IsSet", "path": "upperBound" } },
        { "_type_": "Compare", "path": "upperBound", "op": "EQ", "value": "1" } ] });
    let (_dir, mut state) = class_dialog(json!({ "presentations": "choix-propriete",
        "source": "..", "selectable": [ { "class": "Reference", "when": simple } ],
        "result": "Path" }));
    let attributes = row_at(&state, &["attributes"]);
    assert!(!dialog(&state).rows[attributes].expandable);
    assert!(!dialog(&state).rows[attributes].selectable);
    let super_class = row_at(&state, &["superClass"]);
    assert!(dialog(&state).rows[super_class].selectable);
    toggle(&mut state, &["superClass"]);
    assert_eq!(
        children_of(&state, row_at(&state, &["superClass"])),
        [
            "name",
            "abstract",
            "qualified",
            "superClass",
            "attributes",
            "references",
            "constraints"
        ]
    );
}

/// Scenario "Classe atteinte deux fois": the rows `superClass` of depth 1 and 2 are unfolded
/// apart.
#[test]
fn class_reached_twice() {
    let (_dir, mut state) = class_dialog(json!({ "presentations": "choix-propriete",
        "source": "..", "selectable": [ { "class": "Reference" } ], "result": "Path" }));
    toggle(&mut state, &["superClass"]);
    toggle(&mut state, &["superClass", "superClass"]);
    assert!(node(&state, &["superClass"]).expanded);
    assert!(node(&state, &["superClass", "superClass"]).expanded);
    assert_eq!(node(&state, &["superClass", "superClass"]).depth, 2);
    toggle(&mut state, &["superClass"]);
    assert!(!node(&state, &["superClass"]).expanded);
    toggle(&mut state, &["superClass"]);
    assert!(node(&state, &["superClass", "superClass"]).expanded);
}

/// Scenario "Héritage cyclique": `A` inherits from `B`, which inherits from `A`; the properties
/// of each once, those inherited from `B` first.
#[test]
fn inheritance_cycle() {
    let dir = test_data_copy();
    let model = json!({ "formatVersion": "0.11", "packages": [ { "name": "p", "classes": [
        { "name": "A", "superClass": "B",
          "attributes": [ { "name": "a", "type": "String" } ],
          "constraints": [ { "name": "c", "condition": { "_type_": "Cycle", "path": "x" } } ] },
        { "name": "B", "superClass": "A",
          "attributes": [ { "name": "b", "type": "String" } ] } ] } ] });
    std::fs::write(
        dir.path().join("model-editor/cycle.model.json"),
        model.to_string(),
    )
    .expect("write");
    let path = dir.path().join("model-editor/app.json");
    let mut app: Value =
        serde_json::from_str(&std::fs::read_to_string(&path).expect("read")).expect("JSON");
    app["sources"][0]["file"] = json!("cycle.model.json");
    with_test_chooser(
        &mut app,
        json!({ "presentations": "choix-propriete", "source": "..",
            "selectable": [ { "class": "Attribute" } ], "result": "Path" }),
    );
    std::fs::write(&path, app.to_string()).expect("write");
    let mut state = open_editor_at(&path);
    select_constraint(&mut state, "A", "c");
    open_from_row(&mut state, "Cycle", 0, "Chemin");
    assert_eq!(rows(&state), ["A", "  b", "  a"]);
}

// --- Source ---

/// Scenario "Conteneur de l'objet montré": from a row of the condition of `bornes`, at any
/// depth, the root is the class `Feature`.
#[test]
fn container_of_the_object_shown() {
    let (_dir, mut state) = metamodel_editor(|_| {});
    select_constraint(&mut state, "Feature", "bornes");
    let (_, rows_of_content) = content(&state);
    let compares = rows_of_content
        .iter()
        .filter(|row| model(&state).class(row.class).name() == "Compare")
        .count();
    assert!(compares >= 2, "{compares}");
    // The last comparison, the deepest.
    open_from_row(&mut state, "Compare", compares - 1, "Chemin");
    assert_eq!(rows(&state)[0], "Feature");
}

/// Scenario "Chemin absolu": a chooser of source `/model` shows the model edited at its root.
#[test]
fn absolute_source() {
    let (_dir, state) = class_dialog(json!({ "presentations": "choix-classe",
        "source": "/model", "selectable": [ { "class": "Class" } ], "result": "Path" }));
    let root = *dialog(&state).rows[0].path.last().expect("a path");
    assert_eq!(
        model(&state).class(store(&state).class_of(root)).name(),
        "Model"
    );
}

// --- Selection ---

/// Scenarios "Attribut seul choisissable" and "Choisir grisé": only the attributes can be
/// chosen; a click selects `baseType`, and « Choisir » is greyed.
#[test]
fn attribute_only() {
    let (_dir, mut state) = pattern_dialog();
    let selectable = |state: &AppState, path: &[&str]| {
        state
            .chooser()
            .expect("a dialog")
            .selectable(row_at(state, path))
    };
    assert!(selectable(&state, &["name"]));
    assert!(selectable(&state, &["pattern"]));
    assert!(!selectable(&state, &["baseType"]));
    assert!(!state.chooser().expect("a dialog").selectable(0));
    click(&mut state, &["baseType"]);
    assert_eq!(selected(&state), Some(vec!["baseType".to_owned()]));
    assert!(node(&state, &["baseType"]).selected);
    assert!(!state.chooser().expect("a dialog").can_choose());
    // « Choisir » greyed gives nothing.
    apply_intent(&mut state, ChooserIntent::Choose);
    assert!(state.chooser().is_some());
}

/// Scenario "Double-clic sur un attribut": the dialog closes, and the answer is written as by
/// « Choisir »; a double click on another row unfolds it.
#[test]
fn double_click() {
    let (_dir, mut state) = pattern_dialog();
    let base_type = row_at(&state, &["baseType"]);
    assert!(node(&state, &["baseType"]).expanded);
    apply_intent(&mut state, ChooserIntent::DoubleClick { row: base_type });
    assert!(!node(&state, &["baseType"]).expanded);
    let pattern = row_at(&state, &["pattern"]);
    apply_intent(&mut state, ChooserIntent::DoubleClick { row: pattern });
    assert!(state.chooser().is_none());
    assert_eq!(row_text(&state, "Compare", 0, "Chemin"), "pattern");
    assert!(modified(&state));
}

/// Scenario "Annuler": nothing changes.
#[test]
fn cancel() {
    let (_dir, mut state) = pattern_dialog();
    click(&mut state, &["pattern"]);
    apply_intent(&mut state, ChooserIntent::Cancel);
    assert!(state.chooser().is_none());
    assert_eq!(row_text(&state, "Compare", 0, "Chemin"), "baseType.name");
    assert!(!modified(&state));
}

/// While the dialog is open, the rest of the window receives nothing.
#[test]
fn modal() {
    let (_dir, mut state) = pattern_dialog();
    choose_path(&mut state, "Compare", 0, "Chemin", "pattern");
    state.dispatch(Intent::Save);
    state.prepare();
    assert!(state.chooser().is_some());
    assert_eq!(row_text(&state, "Compare", 0, "Chemin"), "baseType.name");
    assert!(!modified(&state));
}

// --- Current value ---

/// Scenario "Chemin pointé retrouvé".
#[test]
fn dotted_path_found() {
    let (_dir, state) = pattern_dialog();
    assert!(node(&state, &["baseType"]).expanded);
    assert_eq!(
        selected(&state),
        Some(vec!["baseType".to_owned(), "name".to_owned()])
    );
    assert!(node(&state, &["baseType", "name"]).selected);
}

/// Folding a row above the selection hides it: the selection moves to the folded row, as in a
/// tree view, and « Choisir » follows it (`baseType`, a reference, can be chosen by this
/// chooser). The interface scrolls to the row selected.
#[test]
fn folding_moves_the_selection() {
    let (_dir, mut state) = pattern_dialog();
    let selected_row = row_at(&state, &["baseType", "name"]);
    assert_eq!(
        state.chooser().expect("a dialog").selected_row(),
        Some(selected_row)
    );
    toggle(&mut state, &["baseType"]);
    assert_eq!(selected(&state), Some(vec!["baseType".to_owned()]));
    let dialog = state.chooser().expect("a dialog");
    assert_eq!(dialog.selected_row(), Some(row_at(&state, &["baseType"])));
    assert_eq!(
        dialog.can_choose(),
        dialog.selectable(row_at(&state, &["baseType"]))
    );
    // Unfolded again, the selection stays on `baseType`.
    toggle(&mut state, &["baseType"]);
    assert_eq!(selected(&state), Some(vec!["baseType".to_owned()]));
}

/// Closing the window while the dialog is open: the dialog of the unsaved changes is drawn
/// instead of it, never under it; Annuler brings it back.
#[test]
fn close_of_the_window() {
    let (_dir, mut state) = metamodel_editor(|_| {});
    select_constraint(&mut state, "DataType", "facetteMotif");
    choose_path(&mut state, "Compare", 0, "Chemin", "pattern");
    state.dispatch(Intent::form(FORM, FormIntent::Apply));
    state.prepare();
    open_from_row(&mut state, "Compare", 0, "Chemin");
    assert!(state.chooser().is_some());
    state.dispatch(Intent::RequestClose);
    state.prepare();
    assert!(state.chooser().is_none());
    assert!(
        state.dialog().is_some(),
        "the dialog of the unsaved changes"
    );
    assert!(!state.quit_requested());
    state.dispatch(Intent::CloseDialog);
    state.prepare();
    assert!(state.chooser().is_some());
}

/// Each opening of a dialog has its own number: the interface scrolls once per opening.
#[test]
fn number_of_an_opening() {
    let (_dir, mut state) = pattern_dialog();
    let first = state.chooser().expect("a dialog").opening();
    apply_intent(&mut state, ChooserIntent::Cancel);
    open_from_row(&mut state, "Compare", 0, "Chemin");
    assert_ne!(state.chooser().expect("a dialog").opening(), first);
}

/// Scenario "Chemin introuvable": the path typed, not applied, is that of the copy.
#[test]
fn path_not_found() {
    let (_dir, mut state) = metamodel_editor(|_| {});
    select_constraint(&mut state, "DataType", "facetteMotif");
    choose_path(&mut state, "Compare", 0, "Chemin", "baseType.inconnu");
    open_from_row(&mut state, "Compare", 0, "Chemin");
    assert!(node(&state, &["baseType"]).expanded);
    assert_eq!(selected(&state), None);
}

/// Scenarios "Classe actuelle" and "Super-classe" (`form-view`): the list of the super class
/// has an active button; its dialog unfolds the package `ortelia` and selects `Type`.
#[test]
fn current_class() {
    let (_dir, mut state) = metamodel_editor(|_| {});
    select(&mut state, "Classe : DataType");
    let button = form(&state, FORM)
        .link_chooser(link_cell(&state, "Super-classe"))
        .expect("a chooser button");
    assert!(button.enabled);
    state.dispatch(form(&state, FORM).chooser_intent(&button));
    state.prepare();
    assert!(
        dialog(&state)
            .expanded
            .contains(&dialog(&state).rows[0].path)
    );
    assert!(node(&state, &["[Model]", "ortelia"]).expanded);
    assert_eq!(
        selected(&state),
        Some(vec![
            "[Model]".to_owned(),
            "ortelia".to_owned(),
            "Type".to_owned()
        ])
    );
}

// --- Answer ---

/// Scenarios "Chemin à travers une référence" and "Propriété héritée": the identifiers of the
/// rows below the source, joined by points; an object put in line is not in the text.
#[test]
fn path_answers() {
    let (_dir, mut state) = metamodel_editor(|_| {});
    select_constraint(&mut state, "DataType", "facetteMotif");
    choose_path(&mut state, "Compare", 0, "Chemin", "pattern");
    open_from_row(&mut state, "Compare", 0, "Chemin");
    toggle(&mut state, &["baseType"]);
    click(&mut state, &["baseType", "name"]);
    apply_intent(&mut state, ChooserIntent::Choose);
    assert_eq!(row_text(&state, "Compare", 0, "Chemin"), "baseType.name");
    open_from_row(&mut state, "Compare", 0, "Chemin");
    click(&mut state, &["name"]);
    apply_intent(&mut state, ChooserIntent::Choose);
    assert_eq!(row_text(&state, "Compare", 0, "Chemin"), "name");
}

/// Scenarios "Chemin choisi puis appliqué" and "Valeur choisie dans un champ non modifiable"
/// (`form-editing`): the form modified, the document unchanged until Apply.
#[test]
fn path_chosen_then_applied() {
    let (_dir, mut state) = pattern_dialog();
    click(&mut state, &["pattern"]);
    apply_intent(&mut state, ChooserIntent::Choose);
    assert!(modified(&state));
    let compare = |state: &AppState| {
        let store = store(state);
        let class = store.model().class_id("Compare").expect("Compare");
        let path = store.model().class(class).attribute("path").expect("path");
        store
            .descendants(shown(state))
            .into_iter()
            .find(|&obj| store.class_of(obj) == class)
            .map(|obj| match store.get(obj, path) {
                ortelia_model::value::Value::Str(text) => text.to_owned(),
                other => panic!("{other:?}"),
            })
            .expect("a comparison")
    };
    assert_eq!(compare(&state), "baseType.name");
    form_intent(&mut state, FormIntent::Apply);
    assert!(!modified(&state));
    assert_eq!(compare(&state), "pattern");
}

/// Scenario "Même valeur": the form is not modified.
#[test]
fn same_value() {
    let (_dir, mut state) = pattern_dialog();
    apply_intent(&mut state, ChooserIntent::Choose);
    assert!(state.chooser().is_none());
    assert_eq!(row_text(&state, "Compare", 0, "Chemin"), "baseType.name");
    assert!(!modified(&state));
}

/// Scenario "Classe choisie": the class chosen is the target of the list of the super class.
#[test]
fn class_chosen() {
    let (_dir, mut state) = editor_on("../annuaire/annuaire.model.json", |_| {});
    select(&mut state, "Classe : Annuaire");
    let button = form(&state, FORM)
        .link_chooser(link_cell(&state, "Super-classe"))
        .expect("a chooser button");
    state.dispatch(form(&state, FORM).chooser_intent(&button));
    state.prepare();
    assert_eq!(selected(&state), None);
    toggle(&mut state, &["[Model]"]);
    toggle(&mut state, &["[Model]", "annuaire"]);
    click(&mut state, &["[Model]", "annuaire", "Personne"]);
    apply_intent(&mut state, ChooserIntent::Choose);
    let shown_form = form(&state, FORM);
    let choice = shown_form.link_choice(link_cell(&state, "Super-classe"));
    assert_eq!(choice.text, "Classe : Personne");
    assert!(matches!(choice.target, LinkTarget::Object(_)));
    assert!(modified(&state));
}

// --- Button of a field ---

/// Scenarios "Chemin d'une comparaison" (`form-view`) and "Chemin non saisi" (`model-editor`): the
/// button of the field `Chemin` is active, but its text cannot be typed: a text typed is ignored.
#[test]
fn button_of_a_comparison() {
    let (_dir, mut state) = metamodel_editor(|_| {});
    select_constraint(&mut state, "DataType", "facetteMotif");
    let (button, _) = row_button(&state, "Compare", 0, "Chemin").expect("a button");
    assert!(button.enabled);
    type_in_row(&mut state, "Compare", 0, "Chemin", "pattern");
    assert_eq!(row_text(&state, "Compare", 0, "Chemin"), "baseType.name");
}

/// The answer of a dialog is only written in a field that cites a chooser: the value of a
/// comparison, without one, keeps its text.
#[test]
fn answer_needs_a_chooser() {
    let (_dir, mut state) = metamodel_editor(|_| {});
    select_constraint(&mut state, "DataType", "facetteMotif");
    let before = row_text(&state, "Compare", 0, "Valeur");
    choose_path(&mut state, "Compare", 0, "Valeur", "autre");
    assert_eq!(row_text(&state, "Compare", 0, "Valeur"), before);
    assert!(!modified(&state));
}

/// Scenario "Formulaire sans objet" (`form-view`): no button is active.
#[test]
fn form_without_object() {
    let (_dir, state) = metamodel_editor(|_| {});
    let shown = form(&state, FORM);
    assert!(shown.object().is_none());
    let Some(grid) = shown.form() else {
        return;
    };
    for cell in &grid.cells {
        let button = match cell {
            FormCell::Widget(field) => shown.chooser(field),
            FormCell::Link(link) => shown.link_chooser(link),
            _ => None,
        };
        assert!(button.is_none_or(|b| !b.enabled));
    }
}

/// Scenario "Source en lecture seule" (`form-view`): the button is disabled, and its intent
/// opens nothing.
#[test]
fn read_only_source() {
    let (_dir, mut state) = editor_on("../annuaire/annuaire.model.json", |app| {
        app["sources"][0]["readOnly"] = json!(true);
    });
    select(&mut state, "Classe : Personne");
    let button = form(&state, FORM)
        .link_chooser(link_cell(&state, "Super-classe"))
        .expect("a chooser button");
    assert!(!button.enabled);
    state.dispatch(form(&state, FORM).chooser_intent(&button));
    state.prepare();
    assert!(state.chooser().is_none());
}

// --- Texts ---

/// Scenarios "Boîte en français" and "Boîte en anglais" (`ui-texts`): the title is the label
/// of the field, and the texts follow the language.
#[test]
fn texts_of_the_dialog() {
    let (_dir, mut state) = pattern_dialog();
    let texts = |state: &AppState| {
        let dialog = state.chooser().expect("a dialog");
        (
            dialog.title().to_owned(),
            dialog.choose_text().to_owned(),
            dialog.cancel_text().to_owned(),
            state.texts().chooser_open.clone(),
        )
    };
    assert_eq!(
        texts(&state),
        (
            "Chemin".into(),
            "Choisir".into(),
            "Annuler".into(),
            "Choisir…".into()
        )
    );
    state.dispatch(Intent::SetLanguage("en".into()));
    state.prepare();
    assert_eq!(
        texts(&state),
        (
            "Path".into(),
            "Choose".into(),
            "Cancel".into(),
            "Choose…".into()
        )
    );
}

// --- Labels of the rows ---

/// The names of the classes whose labels the tree of the chooser `id` prepares, sorted.
fn prepared_classes(state: &AppState, id: &str) -> Vec<String> {
    let opened = state.app.as_ref().expect("app");
    let app = opened.context.app();
    let model = opened.context.document().model();
    let index = app
        .choosers
        .iter()
        .position(|chooser| chooser.id == id)
        .expect("chooser");
    let children = &opened.chooser_trees[index].children;
    let mut names: Vec<String> = shown_classes(app, model, &opened.layout, index, children)
        .into_iter()
        .map(|class| model.class(class).name().to_owned())
        .collect();
    names.sort();
    names
}

/// The classes of the metamodel among [`prepared_classes`]: the conditions of the configuration
/// cite the same choosers.
fn prepared_metamodel_classes(state: &AppState, id: &str) -> Vec<String> {
    let model = state.app.as_ref().expect("app").context.document().model();
    let mut names = prepared_classes(state, id);
    names.retain(|name| model.metamodel_class(name).is_some());
    names
}

/// Only the classes that a chooser can show have their labels prepared, as for a tree view: a
/// missing key of a class never shown in its tree is not reported. From an absolute source,
/// the tree of its set.
#[test]
fn labels_of_an_absolute_source() {
    let (_dir, state) = metamodel_editor(|_| {});
    assert_eq!(
        prepared_classes(&state, "classe"),
        ["Class", "ImportedModels", "Model", "Package", "Workspace"]
    );
}

/// From `..`, the containers of the objects that a form shows with the button: a constraint
/// (its conditions in lines) or a condition, then the tree of the set.
#[test]
fn labels_of_the_container() {
    let (_dir, state) = metamodel_editor(|_| {});
    let classes = prepared_classes(&state, "chemin-attribut");
    for shown in ["Attribute", "Class", "Reference"] {
        assert!(classes.iter().any(|c| c == shown), "{shown}: {classes:?}");
    }
    for never in ["Package", "Model", "Workspace", "Enum", "BaseType"] {
        assert!(!classes.iter().any(|c| c == never), "{never}: {classes:?}");
    }
}

/// From `.`, the objects that a form shows with the button: a `Cycle`, whose form cites the
/// chooser, and a constraint, whose lines do. A section of icon too, whose rules have conditions:
/// as it is no node of the tree, its children are not declared, and all of these can show.
#[test]
fn labels_of_the_object_shown() {
    let (_dir, state) = metamodel_editor(|app| {
        with_test_chooser(
            app,
            json!({ "presentations": "choix-classe", "source": ".",
                    "selectable": [ { "class": "Class" } ], "result": "Path" }),
        );
    });
    assert_eq!(
        prepared_metamodel_classes(&state, "essai"),
        [
            "Among",
            "And",
            "Compare",
            "CompareAttributes",
            "Constraint",
            "Cycle",
            "In",
            "InValue",
            "InstanceOf",
            "IsSet",
            "Not",
            "Or",
            "Unique"
        ]
    );
    // A class that shows no condition, even in its lines, is not one of them.
    let all = prepared_classes(&state, "essai");
    assert!(all.iter().any(|c| c == "TreeChooser"), "{all:?}");
    for never in ["Channel", "Language", "Application"] {
        assert!(!all.iter().any(|c| c == never), "{never}: {all:?}");
    }
}
