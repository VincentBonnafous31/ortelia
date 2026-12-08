//! Tests of the state of the application (specifications `app-launch` and `labels`): opened or
//! in error, dialogs, status bar, intents.

use super::*;
use crate::test_support::{
    app_errors, capture_log, directory_with, example, folder, lock_log_tests, open_dir,
    open_example, table, without_labels,
};

/// The annuaire without the French labels of `Personne.prenom` and `SituationFamiliale.VEUF`.
fn two_missing_labels() -> String {
    without_labels(
        &example("annuaire/app.json"),
        "fr",
        &["Personne.prenom", "SituationFamiliale.VEUF"],
    )
}

/// Scenario "Textes de la fenêtre principale".
#[test]
fn texts_of_the_main_window() {
    let state = open_example();
    assert_eq!(
        state.window(),
        &WindowViewModel {
            title: "Annuaire".into(),
            width: 1000.0,
            height: 700.0
        }
    );
    // The layout itself is checked by the tests of `layout`: the split `general`, with the tree
    // and the split `principal` of the table of the persons and the form view `proprietes`.
    let MainContent::Layout(LayoutNode::Split(root)) = state.content() else {
        panic!("a split")
    };
    assert_eq!(root.id(), "general");
    assert!(matches!(state.view("proprietes"), Some(ViewRef::Form(_))));
    let table = table(&state);
    assert_eq!(table.id(), "personnes");
    assert_eq!(table.row_count(), 10);
    assert_eq!(table.columns()[0].header(), "Nom");
    assert_eq!(state.dialog(), None);
    assert_eq!(state.exit_code(), 0);
}

/// Scenario "Clé libre du titre de la fenêtre" (`labels`): the English text of the key of the
/// title.
#[test]
fn free_key_of_the_window_title() {
    let context = crate::test_support::directory();
    let app = context.app();
    let key = app.window.title.as_deref().expect("a title");
    let mut lookup = LabelLookup::new(&app.labels, context.document().model(), "en");
    assert_eq!(lookup.key(key), "Directory");
}

/// Scenario "Titre de la fenêtre manquant" (`labels`).
#[test]
fn missing_window_title() {
    let _lock = lock_log_tests();
    let app = without_labels(&example("annuaire/app.json"), "fr", &["annuaire.titre"]);
    let dir = directory_with(&app, &example("annuaire/personnes.json"));
    let mut state = open_dir(&dir);
    assert_eq!(state.window().title, "#annuaire.titre#");
    state.dispatch(Intent::ShowWarnings);
    let lines = state.dialog().expect("dialog").lines;
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(
        lines[0].contains("`annuaire.titre`") && lines[0].contains("(fr)"),
        "{lines:?}"
    );
}

/// Scenario "Titre par défaut" (`app-config`): the name of the application, without warning.
#[test]
fn default_title() {
    let dir = crate::test_support::directory_edited(|app| {
        app["window"]
            .as_object_mut()
            .expect("window")
            .remove("title");
        // Its labels too: cited by nothing, they would be warnings.
        for group in app["labels"].as_array_mut().expect("labels") {
            group["entries"]
                .as_array_mut()
                .expect("entries")
                .retain(|entry| entry["key"] != "annuaire.titre");
        }
    });
    let state = open_dir(&dir);
    assert_eq!(state.window().title, "Annuaire des personnes");
    assert_eq!(state.status_bar(), None);
}

/// Scenarios "Application qui ne s'ouvre pas" and "Dossier sans `app.json`".
#[test]
fn application_that_does_not_open() {
    let dir = folder(&[]);
    let state = open_dir(&dir);
    assert_eq!(state.window().title, "Ortelia");
    assert!(matches!(state.content(), MainContent::Nothing));
    let dialog = state.dialog().expect("dialog");
    // Without session state nor system language, Ortelia speaks English (`ui-language`).
    assert_eq!(dialog.title, "Cannot open the application");
    assert_eq!(dialog.buttons[0].text, "Quit");
    assert_eq!(dialog.buttons[0].intent, Intent::Quit);
    assert_eq!(dialog.lines.len(), 1);
    assert!(dialog.lines[0].contains("app.json"), "{:?}", dialog.lines);
    assert!(
        dialog.lines[0].ends_with(": file not found"),
        "{:?}",
        dialog.lines
    );
    // The error output gives the text of the system.
    assert_eq!(state.open_errors().len(), 1);
    assert!(state.open_errors()[0].contains("app.json"));
    assert_eq!(state.exit_code(), 1);
    assert_eq!(state.status_bar(), None);
}

