//! Tests of the content fields of a form in the presentation (specification `form-contents`,
//! deltas of `validation` and `default-values`): the rows of the condition of a constraint in
//! the model editor, and a small application whose groups hold members and rules.

use serde_json::json;
use tempfile::TempDir;

use crate::form::{
    ContentCell, ContentLine, FieldKind, FieldValue, FormCell, FormRef, RowLine, Slot,
};
use crate::model_editor_tests::{
    FORM, create_in, form_intent, metamodel_in_the_editor, problems, select, shown, unfold,
};
use crate::test_support::{cells_of, folder, form, open_dir};
use crate::tree::tests::{row as tree_row, tree_intent};
use crate::{AppState, FormIntent, Intent, TreeIntent};
use ortelia_model::analysis;
use ortelia_model::condition::ConditionDef;
use ortelia_model::metamodel::ClassId;
use ortelia_model::store::ObjectId;
use ortelia_model::validation::{ProblemKind, Severity};
use ortelia_model::value::Value;

// --- Reading ---

/// The content field of the form `view`: its first.
/// The first content of the view `view` shown in rows or in a table, with the form that shows it:
/// that of the view, or of an object that it contains.
fn content_in<'a>(state: &'a AppState, view: &str) -> (FormRef<'a>, &'a ContentCell) {
    (cells_of(form(state, view)).into_iter())
        .find_map(|(form, cell)| match cell {
            FormCell::Content(content) if !content.is_form() && !content.has_row_form() => {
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

// --- Changing ---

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

/// The editor on a copy of `examples`, with a constraint just created in `Personne`, whose
/// condition is of class `class`.
fn new_constraint(class: &str) -> (TempDir, AppState) {
    let dir = crate::model_editor_tests::examples_copy();
    let app = dir.path().join("model-editor/app.json");
    let mut state = crate::model_editor_tests::open_editor_at(&app);
    create_in(&mut state, "Classe : Personne", "nouvelle-contrainte");
    choose_empty(&mut state, class);
    (dir, state)
}

fn modified(state: &AppState) -> bool {
    form(state, FORM).modified()
}

// --- Rows read in the document ---

/// Scenarios "Condition de `bornes`", "Ligne d'une comparaison", "Ligne d'une négation" and
/// "Bouts de la liste".
#[test]
fn condition_of_bornes() {
    let (_dir, state) = bornes();
    let expected = [
        ("Ou", 0),
        ("Non", 1),
        ("Valeur renseignée", 2),
        ("Comparaison", 1),
        ("Comparaison d'attributs", 1),
        ("Et", 1),
        ("Non", 2),
        ("Valeur renseignée", 3),
        ("Comparaison", 2),
    ];
    let expected: Vec<(String, usize)> = expected
        .iter()
        .map(|(c, d)| ((*c).to_owned(), *d))
        .collect();
    assert_eq!(outline(&state), expected);
    let compare = nth_row(&state, "Comparaison", 0);
    assert_eq!(
        row_values(&state, &compare),
        pairs(&[
            ("Chemin", "upperBound"),
            ("Opérateur", "="),
            ("Valeur", "-1")
        ])
    );
    let not = nth_row(&state, "Non", 0);
    assert_eq!(row_values(&state, &not), []);
    let is_set = nth_row(&state, "Valeur renseignée", 0);
    assert_eq!(
        row_values(&state, &is_set),
        pairs(&[("Chemin", "lowerBound")])
    );
    // The conditions of the `Ou`: the first cannot go up, the last cannot go down.
    let of_or: Vec<RowLine> = rows(&state)
        .into_iter()
        .filter(|row| row.depth == 1)
        .collect();
    assert_eq!(of_or.first().and_then(|row| row.moves), Some((false, true)));
    assert_eq!(of_or.last().and_then(|row| row.moves), Some((true, false)));
    // A single reference: no button that moves or removes, the empty entry.
    let or = nth_row(&state, "Ou", 0);
    assert_eq!((or.moves, or.removable, or.single), (None, false, true));
    assert!(!modified(&state));
}

/// Scenarios "Classes d'une condition" and "Classes en anglais".
#[test]
fn classes_of_a_condition() {
    let (_dir, mut state) = bornes();
    let or = nth_row(&state, "Ou", 0);
    let texts = |state: &AppState| -> Vec<String> {
        form(state, FORM)
            .content_classes(or.reference)
            .iter()
            .map(|(_, text)| text.clone())
            .collect()
    };
    assert_eq!(
        texts(&state),
        [
            "Comparaison",
            "Valeur parmi",
            "Valeur renseignée",
            "Comparaison d'attributs",
            "Instance d'une classe",
            "Unicité",
            "Cycle",
            "Et",
            "Ou",
            "Non"
        ]
    );
    assert_eq!(class_text(&state, &or), "Ou");
    run(&mut state, Intent::SetLanguage("en".into()));
    assert_eq!(
        texts(&state),
        [
            "Comparison",
            "Value among",
            "Value set",
            "Comparison of attributes",
            "Instance of a class",
            "Uniqueness",
            "Cycle",
            "And",
            "Or",
            "Not"
        ]
    );
}

// --- A small application: groups, their members (two at most) and their rules (not ordered) ---

const MODEL: &str = r#"{ "formatVersion": "0.9", "packages": [ { "name": "p", "classes": [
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
    let app = json!({ "formatVersion": "0.42", "id": "t", "name": "T", "icons": {}, "actions": {}, "labels": { "languages": [{ "code": "fr" }] },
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

/// Scenario "Formulaire sans objet".
#[test]
fn form_without_object() {
    let dir = groups_app("members");
    let state = open_dir(&dir);
    assert_eq!(form(&state, GROUP).object(), None);
    assert_eq!(lines_of(&state, GROUP), []);
}

/// Scenario "Liste à sa borne supérieure".
#[test]
fn list_at_its_upper_bound() {
    let (_dir, mut state) = group_selected("members", "g");
    let members = rows_of(&state, GROUP);
    assert_eq!(members.len(), 2);
    assert_eq!(add_line(&state).map(|add| add.full), Some(true));
    let intent = form(&state, GROUP).remove_intent(&content_cell_of(&state, GROUP), &members[0]);
    run(&mut state, intent);
    assert_eq!(rows_of(&state, GROUP).len(), 1);
    assert_eq!(add_line(&state).map(|add| add.full), Some(false));
}

/// Scenario "Liste non ordonnée".
#[test]
fn unordered_list() {
    let (_dir, state) = group_selected("rules", "g");
    let rules = rows_of(&state, GROUP);
    assert_eq!(rules.len(), 2);
    assert!(rules.iter().all(|row| row.moves.is_none() && row.removable));
}

/// Scenario "Source en lecture seule": nothing can change, and an intent that would is ignored.
#[test]
fn read_only_source() {
    let (_dir, mut state) = group_selected("members", "f");
    let members = rows_of(&state, GROUP);
    assert_eq!(members.len(), 2);
    assert!(
        members
            .iter()
            .all(|row| row.moves.is_none() && !row.removable)
    );
    assert_eq!(add_line(&state), None);
    let shown = form(&state, GROUP);
    assert!(!shown.content_editable());
    let cell = content_cell_of(&state, GROUP);
    let scoped = shown.row(&cell, &members[0]);
    let row_form = shown.row_form(members[0].class).expect("row form");
    let FormCell::Widget(name) = &row_form.fields[0].cell else {
        panic!("a field");
    };
    assert!(!scoped.field_editable(name));
    let intents = [
        shown.remove_intent(&cell, &members[0]),
        scoped.type_intent(name, "x".into()),
    ];
    for intent in intents {
        run(&mut state, intent);
    }
    assert_eq!(rows_of(&state, GROUP).len(), 2);
    assert!(!form(&state, GROUP).modified());
}

/// Scenario "Objet ajouté à un contenu" (`default-values`).
#[test]
fn object_added_to_a_content() {
    let (_dir, mut state) = group_selected("rules", "g");
    let before = revision(&state);
    let add = add_line(&state).expect("button that adds");
    let regle = form(&state, GROUP).content_classes(add.reference)[0].0;
    let intent = form(&state, GROUP).add_intent(&content_cell_of(&state, GROUP), &add, regle);
    run(&mut state, intent);
    let rules = rows_of(&state, GROUP);
    assert_eq!(rules.len(), 3);
    let values = row_values_of(&state, GROUP, &rules[2]);
    assert!(
        values.contains(&("Actif".to_owned(), "Some(true)".to_owned()))
            || values.iter().any(|(_, v)| v == "Some(true)"),
        "{values:?}"
    );
    assert_eq!(revision(&state), before);
    assert!(form(&state, GROUP).modified());
}

// --- In a table (widget `ContentTable`) ---

/// The application, whose group shows its members in a table, with a value `name` required, a
/// value `level`, and a `note` shown for the members of level 1 only; the group `name`
/// selected.
fn members_in_a_table(name: &str) -> (TempDir, AppState) {
    let dir = groups_app("members");
    let write = |file: &str, text: String| {
        std::fs::write(dir.path().join(file), text).expect("write");
    };
    write(
        "t.model.json",
        MODEL
            .replace("\"upperBound\": 2", "\"upperBound\": -1")
            .replace(
                r#"{ "name": "Member", "attributes": [ { "name": "name", "type": "String" } ] }"#,
                r#"{ "name": "Member", "attributes": [
                { "name": "name", "type": "String", "lowerBound": 1 },
                { "name": "level", "type": "Int" }, { "name": "note", "type": "String" } ] }"#,
            ),
    );
    let members = r#"[ { "name": "g", "members": [ { "name": "m1", "level": 2, "note": "n1" },
        { "name": "m2", "level": 1, "note": "n2" }, { "name": "m3", "level": 1 } ] },
        { "name": "vide" } ]"#;
    write("groups.json", members.to_owned());
    let app = dir.path().join("app.json");
    let mut json: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&app).expect("read")).expect("JSON");
    json["presentations"]["items"][0]["form"]["elements"][1]["widget"] =
        json!({ "_type_": "ContentTable" });
    json["presentations"]["items"][0]["tree"] = json!({ "children": [ { "path": "members" } ] });
    let member = json!({ "class": "Member", "label": { "path": "name" }, "form": { "elements": [
        { "_type_": "Field", "path": "name" }, { "_type_": "Field", "path": "level" },
        { "_type_": "Field", "path": "note", "visible":
            { "_type_": "Compare", "path": "level", "op": "EQ", "value": "1" } } ] } });
    json["presentations"]["items"]
        .as_array_mut()
        .expect("list")
        .push(member);
    write("app.json", json.to_string());
    let mut state = open_dir(&dir);
    let row = tree_row(&state, name);
    let click = TreeIntent::ClickRow {
        row,
        toggle: false,
        range: false,
    };
    tree_intent(&mut state, click);
    (dir, state)
}

