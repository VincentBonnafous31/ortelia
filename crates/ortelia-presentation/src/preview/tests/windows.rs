//! Tests of the windows beside the main one in design mode (specifications `secondary-windows`
//! and `layout-editor`), on the directory whose form is in the window `fiches`.

use serde_json::{Value as Json, json};

use super::arrange::{add, menu};
use super::configuration::{configure, configured};
use super::start::save_design;
use super::view_config::{apply, flip, settings, share};
use super::*;
use crate::test_support::{directory_with_cards, open_windows, presentation_of};
use crate::{SharedWith, Side, WindowGeometry};

/// The directory with its window `fiches`, its `app.json` changed by `edit`, in design mode.
fn with_cards(edit: impl FnOnce(&mut Json)) -> (TempDir, AppState) {
    let dir = directory_with_cards(edit);
    let state = enter(&dir);
    (dir, state)
}

/// Scenario "Entrée en mode design"; the views of the window have no entry of the layout either.
#[test]
fn only_the_main_window_is_arranged() {
    let (_dir, state) = with_cards(|app| {
        let person = json!({ "_type_": "Item", "action": "supprimer-personne" });
        let table = json!({ "_type_": "View", "id": "liste", "widget": { "_type_": "Table",
            "data": "/annuaire/personnes", "contextMenu": [ person ] } });
        let form = app["windows"][0]["content"].take();
        app["windows"][0]["content"] = json!({ "_type_": "Split", "id": "s",
            "direction": "vertical", "children": [ form, table ] });
    });
    assert_eq!(open_windows(&state), ["fiches"]);
    for view in ["arbre", "personnes"] {
        assert!(state.view_band(view).is_some(), "{view}");
        assert!(!menu(&state, view).is_empty(), "{view}");
        assert!(state.moves_contents(view), "{view}");
    }
    for view in ["proprietes", "liste"] {
        assert!(state.view_band(view).is_none(), "{view}");
        assert!(!state.moves_contents(view), "{view}");
        assert_eq!(menu(&state, view), [""; 0], "{view}");
    }
}

/// Nor while the preview is not up to date, where a view of the main window gives the reason.
#[test]
fn no_reason_out_of_the_main_window() {
    let (_dir, mut state) = with_cards(|_| {});
    configure(&mut state, |json| json["window"]["width"] = json!(5));
    assert!(state.preview_stale().is_some());
    assert_eq!(menu(&state, "arbre").len(), 1);
    assert_eq!(menu(&state, "proprietes"), [""; 0]);
}

/// Scenarios "Configuration changée" and "Configuration enregistrée": the window stays open, at its
/// place, with the state of its views, and its description is written as it was.
#[test]
fn windows_kept_by_the_preview() {
    let (dir, mut state) = with_cards(|app| app["windows"][0]["openAtStart"] = json!(false));
    let before: Json = serde_json::from_str(&read(&dir, "app.json")).expect("JSON");
    for _ in 0..2 {
        state.dispatch(Intent::window_action("ouvrir-fiches"));
    }
    let geometry = WindowGeometry {
        width: 700.0,
        height: 400.0,
        position: Some((1950.0, 80.0)),
    };
    let window = "fiches".to_owned();
    state.dispatch(Intent::SecondaryWindowChanged { window, geometry });
    click(&mut state, "personnes", "Dupont");
    let generation = state.generation();

    configure(&mut state, |json| {
        presentation_of(json, "Personne")["table"]["columns"][0]["width"] = json!(200);
    });
    assert_ne!(state.generation(), generation);
    let windows = state.windows();
    assert_eq!(windows.len(), 1);
    assert_eq!((windows[0].geometry, windows[0].fronts), (geometry, 1));
    let dupont = person(&state, "Dupont");
    assert_eq!(form(&state, "proprietes").object(), Some(dupont));

    save_design(&mut state);
    let after: Json = serde_json::from_str(&read(&dir, "app.json")).expect("JSON");
    assert_ne!(after, before);
    assert_eq!(after["windows"], before["windows"]);
}

/// A window whose opening at the start changes stays as the user left it; one removed goes.
#[test]
fn window_changed_and_removed() {
    let (_dir, mut state) = with_cards(|_| {});
    configure(&mut state, |json| {
        json["windows"][0]["openAtStart"] = json!(false)
    });
    assert_eq!(open_windows(&state), ["fiches"]);
    configure(&mut state, |json| {
        json.as_object_mut().expect("application").remove("windows");
        let menu = &mut json["window"]["menu"][0]["entries"];
        menu.as_array_mut().expect("entries").remove(1);
        let actions = &mut json["actions"]["items"];
        actions.as_array_mut().expect("actions").pop();
    });
    assert_eq!(state.preview_stale(), None);
    assert_eq!(open_windows(&state), [""; 0]);
}

/// Scenario "Nombre pris dans une autre fenêtre".
#[test]
fn identifier_of_another_window() {
    let (_dir, mut state) = with_cards(|app| {
        app["window"]["content"]["children"][0]["id"] = json!("vue-1");
        app["windows"][0]["content"]["id"] = json!("vue-2");
    });
    add(&mut state, "vue-1", Side::Right);
    assert!(state.view_band("vue-3").is_some());
}

/// A channel that only a view of another window still uses is kept, and can be joined again.
#[test]
fn channel_of_another_window() {
    let (_dir, mut state) = with_cards(|app| {
        let tree = app["window"]["content"]["children"][0].take();
        app["window"]["content"] = tree;
    });
    flip(&mut state, "arbre");
    share(&mut state, "arbre", SharedWith::Nobody);
    apply(&mut state, "arbre");
    assert_eq!(
        configured(&state)["channels"],
        json!([ { "id": "personne" } ])
    );
    flip(&mut state, "arbre");
    let selection = settings(&state, "arbre")
        .selection
        .as_ref()
        .expect("a selection");
    let choices: Vec<_> = (selection.choices.iter())
        .map(|choice| &choice.value)
        .collect();
    assert!(
        choices.contains(&&SharedWith::Channel("personne".into())),
        "{choices:?}"
    );
}
