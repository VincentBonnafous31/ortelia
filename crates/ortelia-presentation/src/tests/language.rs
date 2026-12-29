//! Tests of the current language of the application (specifications `ui-language`, `ui-texts`,
//! `labels` and `session-state`): at the opening, at a change, in the session state. On copies
//! of the annuaire in temporary folders.

use std::path::PathBuf;

use tempfile::TempDir;

use crate::layout::ViewContent;
use crate::test_support::{
    app_errors, assert_parts, capture_log, click, directory_copy, directory_edited_with,
    directory_with, entry_intent, folder, lock_log_tests, open_dir, open_directory, outline,
    row_of, selected_names, split, table, test_file, without_labels,
};
use crate::*;

fn app_file(dir: &TempDir) -> PathBuf {
    dir.path().join("app.json")
}

fn state_file(dir: &TempDir) -> PathBuf {
    dir.path().join("app.session.json")
}

fn langs(codes: &[&str]) -> Vec<String> {
    codes.iter().map(|&c| c.to_owned()).collect()
}

/// A session state that only saves the language `lang`.
fn saved_language(lang: &str) -> String {
    format!(r#"{{ "formatVersion": "1", "language": "{lang}" }}"#)
}

/// A copy of the annuaire, with the session state `saved` if any, opened with its session
/// state and the system languages `system`, prepared.
fn open_copy(saved: Option<&str>, system: &[&str]) -> (TempDir, AppState) {
    let dir = directory_copy();
    if let Some(saved) = saved {
        std::fs::write(state_file(&dir), saved).expect("write");
    }
    let mut state = AppState::open_with_session(&app_file(&dir), &langs(system));
    state.prepare();
    (dir, state)
}

/// The header of the column of the attribute `nom`, the first of the annuaire.
fn name_header(state: &AppState) -> String {
    table(state).columns()[0].header().to_owned()
}

// --- At the opening ---

/// Scenario "Choix enregistré".
#[test]
fn saved_choice() {
    let (_dir, state) = open_copy(Some(&saved_language("en")), &["fr-FR"]);
    assert_eq!(state.language(), Some("en"));
    assert_eq!(name_header(&state), "Last name");
    assert_eq!(state.window().title, "Directory");
}

/// Scenario "Langue du système".
#[test]
fn system_language() {
    let (_dir, state) = open_copy(None, &["de-DE", "en-US"]);
    assert_eq!(state.language(), Some("en"));
    assert_eq!(name_header(&state), "Last name");
}

/// Scenario "Aucune langue du système proposée".
#[test]
fn no_system_language_offered() {
    let (_dir, state) = open_copy(None, &["C"]);
    assert_eq!(state.language(), Some("fr"));
    assert_eq!(name_header(&state), "Nom");
}

/// Scenario "Ouverture sans état de session": the first language, whatever the computer.
#[test]
fn opening_without_session_state() {
    let state = open_directory();
    assert_eq!(state.language(), Some("fr"));
    assert_eq!(name_header(&state), "Nom");
    assert_eq!(state.texts().filter_hint, "Filtrer");
}

/// Scenario "Libellés manquants de la langue retrouvée seulement" (`session-state`): the views
/// are built in English from the start; nothing is looked up in French.
#[test]
fn missing_labels_of_the_saved_language_only() {
    let _lock = lock_log_tests();
    let app = without_labels(&test_file("annuaire/app.json"), "fr", &["Personne.prenom"]);
    let dir = directory_with(&app, &test_file("annuaire/personnes.json"));
    std::fs::write(state_file(&dir), saved_language("en")).expect("write");
    let (state, log) = capture_log(|| AppState::open_with_session(&app_file(&dir), &[]));
    assert_eq!(state.language(), Some("en"));
    assert_eq!(state.status_bar(), None);
    assert!(!log.contains("missing label"), "{log}");
}

/// Scenario "Langue qui n'est plus proposée" (`session-state`): ignored, the system decides,
/// the rest is restored, and the session state no longer gives a language.
#[test]
fn language_no_longer_offered() {
    let saved = r#"{ "formatVersion": "1", "language": "de",
                     "window": { "width": 1200, "height": 800 } }"#;
    let (_dir, state) = open_copy(Some(saved), &["en-US"]);
    assert_eq!(state.language(), Some("en"));
    assert_eq!(state.window().width, 1200.0);
    assert_eq!(state.session().expect("open").language, None);
    assert_eq!(state.status_bar(), None);
}