/// The headers of the table of the view `groupe`.
fn headers(state: &AppState) -> Vec<String> {
    form(state, GROUP)
        .content_columns(&content_cell_of(state, GROUP))
        .expect("a table")
        .iter()
        .map(|column| column.label.clone())
        .collect()
}

/// The names of the members of the table, from top to bottom.
fn member_names(state: &AppState) -> Vec<String> {
    rows_of(state, GROUP)
        .iter()
        .map(|row| row_values_of(state, GROUP, row)[0].1.clone())
        .collect()
}

/// Scenarios "Colonnes d'une table" and "Liste vide".
#[test]
fn columns_of_a_table() {
    let (_dir, state) = members_in_a_table("g");
    assert_eq!(headers(&state).len(), 3);
    assert_eq!(member_names(&state), ["m1", "m2", "m3"]);
    let (_dir, empty) = members_in_a_table("vide");
    assert_eq!(headers(&empty), headers(&state));
    assert_eq!(rows_of(&empty, GROUP), []);
    assert_eq!(add_line(&empty).map(|add| add.full), Some(false));
    // A content without the widget has no columns.
    let (_dir, rows) = group_selected("members", "g");
    let cell = content_cell_of(&rows, GROUP);
    assert!(form(&rows, GROUP).content_columns(&cell).is_none());
}

/// Scenario "Ligne descendue".
#[test]
fn row_of_a_table_moved_down() {
    let (_dir, mut state) = members_in_a_table("g");
    let before = revision(&state);
    let first = rows_of(&state, GROUP)[0].clone();
    let intent = form(&state, GROUP).move_intent(&content_cell_of(&state, GROUP), &first, false);
    run(&mut state, intent);
    assert_eq!(member_names(&state), ["m2", "m1", "m3"]);
    assert_eq!(revision(&state), before);
    let apply = form(&state, GROUP).intent(FormIntent::Apply);
    run(&mut state, apply);
    assert!(revision(&state) > before);
    assert!(!form(&state, GROUP).modified());
    assert_eq!(member_names(&state), ["m2", "m1", "m3"]);
}

/// Scenario "Cellule masquée": the fields of a row are indices of the columns.
#[test]
fn hidden_cell_of_a_table() {
    let (_dir, state) = members_in_a_table("g");
    let rows = rows_of(&state, GROUP);
    assert_eq!(rows[0].fields, [0, 1]);
    assert_eq!(rows[1].fields, [0, 1, 2]);
    assert_eq!(row_values_of(&state, GROUP, &rows[1])[2].1, "n2");
}

/// Scenario "Cellule en erreur".
#[test]
fn cell_of_a_table_in_error() {
    let (_dir, mut state) = members_in_a_table("g");
    let cell = content_cell_of(&state, GROUP);
    let add = add_line(&state).expect("button that adds");
    let class = form(&state, GROUP).content_classes(add.reference)[0].0;
    let intent = form(&state, GROUP).add_intent(&cell, &add, class);
    run(&mut state, intent);
    let added = rows_of(&state, GROUP).pop().expect("a row");
    let shown = form(&state, GROUP);
    let columns = shown.content_columns(&cell).expect("a table");
    let shown_cell = (shown.table_cell(&cell, &added, &columns[0])).expect("a cell");
    let FormCell::Widget(name) = shown_cell.cell else {
        panic!("a field");
    };
    let set = shown.problem_set();
    assert!(set.table_cell(&cell, &shown_cell).field(name).is_some());
    assert_eq!(set.banner().map(|p| p.count), Some(1));
}

/// A table hidden by its condition, then shown again after Apply: its filter still shows the rows
/// that match, and not an empty table.
#[test]
fn filtered_table_hidden_then_shown() {
    let (dir, _) = members_in_a_table("g");
    let app = dir.path().join("app.json");
    let text = std::fs::read_to_string(&app).expect("read");
    let mut json: serde_json::Value = serde_json::from_str(&text).expect("JSON");
    let field = &mut json["presentations"]["items"][0]["form"]["elements"][1];
    field["widget"]["filter"] = json!(true);
    field["visible"] = json!({ "_type_": "Compare", "path": "name", "op": "NE", "value": "h" });
    std::fs::write(&app, json.to_string()).expect("write");
    let mut state = open_dir(&dir);
    let row = tree_row(&state, "g");
    let click = TreeIntent::ClickRow {
        row,
        toggle: false,
        range: false,
    };
    tree_intent(&mut state, click);
    let intent = form(&state, GROUP).filter_intent(&content_cell_of(&state, GROUP), "m2".into());
    run(&mut state, intent);
    assert_eq!(member_names(&state), ["m2"]);
    let rename = |state: &mut AppState, name: &str| {
        let intents = {
            let shown = form(state, GROUP);
            let cells = &shown.form().expect("a form").cells;
            let field = cells.iter().find_map(|cell| match cell {
                FormCell::Widget(field) => Some(field),
                _ => None,
            });
            let typed = shown.type_intent(field.expect("the field of the name"), name.to_owned());
            [typed, shown.intent(FormIntent::Apply)]
        };
        for intent in intents {
            run(state, intent);
        }
    };
    rename(&mut state, "h");
    rename(&mut state, "k");
    assert_eq!(member_names(&state), ["m2"]);
}

/// A list without order, whose table is sorted by a number: by its value, not by its text, the
/// members without one last; and the buttons above it, disabled when the list is full.
#[test]
fn table_sorted_by_a_number() {
    let (dir, _) = members_in_a_table("g");
    let change = |file: &str, edit: &dyn Fn(&mut serde_json::Value)| {
        let path = dir.path().join(file);
        let text = std::fs::read_to_string(&path).expect("read");
        let mut json = serde_json::from_str(&text).expect("JSON");
        edit(&mut json);
        std::fs::write(&path, json.to_string()).expect("write");
    };
    change("t.model.json", &|json| {
        let classes = json["packages"][0]["classes"].as_array_mut();
        let references = (classes.expect("classes").iter_mut())
            .filter_map(|class| class.get_mut("references")?.as_array_mut())
            .flatten();
        for reference in references.filter(|r| r["name"] == "members") {
            reference["ordered"] = json!(false);
            reference["upperBound"] = json!(5);
        }
    });
    change("groups.json", &|json| {
        json[0]["members"] = json!([ { "name": "a", "level": 10 }, { "name": "b" },
            { "name": "c", "level": 9 }, { "name": "d", "level": 10 } ]);
    });
    let mut state = open_dir(&dir);
    let row = tree_row(&state, "g");
    let click = TreeIntent::ClickRow {
        row,
        toggle: false,
        range: false,
    };
    tree_intent(&mut state, click);
    // The columns: name, level, note.
    let level = 1;
    let sort = |state: &mut AppState| {
        let cell = content_cell_of(state, GROUP);
        let intent = form(state, GROUP).sort_intent(&cell, level);
        run(state, intent.expect("a list without order"));
        member_names(state)
    };
    assert_eq!(sort(&mut state), ["c", "a", "d", "b"]);
    assert_eq!(sort(&mut state), ["a", "d", "c", "b"]);
    assert_eq!(sort(&mut state), ["a", "b", "c", "d"]);

    // A click on the header while a number is typed: sorted by this number.
    let intent = {
        let shown = form(&state, GROUP);
        let row = rows_of(&state, GROUP).remove(0);
        let cell = content_cell_of(&state, GROUP);
        let widgets = shown.row_form(row.class).expect("a row form");
        let FormCell::Widget(field) = &widgets.fields[level].cell else {
            panic!("the field of the level");
        };
        shown.row(&cell, &row).type_intent(field, "5".into())
    };
    run(&mut state, intent);
    assert_eq!(sort(&mut state), ["a", "c", "d", "b"]);
    assert_eq!(sort(&mut state), ["d", "c", "a", "b"]);
    assert_eq!(sort(&mut state), ["a", "b", "c", "d"]);

    let add = |state: &AppState| {
        let cell = content_cell_of(state, GROUP);
        let buttons = form(state, GROUP).table_buttons(&cell).expect("buttons");
        // One class, without name; and no order.
        assert!(buttons.moves.is_none() && buttons.add[0].class.is_none());
        buttons.add.into_iter().next().and_then(|add| add.intent)
    };
    let intent = add(&state).expect("room for one more");
    run(&mut state, intent);
    assert!(add(&state).is_none());
}

