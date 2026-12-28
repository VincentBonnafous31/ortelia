//! Tests of the messages of the lower layers rendered in the current language (specification
//! `error-messages`, and the scenario "Détail traduit" of `ui-texts`).

use std::path::Path;

use ortelia_model::message::ToUserMessage;
use ortelia_service::app::AppContext;

use crate::test_support::{
    capture_log, copy_icons, directory_with, folder, lock_log_tests, open_dir, test_file,
};
use crate::texts::Catalog;
use crate::*;

/// The annuaire with the persons `persons`, opened in French.
fn directory(persons: &str) -> (tempfile::TempDir, AppState) {
    let dir = directory_with(&test_file("annuaire/app.json"), persons);
    let state = open_dir(&dir);
    (dir, state)
}

/// Scenario "Avertissement de la configuration".
#[test]
fn warning_of_the_configuration() {
    let app = test_file("annuaire/app.json").replace(
        r#""channels": [ { "id": "personne" } ]"#,
        r#""channels": [ { "id": "personne" }, { "id": "inutile" } ]"#,
    );
    let dir = directory_with(&app, &test_file("annuaire/personnes.json"));
    let state = open_dir(&dir);
    assert_eq!(state.warnings, ["canal `inutile` ni envoyé ni reçu"]);
}

/// Scenarios "Diagnostic des données", then "Avertissement après le passage à l'anglais": the
/// dialog of the validation errors, rendered again in English without a new validation.
#[test]
fn problem_of_the_data_in_both_languages() {
    let (_dir, mut state) = directory(r#"[ { "nom": "A" }, { "prenom": "B" } ]"#);
    assert!(state.warnings.is_empty(), "{:?}", state.warnings);
    state.dispatch(Intent::ShowValidation);
    let lines = |state: &AppState| state.dialog().expect("dialog").lines.to_vec();
    assert_eq!(
        lines(&state),
        ["✖ Personne — Nom : valeur obligatoire absente"]
    );
    let validations = state.app.as_ref().expect("app").validation.validations;
    state.dispatch(Intent::SetLanguage("en".into()));
    assert_eq!(
        lines(&state),
        ["✖ Person — Last name: required value missing"]
    );
    assert_eq!(
        state.app.as_ref().expect("app").validation.validations,
        validations
    );
}

/// Scenario "Erreur de données".
#[test]
fn error_of_the_data() {
    let (_dir, state) = directory(
        r#"[ { "nom": "A" }, { "nom": "B" }, { "nom": "C" }, { "nom": "D", "nombre_enfants": "deux" } ]"#,
    );
    assert_eq!(
        state.source_errors,
        [
            "source `personnes` : /annuaire/personnes/3/nombre_enfants : l'attribut `nombre_enfants` attend une valeur de type `Int`, trouvé `deux`"
        ]
    );
}

/// Scenario "Fichier de données introuvable": the kind of the error, not the text of the
/// system.
#[test]
fn data_file_not_found() {
    let dir = folder(&[
        ("app.json", &test_file("annuaire/app.json")),
        (
            "annuaire.model.json",
            &test_file("annuaire/annuaire.model.json"),
        ),
    ]);
    copy_icons(dir.path());
    let state = open_dir(&dir);
    let [line] = state.source_errors.as_slice() else {
        panic!("{:?}", state.source_errors)
    };
    assert!(line.starts_with("source `personnes` : "), "{line}");
    assert!(line.contains("personnes.json"), "{line}");
    assert!(line.ends_with(" : fichier introuvable"), "{line}");
    assert!(!line.contains("os error"), "{line}");
}

/// Scenario "Objet à la place d'une liste".
#[test]
fn object_instead_of_a_list() {
    let (_dir, state) = directory("{}");
    assert_eq!(
        state.source_errors,
        ["source `personnes` : /annuaire/personnes : une liste d'objets était attendue"]
    );
}

/// Scenario "Détail traduit" (`ui-texts`).
#[test]
fn detail_translated() {
    let (_dir, state) = directory(r#"[ { "nom": "#);
    let [line] = state.source_errors.as_slice() else {
        panic!("{:?}", state.source_errors)
    };
    // The path is where the reading stopped.
    assert!(line.starts_with("source `personnes` : "), "{line}");
    assert!(
        line.contains(" : JSON invalide à la ligne 1, colonne "),
        "{line}"
    );
}

/// The lines of the dialog of an opening that fails in `language`, with the files `files`
/// (`app.json` first), and the path of `app.json`.
fn open_lines(files: &[(&str, &str)], language: TextLanguage) -> (Vec<String>, String) {
    let dir = folder(files);
    let path = dir.path().join("app.json");
    let error = AppContext::open(&path).expect_err("refused");
    let state = AppState::with_open_error(error, language);
    let lines = state.dialog().expect("dialog").lines.to_vec();
    (lines, path.display().to_string())
}

/// The annuaire with `app.json` changed by `edit`, its model, and no data: the opening fails
/// before the sources.
fn app_lines(edit: impl FnOnce(String) -> String, language: TextLanguage) -> (String, String) {
    let app = edit(test_file("annuaire/app.json"));
    let model = test_file("annuaire/annuaire.model.json");
    let (lines, path) = open_lines(
        &[("app.json", &app), ("annuaire.model.json", &model)],
        language,
    );
    let [line] = lines.as_slice() else {
        panic!("{lines:?}")
    };
    (line.clone(), path)
}

fn unknown_root(app: String) -> String {
    app.replace(r#""root": "Racine""#, r#""root": "Annuaire2""#)
}

/// Scenarios "Racine inconnue en français" and "Racine inconnue en anglais"; the lines of the
/// error output stay in English.
#[test]
fn unknown_root_in_both_languages() {
    let (line, path) = app_lines(unknown_root, TextLanguage::French);
    assert_eq!(
        line,
        format!("{path} : model.root : aucune classe `Annuaire2` dans le modèle")
    );
    let (line, path) = app_lines(unknown_root, TextLanguage::English);
    assert_eq!(
        line,
        format!("{path}: model.root: no class `Annuaire2` in the model")
    );
}

/// Scenario "Virgule manquante".
#[test]
fn missing_comma() {
    let (line, _) = app_lines(
        |app| {
            app.replace(
                r#""name": "Annuaire des personnes","#,
                r#""name": "Annuaire des personnes" "x": 1,"#,
            )
        },
        TextLanguage::French,
    );
    assert!(line.contains(" : ligne 4, colonne "), "{line}");
    assert!(line.ends_with(" : `,` ou `}` attendu"), "{line}");
    assert!(!line.contains("expected"), "{line}");
}

/// Scenario "Fichier tronqué": a model file cut in the middle of an object.
#[test]
fn truncated_file() {
    let model = test_file("annuaire/annuaire.model.json");
    let version = r#""formatVersion": "0.9""#;
    let cut = model.find(version).expect("version") + version.len();
    let (lines, _) = open_lines(
        &[
            ("app.json", &test_file("annuaire/app.json")),
            ("annuaire.model.json", &model[..cut]),
        ],
        TextLanguage::English,
    );
    let [line] = lines.as_slice() else {
        panic!("{lines:?}")
    };
    assert!(line.contains("annuaire.model.json: line "), "{line}");
    assert!(line.contains(", column "), "{line}");
    assert!(
        line.ends_with(": end of file in the middle of an object"),
        "{line}"
    );
}

/// Scenario "Clé inconnue".
#[test]
fn unknown_key() {
    let (line, _) = app_lines(
        |app| app.replace(r#""sources""#, r#""sourcse""#),
        TextLanguage::French,
    );
    assert!(line.contains(" : ligne "), "{line}");
    assert!(
        line.contains("clé inconnue `sourcse` (clés permises : "),
        "{line}"
    );
    assert!(line.contains("`sources`"), "{line}");
    assert!(!line.contains("unknown field"), "{line}");
}

/// Scenario "Clé obligatoire absente".
#[test]
fn missing_key() {
    let (line, _) = app_lines(
        |app| {
            app.replace(
                "\"personnes.json\",\n      \"target\": \"/annuaire/personnes\"",
                "\"personnes.json\"",
            )
        },
        TextLanguage::French,
    );
    assert!(line.ends_with(" : clé `target` manquante"), "{line}");
}

/// Scenario "Valeur inconnue".
#[test]
fn unknown_value() {
    let (line, _) = app_lines(
        |app| app.replace(r#""format": "json""#, r#""format": "xml""#),
        TextLanguage::English,
    );
    assert!(
        line.ends_with("unknown value `xml` (allowed values: `json`)"),
        "{line}"
    );
}

/// Scenario "Valeur d'un type incorrect": the type expected is given as serde gives it.
#[test]
fn value_of_a_wrong_type() {
    let (line, _) = app_lines(
        |app| app.replace(r#""width": 1000"#, r#""width": "grande""#),
        TextLanguage::French,
    );
    assert!(
        line.contains(r#"valeur d'un type incorrect : string "grande", attendu : "#),
        "{line}"
    );
}

/// Scenario "Modèle introuvable en anglais".
#[test]
fn model_not_found_in_english() {
    let (lines, path) = open_lines(
        &[("app.json", &test_file("annuaire/app.json"))],
        TextLanguage::English,
    );
    let model = Path::new(&path).with_file_name("annuaire.model.json");
    assert_eq!(lines, [format!("{}: file not found", model.display())]);
}

/// Scenario "Erreur en anglais" of `default-values`: a default value unreadable for its type.
#[test]
fn invalid_default_value_in_english() {
    let model = test_file("annuaire/annuaire.model.json").replace(
        r#"{ "name": "nombre_enfants", "type": "Int" }"#,
        r#"{ "name": "nombre_enfants", "type": "Int", "defaultValue": "deux" }"#,
    );
    let (lines, path) = open_lines(
        &[
            ("app.json", &test_file("annuaire/app.json")),
            ("annuaire.model.json", &model),
        ],
        TextLanguage::English,
    );
    let model = Path::new(&path).with_file_name("annuaire.model.json");
    assert_eq!(
        lines,
        [format!(
            "{}: `Personne.nombre_enfants`: default value `deux` is not a value of type `Int`",
            model.display()
        )]
    );
}

/// An import of the annuaire model that designates no file, in French: the error is on the
/// file that imports, and names the import (`model-imports`).
#[test]
fn import_not_found_in_french() {
    let model = test_file("annuaire/annuaire.model.json").replacen(
        r#""formatVersion": "0.9","#,
        r#""formatVersion": "0.9", "imports": [ { "model": "formes.model.json" } ],"#,
        1,
    );
    let (lines, path) = open_lines(
        &[
            ("app.json", &test_file("annuaire/app.json")),
            ("annuaire.model.json", &model),
        ],
        TextLanguage::French,
    );
    let model = Path::new(&path).with_file_name("annuaire.model.json");
    assert_eq!(
        lines,
        [format!(
            "{} : import `formes.model.json` : fichier introuvable",
            model.display()
        )]
    );
}

/// A class declared by a model that the file does not import, in English.
#[test]
fn not_imported_in_english() {
    let root = r#"{ "formatVersion": "0.9", "imports": [ { "model": "b.model.json" } ],
        "packages": [ { "name": "a", "classes": [ { "name": "Racine", "superClass": "Forme" } ] } ] }"#;
    let b =
        r#"{ "formatVersion": "0.9", "imports": [ { "model": "c.model.json" } ], "packages": [] }"#;
    let c = r#"{ "formatVersion": "0.9", "packages": [ { "name": "c", "classes": [ { "name": "Forme" } ] } ] }"#;
    let app = test_file("annuaire/app.json").replace("annuaire.model.json", "a.model.json");
    let (lines, path) = open_lines(
        &[
            ("app.json", &app),
            ("a.model.json", root),
            ("b.model.json", b),
            ("c.model.json", c),
        ],
        TextLanguage::English,
    );
    let folder = Path::new(&path).parent().expect("folder");
    let (a, c) = (folder.join("a.model.json"), folder.join("c.model.json"));
    assert_eq!(
        lines,
        [format!(
            "{}: `Forme` is declared in `{}`, which this file does not import",
            a.display(),
            c.display()
        )]
    );
}

/// The lines of the error output and of the log stay in English, by `Display`.
#[test]
fn open_errors_stay_in_english() {
    let dir = folder(&[
        ("app.json", &unknown_root(test_file("annuaire/app.json"))),
        (
            "annuaire.model.json",
            &test_file("annuaire/annuaire.model.json"),
        ),
    ]);
    let path = dir.path().join("app.json");
    let error = AppContext::open(&path).expect_err("refused");
    let state = AppState::with_open_error(error, TextLanguage::French);
    assert_eq!(
        state.open_errors(),
        [format!(
            "{}: model.root: no class `Annuaire2` in the model",
            path.display()
        )]
    );
}

/// Scenario "Erreur interne en français".
#[test]
fn internal_error_in_french() {
    let error = ortelia_model::document::IntegrateError::EmptyRoot;
    let text = Catalog::new().user_text(TextLanguage::French, &error.user_message());
    assert_eq!(text, format!("erreur interne : {error}"));
}

/// Scenario "Erreur de données journalisée": the log stays in English, without the value.
#[test]
fn error_of_the_data_logged() {
    let _lock = lock_log_tests();
    let dir = directory_with(
        &test_file("annuaire/app.json"),
        r#"[ { "nom": "A", "nombre_enfants": "deux" } ]"#,
    );
    let (state, log) = capture_log(|| open_dir(&dir));
    assert!(state.source_errors[0].contains("trouvé `deux`"));
    let line = log
        .lines()
        .find(|l| l.contains("source failed"))
        .unwrap_or_else(|| panic!("{log}"));
    assert!(
        line.contains("attribute `nombre_enfants` expects a value of type `Int`"),
        "{line}"
    );
    assert!(!log.contains("deux"), "{log}");
}
