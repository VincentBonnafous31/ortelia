//! Tests of the document of the problems and of its table (specifications `problems-view`,
//! `table-view` and `ui-texts`), of the tree that follows the selection (`tree-view`,
//! `session-state`) and of the form that shows an object in line (`form-view`), in the model
//! editor, whose window shows the table `problemes` under the tree and the form.

use ortelia_model::metamodel::AttrId;
use ortelia_model::store::ObjectId;
use ortelia_model::value::Value;
use tempfile::TempDir;

use super::*;
use crate::format::Cell;
use crate::table::TableIntent;
use crate::test_support::{directory_with, form, open_dir, test_file};
use crate::tests::model_editor::{
    FORM, attr, open_editor, open_editor_at, rename, select, test_data_copy, unfold,
};
use crate::tree::TreeIntent;
use crate::tree::tests::{labels, row, toggle, tree, tree_intent, tree_view};
use crate::{AppState, Intent, ViewRef};

const PROBLEMS: &str = "problemes";
const TREE: &str = "arbre";

/// The document of the problems of `state`, built.
fn built(state: &AppState) -> &ProblemsDocument {
    state
        .app
        .as_ref()
        .expect("app")
        .problems
        .as_ref()
        .expect("the document of the problems")
}

/// The table `problemes`.
fn problems_table(state: &AppState) -> crate::TableRef<'_> {
    match state.view(PROBLEMS) {
        Some(ViewRef::Table(table)) => table,
        _ => panic!("no table {PROBLEMS}"),
    }
}

/// The headers of the table `problemes`.
fn headers(state: &AppState) -> Vec<String> {
    problems_table(state)
        .columns()
        .iter()
        .map(|c| c.header().to_owned())
        .collect()
}

/// The texts of the cells of the table `problemes`, row by row; an empty cell is "".
fn rows(state: &AppState) -> Vec<Vec<String>> {
    let table = problems_table(state);
    (0..table.row_count())
        .map(|row| {
            (0..table.columns().len())
                .map(|column| match table.cell(row, column).value {
                    Cell::Text(text) => text,
                    _ => String::new(),
                })
                .collect()
        })
        .collect()
}

/// The rows of the table `problemes` that are selected.
fn selected_rows(state: &AppState) -> Vec<usize> {
    let table = problems_table(state);
    (0..table.row_count())
        .filter(|&row| table.is_selected(row))
        .collect()
}

/// A click on the row `row` of the table `problemes`, with Ctrl if `toggle`.
fn click_problem(state: &mut AppState, row: usize, toggle: bool) {
    state.dispatch(Intent::table(
        PROBLEMS,
        TableIntent::ClickRow {
            row,
            toggle,
            range: false,
        },
    ));
    state.prepare();
}

/// The object of the tree whose label is `label`.
fn node(state: &AppState, label: &str) -> ObjectId {
    tree(state).object(row(state, label)).expect("object")
}

/// Gives `value` to the attribute `attr` of `obj`, by a transaction of the document; then
/// prepares.
fn set(state: &mut AppState, obj: ObjectId, attr: AttrId, value: Value<'_>) {
    state
        .app
        .as_mut()
        .expect("app")
        .context
        .document_mut()
        .edit()
        .set(obj, attr, value)
        .expect("set");
    state.prepare();
}

/// The labels of the objects of the tree selected, folded or not.
fn tree_selected(state: &AppState) -> Vec<ObjectId> {
    tree_view(state).ordered_selection(store(state))
}

fn store(state: &AppState) -> &ortelia_model::store::Store {
    state.app.as_ref().expect("app").context.document().store()
}

/// The rows of the tree highlighted, by their label.
fn highlighted(state: &AppState) -> Vec<String> {
    let tree = tree(state);
    (0..tree.row_count())
        .filter(|&row| tree.is_selected(row))
        .map(|row| tree.label(row))
        .collect()
}

/// Delivers a `Select` of `objects` on the channel `selection`, as a view that sends it would:
/// to the tree and to the form.
fn deliver(state: &mut AppState, objects: Vec<ObjectId>) {
    let app = state.app.as_mut().expect("app");
    let channel = app.broker.channel("selection").expect("channel").clone();
    crate::broker::deliver(
        &mut app.layout,
        app.context.document().store(),
        &channel,
        None,
        &crate::Event::select(objects),
    );
    state.prepare();
}