/// The rows of a table with a filter do not move while a text is typed in it, and move again once
/// it is blank (scenario "Filtre d'un contenu en table").
#[test]
fn rows_not_moved_under_a_filter() {
    let (dir, _) = members_in_a_table("g");
    let app = dir.path().join("app.json");
    let mut json: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&app).expect("read")).expect("JSON");
    json["presentations"]["items"][0]["form"]["elements"][1]["widget"]["filter"] = json!(true);
    std::fs::write(&app, json.to_string()).expect("write");
    let mut state = open_dir(&dir);
    let row = tree_row(&state, "g");
    let click = TreeIntent::ClickRow {
        row,
        toggle: false,
        range: false,
    };
    tree_intent(&mut state, click);
    // The buttons that move the row `row`, once it is selected: enabled or not.
    let moves = |state: &mut AppState, row: usize| {
        let cell = content_cell_of(state, GROUP);
        let intent = form(state, GROUP).select_intent(&cell, &rows_of(state, GROUP)[row]);
        run(state, intent);
        let buttons = form(state, GROUP).table_buttons(&cell).expect("buttons");
        buttons
            .moves
            .map(|moves| moves.map(|intent| intent.is_some()))
    };
    let filter = |state: &mut AppState, text: &str| {
        let intent = form(state, GROUP).filter_intent(&content_cell_of(state, GROUP), text.into());
        run(state, intent);
    };
    assert_eq!(moves(&mut state, 0), Some([false, true]));
    assert_eq!(moves(&mut state, 1), Some([true, true]));
    assert_eq!(moves(&mut state, 2), Some([true, false]));
    // The words may be in two cells, never across two: the name `m2`, the note `n2`.
    filter(&mut state, "M2 n2");
    assert_eq!(member_names(&state), ["m2"]);
    assert_eq!(moves(&mut state, 0), Some([false, false]));
    filter(&mut state, "m2n2");
    assert_eq!(member_names(&state), [""; 0]);
    // The button that adds stays.
    assert_eq!(add_line(&state).map(|add| add.full), Some(false));
    filter(&mut state, " ");
    assert_eq!(moves(&mut state, 1), Some([true, true]));
}

/// Scenarios "Colonne partagée" and "Champ d'une seule classe": two classes in a list, whose
/// fields `code` and `title` have the same label key.
#[test]
fn columns_of_two_classes() {
    let app = json!({ "formatVersion": "0.42", "id": "t", "name": "T", "icons": {}, "actions": {},
        "labels": { "languages": [ { "code": "fr" } ], "items": [
            { "_type_": "TextLabel", "key": "nom",
              "texts": [ { "lang": "fr", "text": "Nom" } ] } ] },
        "model": { "file": "t.model.json", "root": "Root" },
        "sources": [ { "_type_": "File", "id": "s", "format": "json", "file": "s.json",
            "target": "/" } ],
        "presentations": { "items": [
            { "class": "Root", "tree": { "children": [] }, "form": { "elements": [
                { "_type_": "Field", "path": "items", "widget": { "_type_": "ContentTable" } } ] } },
            { "class": "Coded", "form": { "elements": [
                { "_type_": "Field", "path": "code", "label": "nom" },
                { "_type_": "Field", "path": "note" },
                { "_type_": "Field", "path": "level" } ] } },
            { "class": "Titled", "form": { "elements": [
                { "_type_": "Field", "path": "note" },
                { "_type_": "Field", "path": "title", "label": "nom" } ] } } ] },
        "window": { "content": { "_type_": "Split", "id": "s", "direction": "horizontal",
            "children": [
                { "_type_": "View", "id": "arbre", "widget": { "_type_": "Tree", "data": "/",
                    "send": "sel", "receive": ["sel"] } },
                { "_type_": "View", "id": "groupe",
                  "widget": { "_type_": "Form", "receive": ["sel"] } } ] } },
        "channels": [ { "id": "sel" } ] });
    let model = r#"{ "formatVersion": "0.9", "packages": [ { "name": "p", "classes": [
        { "name": "Root", "references": [ { "name": "items", "type": "Item", "upperBound": -1 } ] },
        { "name": "Item", "abstract": true, "attributes": [ { "name": "note", "type": "String" } ] },
        { "name": "Coded", "superClass": "Item", "attributes": [
            { "name": "code", "type": "String" }, { "name": "level", "type": "Int" } ] },
        { "name": "Titled", "superClass": "Item", "attributes": [
            { "name": "title", "type": "String" } ] } ] } ] }"#;
    let data = r#"{ "items": [ { "_type_": "Titled", "title": "t1", "note": "n1" },
        { "_type_": "Coded", "code": "c2", "level": 3 } ] }"#;
    let dir = folder(&[
        ("app.json", &app.to_string()),
        ("t.model.json", model),
        ("s.json", data),
    ]);
    let mut state = open_dir(&dir);
    let click = TreeIntent::ClickRow {
        row: 0,
        toggle: false,
        range: false,
    };
    tree_intent(&mut state, click);
    // The order of the model, then of the fields of the first class that has them.
    assert_eq!(headers(&state).len(), 3);
    assert_eq!(headers(&state)[0], "Nom");
    let shown = form(&state, GROUP);
    let cell = content_cell_of(&state, GROUP);
    let columns = shown.content_columns(&cell).expect("a table");
    let texts: Vec<Vec<Option<String>>> = (rows_of(&state, GROUP).iter())
        .map(|row| {
            (columns.iter())
                .map(|column| {
                    let shown = shown.table_cell(&cell, row, column)?;
                    let FormCell::Widget(field) = shown.cell else {
                        panic!("a field")
                    };
                    match shown.form.value(field) {
                        FieldValue::Text(text) => Some(text),
                        other => panic!("{other:?}"),
                    }
                })
                .collect()
        })
        .collect();
    let text = |text: &str| Some(text.to_owned());
    assert_eq!(
        texts,
        [
            [text("t1"), text("n1"), None],
            [text("c2"), text(""), text("3")]
        ]
    );
}

/// Scenario "Objet montré en ligne": the table of a class shown in a row of another content is
/// shown in rows, under the row of its object.
#[test]
fn table_in_a_row() {
    let (dir, _) = members_in_a_table("g");
    let app = dir.path().join("app.json");
    let mut json: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&app).expect("read")).expect("JSON");
    json["presentations"]["items"]
        .as_array_mut()
        .expect("list")
        .push(json!({ "class": "Root", "form": { "elements": [
            { "_type_": "Field", "path": "groups" } ] } }));
    let form_view = &mut json["window"]["content"]["children"][1]["widget"];
    form_view.as_object_mut().expect("widget").remove("class");
    std::fs::write(&app, json.to_string()).expect("write");
    let mut state = open_dir(&dir);
    let click = TreeIntent::ClickRow {
        row: 0,
        toggle: false,
        range: false,
    };
    tree_intent(&mut state, click);
    let cell = content_cell_of(&state, GROUP);
    assert!(form(&state, GROUP).content_columns(&cell).is_none());
    let depths: Vec<usize> = rows_of(&state, GROUP).iter().map(|row| row.depth).collect();
    assert_eq!(depths, [0, 1, 1, 1, 0]);
}

// --- Structure ---

/// Scenario "Condition d'une contrainte neuve".
#[test]
fn condition_of_a_new_constraint() {
    let dir = crate::model_editor_tests::examples_copy();
    let app = dir.path().join("model-editor/app.json");
    let mut state = crate::model_editor_tests::open_editor_at(&app);
    create_in(&mut state, "Classe : Personne", "nouvelle-contrainte");
    let created = revision(&state);
    assert!(matches!(
        lines(&state)[..],
        [ContentLine::Empty { depth: 0, .. }]
    ));
    choose_empty(&mut state, "Ou");
    let lines = lines(&state);
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert!(matches!(&lines[0], ContentLine::Row(row) if row.depth == 0));
    assert!(matches!(&lines[1], ContentLine::Add(add) if add.depth == 1));
    assert_eq!(outline(&state), [("Ou".to_owned(), 0)]);
    assert_eq!(revision(&state), created);
    assert!(modified(&state));
}

/// Scenario "Condition retirée".
#[test]
fn condition_removed() {
    let (_dir, mut state) = cycle();
    let not = nth_row(&state, "Non", 0);
    choose_class(&mut state, &not, None);
    assert!(matches!(
        lines(&state)[..],
        [ContentLine::Empty { depth: 0, .. }]
    ));
}

/// Scenarios "Comparaison ajoutée à un `Ou`" and "Ligne retirée".
#[test]
fn comparison_added_then_removed() {
    let (_dir, mut state) = new_constraint("Ou");
    add(&mut state, 0, "Comparaison");
    assert_eq!(
        outline(&state),
        [("Ou".to_owned(), 0), ("Comparaison".to_owned(), 1)]
    );
    assert!(matches!(lines(&state).last(), Some(ContentLine::Add(add)) if add.depth == 1));
    let compare = nth_row(&state, "Comparaison", 0);
    let intent = form(&state, FORM).remove_intent(&content_cell(&state), &compare);
    run(&mut state, intent);
    assert_eq!(outline(&state), [("Ou".to_owned(), 0)]);
    assert!(matches!(lines(&state).last(), Some(ContentLine::Add(_))));
}

