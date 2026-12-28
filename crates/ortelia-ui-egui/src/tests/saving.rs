//! Tests of the saving in the interface (specifications `data-saving` and `unsaved-changes`),
//! with egui_kittest, without a screen: the menu « Fichier », Ctrl+S, the closing of the window
//! intercepted, and the dialog of the unsaved changes.

use egui::{Key, Modifiers, ViewportCommand, ViewportEvent, ViewportId};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable};
use ortelia_presentation::{AppState, FormIntent, Intent};
use tempfile::TempDir;

use crate::OrteliaApp;
use crate::tests::{
    Recorder, WINDOW, directory_copy, dispatcher_of, field_intent, lock_app_tests, recorder_of,
    show, take_intents,
};

/// The directory of a copy, opened: nothing is written in `test-data/`.
fn opened(dir: &TempDir) -> AppState {
    let mut state = AppState::open(&dir.path().join("app.json"));
    state.prepare();
    state
}

/// The directory of a copy, with the first name of `Dupont` typed and applied.
pub(crate) fn modified(dir: &TempDir) -> AppState {
    let mut state = show(opened(dir), "Dupont");
    let typed = field_intent(&state, "Prénom", |form, field| {
        form.type_intent(field, "Anne".into())
    });
    state.dispatch(typed);
    state.dispatch(Intent::form("proprietes", FormIntent::Apply));
    state.prepare();
    assert!(state.is_modified());
    state
}

/// The accessible name of « Enregistrer » in the menu: egui adds the text of the shortcut.
const SAVE_ENTRY: &str = "Enregistrer Ctrl+S";

/// A harness of the size of the window that records the intents of `state`.
fn recorder(state: AppState) -> Harness<'static, Recorder> {
    recorder_of(Harness::builder().with_size(WINDOW), state)
}

/// Scenario "Ctrl+S".
#[test]
fn ctrl_s() {
    let dir = directory_copy();
    let mut harness = recorder(modified(&dir));
    harness.run();
    take_intents(&mut harness);
    harness.key_press_modifiers(Modifiers::COMMAND, Key::S);
    harness.run();
    assert_eq!(take_intents(&mut harness), [Intent::Save]);
}

/// Ctrl+S without changes: « Enregistrer » is greyed out, nothing is emitted.
#[test]
fn ctrl_s_without_changes() {
    let dir = directory_copy();
    let mut harness = recorder(opened(&dir));
    harness.run();
    take_intents(&mut harness);
    harness.key_press_modifiers(Modifiers::COMMAND, Key::S);
    harness.run();
    assert_eq!(take_intents(&mut harness), []);
    harness.get_by_label("Fichier").click();
    harness.run();
    assert!(
        harness
            .get_by_label(SAVE_ENTRY)
            .accesskit_node()
            .is_disabled()
    );
}

/// Scenario "Clic sur Enregistrer": the intent, and the menu closed.
#[test]
fn click_on_save() {
    let dir = directory_copy();
    let mut harness = recorder(modified(&dir));
    harness.run();
    take_intents(&mut harness);
    harness.get_by_label("Fichier").click();
    harness.run();
    assert!(harness.query_by_label("Quitter").is_some());
    harness.get_by_label(SAVE_ENTRY).click();
    harness.run();
    assert_eq!(take_intents(&mut harness), [Intent::Save]);
    assert!(harness.query_by_label("Quitter").is_none(), "menu closed");
}

/// Scenario "Quitter dans la barre" (`menus`): « Fichier > Quitter » emits the request of closing,
/// and the menu closes.
#[test]
fn click_on_quit() {
    let dir = directory_copy();
    let mut harness = recorder(opened(&dir));
    harness.run();
    take_intents(&mut harness);
    harness.get_by_label("Fichier").click();
    harness.run();
    harness.get_by_label("Quitter").click();
    harness.run();
    assert_eq!(take_intents(&mut harness), [Intent::RequestClose]);
    assert!(harness.query_by_label(SAVE_ENTRY).is_none(), "menu closed");
}

/// The commands sent to the window in the last frame.
fn commands(harness: &Harness<'_, OrteliaApp>) -> Vec<ViewportCommand> {
    harness
        .output()
        .viewport_output
        .values()
        .flat_map(|viewport| viewport.commands.iter().cloned())
        .collect()
}

/// The system asks to close the window, at the next frame.
fn close_button(harness: &mut Harness<'_, OrteliaApp>) {
    harness
        .input_mut()
        .viewports
        .entry(ViewportId::ROOT)
        .or_default()
        .events
        .push(ViewportEvent::Close);
}

