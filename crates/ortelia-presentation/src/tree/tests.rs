//! Tests of the tree view (specification `tree-view`): the rows, the children declared or
//! deduced, folding and unfolding, the first levels, the rows computed again. On copies of the
//! directory whose window has a tree view, and on an application of the network model.
use ortelia_model::store::{ObjectId, Position};
use ortelia_model::value::Value;
use serde_json::{Value as Json, json};
use tempfile::TempDir;

use super::{Node, TreeIntent, TreeRef, TreeView};
use crate::layout::ViewContent;
use crate::test_support::{
    add_label, annuaire, capture_log, declared, directory_edited_with, folder, lock_log_tests,
    numbered_persons, open_dir, person, presentation_of, remove_labels, test_file,
};
use crate::{AppState, Intent, ViewRef};

/// The widget of the tree view of the directory: from the root, two levels unfolded, sending and
/// receiving `personne`.
pub(crate) fn tree_widget() -> Json {
    json!({ "_type_": "Tree", "data": "/", "expandLevels": 2,
            "send": "personne", "receive": ["personne"] })
}

/// The directory in a temporary folder, with the persons `persons`, whose tree view `arbre` (the
/// first view of the split `general`) has the widget `widget`; then changed by `edit`.
pub(crate) fn tree_app_with(widget: Json, persons: &str, edit: impl FnOnce(&mut Json)) -> TempDir {
    directory_edited_with(
        |app| {
            app["window"]["content"]["children"][0]["widget"] = widget;
            edit(app);
        },
        persons,
    )
}

/// The directory with a tree view, opened and prepared.
pub(crate) fn open_tree(widget: Json, edit: impl FnOnce(&mut Json)) -> (TempDir, AppState) {
    open_tree_with(widget, &test_file("annuaire/personnes.json"), edit)
}

/// The directory with a tree view and the persons `persons`, opened and prepared.
pub(crate) fn open_tree_with(
    widget: Json,
    persons: &str,
    edit: impl FnOnce(&mut Json),
) -> (TempDir, AppState) {
    let dir = tree_app_with(widget, persons, edit);
    let mut state = open_dir(&dir);
    state.prepare();
    (dir, state)
}

/// The directory with the tree view of the tests, opened and prepared.
pub(crate) fn open_directory_tree() -> (TempDir, AppState) {
    open_tree(tree_widget(), |_| {})
}

/// The tree of the view `arbre`, as the interface reads it.
pub(crate) fn tree(state: &AppState) -> TreeRef<'_> {
    match state.view("arbre") {
        Some(ViewRef::Tree(tree)) => tree,
        _ => panic!("no tree view arbre"),
    }
}

/// The state of the tree of the view `arbre`.
pub(crate) fn tree_view(state: &AppState) -> &TreeView {
    let app = state.app.as_ref().expect("an application");
    match &app.layout.view("arbre").expect("arbre").content {
        ViewContent::Tree(tree) => tree,
        _ => panic!("not a tree"),
    }
}

/// The labels of the rows, in their order.
pub(crate) fn labels(state: &AppState) -> Vec<String> {
    let tree = tree(state);
    (0..tree.row_count()).map(|row| tree.label(row)).collect()
}

/// The labels and the depths of the rows.
fn rows(state: &AppState) -> Vec<(String, u32)> {
    let tree = tree(state);
    (0..tree.row_count())
        .map(|row| (tree.label(row), tree.depth(row)))
        .collect()
}

/// The row of the label `label`.
pub(crate) fn row(state: &AppState, label: &str) -> usize {
    let labels = labels(state);
    (labels.iter().position(|l| l == label))
        .unwrap_or_else(|| panic!("no row {label} in {labels:?}"))
}

/// Applies an intent of the tree `arbre`, then prepares the next frame.
pub(crate) fn tree_intent(state: &mut AppState, intent: TreeIntent) {
    state.dispatch(Intent::tree("arbre", intent));
    state.prepare();
}

/// Clicks on the line `row` of the tree: several nodes may have the same label.
pub(crate) fn select_row(state: &mut AppState, row: usize) {
    tree_intent(
        state,
        TreeIntent::ClickRow {
            row,
            toggle: false,
            range: false,
        },
    );
}

/// Folds or unfolds the node of the row `label`.
pub(crate) fn toggle(state: &mut AppState, label: &str) {
    let row = row(state, label);
    tree_intent(state, TreeIntent::Toggle { row });
}