/// Scenario "Une seule classe possible".
#[test]
fn single_class_possible() {
    let (_dir, mut state) = new_constraint("Unicité");
    let add = lines(&state)
        .into_iter()
        .find_map(|line| match line {
            ContentLine::Add(add) => Some(add),
            _ => None,
        })
        .expect("button that adds");
    let classes = form(&state, FORM).content_classes(add.reference);
    assert_eq!(classes.len(), 1);
    let intent = form(&state, FORM).add_intent(&content_cell(&state), &add, classes[0].0);
    run(&mut state, intent);
    assert_eq!(
        outline(&state),
        [("Unicité".to_owned(), 0), ("Voisinage".to_owned(), 1)]
    );
}

/// Scenario "Chemin gardé".
#[test]
fn path_kept() {
    let (_dir, mut state) = new_constraint("Comparaison");
    let compare = nth_row(&state, "Comparaison", 0);
    choose_path(&mut state, &compare, "Chemin", "nom");
    let compare = nth_row(&state, "Comparaison", 0);
    choose_class(&mut state, &compare, Some("Valeur renseignée"));
    let is_set = nth_row(&state, "Valeur renseignée", 0);
    assert_eq!(row_values(&state, &is_set), pairs(&[("Chemin", "nom")]));
}

/// Scenario "Conditions gardées".
#[test]
fn conditions_kept() {
    let (_dir, mut state) = bornes();
    let before: Vec<Vec<(String, String)>> = rows(&state)
        .iter()
        .skip(1)
        .map(|row| row_values(&state, row))
        .collect();
    let shape: Vec<(String, usize)> = outline(&state).into_iter().skip(1).collect();
    let or = nth_row(&state, "Ou", 0);
    choose_class(&mut state, &or, Some("Et"));
    let after = outline(&state);
    assert_eq!(after[0], ("Et".to_owned(), 0));
    assert_eq!(after[1..], shape[..]);
    let values: Vec<Vec<(String, String)>> = rows(&state)
        .iter()
        .skip(1)
        .map(|row| row_values(&state, row))
        .collect();
    assert_eq!(values, before);
}

/// Scenario "Comparaison enveloppée".
#[test]
fn comparison_wrapped() {
    let (_dir, mut state) = bornes();
    let compare = nth_row(&state, "Comparaison", 0);
    let values = row_values(&state, &compare);
    choose_class(&mut state, &compare, Some("Non"));
    let all = rows(&state);
    let index = all
        .iter()
        .position(|row| row.depth == 1 && class_text(&state, row) == "Non" && row != &all[1])
        .expect("the new Non");
    let inner = &all[index + 1];
    assert_eq!(class_text(&state, inner), "Comparaison");
    assert_eq!(inner.depth, 2);
    assert_eq!(row_values(&state, inner), values);
}

/// Scenario "Enveloppement non défait".
#[test]
fn wrapping_not_undone() {
    let (_dir, mut state) = cycle();
    let not = nth_row(&state, "Non", 0);
    choose_class(&mut state, &not, Some("Cycle"));
    assert_eq!(outline(&state), [("Cycle".to_owned(), 0)]);
    let cycle = nth_row(&state, "Cycle", 0);
    assert_eq!(row_values(&state, &cycle), pairs(&[("Chemin", "")]));
}

/// Scenario "Condition descendue".
#[test]
fn condition_moved_down() {
    let (_dir, mut state) = bornes();
    let not = nth_row(&state, "Non", 0);
    let intent = form(&state, FORM).move_intent(&content_cell(&state), &not, false);
    run(&mut state, intent);
    let of_or: Vec<String> = rows(&state)
        .iter()
        .filter(|row| row.depth == 1)
        .map(|row| class_text(&state, row))
        .collect();
    assert_eq!(
        of_or,
        ["Comparaison", "Non", "Comparaison d'attributs", "Et"]
    );
    let outline = outline(&state);
    assert_eq!(outline[2], ("Non".to_owned(), 1));
    assert_eq!(outline[3], ("Valeur renseignée".to_owned(), 2));
}

// --- Working copy and Apply ---

/// Scenarios "Valeur saisie dans une ligne" and "Annuler".
#[test]
fn value_typed_in_a_row_then_cancelled() {
    let (_dir, mut state) = bornes();
    let before = revision(&state);
    let compare = nth_row(&state, "Comparaison", 0);
    type_in_row(&mut state, &compare, "Valeur", "-2");
    let compare = nth_row(&state, "Comparaison", 0);
    assert!(row_values(&state, &compare).contains(&("Valeur".to_owned(), "-2".to_owned())));
    assert_eq!(revision(&state), before);
    assert!(modified(&state));
    // The document keeps its value.
    let store = state.app.as_ref().expect("app").context.document().store();
    let model = store.model();
    let value_attr = model
        .class(model.class_id("Compare").expect("Compare"))
        .attribute("value")
        .expect("value");
    let constraint = shown(&state);
    let values: Vec<String> = store
        .descendants(constraint)
        .into_iter()
        .filter(|&obj| store.class_of(obj) == model.class_id("Compare").expect("Compare"))
        .map(|obj| format!("{:?}", store.get(obj, value_attr)))
        .collect();
    assert!(values[0].contains("-1"), "{values:?}");
    form_intent(&mut state, FormIntent::Cancel);
    let compare = nth_row(&state, "Comparaison", 0);
    assert!(row_values(&state, &compare).contains(&("Valeur".to_owned(), "-1".to_owned())));
    assert!(!modified(&state));
}

/// Scenario "Autre sélection".
#[test]
fn other_selection() {
    let (_dir, mut state) = bornes();
    add(&mut state, 0, "Comparaison");
    let count = rows(&state).len();
    unfold(&mut state, "Classe : Class");
    select(&mut state, "Contrainte : cycleHeritage");
    assert!(state.dialog().is_some());
    assert_eq!(rows(&state).len(), count);
    assert_eq!(nth_row(&state, "Ou", 0).depth, 0);
}

/// Scenario "Nom et condition appliqués ensemble"; the source is modified.
#[test]
fn name_and_condition_applied_together() {
    let dir = crate::model_editor_tests::examples_copy();
    let app = dir.path().join("model-editor/app.json");
    let mut state = crate::model_editor_tests::open_editor_at(&app);
    create_in(&mut state, "Classe : Personne", "nouvelle-contrainte");
    let created = revision(&state);
    let name = crate::model_editor_tests::attr(&state, "Constraint", "name");
    crate::model_editor_tests::type_and_leave(&mut state, name, "nomRenseigne");
    choose_empty(&mut state, "Valeur renseignée");
    let is_set = nth_row(&state, "Valeur renseignée", 0);
    choose_path(&mut state, &is_set, "Chemin", "nom");
    form_intent(&mut state, FormIntent::Apply);
    assert_eq!(revision(&state), created + 1);
    assert!(!modified(&state));
    let store = state.app.as_ref().expect("app").context.document().store();
    let model = store.model();
    let constraint = shown(&state);
    assert_eq!(
        format!("{:?}", store.get(constraint, name)),
        format!("{:?}", ortelia_model::value::Value::Str("nomRenseigne"))
    );
    let condition = model
        .class(store.class_of(constraint))
        .reference("condition")
        .expect("condition");
    let [head] = store.children(constraint, condition) else {
        panic!("one condition");
    };
    let is_set_class = model.class_id("IsSet").expect("IsSet");
    assert_eq!(store.class_of(*head), is_set_class);
    let path = model.class(is_set_class).attribute("path").expect("path");
    assert_eq!(
        format!("{:?}", store.get(*head, path)),
        format!("{:?}", ortelia_model::value::Value::Str("nom"))
    );
    assert!(state.is_modified());
    // The rows are read in the document again.
    assert!(
        rows(&state)
            .iter()
            .all(|row| matches!(row.object, crate::form::ContentId::Document(_)))
    );
}

/// Scenario "Valeur parmi construite" (`model-editor`): a condition `In` built in the form,
/// applied, converted back to the declarations of a model file without any compile error.
#[test]
fn value_among_built() {
    use ortelia_model::condition::{InDef, InValueDef};
    let (_dir, mut state) = new_constraint("Valeur parmi");
    let name = crate::model_editor_tests::attr(&state, "Constraint", "name");
    crate::model_editor_tests::type_and_leave(&mut state, name, "peuDEnfants");
    let among = nth_row(&state, "Valeur parmi", 0);
    choose_path(&mut state, &among, "Chemin", "nombre_enfants");
    for value in ["1", "2"] {
        add(&mut state, 0, "Valeur");
        let row = last_row(&state, "Valeur");
        type_in_row(&mut state, &row, "Valeur", value);
    }
    assert_eq!(
        outline(&state),
        [
            ("Valeur parmi".to_owned(), 0),
            ("Valeur".to_owned(), 1),
            ("Valeur".to_owned(), 1)
        ]
    );
    form_intent(&mut state, FormIntent::Apply);
    assert_eq!(
        condition_named(&state, "peuDEnfants"),
        ConditionDef::In(InDef {
            path: "nombre_enfants".to_owned(),
            values: ["1", "2"]
                .map(|value| InValueDef {
                    value: value.to_owned()
                })
                .to_vec(),
        })
    );
    assert!(
        problems(&state)
            .iter()
            .all(|problem| !matches!(problem.kind, ProblemKind::Compile(_))),
        "{:?}",
        problems(&state)
    );
}

