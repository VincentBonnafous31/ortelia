//! Tests of the saving (specifications `data-saving` and `unsaved-changes`): the modified state,
//! the asterisk of the title, Save, its failure, the dialog of the unsaved changes and the menu
//! « Fichier ». The applications are copies in temporary folders: nothing is written in
//! `test-data/`.

use std::fs;
use std::path::PathBuf;

use tempfile::TempDir;

use crate::test_support::{
    capture_log, click, directory_copy, directory_edited, directory_with, entry_intent,
    lock_log_tests, open_dir, open_directory, outline, row_of, table, test_file, widget_of,
};
use crate::{AppState, AttrId, Cell, DialogViewModel, FormIntent, Intent};

const FORM: &str = "proprietes";

pub(crate) fn persons_file(dir: &TempDir) -> PathBuf {
    dir.path().join("personnes.json")
}

/// The attribute `name` of `Personne`, or of `Individu`, which it is renamed in design mode.
fn attr(state: &AppState, name: &str) -> AttrId {
    let model = state.app.as_ref().expect("app").context.document().model();
    let personne = (model.class_id("Personne")).or_else(|| model.class_id("Individu"));
    model
        .class(personne.expect("Personne"))
        .attribute(name)
        .expect(name)
}

fn form_intent(state: &mut AppState, intent: FormIntent) {
    state.dispatch(Intent::form(FORM, intent));
    state.prepare();
}

/// Shows `Dupont` in the form and types `Anne` in its first name, without Apply.
fn type_first_name(state: &mut AppState) {
    click(state, "personnes", "Dupont");
    let prenom = attr(state, "prenom");
    form_intent(
        state,
        FormIntent::Type {
            attr: prenom,
            text: "Anne".to_owned(),
            format: None,
        },
    );
    form_intent(state, FormIntent::Commit { attr: prenom });
}

/// The first name of `Dupont` becomes `Anne`, and is applied.
pub(crate) fn apply_first_name(state: &mut AppState) {
    type_first_name(state);
    form_intent(state, FormIntent::Apply);
}

/// A copy of the directory, opened, with the first name of `Dupont` applied.
pub(crate) fn modified_copy() -> (TempDir, AppState) {
    let dir = directory_copy();
    let mut state = open_dir(&dir);
    apply_first_name(&mut state);
    (dir, state)
}

// Only the tests reserved to Linux (read-only folders) read it.
#[cfg(unix)]
pub(crate) fn dialog_title(state: &AppState) -> Option<String> {
    state.dialog().map(|d| d.title.to_owned())
}

/// Clicks on the button `label` of the dialog open.
pub(crate) fn answer(state: &mut AppState, label: &str) {
    let dialog = state.dialog().expect("a dialog");
    let button = buttons(&dialog).into_iter().find(|(text, _)| text == label);
    let (_, intent) = button.unwrap_or_else(|| panic!("no button {label}"));
    crate::tests::content::run(state, intent);
}

pub(crate) fn buttons(dialog: &DialogViewModel<'_>) -> Vec<(String, Intent)> {
    dialog
        .buttons
        .iter()
        .map(|b| (b.text.to_owned(), b.intent.clone()))
        .collect()
}

// --- Modified state and title ---

/// Scenarios "Annuaire ouvert", "Prénom appliqué" and "Titre modifié".
#[test]
fn first_name_applied() {
    let dir = directory_copy();
    let mut state = open_dir(&dir);
    assert!(!state.is_modified());
    assert_eq!(state.window().title, "Annuaire");
    apply_first_name(&mut state);
    assert!(state.is_modified());
    assert_eq!(state.window().title, "*Annuaire");
}

/// Scenario "Copie non appliquée".
#[test]
fn copy_not_applied() {
    let dir = directory_copy();
    let mut state = open_dir(&dir);
    type_first_name(&mut state);
    assert!(!state.is_modified());
    assert_eq!(state.window().title, "Annuaire");
}

/// Scenario "Titre en anglais".
#[test]
fn title_in_english() {
    let (_dir, mut state) = modified_copy();
    state.dispatch(Intent::SetLanguage("en".to_owned()));
    assert_eq!(state.window().title, "*Directory");
    state.dispatch(Intent::SetLanguage("fr".to_owned()));
    assert_eq!(state.window().title, "*Annuaire");
}

// --- Save ---