/// The ten persons of the directory, in the order of `personnes.json`.
const PERSONS: [&str; 10] = [
    "Dupont", "Martin", "Bernard", "Petit", "Robert", "Richard", "Durand", "Moreau", "Lefebvre",
    "Garcia",
];

/// Scenario "Arbre de l'annuaire".
#[test]
fn tree_of_the_directory() {
    let (_dir, state) = open_directory_tree();
    let mut expected = vec![("Racine".to_owned(), 0), ("Annuaire".to_owned(), 1)];
    expected.extend(PERSONS.iter().map(|p| (p.to_string(), 2)));
    assert_eq!(rows(&state), expected);
}

/// Scenario "Départ sur l'annuaire".
#[test]
fn start_on_the_directory() {
    let (_dir, state) = open_tree(
        json!({ "_type_": "Tree", "data": "/annuaire", "expandLevels": 2 }),
        |_| {},
    );
    let rows = rows(&state);
    assert_eq!(rows.len(), 11);
    assert_eq!(rows[0], ("Annuaire".to_owned(), 0));
    assert!(rows[1..].iter().all(|(_, depth)| *depth == 1), "{rows:?}");
}

/// Scenario "Objet de départ absent": no source creates the directory.
#[test]
fn start_object_missing() {
    let (_dir, state) = open_tree(
        json!({ "_type_": "Tree", "data": "/annuaire", "expandLevels": 2 }),
        |app| app["sources"] = json!([]),
    );
    assert_eq!(tree(&state).row_count(), 0);
}

/// Scenario "Personnes de l'annuaire".
#[test]
fn persons_of_the_directory() {
    let (_dir, state) = open_directory_tree();
    assert_eq!(labels(&state)[2..], PERSONS.map(str::to_owned));
}

/// Scenario "Feuilles déclarées".
#[test]
fn leaves_declared() {
    let (_dir, state) = open_tree(tree_widget(), |app| {
        presentation_of(app, "Annuaire")["tree"] = json!({ "children": [] });
    });
    assert_eq!(labels(&state), ["Racine", "Annuaire"]);
    assert!(!tree(&state).expandable(1));
}

/// Scenario "Arbre d'un jeu nommé": the set `plat` makes `Annuaire` a leaf in the view `arbre`
/// only; its labels and icons come from the default set, its parent.
#[test]
fn tree_of_a_named_set() {
    let mut widget = tree_widget();
    widget["presentations"] = json!("plat");
    let (_dir, state) = open_tree(widget, |app| {
        app["presentationSets"] = json!([ { "name": "plat", "presentations": [
            { "class": "Annuaire", "tree": { "children": [] } } ] } ]);
    });
    assert_eq!(labels(&state), ["Racine", "Annuaire"]);
    assert!(!tree(&state).expandable(1));
    assert!(tree(&state).icon(1).is_some());
    // The table, in the default set, still shows the persons.
    assert_eq!(
        crate::test_support::table(&state).row_count(),
        PERSONS.len()
    );
}

/// Scenario "Jeu inconnu": the application does not open, and its error cites the view and the
/// set.
#[test]
fn unknown_set_of_a_tree() {
    let mut widget = tree_widget();
    widget["presentations"] = json!("plat");
    let dir = tree_app_with(widget, &test_file("annuaire/personnes.json"), |_| {});
    let state = AppState::open(&dir.path().join("app.json"));
    assert_eq!(state.exit_code(), 1);
    let errors = state.open_errors();
    assert!(
        errors
            .iter()
            .any(|e| e.contains("`arbre`") && e.contains("`plat`")),
        "{errors:?}"
    );
}

/// Scenario "Annuaire sans présentations de Racine et Annuaire": the children deduced.
#[test]
fn children_deduced() {
    let (_dir, state) = open_tree(tree_widget(), |app| {
        app["presentations"]["items"]
            .as_array_mut()
            .expect("presentations")
            .retain(|p| p["class"] == "Personne");
    });
    let (_dir, directory) = open_directory_tree();
    assert_eq!(rows(&state), rows(&directory));
}

/// Scenario "Présentation sans arbre": a presentation of `Annuaire` that has only a label gives
/// the children deduced from the model.
#[test]
fn presentation_without_tree() {
    let (_dir, state) = open_tree(tree_widget(), |app| {
        *presentation_of(app, "Annuaire") =
            json!({ "class": "Annuaire", "label": { "text": "libelle-annuaire" } });
        add_label(app, "fr", "libelle-annuaire", "Tout l'annuaire");
        add_label(app, "en", "libelle-annuaire", "Whole directory");
    });
    assert_eq!(labels(&state)[2..], PERSONS.map(str::to_owned));
    assert_eq!(labels(&state)[1], "Tout l'annuaire");
}