/// Scenario "Classe d'une instance".
#[test]
fn class_of_an_instance() {
    let (_dir, mut state) = new_constraint("Instance d'une classe");
    choose_instance_class(&mut state, "Classe : Annuaire");
    let instance = nth_row(&state, "Instance d'une classe", 0);
    assert!(
        row_values(&state, &instance)
            .contains(&("Classe".to_owned(), "Classe : Annuaire".to_owned())),
        "{:?}",
        row_values(&state, &instance)
    );
    form_intent(&mut state, FormIntent::Apply);
    let store = state.app.as_ref().expect("app").context.document().store();
    let model = store.model();
    let constraint = shown(&state);
    let condition = model
        .class(store.class_of(constraint))
        .reference("condition")
        .expect("condition");
    let [head] = store.children(constraint, condition) else {
        panic!("one condition");
    };
    let class_ref = model
        .class(store.class_of(*head))
        .reference("class")
        .expect("class");
    let Some(ortelia_model::store::LinkRef::Object(target)) = store.link(*head, class_ref) else {
        panic!("a linked class");
    };
    assert_eq!(store.identifier_of(target), Some("Annuaire"));
}

/// Chooses the class `target` in the list of the first instance row: copies the content.
fn choose_instance_class(state: &mut AppState, target: &str) {
    let instance = nth_row(state, "Instance d'une classe", 0);
    let intent = {
        let shown = form(state, FORM);
        let cell = content_cell(state);
        let scoped = shown.row(&cell, &instance);
        let row_form = shown.row_form(instance.class).expect("row form");
        let link = row_form
            .fields
            .iter()
            .find_map(|f| match &f.cell {
                FormCell::Link(link) if link.list() => Some(link),
                _ => None,
            })
            .expect("the list of the class");
        let entry = scoped
            .link_candidates(link)
            .into_iter()
            .find(|entry| entry.text == target)
            .unwrap_or_else(|| panic!("no entry {target}"));
        scoped.link_intent(link, entry.target).expect("intent")
    };
    run(state, intent);
}

/// The target chosen in a row of a draft follows the document, as Apply will resolve it: a
/// later transaction that gives its full name to a second class makes it designate nothing, and
/// the draft is given up (design D180), as for a target copied from the document.
#[test]
fn target_of_a_draft_follows_the_document() {
    let (_dir, mut state) = new_constraint("Instance d'une classe");
    choose_instance_class(&mut state, "Classe : Annuaire");
    let class_value = |state: &AppState| {
        let instance = nth_row(state, "Instance d'une classe", 0);
        row_values(state, &instance)
            .into_iter()
            .find(|(label, _)| label == "Classe")
            .map(|(_, value)| value)
    };
    assert_eq!(class_value(&state).as_deref(), Some("Classe : Annuaire"));
    {
        let document = state.app.as_mut().expect("app").context.document_mut();
        let store = document.store();
        let model = store.model();
        let class = model.class_id("Class").expect("Class");
        let name = model.class(class).attribute("name").expect("name");
        let other = store
            .descendants(document.root())
            .into_iter()
            .find(|&obj| {
                store.class_of(obj) == class && store.identifier_of(obj) != Some("Annuaire")
            })
            .expect("another class");
        let mut edit = document.edit();
        edit.set(other, name, Value::Str("Annuaire")).expect("name");
    }
    state.prepare();
    assert_eq!(
        state.dialog().expect("dialog").title,
        "Contenu modifié ailleurs"
    );
    assert!(!modified(&state));
}

/// Scenario "Contenu non modifié".
#[test]
fn content_not_changed() {
    let (_dir, mut state) = cycle();
    let constraint = shown(&state);
    let store = state.app.as_ref().expect("app").context.document().store();
    let before = store.descendants(constraint);
    let severity = crate::model_editor_tests::attr(&state, "Constraint", "severity");
    form_intent(
        &mut state,
        FormIntent::Set {
            attr: severity,
            value: ortelia_model::document::OwnedValue::Enum(1),
        },
    );
    form_intent(&mut state, FormIntent::Apply);
    let document = state.app.as_ref().expect("app").context.document();
    let changes = &document.journal().last().expect("a transaction").changes;
    assert_eq!(changes.len(), 1, "{changes:?}");
    assert_eq!(document.store().descendants(constraint), before);
}

// --- Problems ---

/// Scenarios "`Ou` sans condition" and "Chemin vide".
#[test]
fn problems_of_a_content() {
    let dir = crate::model_editor_tests::examples_copy();
    let app = dir.path().join("model-editor/app.json");
    let mut state = crate::model_editor_tests::open_editor_at(&app);
    create_in(&mut state, "Classe : Personne", "nouvelle-contrainte");
    let alone = form(&state, FORM).problems().map_or(0, |p| p.count);
    choose_empty(&mut state, "Ou");
    let or = nth_row(&state, "Ou", 0);
    let set = form(&state, FORM).problem_set();
    let list = set
        .row(&content_cell(&state), &or)
        .class_list()
        .expect("problem on Ou");
    assert_eq!(list.severity, Severity::Error);
    // The condition is set, but the `Ou` lacks its conditions: one error for another.
    assert_eq!(set.banner().map_or(0, |p| p.count), alone);
    add(&mut state, 0, "Comparaison");
    let set = form(&state, FORM).problem_set();
    let or = nth_row(&state, "Ou", 0);
    assert_eq!(set.row(&content_cell(&state), &or).class_list(), None);
    let compare = nth_row(&state, "Comparaison", 0);
    let row_set = set.row(&content_cell(&state), &compare);
    let shown = form(&state, FORM);
    let row_form = shown.row_form(compare.class).expect("row form");
    let FormCell::Widget(path) = &row_form.fields[0].cell else {
        panic!("Chemin");
    };
    assert!(row_set.field(path).is_some());
}

/// Scenario "Objet d'un contenu" (`validation`): the comparison made from the cycle keeps
/// its path, but has no value.
#[test]
fn object_of_a_content() {
    let (_dir, mut state) = cycle();
    let cycle = nth_row(&state, "Cycle", 0);
    choose_class(&mut state, &cycle, Some("Comparaison"));
    let compare = nth_row(&state, "Comparaison", 0);
    let shown = form(&state, FORM);
    let row_form = shown.row_form(compare.class).expect("row form");
    let value = row_form
        .fields
        .iter()
        .find_map(|f| match &f.cell {
            FormCell::Widget(widget) if f.label == "Valeur" => Some(widget),
            _ => None,
        })
        .expect("Valeur");
    let set = shown.problem_set();
    assert!(
        set.row(&content_cell(&state), &compare)
            .field(value)
            .is_some()
    );
    let validation = &state.app.as_ref().expect("app").validation;
    assert_eq!(validation.counts().total(), 0);
}

// --- A constraint built in the editor (`model-editor`) ---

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

/// Fills the last comparison: its path, its operator and its value (or other path).
fn fill(state: &mut AppState, class: &str, path: &str, op: &str, last: (&str, &str)) {
    let row = last_row(state, class);
    choose_path(state, &row, "Chemin", path);
    let row = last_row(state, class);
    choose_in_row(state, &row, "Opérateur", op);
    let row = last_row(state, class);
    match last.0 {
        "Autre chemin" => choose_path(state, &row, last.0, last.1),
        _ => type_in_row(state, &row, last.0, last.1),
    }
}

/// Scenario "Copie de `bornes`" (`model-editor`): a whole constraint built in the form, applied,
/// saved, and compiled with the same condition as `bornes`.
#[test]
fn copy_of_bornes() {
    let (dir, mut state) = metamodel_in_the_editor();
    create_in(&mut state, "Classe : Feature", "nouvelle-contrainte");
    let name = crate::model_editor_tests::attr(&state, "Constraint", "name");
    crate::model_editor_tests::type_and_leave(&mut state, name, "bornesCopie");
    choose_empty(&mut state, "Ou");
    // The `Ou` has one button that adds until the `Et`, whose own comes first.
    add(&mut state, 0, "Non");
    choose_empty(&mut state, "Valeur renseignée");
    let is_set = last_row(&state, "Valeur renseignée");
    choose_path(&mut state, &is_set, "Chemin", "lowerBound");
    add(&mut state, 0, "Comparaison");
    fill(
        &mut state,
        "Comparaison",
        "upperBound",
        "=",
        ("Valeur", "-1"),
    );
    add(&mut state, 0, "Comparaison d'attributs");
    fill(
        &mut state,
        "Comparaison d'attributs",
        "lowerBound",
        "≤",
        ("Autre chemin", "upperBound"),
    );
    add(&mut state, 0, "Et");
    add(&mut state, 0, "Non");
    choose_empty(&mut state, "Valeur renseignée");
    let is_set = last_row(&state, "Valeur renseignée");
    choose_path(&mut state, &is_set, "Chemin", "upperBound");
    add(&mut state, 0, "Comparaison");
    fill(
        &mut state,
        "Comparaison",
        "lowerBound",
        "≤",
        ("Valeur", "1"),
    );
    form_intent(&mut state, FormIntent::Apply);
    assert!(!modified(&state));
    let constraint = shown(&state);
    {
        let app = state.app.as_ref().expect("app");
        let store = app.context.document().store();
        for obj in store.descendants(constraint) {
            assert_eq!(app.validation.of(obj), [], "{obj:?}");
        }
    }
    state.dispatch(Intent::Save);
    state.prepare();
    let text = std::fs::read_to_string(dir.path().join("model-editor/metamodel.model.json"))
        .expect("the model written");
    let file = ortelia_model::metamodel::ModelFile::parse(&text).expect("parse");
    let model = ortelia_model::metamodel::Model::compile(&[file]).expect("compile");
    let feature = model.class_id("Feature").expect("Feature");
    let condition_of = |name: &str| {
        model
            .constraints_of(feature)
            .find(|c| c.name() == name)
            .map(|c| c.condition().clone())
            .unwrap_or_else(|| panic!("no constraint {name}"))
    };
    assert_eq!(condition_of("bornesCopie"), condition_of("bornes"));
}