/// The editor whose attribute `prenom` of `Personne` is renamed `pré nom`, its class unfolded.
pub(crate) fn editor_with_an_invalid_name() -> AppState {
    let mut state = open_editor();
    unfold(&mut state, "Classe : Personne");
    rename(&mut state, "Attribut prenom : String", "Feature", "pré nom");
    state
}

/// The text of the pattern problem of a name, in French.
fn pattern_message(state: &AppState) -> String {
    rows(state)[0][1].clone()
}

// --- Content of the document ---

/// Scenarios "Nom invalide dans l'éditeur" (`problems-view`), "Ligne d'un nom invalide" and
/// "En-têtes en français" (`ui-texts`).
#[test]
fn invalid_name_in_the_editor() {
    let state = editor_with_an_invalid_name();
    assert_eq!(
        headers(&state),
        ["Sévérité", "Message", "Objet", "Propriété", "Emplacement"]
    );
    let rows = rows(&state);
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!(rows[0][0], "✖ Erreur");
    assert!(!rows[0][1].is_empty());
    assert_eq!(
        rows[0][2..],
        ["Attribut pré nom : String", "Nom", "Classe : Personne"]
    );
    // The message is that of the validation, as the dialog of the problems gives it.
    assert!(pattern_message(&state).contains("^[A-Za-z_]"), "{rows:?}");
}

/// Scenario "Ordre des problèmes": the order of the validation, that of the document.
#[test]
fn order_of_the_problems() {
    let persons = r#"[ { "prenom": "A" }, { "nom": "B" }, { "prenom": "C" } ]"#;
    let dir = directory_with(
        &with_problems_table(&test_file("annuaire/app.json")),
        persons,
    );
    let state = open_dir(&dir);
    let document = built(&state);
    let objects = document.objects.clone();
    assert_eq!(objects.len(), 2);
    let app_store = store(&state);
    let first = document.key(objects[0]).expect("key").object;
    let third = document.key(objects[1]).expect("key").object;
    let persons: Vec<ObjectId> = app_store
        .descendants(app_store.root().expect("root"))
        .into_iter()
        .collect();
    let position = |obj| persons.iter().position(|&p| p == obj).expect("person");
    assert!(position(first) < position(third));
}

/// Scenario "Problème sans propriété": a problem without property has no `feature`; on the root,
/// without container, it has no `location` either.
#[test]
fn problem_without_a_property() {
    use ortelia_model::validation::{Problem, ProblemKind, Severity};
    let state = open_editor();
    let app = state.app.as_ref().expect("app");
    let root = app.context.document().root();
    let keys = Arc::new(vec![Problem {
        object: root,
        feature: None,
        position: 0,
        severity: Severity::Warning,
        kind: ProblemKind::Required { lower_bound: 1 },
    }]);
    let rebuilt = built(&state).rebuild_with(
        keys,
        &Sources {
            app: app.context.app(),
            store: app.context.document().store(),
            validation: &app.validation,
            language: &app.language,
            units: &app.units,
            catalog: &state.catalog,
            text_language: state.text_language,
        },
    );
    let names = Names::of(rebuilt.document().model());
    let store = rebuilt.document().store();
    let [problem] = rebuilt.objects[..] else {
        panic!("one problem")
    };
    assert_eq!(store.get(problem, names.feature), Value::Unset);
    assert_eq!(store.get(problem, names.location), Value::Unset);
    assert_eq!(
        store.get(problem, names.object),
        Value::Str("Espace de travail")
    );
    assert_eq!(store.get(problem, names.severity), Value::Enum(1));
}

// --- Rebuilds ---

/// Scenario "Problème corrigé".
#[test]
fn problem_corrected() {
    let mut state = editor_with_an_invalid_name();
    rename(&mut state, "Attribut pré nom : String", "Feature", "prenom");
    assert_eq!(rows(&state), Vec::<Vec<String>>::new());
    assert!(built(&state).objects.is_empty());
}

