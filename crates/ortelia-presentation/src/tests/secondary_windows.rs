//! Tests of the windows beside the main one in the window of design (specification
//! `configuration-editor`), on a copy of the directory.

use ortelia_model::message::MessageArg;
use ortelia_model::validation::{ProblemKind, Severity};
use ortelia_model::value::OwnedValue;
use serde_json::json;

use crate::test_support::{add_cards, form, shown_labels};
use crate::tests::config_paths::{At, applied, apply, design, directory, directory_with, type_at};
use crate::tests::design_config::APPLICATION;
use crate::tests::label_editor::{edit_json, saved};
use crate::tests::model_editor::{
    FORM, ask_deletion, attr, create_in, form_intent, menu, problems, select,
};
use crate::tests::saving::answer;
use crate::tree::tests::{labels, row, tree};
use crate::{AppState, FormIntent, Intent};

const CARDS: &str = "Fenêtre : fiches";

/// The entries of the context menu of the node `label` that create something.
fn creations(state: &AppState, label: &str) -> Vec<String> {
    let mut entries: Vec<String> = menu(state, label).iter().map(|e| e.trim().into()).collect();
    entries.retain(|entry| entry.starts_with("Nouve"));
    entries
}

/// The windows that no entry opens: all the problems of the configuration, but the texts to
/// translate.
pub(crate) fn never_opened(state: &AppState) -> Vec<String> {
    (problems(state).into_iter())
        .filter(|problem| problem.severity != Severity::Info)
        .map(|problem| {
            let ProblemKind::Configuration(message) = problem.kind else {
                panic!("{problem:?}")
            };
            assert_eq!(message.id, "config-window-never-opened");
            match &message.args[0] {
                (_, MessageArg::Text(window)) => window.clone(),
                other => panic!("{other:?}"),
            }
        })
        .collect()
}

/// Scenario "Fenêtre créée": the last node of the application, its view under it.
#[test]
fn window_created() {
    let (_dir, mut state) = directory();
    let editor = design(&mut state);
    select(editor, APPLICATION);
    assert!(creations(editor, APPLICATION).contains(&"Nouvelle fenêtre secondaire".into()));
    create_in(editor, APPLICATION, "nouvelle-fenetre-secondaire");
    type_at(editor, At::Shown, "Identifiant", "fiches");
    apply(editor);
    assert_eq!(never_opened(editor), ["fiches"]);
    assert_eq!(
        creations(editor, CARDS),
        ["Nouvelle vue", "Nouveau split", "Nouvelle pile d'onglets"]
    );
    create_in(editor, CARDS, "nouvelle-vue-de-fenetre");
    type_at(editor, At::Shown, "Identifiant", "carte");
    apply(editor);
    assert_eq!(creations(editor, CARDS), [""; 0]);
    let labels = labels(editor);
    let (window, cards) = (row(editor, "Fenêtre"), row(editor, CARDS));
    assert!(window < cards);
    assert_eq!(labels[cards + 1], "Vue : carte");
    let nodes = tree(editor);
    assert_eq!(nodes.depth(window), nodes.depth(cards));
    assert_eq!(nodes.depth(cards + 1), nodes.depth(cards) + 1);
    // The last one of the application.
    assert!(nodes.depth(cards + 2) < nodes.depth(cards));
}

/// Scenario "Fenêtre réglée et enregistrée".
#[test]
fn window_configured() {
    let (dir, mut state) = directory_with(|dir| {
        edit_json(&dir.join("app.json"), |app| {
            add_cards(app);
            let window = app["windows"][0].as_object_mut().expect("window");
            window.remove("openAtStart");
        });
    });
    let editor = design(&mut state);
    select(editor, CARDS);
    assert_eq!(
        shown_labels(&form(editor, FORM)),
        [
            "Identifiant",
            "Titre",
            "Largeur",
            "Hauteur",
            "Ouverte au démarrage"
        ]
    );
    type_at(editor, At::Shown, "Largeur", "640");
    let open = attr(editor, "SecondaryWindow", "openAtStart");
    let value = OwnedValue::Bool(true);
    form_intent(editor, FormIntent::Set { attr: open, value });
    applied(&mut state);
    state.dispatch(Intent::Design(Box::new(Intent::Save)));
    let window = &saved(&dir)["windows"][0];
    assert_eq!(
        (&window["openAtStart"], &window["width"], &window["height"]),
        (&json!(true), &json!(640), &json!(500))
    );
}

/// Scenario "Fenêtre citée supprimée": its views go with it, and the dialog asks for the action.
#[test]
fn window_removed() {
    let (_dir, mut state) = directory_with(|dir| edit_json(&dir.join("app.json"), add_cards));
    let editor = design(&mut state);
    ask_deletion(editor, CARDS);
    let dialog = editor.dialog().expect("asked");
    let buttons: Vec<&str> = dialog.buttons.iter().map(|button| button.text).collect();
    assert_eq!(
        buttons,
        [
            "Supprimer et vider les références",
            "Supprimer et garder les identifiants",
            "Annuler"
        ]
    );
    assert!(
        dialog
            .lines
            .contains(&"« Action : ouvrir-fiches » (Fenêtre)".to_owned()),
        "{dialog:?}"
    );
    answer(editor, "Supprimer et vider les références");
    assert!(!labels(editor).contains(&CARDS.to_owned()));
}