/// The objects of class `class` in the content of the constraint shown, in the document.
fn document_objects(state: &AppState, class: &str) -> Vec<ObjectId> {
    let store = state.app.as_ref().expect("app").context.document().store();
    let class = store.model().class_id(class).expect(class);
    store
        .descendants(shown(state))
        .into_iter()
        .filter(|&obj| store.class_of(obj) == class)
        .collect()
}

/// Scenario "Contenu modifié ailleurs": a transaction that changes the copied content gives the
/// draft up, with a dialog; Apply would have brought back the object deleted elsewhere.
#[test]
fn content_changed_elsewhere() {
    let (_dir, mut state) = bornes();
    let compare = nth_row(&state, "Comparaison", 0);
    type_in_row(&mut state, &compare, "Valeur", "-2");
    assert!(modified(&state));
    let [deleted] = document_objects(&state, "CompareAttributes")[..] else {
        panic!("one CompareAttributes");
    };
    {
        let document = state.app.as_mut().expect("app").context.document_mut();
        let mut edit = document.edit();
        edit.delete(deleted).expect("delete");
    }
    state.prepare();
    assert_eq!(
        state.dialog().expect("dialog").title,
        "Contenu modifié ailleurs"
    );
    assert!(!modified(&state));
    assert!(
        !outline(&state)
            .iter()
            .any(|(c, _)| c == "Comparaison d'attributs")
    );
    let compare = nth_row(&state, "Comparaison", 0);
    assert!(row_values(&state, &compare).contains(&("Valeur".to_owned(), "-1".to_owned())));
}

/// A transaction outside the copied content keeps the draft, without dialog.
#[test]
fn change_outside_the_content_keeps_the_draft() {
    let (_dir, mut state) = bornes();
    let compare = nth_row(&state, "Comparaison", 0);
    type_in_row(&mut state, &compare, "Valeur", "-2");
    {
        let document = state.app.as_mut().expect("app").context.document_mut();
        let store = document.store();
        let model = store.model();
        let class = model.class_id("Class").expect("Class");
        let name = model.class(class).attribute("name").expect("name");
        let other = store
            .descendants(document.root())
            .into_iter()
            .find(|&obj| store.class_of(obj) == class)
            .expect("a class");
        let mut edit = document.edit();
        edit.set(other, name, Value::Str("Renommee")).expect("name");
    }
    state.prepare();
    assert_eq!(state.dialog(), None);
    assert!(modified(&state));
    let compare = nth_row(&state, "Comparaison", 0);
    assert!(row_values(&state, &compare).contains(&("Valeur".to_owned(), "-2".to_owned())));
}

// --- Fields typed by the path of a condition (`comparaisons-typees`) ---

/// A constraint just created in `Personne`, whose condition is a comparison of path `path`.
fn comparison_on(path: &str) -> (TempDir, AppState) {
    let (dir, mut state) = new_constraint("Comparaison");
    let row = nth_row(&state, "Comparaison", 0);
    choose_path(&mut state, &row, "Chemin", path);
    (dir, state)
}

/// The field of label `label` of the last row of class `class`, as the interface draws it.
fn shown_row_field(state: &AppState, class: &str, label: &str) -> crate::form::FieldCell {
    let row = last_row(state, class);
    let shown = form(state, FORM);
    let cell = content_cell(state);
    let row_form = shown.row_form(row.class).expect("a row form");
    let field = row_form
        .fields
        .iter()
        .find_map(|f| match &f.cell {
            FormCell::Widget(widget) if f.label == label => Some(widget),
            _ => None,
        })
        .unwrap_or_else(|| panic!("no field {label}"));
    shown.row(&cell, &row).shown_field(field).clone()
}

/// The value of the field `label` of the last row of class `class`.
fn row_value(state: &AppState, class: &str, label: &str) -> String {
    let row = last_row(state, class);
    row_values(state, &row)
        .into_iter()
        .find(|(l, _)| l == label)
        .map(|(_, value)| value)
        .unwrap_or_else(|| panic!("no value {label}"))
}

