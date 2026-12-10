//! Tests of the content fields of a form in the presentation (specification `form-contents`,
//! deltas of `validation` and `default-values`): the rows of the condition of a constraint in
//! the model editor, and a small application whose groups hold members and rules.

use serde_json::json;
use tempfile::TempDir;

use crate::form::{ContentCell, ContentLine, FieldValue, FormCell, RowLine, Slot};
use crate::model_editor_tests::{
    FORM, create_in, form_intent, metamodel_in_the_editor, select, shown, unfold,
};
use crate::test_support::{folder, form, open_dir};
use crate::tree::tests::{row as tree_row, tree_intent};
use crate::{AppState, FormIntent, Intent, TreeIntent};
use ortelia_model::metamodel::ClassId;
use ortelia_model::store::ObjectId;
use ortelia_model::validation::Severity;
use ortelia_model::value::Value;

// --- Reading ---

/// The content field of the form `view`: its first.
fn content_cell_of(state: &AppState, view: &str) -> ContentCell {
    form(state, view)
        .form()
        .expect("a form")
        .cells
        .iter()
        .find_map(|cell| match cell {
            FormCell::Content(content) => Some(content.clone()),
            _ => None,
        })
        .expect("a content field")
}

fn content_cell(state: &AppState) -> ContentCell {
    content_cell_of(state, FORM)
}

fn lines_of(state: &AppState, view: &str) -> Vec<ContentLine> {
    form(state, view)
        .content_lines(&content_cell_of(state, view))
        .into_owned()
}

fn lines(state: &AppState) -> Vec<ContentLine> {
    lines_of(state, FORM)
}

fn rows_of(state: &AppState, view: &str) -> Vec<RowLine> {
    lines_of(state, view)
        .into_iter()
        .filter_map(|line| match line {
            ContentLine::Row(row) => Some(row),
            _ => None,
        })
        .collect()
}

fn rows(state: &AppState) -> Vec<RowLine> {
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
fn nth_row(state: &AppState, class: &str, n: usize) -> RowLine {
    rows(state)
        .into_iter()
        .filter(|row| class_text(state, row) == class)
        .nth(n)
        .unwrap_or_else(|| panic!("no row {class} {n}"))
}

/// The fields shown by `row`, as `(label, value)`.
fn row_values_of(state: &AppState, view: &str, row: &RowLine) -> Vec<(String, String)> {
    let shown = form(state, view);
    let cell = content_cell_of(state, view);
    let scoped = shown.row(&cell, row);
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

fn run(state: &mut AppState, intent: Intent) {
    state.dispatch(intent);
    state.prepare();
}

fn revision(state: &AppState) -> u64 {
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
fn type_in_row(state: &mut AppState, row: &RowLine, label: &str, text: &str) {
    let intents = {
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

const MODEL: &str = r#"{ "formatVersion": "0.6", "packages": [ { "name": "p", "classes": [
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
    let app = json!({ "formatVersion": "0.21", "id": "t", "name": "T", "languages": ["fr"],
        "model": { "files": ["t.model.json"], "root": "Root" },
        "sources": [
            { "_type_": "File", "id": "groups", "format": "json", "file": "groups.json",
              "target": "/groups" },
            { "_type_": "File", "id": "fixed", "format": "json", "file": "fixed.json",
              "target": "/fixed", "readOnly": true } ],
        "channels": [ { "id": "sel" } ],
        "presentations": [
            { "class": "Group", "label": { "path": "name" },
              "tree": { "children": [] },
              "form": { "elements": [
                  { "_type_": "Field", "path": "name" },
                  { "_type_": "Field", "path": field } ] } } ],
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

/// The target of a row of a draft follows the document, as Apply will resolve it: a later
/// transaction that gives its identifier to a second class makes it not found.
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
    assert!(modified(&state));
    assert_eq!(
        class_value(&state).as_deref(),
        Some("Annuaire (introuvable)")
    );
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
