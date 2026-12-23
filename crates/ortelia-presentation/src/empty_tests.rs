//! Tests of an application without model, without root or without content: an empty window with
//! its menu bar (specification `window-layout`, "Fenêtre sans contenu", and `design-mode`).

use tempfile::TempDir;

use crate::model_editor_tests::{attr, create_in, form_intent, type_and_leave};
use crate::test_support::{entry, example, folder, open_dir, outline};
use crate::{AppState, FormIntent, Intent, MainContent, WindowViewModel};

/// The smallest `app.json`, named `Essai`, of 800 × 600 points, with `keys` before its window.
fn app(keys: &str) -> String {
    format!(
        r#"{{ "formatVersion": "0.29", "id": "essai", "name": "Essai",
             "languages": [ {{ "code": "fr" }}, {{ "code": "en" }} ], {keys}
             "window": {{ "width": 800, "height": 600 }} }}"#
    )
}

/// The application that declares neither model nor content.
fn empty() -> (TempDir, AppState) {
    let dir = folder(&[("app.json", &app(""))]);
    let mut state = open_dir(&dir);
    state.prepare();
    (dir, state)
}

fn assert_shows_nothing(state: &AppState) {
    assert!(matches!(state.content(), MainContent::Nothing));
    assert_eq!(state.status_bar(), None);
    assert_eq!(state.validation_count(), None);
    assert_eq!(state.preview_stale(), None);
    assert!(state.dialog().is_none(), "{:?}", state.dialog());
}

/// Scenarios "Titre et taille" and "Application sans modèle" (`design-mode`): the default menu
/// bar, whose entry « Mode design » is greyed out.
#[test]
fn window_of_an_empty_application() {
    let (_dir, mut state) = empty();
    assert_shows_nothing(&state);
    assert_eq!(state.exit_code(), 0);
    assert_eq!(
        state.window(),
        &WindowViewModel {
            title: "Essai".into(),
            width: 800.0,
            height: 600.0
        }
    );
    assert!(!state.can_toggle_design());
    let bar = state.menu_bar().expect("the menu bar");
    let design = entry(&bar, "Mode design").expect("the entry « Mode design »");
    let lines = outline(std::slice::from_ref(design));
    assert!(lines[0].contains("[off]"), "{lines:?}");
    // The shortcut does nothing either.
    state.dispatch(Intent::ToggleDesign);
    assert!(state.design().is_none());
    assert_shows_nothing(&state);
}

/// The whole life of an empty application: a change of language, Save, the session state, the
/// opening again, the closing. Nothing needs an object.
#[test]
fn life_of_an_empty_application() {
    let dir = folder(&[("app.json", &app(""))]);
    let path = dir.path().join("app.json");
    let mut state = AppState::open_with_session(&path, &[]);
    state.prepare();
    state.dispatch(Intent::SetLanguage("en".into()));
    state.dispatch(Intent::Save);
    state.prepare();
    let bar = state.menu_bar().expect("the menu bar");
    assert!(outline(&bar)[0].starts_with("File"), "{:?}", outline(&bar));
    assert_shows_nothing(&state);
    assert!(!state.is_modified() && !state.close_needs_question());
    state.save_session();

    let mut state = AppState::open_with_session(&path, &[]);
    state.prepare();
    assert_eq!(state.language(), Some("en"));
    assert_shows_nothing(&state);
    state.dispatch(Intent::RequestClose);
    assert!(state.quit_requested());
}

/// Scenario "Classe ajoutée sans racine" (`design-mode`): the application follows its model, and
/// its window stays empty; back to the model of the file when the design mode ends.
#[test]
fn model_without_root_in_design_mode() {
    let dir = folder(&[
        (
            "app.json",
            &app(r#""model": { "file": "annuaire.model.json" },"#),
        ),
        (
            "annuaire.model.json",
            &example("annuaire/annuaire.model.json"),
        ),
    ]);
    let mut state = open_dir(&dir);
    state.prepare();
    assert_shows_nothing(&state);
    state.dispatch(Intent::ToggleDesign);
    let has_class = |state: &AppState| {
        let app = state.app.as_ref().expect("opened");
        app.context.model().class_id("Adresse").is_some()
    };
    {
        let editor = &mut state.design.as_mut().expect("design mode").state;
        editor.prepare();
        create_in(editor, "Package : annuaire", "nouvelle-classe");
        // The new class is selected and shown.
        let name = attr(editor, "Class", "name");
        type_and_leave(editor, name, "Adresse");
        form_intent(editor, FormIntent::Apply);
    }
    // Any intent of the window of design ends by the preview.
    state.dispatch(Intent::Design(Box::new(Intent::CloseDialog)));
    state.prepare();
    assert!(has_class(&state));
    assert_shows_nothing(&state);
}