/// Names the constraint shown `essai`, applies, and gives its condition as the model file
/// would write it.
fn applied_condition(state: &mut AppState) -> ConditionDef {
    let name = crate::model_editor_tests::attr(state, "Constraint", "name");
    crate::model_editor_tests::type_and_leave(state, name, "essai");
    form_intent(state, FormIntent::Apply);
    condition_named(state, "essai")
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

/// The value of the comparison `condition`.
fn compared_value(condition: &ConditionDef) -> &str {
    match condition {
        ConditionDef::Compare(compare) => &compare.value,
        other => panic!("{other:?}"),
    }
}

/// Scenario "Éditeur de modèles" (`typed-comparisons`): the value `-1` of the comparison of
/// `upperBound` in `bornes` is a number.
#[test]
fn value_of_bornes_is_a_number() {
    let (_dir, state) = bornes();
    // The last comparison is that of `lowerBound`, an integer too.
    let field = shown_row_field(&state, "Comparaison", "Valeur");
    assert_eq!(field.kind(), FieldKind::NumberField);
    let upper = nth_row(&state, "Comparaison", 0);
    assert!(
        row_values(&state, &upper).contains(&("Valeur".to_owned(), "-1".to_owned())),
        "{:?}",
        row_values(&state, &upper)
    );
}

/// Scenario "Nombre décimal en français".
#[test]
fn decimal_in_french() {
    let (_dir, mut state) = comparison_on("taille");
    assert_eq!(
        shown_row_field(&state, "Comparaison", "Valeur").kind(),
        FieldKind::NumberField
    );
    let row = last_row(&state, "Comparaison");
    choose_in_row(&mut state, &row, "Opérateur", "=");
    let row = last_row(&state, "Comparaison");
    type_in_row(&mut state, &row, "Valeur", "1,75");
    assert_eq!(row_value(&state, "Comparaison", "Valeur"), "1,75");
    assert_eq!(compared_value(&applied_condition(&mut state)), "1.75");
}

/// Scenario "Date choisie dans le calendrier".
#[test]
fn date_chosen_in_the_calendar() {
    let (_dir, mut state) = comparison_on("date_naissance");
    let row = last_row(&state, "Comparaison");
    choose_in_row(&mut state, &row, "Opérateur", "=");
    let field = shown_row_field(&state, "Comparaison", "Valeur");
    assert_eq!(field.kind(), FieldKind::DateField);
    let row = last_row(&state, "Comparaison");
    let open = {
        let shown = form(&state, FORM);
        shown
            .row(&content_cell(&state), &row)
            .calendar_button_intent(&field)
    };
    run(&mut state, open);
    let calendar = |state: &AppState| {
        let shown = form(state, FORM);
        shown
            .row(&content_cell(state), &last_row(state, "Comparaison"))
            .calendar(&field)
            .expect("calendar open")
    };
    let year = calendar(&state).year_intent(1985);
    run(&mut state, year);
    let month = calendar(&state).month_intent(3);
    run(&mut state, month);
    let day = calendar(&state).day_intent(12);
    run(&mut state, day);
    assert_eq!(row_value(&state, "Comparaison", "Valeur"), "12/03/1985");
    assert_eq!(compared_value(&applied_condition(&mut state)), "1985-03-12");
}

/// Scenario "Littéral choisi dans une liste".
#[test]
fn literal_chosen_in_a_list() {
    let (_dir, mut state) = comparison_on("situation");
    let field = shown_row_field(&state, "Comparaison", "Valeur");
    assert_eq!(field.kind(), FieldKind::ComboBox);
    assert_eq!(
        field.choices(),
        ["CELIBATAIRE", "MARIE", "PACSE", "DIVORCE", "VEUF"]
    );
    let row = last_row(&state, "Comparaison");
    choose_in_row(&mut state, &row, "Opérateur", "=");
    let row = last_row(&state, "Comparaison");
    choose_in_row(&mut state, &row, "Valeur", "MARIE");
    assert_eq!(row_value(&state, "Comparaison", "Valeur"), "MARIE");
    assert_eq!(compared_value(&applied_condition(&mut state)), "MARIE");
}

/// Scenarios "Booléen choisi dans une liste" (`typed-comparisons`) and "Liste d'un booléen"
/// (`ui-texts`).
#[test]
fn boolean_chosen_in_a_list() {
    let (_dir, mut state) = comparison_on("contact_autorise");
    let field = shown_row_field(&state, "Comparaison", "Valeur");
    assert_eq!(field.kind(), FieldKind::ComboBox);
    assert_eq!(field.choices(), ["vrai", "faux"]);
    let row = last_row(&state, "Comparaison");
    choose_in_row(&mut state, &row, "Valeur", "vrai");
    assert_eq!(row_value(&state, "Comparaison", "Valeur"), "vrai");
    run(&mut state, Intent::SetLanguage("en".into()));
    let field = shown_row_field(&state, "Comparison", "Value");
    assert_eq!(field.choices(), ["true", "false"]);
    assert_eq!(row_value(&state, "Comparison", "Value"), "true");
    run(&mut state, Intent::SetLanguage("fr".into()));
    let condition = applied_condition(&mut state);
    assert_eq!(compared_value(&condition), "true");
    let ConditionDef::Compare(compare) = condition else {
        panic!("{condition:?}");
    };
    assert_eq!(compare.op, ortelia_model::condition::CompareOp::Eq);
}

/// Scenario "Opérateur d'un booléen": `=` is the only operator of a boolean, the value of the
/// operator of a comparison created; its list is not shown.
#[test]
fn operator_of_a_boolean() {
    let (_dir, state) = comparison_on("contact_autorise");
    let row = last_row(&state, "Comparaison");
    let labels: Vec<String> = row_values(&state, &row)
        .into_iter()
        .map(|(l, _)| l)
        .collect();
    assert_eq!(labels, ["Chemin", "Valeur"]);
    // A path of another type shows it again.
    let (_dir, state) = comparison_on("nombre_enfants");
    let row = last_row(&state, "Comparaison");
    let labels: Vec<String> = row_values(&state, &row)
        .into_iter()
        .map(|(l, _)| l)
        .collect();
    assert_eq!(labels, ["Chemin", "Opérateur", "Valeur"]);
    assert_eq!(row_value(&state, "Comparaison", "Opérateur"), "=");
}

/// Scenario "Valeur parmi depuis les opérateurs": the entry « parmi… » of the operators of a
/// comparison of an enum changes it into a value among of the same path, whose box of the value
/// already chosen is checked.
#[test]
fn among_from_the_operators() {
    let (_dir, mut state) = comparison_on("situation");
    let row = last_row(&state, "Comparaison");
    choose_in_row(&mut state, &row, "Valeur", "MARIE");
    let row = last_row(&state, "Comparaison");
    choose_in_row(&mut state, &row, "Opérateur", "parmi…");
    assert_eq!(outline(&state), [("Valeur parmi".to_owned(), 0)]);
    let checked: Vec<String> = boxes(&state)
        .into_iter()
        .filter(|(_, on)| *on)
        .map(|(name, _)| name)
        .collect();
    assert_eq!(checked, ["MARIE"]);
    assert_eq!(row_value(&state, "Valeur parmi", "Chemin"), "situation");
}

/// Scenario "Valeur illisible": the text that is not a number is given up, as in the field of
/// an integer attribute (`form-editing`, « Texte illisible »).
#[test]
fn unreadable_value() {
    let (_dir, mut state) = comparison_on("nombre_enfants");
    let row = last_row(&state, "Comparaison");
    type_in_row(&mut state, &row, "Valeur", "2");
    let row = last_row(&state, "Comparaison");
    type_in_row(&mut state, &row, "Valeur", "deux");
    assert_eq!(row_value(&state, "Comparaison", "Valeur"), "2");
}

/// Scenario "Chemin non résolu": a path that designates nothing leaves a text field.
#[test]
fn unresolved_path() {
    let (_dir, mut state) = comparison_on("age");
    let field = shown_row_field(&state, "Comparaison", "Valeur");
    assert_eq!(field.kind(), FieldKind::TextField);
    let row = last_row(&state, "Comparaison");
    type_in_row(&mut state, &row, "Valeur", "30");
    assert_eq!(row_value(&state, "Comparaison", "Valeur"), "30");
}

/// The class of the model of the analysis that compiles the class holding the constraint
/// shown, and its name.
fn context_class_name(state: &AppState, constraint: ObjectId) -> String {
    let app = state.app.as_ref().expect("app");
    let store = app.context.document().store();
    let (class_obj, _) = store.container(constraint).expect("a class");
    let class = app
        .validation
        .class_of_object(class_obj)
        .expect("a class compiled");
    let model = state.analysis_model().expect("a model of the analysis");
    model.class(class).name().to_owned()
}

/// Scenario "Contrainte d'une classe".
#[test]
fn context_of_a_constraint() {
    let (_dir, state) = bornes();
    assert_eq!(context_class_name(&state, shown(&state)), "Feature");
}

/// Scenario "Classe renommée sans appliquer": the class is found by its object, and the paths
/// of its conditions are resolved as before.
#[test]
fn class_renamed_without_applying() {
    let (_dir, mut state) = comparison_on("taille");
    let constraint = shown(&state);
    form_intent(&mut state, FormIntent::Cancel);
    select(&mut state, "Classe : Personne");
    let name = crate::model_editor_tests::attr(&state, "Class", "name");
    crate::model_editor_tests::type_and_leave(&mut state, name, "Individu");
    assert!(modified(&state));
    assert_eq!(context_class_name(&state, constraint), "Personne");
}

/// The entries of the list `Opérateur` (`label`) of the last row of class `class`.
fn operators(state: &AppState, class: &str, label: &str) -> Vec<String> {
    shown_row_field(state, class, label).choices().to_vec()
}

/// Scenarios "Opérateurs d'un entier", "Opérateurs d'un booléen et d'un énuméré"
/// (`typed-comparisons`) and "Opérateurs d'un texte" (`model-editor`).
#[test]
fn operators_by_type() {
    for (path, expected) in [
        (
            "nombre_enfants",
            &["=", "≠", "<", "≤", ">", "≥", "parmi…"][..],
        ),
        ("taille", &["=", "≠", "<", "≤", ">", "≥"][..]),
        ("contact_autorise", &["="][..]),
        ("situation", &["=", "≠", "parmi…"][..]),
        ("nom", &["=", "≠", "contient", "commence par", "parmi…"][..]),
    ] {
        let (_dir, state) = comparison_on(path);
        assert_eq!(
            operators(&state, "Comparaison", "Opérateur"),
            expected,
            "{path}"
        );
    }
    let (_dir, mut state) = comparison_on("nom");
    run(&mut state, Intent::SetLanguage("en".into()));
    assert_eq!(
        operators(&state, "Comparison", "Operator"),
        ["=", "≠", "contains", "starts with", "among…"]
    );
}

/// Scenario "Texte remplacé par un entier": the operator becomes `=`, and the value, which is
/// not an integer, is emptied.
#[test]
fn text_replaced_by_an_integer() {
    let (_dir, mut state) = comparison_on("nom");
    let row = last_row(&state, "Comparaison");
    choose_in_row(&mut state, &row, "Opérateur", "contient");
    let row = last_row(&state, "Comparaison");
    type_in_row(&mut state, &row, "Valeur", "Du");
    let row = last_row(&state, "Comparaison");
    choose_path(&mut state, &row, "Chemin", "nombre_enfants");
    assert_eq!(row_value(&state, "Comparaison", "Opérateur"), "=");
    assert_eq!(row_value(&state, "Comparaison", "Valeur"), "");
}

/// Scenario "Booléen remplacé par un énuméré": the value `faux` is not a literal of
/// `SituationFamiliale`, and is emptied; the list of the value shows no entry chosen.
#[test]
fn boolean_replaced_by_an_enum() {
    let (_dir, mut state) = comparison_on("contact_autorise");
    let row = last_row(&state, "Comparaison");
    choose_in_row(&mut state, &row, "Valeur", "faux");
    assert_eq!(row_value(&state, "Comparaison", "Valeur"), "faux");
    let row = last_row(&state, "Comparaison");
    choose_path(&mut state, &row, "Chemin", "situation");
    assert_eq!(row_value(&state, "Comparaison", "Valeur"), "");
    let row = last_row(&state, "Comparaison");
    choose_in_row(&mut state, &row, "Valeur", "MARIE");
    assert_eq!(compared_value(&applied_condition(&mut state)), "MARIE");
}

/// Scenario "Valeur encore lisible": `2`, an integer, reads as a decimal, and stays.
#[test]
fn value_still_readable() {
    let (_dir, mut state) = comparison_on("nombre_enfants");
    let row = last_row(&state, "Comparaison");
    type_in_row(&mut state, &row, "Valeur", "2");
    let row = last_row(&state, "Comparaison");
    choose_path(&mut state, &row, "Chemin", "taille");
    assert_eq!(row_value(&state, "Comparaison", "Valeur"), "2");
}

/// Scenario "Opérateur encore permis".
#[test]
fn operator_still_allowed() {
    let (_dir, mut state) = comparison_on("nombre_enfants");
    let row = last_row(&state, "Comparaison");
    choose_in_row(&mut state, &row, "Opérateur", "<");
    let row = last_row(&state, "Comparaison");
    choose_path(&mut state, &row, "Chemin", "taille");
    assert_eq!(row_value(&state, "Comparaison", "Opérateur"), "<");
}

/// The editor on a copy of `examples` whose class `Personne` has the constraint
/// `situationConnue`, a value among of `path` with the values `values`, selected.
fn value_among(path: &str, values: &[&str]) -> (TempDir, AppState) {
    let values = values
        .iter()
        .map(|value| format!(r#"{{ "value": "{value}" }}"#))
        .collect::<Vec<_>>()
        .join(", ");
    with_constraint(&format!(
        r#"{{ "_type_": "In", "path": "{path}", "values": [{values}] }}"#
    ))
}

/// The editor on a copy of `examples` whose class `Personne` has the constraint
/// `situationConnue` of condition `condition` (JSON), selected.
fn with_constraint(condition: &str) -> (TempDir, AppState) {
    let dir = crate::model_editor_tests::examples_copy();
    let file = crate::model_editor_tests::model_file(&dir);
    let text = std::fs::read_to_string(&file).expect("model file");
    let last = "{ \"name\": \"notes\", \"type\": \"TexteLong\" }\n          ]";
    assert!(text.contains(last));
    let constraint = format!(
        "{last},\n          \"constraints\": [ {{ \"name\": \"situationConnue\", \"condition\": \
         {condition} }} ]"
    );
    std::fs::write(&file, text.replacen(last, &constraint, 1)).expect("write");
    let app = dir.path().join("model-editor/app.json");
    let mut state = crate::model_editor_tests::open_editor_at(&app);
    unfold(&mut state, "Classe : Personne");
    select(&mut state, "Contrainte : situationConnue");
    (dir, state)
}

/// The boxes of the row `Valeur parmi`.
fn boxes(state: &AppState) -> Vec<(String, bool)> {
    nth_row(state, "Valeur parmi", 0)
        .literals
        .expect("boxes of the literals")
}

/// Clicks on the box of `literal`.
fn click_box(state: &mut AppState, literal: &str, on: bool) {
    let row = nth_row(state, "Valeur parmi", 0);
    let intent = form(state, FORM).literal_intent(&content_cell(state), &row, literal, on);
    run(state, intent);
}

/// Scenario "Cases cochées".
#[test]
fn boxes_checked() {
    let (_dir, state) = value_among("situation", &["MARIE", "PACSE"]);
    assert_eq!(
        boxes(&state),
        [
            ("CELIBATAIRE".to_owned(), false),
            ("MARIE".to_owned(), true),
            ("PACSE".to_owned(), true),
            ("DIVORCE".to_owned(), false),
            ("VEUF".to_owned(), false)
        ]
    );
    assert_eq!(outline(&state), [("Valeur parmi".to_owned(), 0)]);
    assert!(
        !lines(&state)
            .iter()
            .any(|line| matches!(line, ContentLine::Add(_))),
        "{:?}",
        lines(&state)
    );
}

/// Scenario "Cocher et décocher".
#[test]
fn check_and_uncheck() {
    let (_dir, mut state) = value_among("situation", &["MARIE", "PACSE"]);
    click_box(&mut state, "CELIBATAIRE", true);
    click_box(&mut state, "PACSE", false);
    assert_eq!(
        boxes(&state)
            .into_iter()
            .filter(|(_, on)| *on)
            .map(|(name, _)| name)
            .collect::<Vec<_>>(),
        ["CELIBATAIRE", "MARIE"]
    );
    form_intent(&mut state, FormIntent::Apply);
    let condition = condition_named(&state, "situationConnue");
    let ConditionDef::In(in_def) = condition else {
        panic!("{condition:?}");
    };
    let values: Vec<String> = in_def.values.into_iter().map(|v| v.value).collect();
    assert_eq!(values, ["CELIBATAIRE", "MARIE"]);
}

/// Scenario "Valeur qui n'est pas un littéral".
#[test]
fn value_that_is_no_literal() {
    let (_dir, state) = value_among("situation", &["MARIE", "INCONNU"]);
    let checked: Vec<String> = boxes(&state)
        .into_iter()
        .filter(|(_, on)| *on)
        .map(|(name, _)| name)
        .collect();
    assert_eq!(checked, ["MARIE"]);
    assert_eq!(
        outline(&state),
        [("Valeur parmi".to_owned(), 0), ("Valeur".to_owned(), 1)]
    );
    assert_eq!(row_value(&state, "Valeur", "Valeur"), "INCONNU");
    let value = crate::model_editor_tests::attr(&state, "InValue", "value");
    assert!(
        problems(&state)
            .iter()
            .any(|problem| matches!(problem.kind, ProblemKind::Compile(_))
                && problem.feature == Some(ortelia_model::validation::Feature::Attribute(value))),
        "{:?}",
        problems(&state)
    );
}

/// Scenario "Valeurs d'un entier".
#[test]
fn values_of_an_integer() {
    let (_dir, state) = value_among("nombre_enfants", &["1", "2"]);
    assert_eq!(nth_row(&state, "Valeur parmi", 0).literals, None);
    assert_eq!(
        outline(&state),
        [
            ("Valeur parmi".to_owned(), 0),
            ("Valeur".to_owned(), 1),
            ("Valeur".to_owned(), 1)
        ]
    );
    assert_eq!(
        shown_row_field(&state, "Valeur", "Valeur").kind(),
        FieldKind::NumberField
    );
    assert!(matches!(lines(&state).last(), Some(ContentLine::Add(add)) if add.depth == 1));
}

/// The filter of `other` in the annuaire: in the dialog of `Autre chemin` of a comparison of
/// attributes whose path is `nombre_enfants`, only the integers can be chosen.
#[test]
fn other_path_of_the_same_type() {
    use crate::chooser::tests::open_from_row;
    let (_dir, mut state) = new_constraint("Comparaison d'attributs");
    let row = nth_row(&state, "Comparaison d'attributs", 0);
    choose_path(&mut state, &row, "Chemin", "nombre_enfants");
    open_from_row(&mut state, "CompareAttributes", 0, "Autre chemin");
    assert!(selectable_row(&state, "nombre_enfants"));
    for other in [
        "nom",
        "taille",
        "date_naissance",
        "contact_autorise",
        "situation",
    ] {
        assert!(!selectable_row(&state, other), "{other}");
    }
}

/// Scenario "Bornes d'une propriété": in the dialog of `Autre chemin` of the comparison of
/// attributes of `bornes`, of path `lowerBound`, the two bounds can be chosen, not `name`.
#[test]
fn bounds_of_a_property() {
    use crate::chooser::tests::open_from_row;
    let (_dir, mut state) = bornes();
    open_from_row(&mut state, "CompareAttributes", 0, "Autre chemin");
    assert!(selectable_row(&state, "lowerBound"));
    assert!(selectable_row(&state, "upperBound"));
    assert!(!selectable_row(&state, "name"));
}

/// The typed fields of a row follow it into the draft: typing the first character in the text
/// value of a comparison copies the content, and the comparison of `nombre_enfants` keeps its
/// number field and its operators of an integer.
#[test]
fn typed_fields_follow_the_copy() {
    let (_dir, mut state) = with_constraint(
        r#"{ "_type_": "And", "conditions": [
            { "_type_": "Compare", "path": "nom", "op": "EQ", "value": "x" },
            { "_type_": "Compare", "path": "nombre_enfants", "op": "GT", "value": "1" } ] }"#,
    );
    let first = nth_row(&state, "Comparaison", 0);
    type_in_row(&mut state, &first, "Valeur", "xy");
    assert!(modified(&state));
    assert_eq!(
        shown_row_field(&state, "Comparaison", "Valeur").kind(),
        FieldKind::NumberField
    );
    assert_eq!(
        operators(&state, "Comparaison", "Opérateur"),
        ["=", "≠", "<", "≤", ">", "≥", "parmi…"]
    );
}

/// `true` if the row of the property `name` below the source of the dialog can be chosen.
fn selectable_row(state: &AppState, name: &str) -> bool {
    use crate::chooser::tests::row_at;
    state
        .chooser()
        .expect("a dialog")
        .selectable(row_at(state, &[name]))
}

/// Scenario "Texte remplacé par un énuméré dans une valeur parmi": the values that are not
/// literals of `SituationFamiliale` are removed, the others become checked boxes.
#[test]
fn among_text_replaced_by_an_enum() {
    let (_dir, mut state) = value_among("nom", &["MARIE", "Dupont"]);
    assert_eq!(boxes_or_none(&state), None);
    let row = nth_row(&state, "Valeur parmi", 0);
    choose_path(&mut state, &row, "Chemin", "situation");
    assert_eq!(outline(&state), [("Valeur parmi".to_owned(), 0)]);
    let checked: Vec<String> = boxes(&state)
        .into_iter()
        .filter(|(_, on)| *on)
        .map(|(name, _)| name)
        .collect();
    assert_eq!(checked, ["MARIE"]);
}

/// Scenario "Valeurs encore lisibles": from a text to an integer, `2` stays, `deux` goes.
#[test]
fn among_values_still_readable() {
    let (_dir, mut state) = value_among("nom", &["2", "deux"]);
    let row = nth_row(&state, "Valeur parmi", 0);
    choose_path(&mut state, &row, "Chemin", "nombre_enfants");
    assert_eq!(
        outline(&state),
        [("Valeur parmi".to_owned(), 0), ("Valeur".to_owned(), 1)]
    );
    assert_eq!(row_value(&state, "Valeur", "Valeur"), "2");
}

/// The boxes of the row `Valeur parmi`, if it has some.
fn boxes_or_none(state: &AppState) -> Option<Vec<(String, bool)>> {
    nth_row(state, "Valeur parmi", 0).literals
}
