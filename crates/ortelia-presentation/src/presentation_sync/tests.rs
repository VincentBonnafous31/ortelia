//! Tests of the presentations that follow the classes of the model, and of their synchronization
//! (specification `presentation-sync`), in the window of design of a copy of the directory.

use ortelia_model::validation::{Problem, Severity};
use ortelia_service::test_apps::copy_directory;
use serde_json::{Value as Json, json};
use tempfile::TempDir;

use super::*;
use crate::chooser::tests::store;
use crate::configuration;
use crate::form::FormIntent;
use crate::menu::MenuNode;
use crate::sync::{SyncGroup, SyncIntent, SyncSubject, applies};
use crate::test_support::form;
use crate::tests::config_paths::{apply, content};
use crate::tests::content::revision;
use crate::tests::design_config::design_of;
use crate::tests::label_editor::edit_json;
use crate::tests::links::confirm;
use crate::tests::model_editor::{
    FORM, ask_deletion, attr, create_in, form_intent, problems, rename, select, type_and_leave,
    unfold,
};
use crate::tests::presentation_editor::check;
use crate::{AppState, Intent, LinkFate};

const NODE: &str = "Présentations";
const PACKAGE: &str = "Package : annuaire";

/// The classes that the presentations `items` designate, and the number of their contents.
fn described(store: &Store, items: &[ObjectId]) -> Vec<(String, usize)> {
    let tree = PresentationTree::of(store).expect("the presentations");
    (items.iter())
        .map(|&item| {
            let names = store.link_names(item, tree.class);
            let class = names.into_iter().next().unwrap_or_default().into_owned();
            // The presentation itself is not counted.
            (class, store.descendants(item).len() - 1)
        })
        .collect()
}

/// The default presentations, in their order.
fn presentations(state: &AppState) -> Vec<(String, usize)> {
    let store = store(state);
    let tree = PresentationTree::of(store).expect("the presentations");
    described(store, tree.items(store))
}

fn presented(state: &AppState) -> Vec<String> {
    (presentations(state).into_iter())
        .map(|(class, _)| class)
        .collect()
}

/// The presentations of the only named set.
fn of_the_set(state: &AppState) -> Vec<String> {
    let store = store(state);
    let application = configuration::application(store).expect("an application");
    let class = store.model().class(store.class_of(application));
    let sets = class.reference("presentationSets").expect("the sets");
    let [set] = store.children(application, sets) else {
        panic!("one set")
    };
    let class = store.model().class(store.class_of(*set));
    let items = class.reference("presentations").expect("its presentations");
    (described(store, store.children(*set, items)).into_iter())
        .map(|(class, _)| class)
        .collect()
}

/// The window of design of a directory whose `app.json` and model are changed before, maybe with
/// errors that keep the application itself from opening.
fn editor_of(config: impl FnOnce(&mut Json), model: impl FnOnce(&mut Json)) -> (TempDir, AppState) {
    let dir = tempfile::tempdir().expect("temporary folder");
    let app = copy_directory(dir.path());
    edit_json(&app, config);
    edit_json(&app.with_file_name("annuaire.model.json"), model);
    let mut state = design_of(&app);
    // An application repaired opens in the language of the system.
    state.dispatch(Intent::SetLanguage("fr".into()));
    state.prepare();
    (dir, state)
}

fn editor_with(config: impl FnOnce(&mut Json)) -> (TempDir, AppState) {
    editor_of(config, |_| {})
}

/// No error: a class added has a text to translate, and an icon may be used no more.
fn no_error(state: &AppState) {
    let problems = problems(state);
    let errors = |p: &Problem| p.severity == Severity::Error;
    assert!(!problems.iter().any(errors), "{problems:?}");
}

fn editor() -> (TempDir, AppState) {
    editor_with(|_| {})
}

fn items(app: &mut Json) -> &mut Vec<Json> {
    (app["presentations"]["items"].as_array_mut()).expect("presentations")
}

/// A set `compact` with a presentation of `Personne`.
fn add_set(app: &mut Json) {
    app["presentationSets"] = json!([ { "name": "compact", "presentations": [
        { "class": "Personne", "label": { "path": "nom" } } ] } ]);
}