/// Scenario "Arbre hérité malgré une présentation sans arbre": `Employe` has badges, but the
/// presentation of `Employe`, which declares only a label, does not hide the tree of
/// `Personne`, which declares no child.
#[test]
fn tree_inherited_despite_a_presentation_without_tree() {
    let model = r#"{ "formatVersion": "0.13", "packages": [ { "name": "p", "classes": [
        { "name": "Racine", "references": [
            { "name": "employes", "type": "Employe", "upperBound": -1 } ] },
        { "name": "Personne", "attributes": [ { "name": "nom", "type": "String" } ] },
        { "name": "Employe", "superClass": "Personne", "references": [
            { "name": "badges", "type": "Badge", "upperBound": -1 } ] },
        { "name": "Badge", "attributes": [ { "name": "code", "type": "String" } ] } ] } ] }"#;
    let data = r#"{ "employes": [ { "nom": "Leroy", "badges": [ { "code": "B1" } ] } ] }"#;
    let app = json!({ "formatVersion": "0.69", "id": "e", "name": "E", "icons": {}, "styles": {}, "actions": {}, "labels": { "languages": [{ "code": "fr" }] },
        "model": { "file": "m.model.json", "root": "Racine" },
        "sources": [ { "_type_": "File", "id": "e", "format": "json", "file": "e.json", "target": "/" } ],
        "presentations": { "items": [
            { "class": "Personne", "tree": { "children": [] } },
            { "class": "Employe", "label": { "path": "nom" } } ] },
        "window": { "content": { "_type_": "View", "id": "arbre",
            "widget": { "_type_": "Tree", "data": "/", "expandLevels": 3 } } } });
    let dir = folder(&[
        ("app.json", &app.to_string()),
        ("m.model.json", model),
        ("e.json", data),
    ]);
    let mut state = open_dir(&dir);
    state.prepare();
    assert_eq!(labels(&state), ["#Racine#", "Leroy"]);
    assert!(!tree(&state).expandable(1));
}

/// An application of the network model, from its data file, whose window is the tree view
/// `arbre` from the root, three levels unfolded; with the given presentations.
fn network(presentations: Json) -> (TempDir, AppState) {
    let app = json!({ "formatVersion": "0.69", "id": "r", "name": "R", "icons": {}, "styles": {}, "actions": {}, "labels": { "languages": [{ "code": "fr" }] },
        "model": { "file": "reseau.model.json", "root": "Reseau" },
        "sources": [ { "_type_": "File", "id": "r", "format": "json", "file": "reseau.json", "target": "/" } ],
        "presentations": { "items": presentations },
        "window": { "content": { "_type_": "View", "id": "arbre",
            "widget": { "_type_": "Tree", "data": "/", "expandLevels": 3 } } } });
    let dir = folder(&[
        ("app.json", &app.to_string()),
        (
            "reseau.model.json",
            &test_file("reseau-meteo/reseau.model.json"),
        ),
        (
            "reseau.json",
            &test_file("reseau-meteo/reseau-exemple.json"),
        ),
    ]);
    let mut state = open_dir(&dir);
    state.prepare();
    (dir, state)
}

/// The names of the classes of the rows at `depth`, in their order, from the row `from`, until
/// a row of a smaller depth.
fn classes_at(state: &AppState, from: usize, depth: u32) -> Vec<String> {
    let tree = tree(state);
    let store = state.app.as_ref().expect("app").context.document().store();
    (from..tree.row_count())
        .take_while(|&row| tree.depth(row) >= depth)
        .filter(|&row| tree.depth(row) == depth)
        .map(|row| {
            let obj = tree.object(row).expect("object");
            store.model().class(store.class_of(obj)).name().to_owned()
        })
        .collect()
}

/// Scenario "Ordre déclaré": the zones before the stations.
#[test]
fn declared_order() {
    let (_dir, state) = network(json!([ { "class": "Reseau", "tree": { "children": [
        { "path": "zones" }, { "path": "stations" } ] } } ]));
    let classes = classes_at(&state, 1, 1);
    let first_station = classes
        .iter()
        .position(|c| c == "Station")
        .expect("a station");
    assert!(first_station > 0, "{classes:?}");
    assert!(
        classes[first_station..].iter().all(|c| c == "Station"),
        "{classes:?}"
    );
}