/// Each error of `app.json` is a line, which names the file.
#[test]
fn errors_of_app_json() {
    let app = example("annuaire/app.json")
        .replace(r#""root": "Racine""#, r#""root": "Racinne""#)
        // The presentation of `Personne`, before the form view of the window.
        .replacen(r#""class": "Personne""#, r#""class": "Persone""#, 1);
    let dir = directory_with(&app, "[]");
    let state = open_dir(&dir);
    let lines = state.dialog().expect("dialog").lines;
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert!(lines.iter().all(|l| l.contains("app.json")), "{lines:?}");
}

/// Scenario "Erreurs nombreuses".
#[test]
fn many_errors() {
    let state = AppState::with_open_error(app_errors(25), TextLanguage::French);
    let dialog = state.dialog().expect("dialog");
    assert_eq!(dialog.lines.len(), 20);
    assert_eq!(
        dialog.lines[19],
        "app.json : deux sources ont l'identifiant `s20`"
    );
    assert_eq!(dialog.more.as_deref(), Some("… et 5 autres"));
    assert_eq!(state.open_errors().len(), 25);
}

/// Scenario "Bouton Quitter", in the presentation; the dialog of the opening does not close.
#[test]
fn quit() {
    let mut state = AppState::with_open_error(app_errors(1), TextLanguage::French);
    state.dispatch(Intent::CloseDialog);
    assert!(state.dialog().is_some());
    assert!(!state.quit_requested());
    state.dispatch(Intent::Quit);
    assert!(state.quit_requested());
    assert_eq!(state.exit_code(), 1);
}

/// Scenario "Fichier de données fautif", then "Bouton Continuer" in the presentation.
#[test]
fn source_that_fails() {
    let dir = directory_with(&example("annuaire/app.json"), "[ { \"nom\": ");
    let mut state = open_dir(&dir);
    assert_eq!(table(&state).total_count(), 0);
    let dialog = state.dialog().expect("dialog");
    assert_eq!(dialog.title, "Certaines données n'ont pas pu être chargées");
    assert_eq!(dialog.buttons[0].text, "Continuer");
    assert!(
        dialog.lines.iter().any(|l| l.contains("`personnes`")),
        "{:?}",
        dialog.lines
    );
    assert_eq!(state.exit_code(), 0);
    state.dispatch(dialog.buttons[0].intent.clone());
    assert_eq!(state.dialog(), None);
}

/// Scenario "Personne sans nom" (`app-launch`): no warning, one validation error, and its
/// dialog names the class and the property.
#[test]
fn person_without_name_in_the_status_bar() {
    let dir = directory_with(
        &example("annuaire/app.json"),
        r#"[ { "nom": "A" }, { "prenom": "B" } ]"#,
    );
    let mut state = open_dir(&dir);
    assert_eq!(state.dialog(), None);
    assert_eq!(state.status_bar(), None);
    assert_eq!(state.validation_count(), Some("✖ 1 erreur"));
    state.dispatch(Intent::ShowValidation);
    let dialog = state.dialog().expect("dialog");
    assert_eq!(dialog.title, "Problèmes de validation");
    assert_eq!(dialog.buttons.len(), 1);
    assert_eq!(dialog.buttons[0].text, "Fermer");
    assert_eq!(dialog.lines.len(), 1);
    assert!(
        dialog.lines[0].starts_with("✖ Personne"),
        "{:?}",
        dialog.lines
    );
    assert!(dialog.lines[0].contains("Nom"), "{:?}", dialog.lines);
    state.dispatch(Intent::CloseDialog);
    assert_eq!(state.dialog(), None);
}

/// Scenarios "Libellés manquants" (`app-launch`) and "Deux libellés manquants" (`labels`): two
/// warnings, each once, logged at the `WARN` level.
#[test]
fn missing_labels() {
    let _lock = lock_log_tests();
    let persons = example("annuaire/personnes.json");
    let dir = directory_with(&two_missing_labels(), &persons);
    let (mut state, log) = capture_log(|| open_dir(&dir));
    for _ in 0..3 {
        state.prepare();
    }
    assert_eq!(
        state.status_bar(),
        Some("⚠ 2 avertissements de configuration")
    );
    state.dispatch(Intent::ShowWarnings);
    let dialog = state.dialog().expect("dialog");
    assert_eq!(dialog.title, "Avertissements");
    assert_eq!(dialog.buttons[0].text, "Fermer");
    assert_eq!(
        dialog.lines,
        [
            "libellé manquant : `Personne.prenom` (fr)",
            "libellé manquant : `SituationFamiliale.VEUF` (fr)"
        ]
    );
    // The header and the literal show their key.
    let table = table(&state);
    assert_eq!(table.columns()[1].header(), "#Personne.prenom#");
    let warnings: Vec<&str> = log
        .lines()
        .filter(|l| l.contains("missing label"))
        .collect();
    assert_eq!(warnings.len(), 2, "{log}");
    assert!(
        warnings
            .iter()
            .all(|l| l.contains(" WARN ") && l.contains("lang=fr"))
    );
    assert!(warnings[0].contains("Personne.prenom"), "{log}");
    assert!(warnings[1].contains("SituationFamiliale.VEUF"), "{log}");
    state.dispatch(Intent::CloseDialog);
    assert_eq!(state.dialog(), None);
}

/// Scenario "Aucun avertissement".
#[test]
fn no_warning() {
    let mut state = open_example();
    assert_eq!(state.status_bar(), None);
    state.dispatch(Intent::ShowWarnings);
    assert_eq!(state.dialog(), None);
}

/// The intents of the table reach it.
#[test]
fn table_intents() {
    let mut state = open_example();
    state.dispatch(Intent::table(
        "personnes",
        TableIntent::SetFilter("dup".into()),
    ));
    state.prepare();
    assert_eq!(table(&state).counter(), "1 / 10");
    assert_eq!(table(&state).filter(), "dup");
}

/// `count` persons whose `nombre_enfants` is not a number: as many errors.
fn persons_in_error(count: usize) -> String {
    let persons: Vec<String> = (0..count)
        .map(|i| format!(r#"{{ "nom": "P{i}", "nombre_enfants": "beaucoup" }}"#))
        .collect();
    format!("[{}]", persons.join(", "))
}

/// Scenario "Textes de l'annuaire en français" (`ui-texts`).
#[test]
fn texts_of_the_directory_in_french() {
    let state = open_example();
    assert_eq!(state.texts().filter_hint, "Filtrer");
    assert_eq!(state.texts().clear_filter, "Effacer le filtre");
    assert_eq!(state.texts().menu_view, "Affichage");
    assert_eq!(state.texts().menu_language, "Langue");
}

/// Scenarios "Problèmes nombreux" (`app-launch`) and "Barre d'état en français et en anglais"
/// (`ui-texts`), in French: 105 persons without a name, 100 lines, then the others counted.
#[test]
fn many_problems_in_french() {
    let persons: Vec<String> = (0..105)
        .map(|i| format!(r#"{{ "prenom": "P{i}" }}"#))
        .collect();
    let dir = directory_with(
        &example("annuaire/app.json"),
        &format!("[{}]", persons.join(", ")),
    );
    let mut state = open_dir(&dir);
    assert_eq!(state.validation_count(), Some("✖ 105 erreurs"));
    state.dispatch(Intent::ShowValidation);
    let dialog = state.dialog().expect("dialog");
    assert_eq!(dialog.lines.len(), 100);
    assert_eq!(dialog.more.as_deref(), Some("… et 5 autres"));
}

/// Scenario "Suite d'une liste" (`ui-texts`), in French: 21, then 25 errors.
#[test]
fn end_of_a_list_in_french() {
    let more = |count: usize| {
        AppState::with_open_error(app_errors(count), TextLanguage::French)
            .dialog()
            .expect("dialog")
            .more
    };
    assert_eq!(more(20), None);
    assert_eq!(more(21).as_deref(), Some("… et 1 autre"));
    assert_eq!(more(25).as_deref(), Some("… et 5 autres"));
}

/// Scenario "Erreurs nombreuses d'une source" (`ui-texts`), in French: the source framed, and
/// the errors not kept counted.
#[test]
fn many_errors_of_a_source_in_french() {
    let dir = directory_with(&example("annuaire/app.json"), &persons_in_error(105));
    let state = open_dir(&dir);
    assert_eq!(state.source_errors.len(), 101);
    assert!(
        state.source_errors[0].starts_with("source `personnes` : "),
        "{:?}",
        state.source_errors[0]
    );
    assert_eq!(
        state.source_errors.last().map(String::as_str),
        Some("source `personnes` : 5 autres erreurs")
    );
}

/// Scenario "Libellé manquant journalisé" (`ui-texts`): the log stays in English.
#[test]
fn missing_label_logged_in_english() {
    let _lock = lock_log_tests();
    let dir = directory_with(&two_missing_labels(), &example("annuaire/personnes.json"));
    let (state, log) = capture_log(|| open_dir(&dir));
    assert_eq!(
        state.warnings[0],
        "libellé manquant : `Personne.prenom` (fr)"
    );
    let line = log
        .lines()
        .find(|l| l.contains("Personne.prenom"))
        .unwrap_or_else(|| panic!("{log}"));
    assert!(
        line.contains(" WARN ") && line.contains("missing label") && line.contains("lang=fr"),
        "{line}"
    );
    assert!(!log.contains("libellé"), "{log}");
}