/// Creates in the package an element by `action`, of class `class`, named `name`.
fn create_named(state: &mut AppState, action: &str, class: &str, name: &str) {
    create_in(state, PACKAGE, action);
    let attr = attr(state, class, "name");
    type_and_leave(state, attr, name);
    apply(state);
}

fn add_service(state: &mut AppState) {
    create_named(state, "nouvelle-classe", "Class", "Service");
}

fn send(state: &mut AppState, intent: SyncIntent) {
    state.dispatch(Intent::Sync(intent));
    state.prepare();
}

fn open_dialog(state: &mut AppState) {
    state.dispatch(Intent::OpenSync(SyncSubject::Presentations));
    assert!(state.sync().is_some());
}

/// The groups of the dialog open: their texts and their lines.
fn groups(state: &AppState) -> Vec<(String, Vec<String>)> {
    let sync = state.sync().expect("the dialog");
    (sync.groups().into_iter())
        .map(|group| {
            assert_eq!(group.checked, group.group != SyncGroup::Doubtful);
            let lines = group.lines.into_iter().map(str::to_owned).collect();
            (group.text, lines)
        })
        .collect()
}

fn group(text: &str, line: &str) -> (String, Vec<String>) {
    (text.to_owned(), vec![line.to_owned()])
}

// --- With the edition of the model ---

/// Scenarios "Classe ajoutée" and "Présentation enregistrée".
#[test]
fn class_added() {
    let (dir, mut state) = editor();
    let before = presentations(&state);
    create_in(&mut state, PACKAGE, "nouvelle-classe");
    // Without a name, the class cannot be designated.
    assert_eq!(presentations(&state), before);
    let revision_before = revision(&state);
    let name = attr(&state, "Class", "name");
    type_and_leave(&mut state, name, "Service");
    form_intent(&mut state, FormIntent::Apply);
    assert_eq!(revision(&state), revision_before + 1);
    let mut expected = before;
    expected.push(("Service".to_owned(), 0));
    assert_eq!(presentations(&state), expected);
    no_error(&state);

    state.dispatch(Intent::Save);
    assert!(state.dialog().is_none(), "{:?}", state.dialog());
    let file = dir.path().join("annuaire/app.json");
    let written = std::fs::read_to_string(&file).expect("read");
    let written: Json = serde_json::from_str(&written).expect("JSON");
    let last = (written["presentations"]["items"].as_array()).and_then(|items| items.last());
    assert_eq!(last, Some(&json!({ "class": "Service" })));
    let mut again = AppState::open(&file);
    assert!(again.open_errors().is_empty(), "{:?}", again.open_errors());
    again.prepare();
    assert_eq!(again.status_bar(), None);
}

/// Scenario "Présentation qui attendait sa classe".
#[test]
fn presentation_that_waited_for_its_class() {
    let (_dir, mut state) =
        editor_with(|app| items(app).push(json!({ "class": "Service", "label": {} })));
    let before = presentations(&state);
    add_service(&mut state);
    assert_eq!(presentations(&state), before);
    let store = store(&state);
    let tree = PresentationTree::of(store).expect("the presentations");
    let last = *tree.items(store).last().expect("a presentation");
    assert!(target(store, last, tree.class).is_some());
}

/// Scenario "Classe renommée".
#[test]
fn class_renamed() {
    let (_dir, mut state) = editor();
    rename(&mut state, "Classe : Personne", "Class", "Individu");
    apply(&mut state);
    assert_eq!(presented(&state), ["Racine", "Annuaire", "Individu"]);
}

/// Scenarios "Autre élément nommé" and "Jeu nommé".
#[test]
fn only_a_class_and_the_default_presentations() {
    let (_dir, mut state) = editor_with(add_set);
    let before = presentations(&state);
    create_named(&mut state, "nouvel-enumere", "Enum", "Statut");
    assert_eq!(presentations(&state), before);
    add_service(&mut state);
    assert_eq!(presentations(&state).len(), before.len() + 1);
    assert_eq!(of_the_set(&state), ["Personne"]);
}