/// Scenario "Bouton de fermeture avec modification", then « Ne pas enregistrer », which closes
/// the window without cancelling it.
#[test]
fn close_button_with_changes() {
    let _lock = lock_app_tests();
    let dir = directory_copy();
    let mut harness = Harness::builder()
        .with_size(WINDOW)
        .build_eframe(|_cc| OrteliaApp::new(modified(&dir)));
    harness.run();
    close_button(&mut harness);
    harness.step();
    assert!(commands(&harness).contains(&ViewportCommand::CancelClose));
    assert!(!harness.state().state.quit_requested());
    harness.run();
    assert!(
        harness
            .query_by_label("Modifications non enregistrées")
            .is_some()
    );
    harness.get_by_label("Ne pas enregistrer").click();
    harness.step();
    assert!(harness.state().state.quit_requested());
    assert!(commands(&harness).contains(&ViewportCommand::Close));
    // The closing asked by the interface comes back from the system: not cancelled.
    close_button(&mut harness);
    harness.step();
    assert!(!commands(&harness).contains(&ViewportCommand::CancelClose));
}

/// Scenario "Bouton de fermeture sans modification".
#[test]
fn close_button_without_changes() {
    let _lock = lock_app_tests();
    let dir = directory_copy();
    let mut harness = Harness::builder()
        .with_size(WINDOW)
        .build_eframe(|_cc| OrteliaApp::new(opened(&dir)));
    harness.run();
    close_button(&mut harness);
    harness.step();
    assert!(!commands(&harness).contains(&ViewportCommand::CancelClose));
    assert!(
        harness
            .query_by_label("Modifications non enregistrées")
            .is_none()
    );
}

/// The dialog of the unsaved changes: its three buttons, and Escape that closes it.
#[test]
fn escape_closes_the_dialog() {
    let dir = directory_copy();
    let mut state = modified(&dir);
    state.dispatch(Intent::RequestClose);
    let mut harness = dispatcher_of(Harness::builder().with_size(WINDOW), state);
    harness.run();
    // `Annuler` is also the button of the form, greyed out under the dialog.
    for (button, count) in [
        ("Enregistrer", 1),
        ("Ne pas enregistrer", 1),
        ("Annuler", 2),
    ] {
        assert_eq!(
            harness.query_all_by_label(button).count(),
            count,
            "{button}"
        );
    }
    harness.key_press(Key::Escape);
    harness.run();
    assert!(
        harness
            .query_by_label("Modifications non enregistrées")
            .is_none()
    );
    assert!(!harness.state().state.quit_requested());
    assert!(harness.state().state.is_modified());
}

/// Ctrl+Shift+S is not Save.
#[test]
fn ctrl_shift_s_is_not_save() {
    let dir = directory_copy();
    let mut harness = recorder(modified(&dir));
    harness.run();
    take_intents(&mut harness);
    harness.key_press_modifiers(Modifiers::COMMAND | Modifiers::SHIFT, Key::S);
    harness.run();
    assert_eq!(take_intents(&mut harness), []);
}

/// Scenario "Ctrl+S dans un champ" (`actions`): the shortcut of an action of the window acts
/// while a text field has the focus.
#[test]
fn ctrl_s_in_a_field() {
    let dir = directory_copy();
    let mut harness = recorder(modified(&dir));
    harness.run();
    harness
        .get_by_role(egui::Role::Form)
        .get_by_role_and_label(egui::Role::TextInput, "Nom")
        .click();
    harness.run();
    take_intents(&mut harness);
    harness.key_press_modifiers(Modifiers::COMMAND, Key::S);
    harness.run();
    assert_eq!(take_intents(&mut harness), [Intent::Save]);
}

/// Scenario "Enregistrer déclaré par l'éditeur": the name of a class changed and applied in the
/// model editor, whose menu bar is declared, then Ctrl+S.
#[test]
fn save_declared_by_the_editor() {
    let (_dir, state) = crate::tests::model_editor_edited(|_| {});
    let mut harness = dispatcher_of(Harness::builder().with_size(WINDOW), state);
    harness.run();
    harness
        .get_by_role(egui::Role::Tree)
        .get_by_label("Classe : Personne")
        .click();
    harness.run();
    fn name<'h>(h: &'h Harness<'_, Recorder>) -> egui_kittest::Node<'h> {
        h.get_by_role(egui::Role::Form)
            .get_by_role_and_label(egui::Role::TextInput, "Nom")
    }
    name(&harness).click();
    harness.run();
    name(&harness).type_text("e");
    harness.run();
    harness
        .get_by_role_and_label(egui::Role::Button, "Appliquer")
        .click();
    harness.run();
    assert!(harness.state().state.is_modified());
    // From now on, the intents are recorded only.
    harness.state_mut().dispatch = false;
    take_intents(&mut harness);
    harness.key_press_modifiers(Modifiers::COMMAND, Key::S);
    harness.run();
    assert_eq!(take_intents(&mut harness), [Intent::Save]);
}