// --- An application that does not open ---

/// A folder whose `app.json` is not valid JSON, with the session state `saved` if any.
fn broken_app(saved: Option<&str>) -> TempDir {
    let dir = folder(&[("app.json", "{ not JSON")]);
    if let Some(saved) = saved {
        std::fs::write(state_file(&dir), saved).expect("write");
    }
    dir
}

/// Scenario "Langue enregistrée" (`ui-language`): the state file is read even though
/// `app.json` is wrong, and it is not written.
#[test]
fn application_that_does_not_open_in_the_saved_language() {
    let saved = saved_language("en");
    let dir = broken_app(Some(&saved));
    let state = AppState::open_with_session(&app_file(&dir), &langs(&["fr-FR"]));
    let dialog = state.dialog().expect("dialog");
    assert_eq!(dialog.title, "Cannot open the application");
    assert_eq!(dialog.buttons[0].text, "Quit");
    assert_eq!(state.language(), None);
    state.save_session();
    assert_eq!(
        std::fs::read_to_string(state_file(&dir)).expect("state file"),
        saved
    );
}

/// Scenario "Langue du système" (`ui-language`, application that does not open).
#[test]
fn application_that_does_not_open_in_the_system_language() {
    let dir = broken_app(None);
    let state = AppState::open_with_session(&app_file(&dir), &langs(&["de-DE", "fr-FR"]));
    assert_eq!(
        state.dialog().expect("dialog").title,
        "Impossible d'ouvrir l'application"
    );
    state.save_session();
    assert!(!state_file(&dir).exists());
}

/// Scenario "Aucune langue connue" (`ui-language`, application that does not open).
#[test]
fn application_that_does_not_open_without_known_language() {
    let dir = broken_app(None);
    let state = AppState::open_with_session(&app_file(&dir), &langs(&["de-DE"]));
    assert_eq!(
        state.dialog().expect("dialog").title,
        "Cannot open the application"
    );
}

// --- A change of language ---

/// The cell of the person `name` in the column of the header `header`.
fn cell_of(state: &AppState, name: &str, header: &str) -> Cell {
    let table = table(state);
    let column = table
        .columns()
        .iter()
        .position(|c| c.header() == header)
        .unwrap_or_else(|| panic!("no column {header}"));
    table.cell(row_of(state, "personnes", name), column).value
}

fn text(text: &str) -> Cell {
    Cell::Text(text.to_owned())
}

/// The annuaire of `test-data/`, without session state, passed to `en`, prepared.
fn in_english() -> AppState {
    let mut state = open_directory();
    state.dispatch(Intent::SetLanguage("en".into()));
    state.prepare();
    state
}

/// The number of computations of the rows of the table `personnes`.
fn row_computations(state: &AppState) -> usize {
    let app = state.app.as_ref().expect("app");
    match &app.layout.view("personnes").expect("view").content {
        ViewContent::Table(table) => table.row_computations(),
        _ => panic!("a table"),
    }
}

/// Scenarios "Annuaire en anglais" and "Passage à l'anglais" (`ui-language`), "Langue choisie"
/// (`labels`), "Titre en anglais" (`app-launch`) and "Textes de l'annuaire en anglais"
/// (`ui-texts`).
#[test]
fn switch_to_english() {
    let state = in_english();
    assert_eq!(state.language(), Some("en"));
    assert_eq!(name_header(&state), "Last name");
    assert_eq!(cell_of(&state, "Dupont", "Height (m)"), text("1.68"));
    assert_eq!(cell_of(&state, "Dupont", "Status"), text("Married"));
    assert_eq!(state.window().title, "Directory");
    let texts = state.texts();
    assert_eq!(texts.filter_hint, "Filter");
    assert_eq!(texts.clear_filter, "Clear the filter");
    assert_eq!(texts.menu_view, "View");
    assert_eq!(texts.menu_language, "Language");
    let menu = outline(&state.menu_bar().expect("menu"));
    assert_eq!(
        menu[3..],
        [
            "View",
            "  Design mode (Ctrl+Shift+D) [ ]",
            "  Language",
            "    Français",
            "    English *"
        ]
    );
}