/// Scenarios "Prénom enregistré", "Après l'enregistrement" and "Titre après l'enregistrement".
#[test]
fn first_name_saved() {
    let (dir, mut state) = modified_copy();
    state.dispatch(Intent::Save);
    assert!(!state.is_modified());
    assert_eq!(state.window().title, "Annuaire");
    assert_eq!(state.dialog(), None);
    assert!(!state.quit_requested());
    // Read back: the table of the file written differs from that of `test-data/` by one cell,
    // the first name of Dupont, which is `Anne`.
    let again = open_dir(&dir);
    let original = open_directory();
    let (written, read) = (table(&again), table(&original));
    assert_eq!(written.row_count(), read.row_count());
    let mut differences = Vec::new();
    for row in 0..written.row_count() {
        for column in 0..written.columns().len() {
            let cell = written.cell(row, column).value;
            if cell != read.cell(row, column).value {
                differences.push((written.cell(row, 0).value, cell));
            }
        }
    }
    assert_eq!(
        differences,
        [(
            Cell::Text("Dupont".to_owned()),
            Cell::Text("Anne".to_owned())
        )]
    );
}

/// Scenario "Rien à enregistrer": the file is not written again.
#[test]
fn nothing_to_save() {
    let dir = directory_copy();
    let before = fs::metadata(persons_file(&dir))
        .and_then(|m| m.modified())
        .expect("date");
    let content = fs::read_to_string(persons_file(&dir)).expect("read");
    let mut state = open_dir(&dir);
    state.dispatch(Intent::Save);
    let after = fs::metadata(persons_file(&dir))
        .and_then(|m| m.modified())
        .expect("date");
    assert_eq!(after, before);
    assert_eq!(
        fs::read_to_string(persons_file(&dir)).expect("read"),
        content
    );
    assert_eq!(state.dialog(), None);
}

/// Scenario "Personne sans nom": written without dialog, the problem still reported by the
/// validation.
#[test]
fn person_without_name() {
    let persons = r#"[ { "nom": "Dupont", "prenom": "Jean" }, { "prenom": "Sans nom" } ]"#;
    let dir = directory_with(&test_file("annuaire/app.json"), persons);
    let mut state = open_dir(&dir);
    assert_eq!(state.validation_count(), Some("✖ 1 erreur"));
    apply_first_name(&mut state);
    state.dispatch(Intent::Save);
    assert_eq!(state.dialog(), None);
    assert!(!state.is_modified());
    assert_eq!(state.validation_count(), Some("✖ 1 erreur"));
    let written = fs::read_to_string(persons_file(&dir)).expect("read");
    assert_eq!(written.matches("\"nom\"").count(), 1, "{written}");
    assert!(written.contains("\"Anne\""), "{written}");
}

/// Scenario "Ligne du journal": the source, its file and its objects, and no name of a person.
#[test]
fn line_of_the_log() {
    let _lock = lock_log_tests();
    let (_dir, mut state) = modified_copy();
    let ((), log) = capture_log(|| state.dispatch(Intent::Save));
    let line = log
        .lines()
        .find(|line| line.contains("source saved"))
        .unwrap_or_else(|| panic!("{log}"));
    assert!(line.contains("INFO"), "{line}");
    assert!(line.contains("personnes"), "{line}");
    assert!(line.contains("personnes.json"), "{line}");
    assert!(line.contains("objects=10"), "{line}");
    for name in ["Dupont", "Anne", "Durand"] {
        assert!(!log.contains(name), "{log}");
    }
}

/// Scenarios "Dossier en lecture seule" of `data-saving` (two) and "Boîte de l'échec en
/// français" of `ui-texts`.
#[cfg(unix)]
#[test]
fn read_only_folder() {
    use std::os::unix::fs::PermissionsExt;

    let (dir, mut state) = modified_copy();
    let before = fs::read_to_string(persons_file(&dir)).expect("read");
    let mode = fs::Permissions::from_mode;
    fs::set_permissions(dir.path(), mode(0o555)).expect("read only");
    state.dispatch(Intent::Save);
    fs::set_permissions(dir.path(), mode(0o755)).expect("writable");
    let dialog = state.dialog().expect("a dialog");
    assert_eq!(dialog.title, "Enregistrement impossible");
    assert_eq!(dialog.lines.len(), 1, "{:?}", dialog.lines);
    assert!(
        dialog.lines[0].contains("personnes.json"),
        "{:?}",
        dialog.lines
    );
    assert!(
        dialog.lines[0].contains("accès refusé"),
        "{:?}",
        dialog.lines
    );
    assert_eq!(
        buttons(&dialog),
        [("Fermer".to_owned(), Intent::CloseDialog)]
    );
    assert!(state.is_modified());
    assert_eq!(
        fs::read_to_string(persons_file(&dir)).expect("read"),
        before
    );
    let entries = fs::read_dir(dir.path()).expect("folder").count();
    assert_eq!(entries, 4);
    // The dialog in English after a change of language, then closed.
    state.dispatch(Intent::SetLanguage("en".to_owned()));
    assert_eq!(dialog_title(&state).as_deref(), Some("Cannot save"));
    state.dispatch(Intent::CloseDialog);
    assert_eq!(state.dialog(), None);
}