/// Scenario "Références héritées d'abord": under a station, the equipments, then the
/// interventions, in the order of the model.
#[test]
fn references_in_the_order_of_the_model() {
    let (_dir, state) = network(json!([]));
    // Without presentation: the stations, then the zones, under the network.
    let classes = classes_at(&state, 1, 1);
    assert_eq!(classes[0], "Station", "{classes:?}");
    let under_station = classes_at(&state, 2, 2);
    let first_intervention = under_station
        .iter()
        .position(|c| !["Thermometre", "Anemometre", "Pluviometre", "Camera"].contains(&c.as_str()))
        .expect("an intervention");
    assert!(first_intervention > 0, "{under_station:?}");
    assert!(
        under_station[first_intervention..].iter().all(|c| ![
            "Thermometre",
            "Anemometre",
            "Pluviometre",
            "Camera"
        ]
        .contains(&c.as_str())),
        "{under_station:?}"
    );
}

/// Scenario "Personne feuille".
#[test]
fn person_leaf() {
    let (_dir, state) = open_directory_tree();
    let tree = tree(&state);
    let dupont = row(&state, "Dupont");
    assert!(!tree.expandable(dupont));
    assert!(tree.expandable(1) && tree.expanded(1));
}

/// Scenario "Annuaire sans personne".
#[test]
fn directory_without_person() {
    let (_dir, state) = open_tree_with(tree_widget(), "[]", |_| {});
    assert_eq!(labels(&state), ["Racine", "Annuaire"]);
    assert!(!tree(&state).expandable(1));
}

/// Scenarios "Annuaire replié" and "Racine repliée puis dépliée"; a request on a leaf does
/// nothing.
#[test]
fn fold_and_unfold() {
    let (_dir, mut state) = open_directory_tree();
    toggle(&mut state, "Annuaire");
    assert_eq!(labels(&state), ["Racine", "Annuaire"]);
    assert!(!tree(&state).expanded(1));
    toggle(&mut state, "Annuaire");
    assert_eq!(tree(&state).row_count(), 12);

    toggle(&mut state, "Racine");
    assert_eq!(labels(&state), ["Racine"]);
    toggle(&mut state, "Racine");
    assert_eq!(tree(&state).row_count(), 12);
    assert!(tree(&state).expanded(1));

    toggle(&mut state, "Dupont");
    assert_eq!(tree(&state).row_count(), 12);
}

/// The objects of the persons `names` of an open application.
fn persons(state: &AppState, names: &[&str]) -> Vec<ObjectId> {
    names.iter().map(|name| person(state, name)).collect()
}

/// Scenario "Nom modifié".
#[test]
fn name_modified() {
    let (_dir, mut state) = open_directory_tree();
    let dupont = person(&state, "Dupont");
    let app = state.app.as_mut().expect("app");
    let store = app.context.document().store();
    let nom = store.model().class(store.class_of(dupont)).attribute("nom");
    app.context
        .document_mut()
        .edit()
        .set(dupont, nom.expect("nom"), Value::Str("Dupond"))
        .expect("set");
    state.prepare();
    assert_eq!(tree(&state).row_count(), 12);
    assert!(tree(&state).expanded(0) && tree(&state).expanded(1));
    assert_eq!(labels(&state)[2], "Dupond");
}

/// Scenario "Branche remplacée": the persons replaced by a list of three persons. A fragment can
/// only be built with the model of the document, which `ortelia-model` keeps: the transaction
/// does the same, deleting the ten persons and creating three others.
#[test]
fn branch_replaced() {
    let (_dir, mut state) = open_directory_tree();
    let annuaire = annuaire(&state);
    let old = persons(&state, &PERSONS);
    let app = state.app.as_mut().expect("app");
    let document = app.context.document_mut();
    let model = document.store().model();
    let class = model.class(document.store().class_of(old[0]));
    let (class_id, nom) = (class.id(), class.attribute("nom").expect("nom"));
    let personnes = model
        .class(document.store().class_of(annuaire))
        .reference("personnes")
        .expect("personnes");
    let mut edit = document.edit();
    edit.delete_many(&old).expect("delete");
    for name in ["A", "B", "C"] {
        let new = edit
            .create_child(annuaire, personnes, Position::End, class_id)
            .expect("create");
        edit.set(new, nom, Value::Str(name)).expect("set");
    }
    drop(edit);
    state.prepare();
    assert_eq!(labels(&state), ["Racine", "Annuaire", "A", "B", "C"]);
    // The removed persons left the nodes unfolded.
    let tree = tree_view(&state);
    assert!(
        old.iter()
            .all(|p| !tree.expanded.contains(&Node::object(*p)))
    );
    assert!(tree.expanded.contains(&Node::object(annuaire)));
}