/// Scenario "Langue non proposée", and a change to the current language: nothing is computed.
/// The current language chosen in the menu is still the choice of the user, saved; a language
/// not offered is not.
#[test]
fn language_not_offered() {
    let mut state = open_directory();
    let computations = row_computations(&state);
    for (language, saved) in [("de", None), ("fr", Some("fr"))] {
        state.dispatch(Intent::SetLanguage(language.into()));
        state.prepare();
        assert_eq!(state.language(), Some("fr"));
        assert_eq!(row_computations(&state), computations);
        assert_eq!(state.session().expect("open").language.as_deref(), saved);
    }
}

/// Applies an intent of the table `personnes`, then prepares.
fn table_intent(state: &mut AppState, intent: TableIntent) {
    state.dispatch(Intent::table("personnes", intent));
    state.prepare();
}

/// Scenario "Disposition gardée".
#[test]
fn layout_kept() {
    let mut state = open_directory();
    let prenom = table(&state)
        .columns()
        .iter()
        .position(|c| c.header() == "Prénom")
        .expect("prenom");
    // The sort of `app.json` replaced by `prenom`, then made descending.
    let sort = TableIntent::SortBy {
        column: prenom,
        add: false,
    };
    table_intent(&mut state, sort.clone());
    if table(&state).sort_indicator(prenom).as_deref() != Some("⏷") {
        table_intent(&mut state, sort);
    }
    let indicator = table(&state).sort_indicator(prenom);
    assert!(
        indicator.as_deref().is_some_and(|i| i.contains('⏷')),
        "{indicator:?}"
    );
    table_intent(
        &mut state,
        TableIntent::ResizeColumn {
            column: 0,
            width: 200.0,
        },
    );
    click(&mut state, "personnes", "Dupont");
    state.dispatch(Intent::SplitResized {
        split: "principal".into(),
        shares: vec![0.4, 0.6],
    });
    let order: Vec<Cell> = (0..10)
        .map(|row| table(&state).cell(row, 0).value)
        .collect();

    state.dispatch(Intent::SetLanguage("en".into()));
    state.prepare();
    let table = table(&state);
    assert_eq!(table.columns()[prenom].header(), "First name");
    assert_eq!(table.sort_indicator(prenom), indicator);
    assert_eq!(table.columns()[0].width(), 200.0);
    let after: Vec<Cell> = (0..10).map(|row| table.cell(row, 0).value).collect();
    assert_eq!(after, order);
    assert_eq!(selected_names(&state, "personnes"), ["Dupont"]);
    assert_parts(split(&state, "principal").parts(), &[0.4, 0.6]);
}

/// Scenario "Filtre refait dans la nouvelle langue".
#[test]
fn filter_done_again_in_the_new_language() {
    let mut state = open_directory();
    table_intent(&mut state, TableIntent::SetFilter("pacsé".into()));
    assert_eq!(table(&state).row_count(), 1);
    state.dispatch(Intent::SetLanguage("en".into()));
    state.prepare();
    assert_eq!(table(&state).filter(), Some("pacsé"));
    assert_eq!(table(&state).row_count(), 0);
    table_intent(&mut state, TableIntent::SetFilter("civil".into()));
    assert_eq!(table(&state).row_count(), 1);
}

/// The annuaire whose English labels `keys` are missing.
fn without_english(keys: &[&str]) -> String {
    without_labels(&test_file("annuaire/app.json"), "en", keys)
}

/// Scenarios "Libellés manquants dans la nouvelle langue" and "Retour à une langue complète"
/// (`labels`): the warnings of the new language replace the others, and are logged.
#[test]
fn missing_labels_computed_again() {
    let _lock = lock_log_tests();
    let dir = directory_with(
        &without_english(&["Personne.prenom"]),
        &test_file("annuaire/personnes.json"),
    );
    let mut state = open_dir(&dir);
    assert_eq!(state.status_bar(), None);
    let (_, log) = capture_log(|| state.dispatch(Intent::SetLanguage("en".into())));
    assert_eq!(state.status_bar(), Some("⚠ 1 configuration warning"));
    assert_eq!(state.warnings, ["missing label: `Personne.prenom` (en)"]);
    let logged: Vec<&str> = log
        .lines()
        .filter(|l| l.contains("missing label"))
        .collect();
    assert_eq!(logged.len(), 1, "{log}");
    assert!(
        logged[0].contains(" WARN ") && logged[0].contains("lang=en"),
        "{log}"
    );

    state.dispatch(Intent::SetLanguage("fr".into()));
    assert!(state.warnings.is_empty(), "{:?}", state.warnings);
    assert_eq!(state.status_bar(), None);
}

