//! Tests of the module `language`.

use super::*;

fn langs(codes: &[&str]) -> Vec<String> {
    codes.iter().map(|&c| c.to_owned()).collect()
}

/// Scenario "Langue seule".
#[test]
fn language_alone() {
    assert_eq!(closest(&langs(&["fr", "en"]), "fr-CA"), Some("fr"));
}

/// Scenario "Code exact préféré": `fr_CA` goes to `fr-CA` rather than to `fr-FR`.
#[test]
fn exact_code_preferred() {
    assert_eq!(closest(&langs(&["fr-FR", "fr-CA"]), "fr_CA"), Some("fr-CA"));
    assert_eq!(closest(&langs(&["fr-FR", "fr-CA"]), "FR-ca"), Some("fr-CA"));
}

/// Scenario "Langue régionale de l'application".
#[test]
fn regional_language_of_the_application() {
    assert_eq!(closest(&langs(&["en-GB", "fr"]), "en-US"), Some("en-GB"));
}

/// `C` and `POSIX` come close to nothing.
#[test]
fn no_close_language() {
    assert_eq!(closest(&langs(&["fr", "en"]), "C"), None);
    assert_eq!(closest(&langs(&["fr", "en"]), "POSIX"), None);
    assert_eq!(closest(&langs(&["fr", "en"]), "de-DE"), None);
}

/// Scenario "Choix enregistré", at the level of `initial`.
#[test]
fn saved_choice() {
    let initial = initial(&langs(&["fr", "en"]), Some("en"), &langs(&["fr-FR"]));
    assert_eq!(
        initial,
        Initial {
            language: "en".into(),
            chosen: true
        }
    );
}

/// The saved choice is compared to the whole code only; a language no longer offered is
/// ignored.
#[test]
fn saved_choice_not_offered() {
    let languages = langs(&["fr", "en"]);
    let initial_of = |saved| initial(&languages, Some(saved), &langs(&["en-US"]));
    assert_eq!(initial_of("de").language, "en");
    assert!(!initial_of("de").chosen);
    assert_eq!(initial_of("en-US").language, "en");
    assert!(!initial_of("en-US").chosen);
}

/// Scenario "Langue du système", at the level of `initial`.
#[test]
fn system_language() {
    let initial = initial(&langs(&["fr", "en"]), None, &langs(&["de-DE", "en-US"]));
    assert_eq!(initial.language, "en");
    assert!(!initial.chosen);
}

/// Scenario "Aucune langue du système proposée", at the level of `initial`; and without
/// any system language.
#[test]
fn no_system_language_offered() {
    assert_eq!(
        initial(&langs(&["fr", "en"]), None, &langs(&["C"])).language,
        "fr"
    );
    assert_eq!(initial(&langs(&["fr", "en"]), None, &[]).language, "fr");
}

#[test]
fn french() {
    assert!(is_french("fr"));
    assert!(is_french("FR_ca"));
    assert!(!is_french("fra"));
    assert!(!is_french("en"));
}

/// The language of the texts without application: saved, then system, then English.
#[test]
fn texts_of_an_application_that_does_not_open() {
    let system = langs(&["fr-FR"]);
    assert_eq!(
        texts_without_app(Some("en"), &system),
        TextLanguage::English
    );
    assert_eq!(texts_without_app(Some("de"), &system), TextLanguage::French);
    assert_eq!(
        texts_without_app(None, &langs(&["de-DE", "fr-FR"])),
        TextLanguage::French
    );
    assert_eq!(
        texts_without_app(None, &langs(&["de-DE"])),
        TextLanguage::English
    );
}

/// Scenarios "Langue connue", "Langue régionale" and "Langue inconnue de la table".
#[test]
fn names() {
    assert_eq!(name("fr"), "Français");
    assert_eq!(name("en"), "English");
    assert_eq!(name("de"), "Deutsch");
    assert_eq!(name("es"), "Español");
    assert_eq!(name("it"), "Italiano");
    assert_eq!(name("en-GB"), "English (en-GB)");
    assert_eq!(name("eu"), "eu");
}