/// Scenario "Sans nouvelle révision": built once at the opening, never again without a
/// transaction or a change of language.
#[test]
fn without_a_new_revision() {
    let mut state = open_editor();
    let builds = built(&state).builds;
    state.prepare();
    let _ = rows(&state);
    state.prepare();
    let _ = rows(&state);
    assert_eq!(built(&state).builds, builds);
    assert_eq!(builds, 1);
}

/// Scenarios "Changement de langue" (`problems-view`), "En-têtes en anglais" and "Erreur en
/// anglais" (`ui-texts`).
#[test]
fn change_of_language() {
    let mut state = editor_with_an_invalid_name();
    let builds = built(&state).builds;
    state.dispatch(Intent::SetLanguage("en".into()));
    state.prepare();
    assert_eq!(built(&state).builds, builds + 1);
    assert_eq!(
        headers(&state),
        ["Severity", "Message", "Object", "Property", "Location"]
    );
    let rows = rows(&state);
    assert_eq!(rows[0][0], "✖ Error");
    assert_eq!(rows[0][2], "Attribute pré nom: String");
    assert_eq!(rows[0][4], "Class: Personne");
}

/// Scenario "Application sans vue des problèmes".
#[test]
fn application_without_a_view_of_the_problems() {
    let state = crate::test_support::open_directory();
    assert!(state.app.as_ref().expect("app").problems.is_none());
}