/// Scenario "Boîte des avertissements en anglais" (`ui-texts`); and the frame of a missing
/// label in English.
#[test]
fn warnings_dialog_in_english() {
    let app = without_english(&["Personne.prenom", "SituationFamiliale.VEUF"]);
    let dir = directory_with(&app, &test_file("annuaire/personnes.json"));
    std::fs::write(state_file(&dir), saved_language("en")).expect("write");
    let mut state = AppState::open_with_session(&app_file(&dir), &[]);
    assert_eq!(state.status_bar(), Some("⚠ 2 configuration warnings"));
    state.dispatch(Intent::ShowWarnings);
    let dialog = state.dialog().expect("dialog");
    assert_eq!(
        (dialog.title, dialog.buttons[0].text),
        ("Warnings", "Close")
    );
    assert_eq!(dialog.lines[0], "missing label: `Personne.prenom` (en)");
}

/// The annuaire with the persons `persons`, opened in English by its session state.
fn opened_in_english(persons: &str) -> (TempDir, AppState) {
    let dir = directory_with(&test_file("annuaire/app.json"), persons);
    std::fs::write(state_file(&dir), saved_language("en")).expect("write");
    let state = AppState::open_with_session(&app_file(&dir), &[]);
    (dir, state)
}

/// Scenario "Boîtes en anglais" (`ui-texts`).
#[test]
fn dialogs_in_english() {
    let (_dir, state) = opened_in_english(r#"[ { "nom": "#);
    let dialog = state.dialog().expect("dialog");
    assert_eq!(dialog.title, "Some data could not be loaded");
    assert_eq!(dialog.buttons[0].text, "Continue");
    assert!(
        dialog.lines[0].starts_with("source `personnes`: "),
        "{:?}",
        dialog.lines
    );
}

/// Scenarios "Une erreur" and "Barre d'état en français et en anglais" (`ui-texts`), in
/// English: validation errors, and no warning.
#[test]
fn plurals_in_english() {
    let (_dir, state) = opened_in_english(r#"[ { "prenom": "A" } ]"#);
    assert_eq!(state.status_bar(), None);
    assert_eq!(state.validation_count(), Some("✖ 1 error"));
    let (_dir, state) = opened_in_english(r#"[ { "prenom": "A" }, { "prenom": "B" } ]"#);
    assert_eq!(state.validation_count(), Some("✖ 2 errors"));
}

/// Scenario "Titre de la boîte en anglais" (`ui-texts`).
#[test]
fn validation_dialog_in_english() {
    let (_dir, mut state) = opened_in_english(r#"[ { "prenom": "A" } ]"#);
    state.dispatch(Intent::ShowValidation);
    let dialog = state.dialog().expect("dialog");
    assert_eq!(dialog.title, "Validation problems");
    assert_eq!(dialog.buttons[0].text, "Close");
    assert_eq!(dialog.buttons[0].intent, Intent::CloseDialog);
}

/// Scenario "Suite d'une liste" (`ui-texts`), in English.
#[test]
fn end_of_a_list_in_english() {
    let more = |count: usize| {
        AppState::with_open_error(app_errors(count), TextLanguage::English)
            .dialog()
            .expect("dialog")
            .more
    };
    assert_eq!(more(21).as_deref(), Some("… and 1 more"));
    assert_eq!(more(25).as_deref(), Some("… and 5 more"));
}

/// Scenario "Erreurs nombreuses d'une source" (`ui-texts`), in English.
#[test]
fn many_errors_of_a_source_in_english() {
    let persons: Vec<String> = (0..105)
        .map(|i| format!(r#"{{ "nom": "P{i}", "nombre_enfants": "beaucoup" }}"#))
        .collect();
    let (_dir, state) = opened_in_english(&format!("[{}]", persons.join(", ")));
    assert_eq!(
        state.source_errors.last().map(String::as_str),
        Some("source `personnes`: 5 more errors")
    );
}

/// The annuaire with the languages `languages` (one or two) and invalid persons: the French
/// labels are those of the first language, the English ones those of the second.
fn directory_in(languages: &[&str]) -> TempDir {
    directory_edited_with(
        |app| {
            app["labels"]["languages"] = languages
                .iter()
                .map(|code| serde_json::json!({ "code": code }))
                .collect();
            for label in app["labels"]["items"].as_array_mut().expect("labels") {
                let texts = label["texts"].as_array_mut().expect("texts");
                texts.truncate(languages.len());
                for (text, lang) in texts.iter_mut().zip(languages) {
                    text["lang"] = serde_json::json!(lang);
                }
            }
        },
        r#"[ { "nom": "#,
    )
}

/// Scenarios "Variante régionale" and "Langue sans catalogue" (`ui-texts`).
#[test]
fn catalog_of_the_current_language() {
    let dir = directory_in(&["fr-CA", "en"]);
    let state = open_dir(&dir);
    assert_eq!(state.language(), Some("fr-CA"));
    assert_eq!(state.dialog().expect("dialog").buttons[0].text, "Continuer");

    // The English labels, under `de`: present, without warning.
    let dir = directory_in(&["fr", "de"]);
    let mut state = open_dir(&dir);
    state.dispatch(Intent::SetLanguage("de".into()));
    state.prepare();
    assert_eq!(name_header(&state), "Last name");
    assert_eq!(state.status_bar(), None);
    assert_eq!(state.texts().filter_hint, "Filter");
}

// --- The session state ---

/// Scenarios "Langue choisie" and "Retour à la langue de départ" (`session-state`).
#[test]
fn chosen_language_saved() {
    let mut state = open_directory();
    state.dispatch(Intent::SetLanguage("en".into()));
    assert_eq!(
        state.session().expect("open").language.as_deref(),
        Some("en")
    );
    state.dispatch(Intent::SetLanguage("fr".into()));
    assert_eq!(
        state.session().expect("open").language.as_deref(),
        Some("fr")
    );
}

/// The JSON of the state file of `dir`.
fn saved_json(dir: &TempDir) -> serde_json::Value {
    let text = std::fs::read_to_string(state_file(dir)).expect("state file");
    serde_json::from_str(&text).expect("JSON")
}

/// Scenario "Langue jamais choisie" (`session-state`): the language of the system is not
/// saved.
#[test]
fn language_never_chosen() {
    let (dir, state) = open_copy(None, &["en-US"]);
    assert_eq!(state.language(), Some("en"));
    state.save_session();
    assert_eq!(saved_json(&dir).get("language"), None);
}

/// Scenario "Langue choisie gardée d'une session à l'autre" (`session-state`).
#[test]
fn chosen_language_kept() {
    let (dir, state) = open_copy(Some(&saved_language("en")), &["fr-FR"]);
    state.save_session();
    assert_eq!(saved_json(&dir)["language"], "en");
}

/// Scenario "Langue retrouvée" (`session-state`).
#[test]
fn language_found_again() {
    let (dir, mut state) = open_copy(None, &[]);
    state.dispatch(Intent::SetLanguage("en".into()));
    state.save_session();
    let mut state = AppState::open_with_session(&app_file(&dir), &[]);
    state.prepare();
    assert_eq!(state.language(), Some("en"));
    assert_eq!(name_header(&state), "Last name");
}

// --- The menu ---

/// Scenario "Menu de l'annuaire".
#[test]
fn menu_of_the_directory() {
    let state = open_directory();
    let menu = state.menu_bar().expect("menu");
    assert_eq!(
        outline(&menu)[3..],
        [
            "Affichage",
            "  Mode design (Ctrl+Maj+D) [ ]",
            "  Langue",
            "    Français *",
            "    English"
        ]
    );
    assert_eq!(
        entry_intent(&menu, "English"),
        Intent::SetLanguage("en".to_owned())
    );
}

/// Scenario "Une seule langue".
#[test]
fn single_language() {
    let dir = directory_in(&["fr"]);
    let state = open_dir(&dir);
    // Scenario "Une seule langue" (`menus`): the submenu greyed out, not its menu.
    assert_eq!(
        outline(&state.menu_bar().expect("menu"))[3..],
        [
            "Affichage",
            // Greyed out under the dialog of the persons that could not be read.
            "  Mode design (Ctrl+Maj+D) [ ] [off]",
            "  Langue [off]",
            "    Français * [off]"
        ]
    );
}

/// Scenario "Application qui ne s'ouvre pas" (`ui-language`, menu).
#[test]
fn no_menu_without_application() {
    let dir = broken_app(None);
    assert_eq!(AppState::open(&app_file(&dir)).menu_bar(), None);
}