/// Scenarios "Classe supprimée" and "Suppression annulée".
#[test]
fn class_deleted() {
    let (_dir, mut state) = editor();
    let before = (presentations(&state), revision(&state));
    let announced = "1 présentation sera aussi supprimée.";
    let ask = |state: &mut AppState| {
        ask_deletion(state, "Classe : Personne");
        let lines = state.dialog().expect("dialog").lines.to_vec();
        assert!(lines.iter().any(|line| line == announced), "{lines:?}");
        // Neither the presentation nor what it holds is a reference to choose about.
        let listed = |text: &str| lines.iter().any(|line| line.contains(text));
        assert!(!listed("Présentation :"), "{lines:?}");
        assert!(!listed("Champ :") && !listed("Colonne"), "{lines:?}");
    };
    ask(&mut state);
    state.dispatch(Intent::CloseDialog);
    assert_eq!((presentations(&state), revision(&state)), before);
    ask(&mut state);
    confirm(&mut state, LinkFate::Clear);
    assert_eq!(presented(&state), ["Racine", "Annuaire"]);
    assert_eq!(revision(&state), before.1 + 1);
}

/// Scenario "Package supprimé".
#[test]
fn package_deleted() {
    let (_dir, mut state) = editor();
    ask_deletion(&mut state, PACKAGE);
    let lines = state.dialog().expect("dialog").lines.to_vec();
    let announced = "3 présentations seront aussi supprimées.";
    assert!(lines.iter().any(|line| line == announced), "{lines:?}");
    confirm(&mut state, LinkFate::Keep);
    assert_eq!(presented(&state), Vec::<String>::new());
}

/// Scenario "Présentation d'un jeu".
#[test]
fn presentation_of_a_set_is_a_reference() {
    let (_dir, mut state) = editor_with(add_set);
    ask_deletion(&mut state, "Classe : Personne");
    let lines = state.dialog().expect("dialog").lines.to_vec();
    let named = (lines.iter()).filter(|line| line.contains("Présentation : Personne"));
    assert_eq!(named.count(), 1, "{lines:?}");
    confirm(&mut state, LinkFate::Keep);
    assert_eq!(presented(&state), ["Racine", "Annuaire"]);
    assert_eq!(of_the_set(&state).len(), 1);
}

// --- The dialog ---

/// Scenarios "Classe sans présentation", "Application ouverte", and "Rien à faire".
#[test]
fn class_without_presentation() {
    let (_dir, mut state) = editor_with(|app| items(app).retain(|p| p["class"] != "Racine"));
    let before = revision(&state);
    assert_eq!(presented(&state), ["Annuaire", "Personne"]);
    open_dialog(&mut state);
    let sync = state.sync().expect("the dialog");
    let texts = (sync.title(), sync.up_to_date(), sync.cancel_text());
    assert_eq!(texts, ("Synchroniser les présentations", None, "Annuler"));
    let missing = group("Créer 1 présentation manquante", "Racine");
    assert_eq!(groups(&state), [missing]);
    assert_eq!(revision(&state), before);
    send(&mut state, SyncIntent::Apply);

    open_dialog(&mut state);
    let sync = state.sync().expect("the dialog");
    let up_to_date = Some("Les présentations sont à jour.");
    assert_eq!(
        (sync.up_to_date(), sync.cancel_text()),
        (up_to_date, "Fermer")
    );
    assert!(sync.groups().is_empty() && !sync.can_apply());
    send(&mut state, SyncIntent::Cancel);
    assert!(state.sync().is_none());
    assert_eq!(revision(&state), before + 1);
}

/// Scenarios "Présentation sans classe" and "Groupe décoché".
#[test]
fn presentation_without_class() {
    let (_dir, mut state) = editor_with(|app| {
        items(app).retain(|p| p["class"] != "Racine");
        items(app).push(json!({ "class": "Service" }));
    });
    open_dialog(&mut state);
    let expected = [
        group("Créer 1 présentation manquante", "Racine"),
        group("Supprimer 1 présentation en trop", "Service"),
    ];
    assert_eq!(groups(&state), expected);
    send(&mut state, SyncIntent::Toggle(SyncGroup::Stray));
    send(&mut state, SyncIntent::Apply);
    let expected = ["Annuaire", "Personne", "Service", "Racine"];
    assert_eq!(presented(&state), expected);
    open_dialog(&mut state);
    send(&mut state, SyncIntent::Apply);
    assert_eq!(presented(&state), ["Annuaire", "Personne", "Racine"]);
}

