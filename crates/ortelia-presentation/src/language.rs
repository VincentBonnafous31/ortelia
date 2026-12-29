//! The current language of the application: the language at the opening (saved choice of the
//! user, languages of the system, first of `languages`), the matching of the codes of
//! languages, and the name of each language.
//!
//! The presentation never reads the languages of the system: the program `ortelia` reads them
//! and gives them, so that the tests do not depend on the computer that runs them.

use crate::texts::TextLanguage;

/// A code of language compared without case, with `_` as `-`: `fr_CA` and `fr-ca` are equal.
fn normalized(code: &str) -> String {
    code.to_lowercase().replace('_', "-")
}

/// The language alone: the part before the first `-` or `_`, in lower case (`fr-CA` gives
/// `fr`).
fn base(code: &str) -> String {
    let end = code.find(['-', '_']).unwrap_or(code.len());
    code[..end].to_lowercase()
}

/// The language of `languages` that `candidate` comes close to: the same code first, else the
/// same language alone, the first of `languages` that fits. Case and separator do not count.
pub fn closest<'a>(languages: &'a [String], candidate: &str) -> Option<&'a str> {
    exact(languages, candidate).or_else(|| {
        let wanted = base(candidate);
        languages
            .iter()
            .find(|lang| base(lang) == wanted)
            .map(String::as_str)
    })
}

/// The language of `languages` with the same code as `candidate`, case and separator aside.
fn exact<'a>(languages: &'a [String], candidate: &str) -> Option<&'a str> {
    let wanted = normalized(candidate);
    languages
        .iter()
        .find(|lang| normalized(lang) == wanted)
        .map(String::as_str)
}

/// The language at the opening, and whether it is the choice of the user.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Initial {
    pub language: String,
    /// `true` if it is the saved choice: then it stays the choice of the user, and the session
    /// state keeps it.
    pub chosen: bool,
}

/// The language at the opening: the saved choice if `languages` has it (the whole code only:
/// it was written from `languages`), else the first system language that comes close to one of
/// `languages`, else the first of `languages`. `languages` is not empty (checked by
/// `ortelia-config`).
pub fn initial(languages: &[String], saved: Option<&str>, system: &[String]) -> Initial {
    if let Some(language) = saved.and_then(|saved| exact(languages, saved)) {
        return Initial {
            language: language.to_owned(),
            chosen: true,
        };
    }
    let language = system
        .iter()
        .find_map(|candidate| closest(languages, candidate))
        .or_else(|| languages.first().map(String::as_str))
        .unwrap_or_default();
    Initial {
        language: language.to_owned(),
        chosen: false,
    }
}

impl Initial {
    /// `language`, which the user did not choose.
    pub(crate) fn proposed(language: String) -> Initial {
        Initial {
            language,
            chosen: false,
        }
    }
}

/// The language of an application that does not declare any yet: the language alone of the first
/// of `saved` then `system` that is one (`C` is not), else English.
pub(crate) fn of_new_application(saved: Option<&str>, system: &[String]) -> String {
    (saved.into_iter())
        .chain(system.iter().map(String::as_str))
        .map(base)
        .find(|lang| matches!(lang.len(), 2 | 3) && lang.bytes().all(|b| b.is_ascii_alphabetic()))
        .unwrap_or_else(|| "en".into())
        .to_string()
}

/// `true` if the language alone of `lang` is `fr`: the conventions of the values and the texts
/// of Ortelia are then French.
pub fn is_french(lang: &str) -> bool {
    base(lang) == "fr"
}

/// The language of the texts of Ortelia without application (the opening failed, so no
/// `languages`): the first, among the saved language then the languages of the system, that
/// Ortelia has texts for (French or English), else English.
pub fn texts_without_app(saved: Option<&str>, system: &[String]) -> TextLanguage {
    // The languages of the catalogs, matched by the same rule as the languages of `app.json`.
    let catalogs = ["fr".to_owned(), "en".to_owned()];
    saved
        .into_iter()
        .chain(system.iter().map(String::as_str))
        .find_map(|lang| closest(&catalogs, lang))
        .map_or(TextLanguage::English, TextLanguage::of)
}

/// The name of each language in that language itself, by language alone.
const NAMES: &[(&str, &str)] = &[
    ("de", "Deutsch"),
    ("en", "English"),
    ("es", "Español"),
    ("fr", "Français"),
    ("it", "Italiano"),
    ("nl", "Nederlands"),
    ("pt", "Português"),
];

/// The name of the language `code`, in that language itself, whatever the current language:
/// `Français`; `English (en-GB)` for a code with a region; the code itself for a language
/// that the table does not know.
pub fn name(code: &str) -> String {
    let alone = base(code);
    match NAMES.iter().find(|(lang, _)| *lang == alone) {
        None => code.to_owned(),
        Some((_, name)) if code.len() == alone.len() => (*name).to_owned(),
        Some((_, name)) => format!("{name} ({code})"),
    }
}

#[cfg(test)]
mod tests;
