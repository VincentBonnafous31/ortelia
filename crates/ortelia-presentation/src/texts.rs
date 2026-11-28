//! The texts of Ortelia itself: those the interface shows on its own, outside the labels of
//! `app.json` (titles and buttons of the dialogs, filter, status bar, menu, frames of the
//! warnings and errors).
//!
//! They are Fluent messages, in two catalogs included in the program at compile time,
//! `locales/fr.ftl` and `locales/en.ftl`: the equivalent in Java of a `ResourceBundle` per
//! language with `MessageFormat` patterns, and `ChoiceFormat` for the plurals. On the Rust side,
//! [`Message`] gives each message its identifier and typed parameters.
//!
//! The log never goes through the catalogs: it stays in English.

use std::borrow::Cow;

use fluent_bundle::{FluentArgs, FluentBundle, FluentResource};
use unic_langid::LanguageIdentifier;

use crate::language::is_french;

const FRENCH_FILE: &str = "locales/fr.ftl";
const ENGLISH_FILE: &str = "locales/en.ftl";
const FRENCH: &str = include_str!("../locales/fr.ftl");
const ENGLISH: &str = include_str!("../locales/en.ftl");

/// The language of the texts of Ortelia: French for a French current language (`fr`,
/// `fr-CA`…), English for any other.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextLanguage {
    French,
    English,
}

impl TextLanguage {
    /// The language of the texts for the language `lang` of an application.
    pub fn of(lang: &str) -> TextLanguage {
        if is_french(lang) {
            TextLanguage::French
        } else {
            TextLanguage::English
        }
    }
}

/// A text of Ortelia itself, with its parameters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Message<'a> {
    OpenFailed,
    SourcesFailed,
    Warnings,
    Quit,
    Continue,
    Close,
    /// The end of a list too long for a dialog: `… et 5 autres`.
    MoreLines {
        count: usize,
    },
    FilterHint,
    ClearFilter,
    /// The status bar: `⚠ 3 avertissements`.
    WarningCount {
        count: usize,
    },
    MenuView,
    MenuLanguage,
    MissingLabel {
        key: &'a str,
        lang: &'a str,
    },
    /// A line about a source: its identifier, then the detail written by the lower layers.
    SourceLine {
        source: &'a str,
        detail: &'a str,
    },
    /// The errors of a source that are not listed.
    MoreErrors {
        source: &'a str,
        count: usize,
    },
    /// The diagnostics of a source that are not listed.
    MoreDiagnostics {
        source: &'a str,
        count: usize,
    },
}

impl Message<'_> {
    /// The identifier of the message in the catalogs: the only place where they are written.
    fn id(&self) -> &'static str {
        // Exhaustive: a new variant does not compile until it has its identifier.
        match self {
            Message::OpenFailed => "dialog-open-failed",
            Message::SourcesFailed => "dialog-sources-failed",
            Message::Warnings => "dialog-warnings",
            Message::Quit => "button-quit",
            Message::Continue => "button-continue",
            Message::Close => "button-close",
            Message::MoreLines { .. } => "dialog-more",
            Message::FilterHint => "filter-hint",
            Message::ClearFilter => "filter-clear",
            Message::WarningCount { .. } => "status-warnings",
            Message::MenuView => "menu-view",
            Message::MenuLanguage => "menu-language",
            Message::MissingLabel { .. } => "missing-label",
            Message::SourceLine { .. } => "source-line",
            Message::MoreErrors { .. } => "source-more-errors",
            Message::MoreDiagnostics { .. } => "source-more-diagnostics",
        }
    }

    /// The parameters of the message, by name.
    fn args(&self) -> FluentArgs<'_> {
        let mut args = FluentArgs::new();
        match *self {
            Message::MoreLines { count } | Message::WarningCount { count } => {
                args.set("count", count);
            }
            Message::MissingLabel { key, lang } => {
                args.set("key", key);
                args.set("lang", lang);
            }
            Message::SourceLine { source, detail } => {
                args.set("source", source);
                args.set("detail", detail);
            }
            Message::MoreErrors { source, count } | Message::MoreDiagnostics { source, count } => {
                args.set("source", source);
                args.set("count", count);
            }
            Message::OpenFailed
            | Message::SourcesFailed
            | Message::Warnings
            | Message::Quit
            | Message::Continue
            | Message::Close
            | Message::FilterHint
            | Message::ClearFilter
            | Message::MenuView
            | Message::MenuLanguage => {}
        }
        args
    }
}

/// The two catalogs, parsed once per [`crate::AppState`].
//
// The non-concurrent `FluentBundle` keeps memos in a `RefCell` (like a `mutable` field in C++),
// so it is not `Sync`: fine for a state that no other thread sees.
pub struct Catalog {
    french: FluentBundle<FluentResource>,
    english: FluentBundle<FluentResource>,
}

impl std::fmt::Debug for Catalog {
    // `FluentBundle` has no `Debug`: the catalogs are not worth printing.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Catalog")
    }
}

impl Catalog {
    pub fn new() -> Catalog {
        Catalog {
            french: bundle("fr", FRENCH_FILE, FRENCH),
            english: bundle("en", ENGLISH_FILE, ENGLISH),
        }
    }

    /// The text of `message` in `language`. A message missing from the catalog shows its
    /// identifier; an error of resolution (a parameter missing) is logged, and the text that
    /// Fluent gives is shown anyway.
    pub fn text(&self, language: TextLanguage, message: &Message<'_>) -> String {
        match self.render(language, message) {
            Ok(text) => text,
            Err((text, errors)) => {
                tracing::warn!(id = message.id(), errors = ?errors, "message of Ortelia not resolved");
                text
            }
        }
    }

    /// The text of `message` in `language`, or, after an error, the text shown anyway and the
    /// errors.
    fn render(
        &self,
        language: TextLanguage,
        message: &Message<'_>,
    ) -> Result<String, (String, Vec<String>)> {
        let bundle = match language {
            TextLanguage::French => &self.french,
            TextLanguage::English => &self.english,
        };
        let id = message.id();
        let Some(pattern) = bundle.get_message(id).and_then(|m| m.value()) else {
            return Err((id.to_owned(), vec![format!("no message `{id}`")]));
        };
        let args = message.args();
        let mut errors = Vec::new();
        let text = Cow::into_owned(bundle.format_pattern(pattern, Some(&args), &mut errors));
        if errors.is_empty() {
            Ok(text)
        } else {
            Err((text, errors.iter().map(ToString::to_string).collect()))
        }
    }
}

/// The bundle of one catalog. A catalog that does not parse is a programming error, which the
/// tests catch.
fn bundle(lang: &str, file: &str, text: &str) -> FluentBundle<FluentResource> {
    let resource = FluentResource::try_new(text.to_owned())
        .unwrap_or_else(|(_, errors)| panic!("{file}: {errors:?}"));
    let lang: LanguageIdentifier = lang.parse().expect("a language identifier");
    let mut bundle = FluentBundle::new(vec![lang]);
    // Without the marks U+2068 and U+2069 around each parameter: the fonts of the interface do
    // not have them.
    bundle.set_use_isolating(false);
    bundle
        .add_resource(resource)
        .unwrap_or_else(|errors| panic!("{file}: {errors:?}"));
    bundle
}

#[cfg(test)]
mod tests;