/// Scenario "Présentation répétée": the first one stays.
#[test]
fn presentation_repeated() {
    let (_dir, mut state) = editor_with(|app| items(app).push(json!({ "class": "Personne" })));
    let before = presentations(&state);
    open_dialog(&mut state);
    let expected = group("Supprimer 1 présentation en trop", "Personne");
    assert_eq!(groups(&state), [expected]);
    send(&mut state, SyncIntent::Apply);
    assert_eq!(presentations(&state), before[..3]);
}

/// Scenario "Nom ambigu": the presentation is deleted only if its box is checked.
#[test]
fn ambiguous_presentation() {
    let (_dir, mut state) = editor_of(
        |app| items(app).push(json!({ "class": "Site" })),
        |model| {
            let packages = model["packages"].as_array_mut().expect("packages");
            for package in ["nord", "sud"] {
                packages.push(json!({ "name": package, "classes": [ { "name": "Site" } ] }));
            }
        },
    );
    open_dialog(&mut state);
    let missing = vec!["nord.Site".to_owned(), "sud.Site".to_owned()];
    let expected = [
        ("Créer 2 présentations manquantes".to_owned(), missing),
        group("Supprimer 1 présentation au nom ambigu", "Site"),
    ];
    assert_eq!(groups(&state), expected);
    send(&mut state, SyncIntent::Apply);
    let directory = ["Racine", "Annuaire", "Personne"];
    let expected = [&directory[..], &["Site", "nord.Site", "sud.Site"]].concat();
    assert_eq!(presented(&state), expected);
    open_dialog(&mut state);
    send(&mut state, SyncIntent::Toggle(SyncGroup::Doubtful));
    send(&mut state, SyncIntent::Apply);
    let expected = [&directory[..], &["nord.Site", "sud.Site"]].concat();
    assert_eq!(presented(&state), expected);
}

/// Scenario "Présentations manquantes créées".
#[test]
fn presentations_created() {
    let (_dir, mut state) = editor_with(|app| items(app).retain(|p| p["class"] == "Personne"));
    let person = presentations(&state).remove(0);
    assert!(person.1 > 0);
    let before = revision(&state);
    open_dialog(&mut state);
    send(&mut state, SyncIntent::Apply);
    let empty = |class: &str| (class.to_owned(), 0);
    let expected = [person, empty("Racine"), empty("Annuaire")];
    assert_eq!(presentations(&state), expected);
    assert_eq!(revision(&state), before + 1);
    no_error(&state);
}

// --- When the action applies ---

/// `true` if the button of the table of the classes, selected, is active.
fn button_active(state: &AppState) -> bool {
    let cell = content(state, "items");
    let nodes = form(state, FORM).table_toolbar(&cell);
    let [
        MenuNode::Item {
            enabled, intent, ..
        },
    ] = &nodes[..]
    else {
        panic!("{nodes:?}")
    };
    assert_eq!(*intent, Intent::OpenSync(SyncSubject::Presentations));
    let app = state.app.as_ref().expect("app");
    assert_eq!(*enabled, applies(SyncSubject::Presentations, app));
    *enabled
}

/// Scenario "Case cochée sans appliquer".
#[test]
fn not_with_changes_to_apply() {
    let (_dir, mut state) = editor();
    select(&mut state, NODE);
    assert!(button_active(&state));
    check(&mut state, "Racine", "Icône");
    assert!(!button_active(&state));
    state.dispatch(Intent::OpenSync(SyncSubject::Presentations));
    assert!(state.sync().is_none());
    apply(&mut state);
    assert!(button_active(&state));
}

/// Scenario "Modèle en erreur".
#[test]
fn not_with_a_model_in_error() {
    let (_dir, mut state) = editor();
    unfold(&mut state, "Classe : Personne");
    rename(&mut state, "Attribut notes : TexteLong", "Feature", "nom");
    apply(&mut state);
    select(&mut state, NODE);
    assert!(!button_active(&state));
}