/// Scenario "Classe de même nom dans l'application": the class `Problem` of the application
/// is not that of the document of the problems.
#[test]
fn class_of_the_same_name_in_the_application() {
    let app = with_problems_table(&test_file("annuaire/app.json"));
    let model = test_file("annuaire/annuaire.model.json").replacen(
        "        }\n      ],\n      \"enums\": [\n        {\n          \"name\": \"SituationFamiliale\",",
        "        },\n        { \"name\": \"Problem\", \"attributes\": [ { \"name\": \"texte\", \"type\": \"String\" } ] }\n      ],\n      \"enums\": [\n        {\n          \"name\": \"SituationFamiliale\",",
        1,
    );
    assert!(model.contains(r#""name": "Problem""#), "{model}");
    let dir = directory_with(&app, &test_file("annuaire/personnes.json"));
    std::fs::write(dir.path().join("annuaire.model.json"), model).expect("write");
    let state = open_dir(&dir);
    assert_eq!(state.dialog(), None);
    let app_model = state.app.as_ref().expect("app").context.document().model();
    let class = app_model.class_id("Problem").expect("class Problem");
    let problems = built(&state).document().model();
    assert!(!std::ptr::eq(app_model, problems));
    assert!(app_model.class(class).attribute("texte").is_some());
    assert!(
        problems
            .class(problems.class_id("Problem").expect("Problem"))
            .attribute("texte")
            .is_none()
    );
}

/// The application `app`, whose table `personnes` is replaced by a table of the document of
/// the problems.
fn with_problems_table(app: &str) -> String {
    let mut json: serde_json::Value = serde_json::from_str(app).expect("JSON");
    *crate::test_support::widget_of(&mut json, "personnes") = serde_json::json!({
        "_type_": "Table",
        "document": "ortelia:problems",
        "data": "/problems"
    });
    serde_json::to_string_pretty(&json).expect("JSON")
}

// --- Read only ---

/// Scenario "Problèmes sans modification".
#[test]
fn problems_without_modification() {
    let dir = test_data_copy();
    let file = dir.path().join("annuaire/annuaire.model.json");
    let text = std::fs::read_to_string(&file).expect("read");
    std::fs::write(
        &file,
        text.replace(r#""name": "prenom""#, r#""name": "pré nom""#),
    )
    .expect("write");
    let state = open_editor_at(&dir.path().join("model-editor/app.json"));
    assert_eq!(rows(&state).len(), 1);
    assert!(
        !state.window().title.starts_with('*'),
        "{}",
        state.window().title
    );
    assert!(!state.is_modified());
    assert_eq!(state.validation_count(), Some("✖ 1 erreur"));
}

// --- Table ---

/// Scenario "Filtre sur la sévérité" (`ui-texts`) and "Erreurs d'abord" (`problems-view`): a
/// warning `identifiantObligatoire` on `prenom`, then an error on `notes`, further in the
/// document.
#[test]
fn errors_first_and_filter_on_the_severity() {
    let mut state = open_editor();
    unfold(&mut state, "Classe : Personne");
    let prenom = node(&state, "Attribut prenom : String");
    let identifier = attr(&state, "Attribute", "identifier");
    set(&mut state, prenom, identifier, Value::Bool(true));
    rename(
        &mut state,
        "Attribut notes : TexteLong",
        "Feature",
        "no tes",
    );
    let severities: Vec<String> = rows(&state).iter().map(|r| r[0].clone()).collect();
    assert_eq!(severities, ["⚠ Avertissement", "✖ Erreur"]);
    // Sorted on the severity, ascending: the error first.
    state.dispatch(Intent::table(
        PROBLEMS,
        TableIntent::SortBy {
            column: 0,
            add: false,
        },
    ));
    state.prepare();
    let severities: Vec<String> = rows(&state).iter().map(|r| r[0].clone()).collect();
    assert_eq!(severities, ["✖ Erreur", "⚠ Avertissement"]);
    // The filter on the text of the severity.
    state.dispatch(Intent::table(
        PROBLEMS,
        TableIntent::SetFilter("avertissement".into()),
    ));
    state.prepare();
    let severities: Vec<String> = rows(&state).iter().map(|r| r[0].clone()).collect();
    assert_eq!(severities, ["⚠ Avertissement"]);
}

/// Scenario "Clic sur un problème": the faulty attribute is sent, shown by the form and
/// selected by the tree.
#[test]
fn click_on_a_problem() {
    let mut state = editor_with_an_invalid_name();
    select(&mut state, "Classe : Annuaire");
    let attribute = node(&state, "Attribut pré nom : String");
    let sent = tree_view(&state).sent.len();
    click_problem(&mut state, 0, false);
    assert_eq!(form(&state, FORM).object(), Some(attribute));
    assert_eq!(tree_selected(&state), [attribute]);
    // The tree received: it sent nothing.
    assert_eq!(tree_view(&state).sent.len(), sent);
}

/// Scenario "Deux problèmes d'un même objet": an attribute with an invalid name and a warning;
/// both rows selected send the attribute once.
#[test]
fn two_problems_of_one_object() {
    let mut state = editor_with_an_invalid_name();
    let attribute = node(&state, "Attribut pré nom : String");
    let identifier = attr(&state, "Attribute", "identifier");
    set(&mut state, attribute, identifier, Value::Bool(true));
    assert_eq!(rows(&state).len(), 2);
    let document = built(&state);
    let objects = document.objects.clone();
    assert_eq!(document.targets(&objects), [attribute]);
    click_problem(&mut state, 0, false);
    click_problem(&mut state, 1, true);
    assert_eq!(selected_rows(&state), [0, 1]);
    assert_eq!(tree_selected(&state), [attribute]);
    assert_eq!(form(&state, FORM).object(), Some(attribute));
}

/// Scenarios "Problème sélectionné corrigé" (`problems-view`) and "Problème retiré sans envoi"
/// (`table-view`): the rebuild sends nothing, and the form still shows the attribute.
#[test]
fn selected_problem_corrected() {
    let mut state = editor_with_an_invalid_name();
    click_problem(&mut state, 0, false);
    let attribute = node(&state, "Attribut pré nom : String");
    assert_eq!(form(&state, FORM).object(), Some(attribute));
    rename(&mut state, "Attribut pré nom : String", "Feature", "prenom");
    state.prepare();
    assert_eq!(rows(&state).len(), 0);
    assert_eq!(selected_rows(&state), Vec::<usize>::new());
    assert_eq!(form(&state, FORM).object(), Some(attribute));
    assert_eq!(tree_selected(&state), [attribute]);
}

/// Scenario "Un problème corrigé sur deux".
#[test]
fn one_problem_corrected_out_of_two() {
    let mut state = editor_with_an_invalid_name();
    rename(
        &mut state,
        "Attribut notes : TexteLong",
        "Feature",
        "no tes",
    );
    assert_eq!(rows(&state).len(), 2);
    click_problem(&mut state, 0, false);
    click_problem(&mut state, 1, true);
    rename(&mut state, "Attribut pré nom : String", "Feature", "prenom");
    let rows = rows(&state);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0][2], "Attribut no tes : TexteLong");
    assert_eq!(selected_rows(&state), [0]);
}

/// Scenario "Sélection gardée au changement de langue".
#[test]
fn selection_kept_at_the_change_of_language() {
    let mut state = editor_with_an_invalid_name();
    click_problem(&mut state, 0, false);
    let attribute = node(&state, "Attribut pré nom : String");
    let french = pattern_message(&state);
    // Something else selected in the tree: an event of the table would select the attribute.
    select(&mut state, "Classe : Personne");
    state.dispatch(Intent::SetLanguage("en".into()));
    state.prepare();
    assert_eq!(selected_rows(&state), [0]);
    assert_ne!(pattern_message(&state), french);
    assert_ne!(tree_selected(&state), [attribute]);
}

// --- Tree that follows the selection ---

/// Scenarios "État initial" and "Bouton basculé" (`tree-view`).
#[test]
fn follow_button_toggled() {
    let mut state = open_editor();
    assert_eq!(tree(&state).follow(), Some(true));
    select(&mut state, "Classe : Personne");
    let selection = tree_selected(&state);
    let sent = tree_view(&state).sent.len();
    tree_intent(&mut state, TreeIntent::ToggleFollow);
    assert_eq!(tree(&state).follow(), Some(false));
    assert_eq!(tree_selected(&state), selection);
    assert_eq!(tree_view(&state).sent.len(), sent);
}

/// Scenario "Attribut d'une classe repliée".
#[test]
fn attribute_of_a_folded_class() {
    let mut state = open_editor();
    unfold(&mut state, "Classe : Personne");
    let nom = node(&state, "Attribut nom : String");
    toggle(&mut state, "Classe : Personne");
    assert!(!labels(&state).contains(&"Attribut nom : String".to_owned()));
    let moves = tree(&state).cursor_moves();
    let sent = tree_view(&state).sent.len();
    deliver(&mut state, vec![nom]);
    assert!(tree(&state).expanded(row(&state, "Classe : Personne")));
    assert_eq!(tree_selected(&state), [nom]);
    assert_eq!(highlighted(&state), ["Attribut nom : String"]);
    assert_eq!(
        tree(&state).cursor_row(),
        Some(row(&state, "Attribut nom : String"))
    );
    assert!(tree(&state).cursor_moves() > moves);
    assert_eq!(tree_view(&state).sent.len(), sent);
}

/// Scenario "Suivi inactif".
#[test]
fn follow_inactive() {
    let mut state = open_editor();
    unfold(&mut state, "Classe : Personne");
    let nom = node(&state, "Attribut nom : String");
    toggle(&mut state, "Classe : Personne");
    tree_intent(&mut state, TreeIntent::ToggleFollow);
    deliver(&mut state, vec![nom]);
    assert!(!tree(&state).expanded(row(&state, "Classe : Personne")));
    assert_eq!(tree_selected(&state), [nom]);
    assert_eq!(highlighted(&state), Vec::<String>::new());
}

/// The editor on a copy of `test-data` whose source `modele` reads `metamodel.model.json`, and
/// the conditions of the constraint `bornes`: the constraint, its condition `Or`, and the
/// conditions of the `Or`.
fn metamodel_editor() -> (TempDir, AppState, ObjectId, Vec<ObjectId>) {
    let dir = test_data_copy();
    let app = dir.path().join("model-editor/app.json");
    let text = std::fs::read_to_string(&app).expect("read");
    std::fs::write(
        &app,
        text.replace("../annuaire/annuaire.model.json", "metamodel.model.json"),
    )
    .expect("write");
    let state = open_editor_at(&app);
    let store = store(&state);
    let model = store.model();
    let constraint_class = model.class_id("Constraint").expect("Constraint");
    let name = model
        .class(constraint_class)
        .attribute("name")
        .expect("name");
    let bornes = store
        .descendants(store.root().expect("root"))
        .into_iter()
        .find(|&obj| {
            store.class_of(obj) == constraint_class && store.get(obj, name) == Value::Str("bornes")
        })
        .expect("constraint bornes");
    // The children of the condition `Or`, at the depth 1.
    let or = store.descendants(bornes)[1];
    let conditions: Vec<ObjectId> = store
        .descendants(or)
        .into_iter()
        .filter(|&obj| store.container(obj).map(|(p, _)| p) == Some(or))
        .collect();
    assert_eq!(conditions.len(), 4);
    (dir, state, bornes, conditions)
}

/// Scenarios "Condition d'une contrainte" and "Deux conditions d'une même contrainte"
/// (`tree-view`), "Condition montrée par sa contrainte" (`form-view`).
#[test]
fn condition_of_a_constraint() {
    let (_dir, mut state, bornes, conditions) = metamodel_editor();
    let compare = conditions[1];
    deliver(&mut state, vec![compare]);
    assert_eq!(tree_selected(&state), [bornes]);
    assert_eq!(highlighted(&state).len(), 1);
    assert_eq!(form(&state, FORM).object(), Some(bornes));
    assert!(
        shows_row(&state, compare),
        "the field `Condition` has a row of the comparison"
    );
    deliver(&mut state, vec![conditions[0], conditions[1]]);
    assert_eq!(tree_selected(&state), [bornes]);
}

/// Scenario "Objet qui n'est pas montré en ligne" (`form-view`).
#[test]
fn object_not_shown_in_line() {
    let mut state = open_editor();
    unfold(&mut state, "Classe : Personne");
    let nom = node(&state, "Attribut nom : String");
    deliver(&mut state, vec![nom]);
    assert_eq!(form(&state, FORM).object(), Some(nom));
}

// --- Session state ---

/// Scenario "Suivi désactivé puis rouvert" (`session-state`).
#[test]
fn follow_inactive_then_reopened() {
    let dir = test_data_copy();
    let app = dir.path().join("model-editor/app.json");
    let mut state = AppState::open_with_session(&app, &[]);
    state.prepare();
    tree_intent(&mut state, TreeIntent::ToggleFollow);
    let saved = state.session().expect("session");
    assert_eq!(
        saved.trees,
        [crate::session::FollowSession {
            view: TREE.into(),
            follow_selection: false
        }]
    );
    state.save_session();
    let mut state = AppState::open_with_session(&app, &[]);
    state.prepare();
    assert_eq!(tree(&state).follow(), Some(false));
}

/// Scenario "Clé retirée de app.json" (`session-state`).
#[test]
fn key_removed_from_the_application() {
    let dir = test_data_copy();
    let app = dir.path().join("model-editor/app.json");
    let session = dir.path().join("model-editor/app.session.json");
    std::fs::write(
        &session,
        format!(
            r#"{{ "formatVersion": "{}", "trees": [ {{ "view": "arbre", "followSelection": false }} ] }}"#,
            crate::session::FORMAT_VERSION
        ),
    )
    .expect("write");
    let text = std::fs::read_to_string(&app).expect("read");
    std::fs::write(
        &app,
        text.replace("                \"followSelection\": true,\n", ""),
    )
    .expect("write");
    let mut state = AppState::open_with_session(&app, &[]);
    state.prepare();
    assert_eq!(state.dialog(), None);
    assert_eq!(state.status_bar(), None);
    assert_eq!(tree(&state).follow(), None);
}

/// Scenario "Annuaire sans suivi" (`session-state`).
#[test]
fn directory_without_follow() {
    let state = crate::test_support::open_directory();
    assert_eq!(state.session().expect("session").trees, []);
}

/// `true` if a content field of the form `proprietes` has a row of `obj`, of the document.
fn shows_row(state: &AppState, obj: ObjectId) -> bool {
    use crate::form::{ContentId, ContentLine, FormCell};
    let shown = form(state, FORM);
    let grid = shown.form().expect("a form");
    grid.cells.iter().any(|cell| match cell {
        FormCell::Content(content) => shown.content_lines(content).iter().any(
            |line| matches!(line, ContentLine::Row(row) if row.object == ContentId::Document(obj)),
        ),
        _ => false,
    })
}

// --- Going to a problem in the editor (`model-editor`) ---

/// The row of the table `problemes` whose problem is about `obj`.
fn problem_row(state: &AppState, obj: ObjectId) -> usize {
    let table = problems_table(state);
    let document = built(state);
    (0..table.row_count())
        .find(|&row| {
            table
                .object(row)
                .and_then(|p| document.key(p))
                .is_some_and(|key| key.object == obj)
        })
        .expect("a row of the problem")
}

/// Scenario "Attribut d'une classe repliée" (`model-editor`): the field `Nom` gives the problem.
#[test]
fn go_to_an_attribute_of_a_folded_class() {
    let mut state = editor_with_an_invalid_name();
    let attribute = node(&state, "Attribut pré nom : String");
    toggle(&mut state, "Classe : Personne");
    click_problem(&mut state, 0, false);
    assert!(tree(&state).expanded(row(&state, "Classe : Personne")));
    assert_eq!(highlighted(&state), ["Attribut pré nom : String"]);
    assert_eq!(form(&state, FORM).object(), Some(attribute));
    assert_eq!(
        crate::tests::model_editor::field_problem_lines(&state, "Nom").len(),
        1
    );
}

/// Scenario "Condition d'une contrainte" (`model-editor`): a path that designates nothing, on
/// a comparison of `bornes`; its field `Chemin` gives the problem.
#[test]
fn go_to_a_condition_of_a_constraint() {
    use crate::form::{ContentLine, FormCell};
    let (_dir, mut state, bornes, conditions) = metamodel_editor();
    let compare = conditions[1];
    let path = attr(&state, "Compare", "path");
    set(&mut state, compare, path, Value::Str("inexistant"));
    let row = problem_row(&state, compare);
    click_problem(&mut state, row, false);
    assert_eq!(tree_selected(&state), [bornes]);
    assert_eq!(form(&state, FORM).object(), Some(bornes));
    let shown = form(&state, FORM);
    let grid = shown.form().expect("a form");
    let cell = grid
        .cells
        .iter()
        .find_map(|cell| match cell {
            FormCell::Content(content) => Some(content),
            _ => None,
        })
        .expect("the field Condition");
    let lines = shown.content_lines(cell);
    let line = lines
        .iter()
        .find_map(|line| match line {
            ContentLine::Row(r) if r.object == crate::form::ContentId::Document(compare) => Some(r),
            _ => None,
        })
        .expect("the row of the comparison");
    let row_form = shown.row_form(line.class).expect("row form");
    let field = row_form
        .fields
        .iter()
        .find_map(|f| match &f.cell {
            FormCell::Widget(widget) if f.label == "Chemin" => Some(widget),
            _ => None,
        })
        .expect("Chemin");
    assert!(shown.problem_set().row(cell, line).field(field).is_some());
}

/// Scenario "Problème corrigé" (`model-editor`).
#[test]
fn go_to_a_problem_then_correct_it() {
    let mut state = editor_with_an_invalid_name();
    let attribute = node(&state, "Attribut pré nom : String");
    click_problem(&mut state, 0, false);
    let name = attr(&state, "Feature", "name");
    crate::tests::model_editor::type_and_leave(&mut state, name, "prenom");
    crate::tests::model_editor::form_intent(&mut state, crate::form::FormIntent::Apply);
    assert_eq!(rows(&state).len(), 0);
    assert_eq!(tree_selected(&state), [attribute]);
    assert_eq!(highlighted(&state), ["Attribut prenom : String"]);
    assert_eq!(form(&state, FORM).object(), Some(attribute));
}

/// Scenario "Suivi inactif" (`model-editor`).
#[test]
fn go_to_a_problem_without_following() {
    let mut state = editor_with_an_invalid_name();
    let attribute = node(&state, "Attribut pré nom : String");
    tree_intent(&mut state, TreeIntent::ToggleFollow);
    toggle(&mut state, "Classe : Personne");
    click_problem(&mut state, 0, false);
    assert!(!tree(&state).expanded(row(&state, "Classe : Personne")));
    assert_eq!(form(&state, FORM).object(), Some(attribute));
}

/// Scenario "Langue changée" (`model-editor`).
#[test]
fn go_to_a_problem_then_change_the_language() {
    let mut state = editor_with_an_invalid_name();
    let attribute = node(&state, "Attribut pré nom : String");
    click_problem(&mut state, 0, false);
    state.dispatch(Intent::SetLanguage("en".into()));
    state.prepare();
    assert_eq!(
        headers(&state),
        ["Severity", "Message", "Object", "Property", "Location"]
    );
    assert_eq!(selected_rows(&state), [0]);
    assert_eq!(form(&state, FORM).object(), Some(attribute));
}