// --- Closing ---

/// Scenarios "Fermeture avec modification" and "Boîte de la fermeture en français".
#[test]
fn closing_with_changes() {
    let (_dir, mut state) = modified_copy();
    state.dispatch(Intent::RequestClose);
    assert!(!state.quit_requested());
    let dialog = state.dialog().expect("a dialog");
    assert_eq!(dialog.title, "Modifications non enregistrées");
    assert_eq!(
        dialog.lines,
        ["Les modifications n'ont pas été enregistrées."]
    );
    assert_eq!(
        buttons(&dialog),
        [
            ("Enregistrer".to_owned(), Intent::SaveAndClose),
            ("Ne pas enregistrer".to_owned(), Intent::Quit),
            ("Annuler".to_owned(), Intent::CloseDialog),
        ]
    );
}

/// Scenario "Fermeture sans modification".
#[test]
fn closing_without_changes() {
    let dir = directory_copy();
    let mut state = open_dir(&dir);
    state.dispatch(Intent::RequestClose);
    assert!(state.quit_requested());
    assert_eq!(state.dialog(), None);
}

/// Scenario "Copie non appliquée à la fermeture", and "Quitter avec une copie modifiée" of
/// `form-editing`: the copy is abandoned, without dialog.
#[test]
fn copy_not_applied_at_the_closing() {
    let dir = directory_copy();
    let mut state = open_dir(&dir);
    type_first_name(&mut state);
    state.dispatch(Intent::RequestClose);
    assert!(state.quit_requested());
    assert_eq!(state.dialog(), None);
}

/// Scenario "Enregistrer puis fermer".
#[test]
fn save_then_close() {
    let (dir, mut state) = modified_copy();
    state.dispatch(Intent::RequestClose);
    state.dispatch(Intent::SaveAndClose);
    assert!(state.quit_requested());
    assert_eq!(state.dialog(), None);
    let written = fs::read_to_string(persons_file(&dir)).expect("read");
    assert!(written.contains("\"Anne\""), "{written}");
}

/// Scenario "Ne pas enregistrer".
#[test]
fn close_without_saving() {
    let (dir, mut state) = modified_copy();
    let before = fs::read_to_string(persons_file(&dir)).expect("read");
    state.dispatch(Intent::RequestClose);
    state.dispatch(Intent::Quit);
    assert!(state.quit_requested());
    assert_eq!(
        fs::read_to_string(persons_file(&dir)).expect("read"),
        before
    );
}

/// Scenario "Annuler".
#[test]
fn cancel_the_closing() {
    let (_dir, mut state) = modified_copy();
    state.dispatch(Intent::RequestClose);
    state.dispatch(Intent::CloseDialog);
    assert_eq!(state.dialog(), None);
    assert!(!state.quit_requested());
    assert!(state.is_modified());
}

/// Enregistrer of the closing dialog after a failure: the window stays open.
#[cfg(unix)]
#[test]
fn save_and_close_fails() {
    use std::os::unix::fs::PermissionsExt;

    let (dir, mut state) = modified_copy();
    state.dispatch(Intent::RequestClose);
    let mode = fs::Permissions::from_mode;
    fs::set_permissions(dir.path(), mode(0o555)).expect("read only");
    state.dispatch(Intent::SaveAndClose);
    fs::set_permissions(dir.path(), mode(0o755)).expect("writable");
    assert!(!state.quit_requested());
    assert_eq!(
        dialog_title(&state).as_deref(),
        Some("Enregistrement impossible")
    );
}

/// SaveAndClose and Save do nothing out of place: without the dialog of the closing, or over
/// another dialog.
#[test]
fn answers_out_of_place() {
    let (dir, mut state) = modified_copy();
    let before = fs::read_to_string(persons_file(&dir)).expect("read");
    state.dispatch(Intent::SaveAndClose);
    assert!(!state.quit_requested());
    state.dispatch(Intent::RequestClose);
    state.dispatch(Intent::Save);
    assert_eq!(
        fs::read_to_string(persons_file(&dir)).expect("read"),
        before
    );
    assert!(state.is_modified());
}

// --- Menu « Fichier » ---

/// Scenario "Barre déclarée vide" (`menus`): the same menus as without `window.menu`.
#[test]
fn empty_menu_bar_is_the_default_one() {
    let mut app: serde_json::Value =
        serde_json::from_str(&test_file("annuaire/app.json")).expect("JSON");
    let bar = |app: &serde_json::Value| {
        let dir = directory_with(&app.to_string(), &test_file("annuaire/personnes.json"));
        let state = open_dir(&dir);
        assert!(state.warnings.is_empty(), "{:?}", state.warnings);
        outline(&state.menu_bar().expect("menu"))
    };
    let default = bar(&app);
    assert!(default[0].starts_with("Fichier"), "{default:?}");
    app["window"]["menu"] = serde_json::json!([]);
    assert_eq!(bar(&app), default);
}