/// Scenario "Deux niveaux dans l'annuaire".
#[test]
fn two_levels() {
    let (_dir, state) = open_directory_tree();
    assert!(tree(&state).expanded(0) && tree(&state).expanded(1));
    assert_eq!(tree(&state).row_count(), 12);
}

/// Scenario "Valeur par défaut" of the levels.
#[test]
fn default_levels() {
    let (_dir, state) = open_tree(json!({ "_type_": "Tree", "data": "/" }), |_| {});
    assert_eq!(labels(&state), ["Racine", "Annuaire"]);
    assert!(tree(&state).expanded(0));
    assert!(!tree(&state).expanded(1));
}

/// Scenario "Aucun niveau".
#[test]
fn no_level() {
    let (_dir, state) = open_tree(
        json!({ "_type_": "Tree", "data": "/", "expandLevels": 0 }),
        |_| {},
    );
    assert_eq!(labels(&state), ["Racine"]);
    assert!(!tree(&state).expanded(0));
}

/// Scenario "Pas de recalcul sans changement".
#[test]
fn no_computation_without_change() {
    let (_dir, mut state) = open_directory_tree();
    for _ in 0..5 {
        state.prepare();
    }
    assert_eq!(tree_view(&state).row_computations(), 1);
    toggle(&mut state, "Annuaire");
    state.prepare();
    assert_eq!(tree_view(&state).row_computations(), 2);
}

/// Scenario "Défilement d'un grand arbre".
#[test]
fn scrolling_a_large_tree() {
    let (_dir, state) = open_tree_with(tree_widget(), &numbered_persons(50_000), |_| {});
    let tree = tree(&state);
    assert_eq!(tree.row_count(), 50_002);
    let before = tree_view(&state).computed_labels();
    for row in 120..=160 {
        tree.label(row);
    }
    assert_eq!(tree_view(&state).computed_labels() - before, 41);
}

/// The labels of `objects` in the tree, in their order.
pub(crate) fn names(state: &AppState, objects: &[ObjectId]) -> Vec<String> {
    let store = state.app.as_ref().expect("app").context.document().store();
    let tree = tree_view(state);
    objects
        .iter()
        .map(|&obj| tree.labels.text(store, obj))
        .collect()
}

/// The labels of the objects selected in the tree, hidden or not, in alphabetical order.
pub(crate) fn selected(state: &AppState) -> Vec<String> {
    let objects: Vec<ObjectId> = tree_view(state)
        .selection
        .selected()
        .iter()
        .copied()
        .collect();
    let mut names = names(state, &objects);
    names.sort();
    names
}

/// The keys of the missing labels of an open application, in their order.
fn missing_labels(state: &AppState) -> Vec<String> {
    state.app.as_ref().expect("app").missing_labels.clone()
}

/// Scenario "Libellé de classe manquant" (specification `labels`), logged at the `WARN` level.
#[test]
fn class_label_missing() {
    let _lock = lock_log_tests();
    let dir = tree_app_with(
        tree_widget(),
        &test_file("annuaire/personnes.json"),
        |app| remove_labels(app, "fr", &["Annuaire"]),
    );
    let (mut state, log) = capture_log(|| open_dir(&dir));
    state.prepare();
    assert_eq!(missing_labels(&state), ["Annuaire"]);
    assert!(
        log.lines()
            .any(|l| l.contains(" WARN ") && l.contains("missing label") && l.contains("Annuaire")),
        "{log}"
    );
    assert_eq!(labels(&state)[1], "#Annuaire#");
}

/// Scenario "Classe que l'arbre ne montre pas".
#[test]
fn class_the_tree_does_not_show() {
    let (_dir, state) = open_tree(json!({ "_type_": "Tree", "data": "/annuaire" }), |app| {
        remove_labels(app, "fr", &["Racine"])
    });
    assert!(
        missing_labels(&state).is_empty(),
        "{:?}",
        missing_labels(&state)
    );
}