/// Scenarios "Menu de l'annuaire" (`data-saving`), "Barre de l'annuaire", "Enregistrer grisé"
/// and "Enregistrer actif" (`menus`): the default menu bar, its entry Enregistrer enabled once
/// modified.
#[test]
fn menu_of_the_directory() {
    let dir = directory_copy();
    let mut state = open_dir(&dir);
    let menu = state.menu_bar().expect("menu");
    assert_eq!(
        outline(&menu),
        [
            "Fichier",
            "  Enregistrer (Ctrl+S) [off]",
            "  Quitter",
            "Affichage",
            "  Mode design (Ctrl+Maj+D) [ ]",
            "  Langue",
            "    Français *",
            "    English",
        ]
    );
    assert_eq!(entry_intent(&menu, "Enregistrer"), Intent::Save);
    assert_eq!(entry_intent(&menu, "Quitter"), Intent::RequestClose);
    apply_first_name(&mut state);
    assert_eq!(
        outline(&state.menu_bar().expect("menu"))[1],
        "  Enregistrer (Ctrl+S)"
    );
}

/// Scenario "Menu en anglais" of `ui-texts`.
#[test]
fn menu_in_english() {
    let dir = directory_copy();
    let mut state = open_dir(&dir);
    state.dispatch(Intent::SetLanguage("en".to_owned()));
    assert_eq!(
        outline(&state.menu_bar().expect("menu"))[..4],
        ["File", "  Save (Ctrl+S) [off]", "  Quit", "View"]
    );
}

/// The entries of the menu bar are greyed out over a dialog, where they do nothing.
#[test]
fn save_greyed_out_over_a_dialog() {
    let (_dir, mut state) = modified_copy();
    state.dispatch(Intent::RequestClose);
    let menu = outline(&state.menu_bar().expect("menu"));
    assert_eq!(
        menu[..3],
        ["Fichier", "  Enregistrer (Ctrl+S) [off]", "  Quitter [off]"]
    );
    assert!(state.window_shortcuts(false).is_empty());
    state.dispatch(Intent::CloseDialog);
    let menu = outline(&state.menu_bar().expect("menu"));
    assert_eq!(
        menu[..3],
        ["Fichier", "  Enregistrer (Ctrl+S)", "  Quitter"]
    );
}

/// The shortcut Ctrl+S of the default menu bar, once the directory is modified.
#[test]
fn shortcut_of_the_default_menu_bar() {
    let dir = directory_copy();
    let mut state = open_dir(&dir);
    // Only the toggle of the design mode, Ctrl+Shift+D, before a modification.
    let intents = |state: &AppState| -> Vec<Intent> {
        state
            .window_shortcuts(false)
            .into_iter()
            .map(|s| s.intent)
            .collect()
    };
    assert_eq!(intents(&state), [Intent::ToggleDesign]);
    apply_first_name(&mut state);
    let shortcuts = state.window_shortcuts(false);
    // The one with more modifiers first.
    assert_eq!(intents(&state), [Intent::ToggleDesign, Intent::Save]);
    assert!(shortcuts[1].shortcut.ctrl && !shortcuts[1].shortcut.shift);
}

/// The directory with the action `SaveAll` cited by the context menu of the table, after the
/// deletion.
fn with_save_in_the_context_menu() -> TempDir {
    directory_edited(|app| {
        app["actions"]["items"]
            .as_array_mut()
            .expect("actions")
            .push(serde_json::json!({ "_type_": "SaveAll", "id": "enregistrer" }));
        widget_of(app, "personnes")["contextMenu"]
            .as_array_mut()
            .expect("context menu")
            .push(serde_json::json!({ "_type_": "Item", "action": "enregistrer" }));
    })
}

/// Scenarios "Enregistrer depuis un menu contextuel" and "Rien à enregistrer" (`actions`).
#[test]
fn save_from_a_context_menu() {
    let dir = with_save_in_the_context_menu();
    let mut state = open_dir(&dir);
    assert!(state.warnings.is_empty(), "{:?}", state.warnings);
    let row = row_of(&state, "personnes", "Dupont");
    assert_eq!(
        outline(&state.context_menu("personnes", Some(row))),
        ["Ajouter une personne (Ctrl+N)", "Supprimer (Suppr)"]
    );
    apply_first_name(&mut state);
    let row = row_of(&state, "personnes", "Dupont");
    let menu = state.context_menu("personnes", Some(row));
    assert_eq!(outline(&menu)[2], "Enregistrer");
    state.dispatch(entry_intent(&menu, "Enregistrer"));
    assert!(!state.is_modified());
}