/// Scenario "Littéral d'un attribut de libellé": a window of the tree alone, so that no table
/// nor form shows the situation; the warning computed again in English, then in French.
#[test]
fn literal_of_a_label_attribute() {
    let (_dir, mut state) = open_tree(tree_widget(), |app| {
        presentation_of(app, "Personne")["label"] = json!({ "path": "situation" });
        let tree = app["window"]["content"]["children"][0].take();
        app["window"]["content"] = tree;
        remove_labels(app, "fr", &["SituationFamiliale.VEUF"]);
    });
    assert_eq!(missing_labels(&state), ["SituationFamiliale.VEUF"]);
    state.dispatch(Intent::SetLanguage("en".into()));
    state.prepare();
    assert!(
        missing_labels(&state).is_empty(),
        "{:?}",
        missing_labels(&state)
    );
    state.dispatch(Intent::SetLanguage("fr".into()));
    state.prepare();
    assert_eq!(missing_labels(&state), ["SituationFamiliale.VEUF"]);
}

/// Scenario "Gabarit manquant" (specification `labels`).
#[test]
fn template_missing() {
    let (_dir, state) = open_tree(tree_widget(), |app| {
        presentation_of(app, "Personne")["label"] = json!({ "text": "libelle-personne" });
        add_label(app, "en", "libelle-personne", "{nom}");
    });
    assert_eq!(missing_labels(&state), ["libelle-personne"]);
    assert_eq!(labels(&state)[2], "#libelle-personne#");
}

/// Scenario "Littéral d'un attribut de gabarit": a window of the tree alone, so that no table
/// nor form shows the situation.
#[test]
fn literal_of_a_template_attribute() {
    let (_dir, state) = open_tree(tree_widget(), |app| {
        presentation_of(app, "Personne")["label"] = json!({ "text": "libelle-personne" });
        add_label(app, "fr", "libelle-personne", "{nom} ({situation})");
        add_label(app, "en", "libelle-personne", "{nom}");
        let tree = app["window"]["content"]["children"][0].take();
        app["window"]["content"] = tree;
        remove_labels(app, "fr", &["SituationFamiliale.VEUF"]);
    });
    assert_eq!(missing_labels(&state), ["SituationFamiliale.VEUF"]);
    assert_eq!(labels(&state)[2], "Dupont (Marié(e))");
}

/// A start object found after the opening has its first levels unfolded: the directory, absent
/// at the opening (no source), created with a person.
#[test]
fn start_object_created_later() {
    let (_dir, mut state) = open_tree(
        json!({ "_type_": "Tree", "data": "/annuaire", "expandLevels": 2 }),
        |app| app["sources"] = json!([]),
    );
    assert_eq!(tree(&state).row_count(), 0);
    let app = state.app.as_mut().expect("app");
    let document = app.context.document_mut();
    let root = document.root();
    let model = document.store().model();
    let racine = model.class(document.store().class_of(root));
    let annuaire_ref = racine.reference("annuaire").expect("annuaire");
    let annuaire_class = model.class_id("Annuaire").expect("Annuaire");
    let personne = model.class_id("Personne").expect("Personne");
    let personnes = model
        .class(annuaire_class)
        .reference("personnes")
        .expect("personnes");
    let mut edit = document.edit();
    let annuaire = edit
        .create_child(root, annuaire_ref, Position::End, annuaire_class)
        .expect("create");
    edit.create_child(annuaire, personnes, Position::End, personne)
        .expect("create");
    drop(edit);
    state.prepare();
    assert_eq!(tree(&state).row_count(), 2);
    assert!(tree(&state).expanded(0));
}

/// The icon of each row of the tree of `state`: the identifier of its icon, if any.
pub(crate) fn row_icons(state: &AppState) -> Vec<Option<String>> {
    let tree = tree(state);
    (0..tree.row_count())
        .map(|row| {
            tree.icon(row).map(|icon| {
                assert!(icon.decorations.is_empty(), "{icon:?}");
                let id = declared(icon.icon.expect("icon"));
                state.icons()[id.0].id.clone()
            })
        })
        .collect()
}

/// Scenario "Icônes de l'annuaire" (`tree-view`), on the directory itself.
#[test]
fn icons_of_the_directory() {
    let state = crate::test_support::open_directory();
    let tree = tree(&state);
    let icon_of = |label: &str| {
        let row = row(&state, label);
        row_icons(&state)[row].clone()
    };
    assert_eq!(tree.row_count(), 12);
    assert_eq!(icon_of("Racine"), None);
    assert_eq!(icon_of("Annuaire"), Some("annuaire".to_owned()));
    assert_eq!(icon_of("Dupont"), Some("personne".to_owned()));
    assert_eq!(tree.icon(tree.row_count()), None);
}
