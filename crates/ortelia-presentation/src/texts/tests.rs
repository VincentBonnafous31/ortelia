//! Tests of the catalogs (specification `ui-texts`): complete, with the same parameters, every
//! message rendered without error nor invisible mark, and the plurals of each language.

use std::collections::{BTreeMap, BTreeSet};

use fluent_syntax::ast;

use super::*;

impl Message<'static> {
    /// An example of each variant. A variant missing here and in the files would escape the
    /// tests: `Message::id`, exhaustive, makes it visible at the review.
    fn samples() -> Vec<Message<'static>> {
        vec![
            Message::OpenFailed,
            Message::SourcesFailed,
            Message::Warnings,
            Message::Quit,
            Message::Continue,
            Message::Close,
            Message::MoreLines { count: 5 },
            Message::FilterHint,
            Message::ClearFilter,
            Message::WarningCount { count: 3 },
            Message::MenuView,
            Message::MenuLanguage,
            Message::MissingLabel {
                key: "Personne.nom",
                lang: "fr",
            },
            Message::SourceLine {
                source: "personnes",
                detail: "line 1",
            },
            Message::MoreErrors {
                source: "personnes",
                count: 5,
            },
            Message::MoreDiagnostics {
                source: "personnes",
                count: 5,
            },
        ]
    }
}

/// The messages of a catalog, with the names of their parameters.
fn messages(text: &str) -> BTreeMap<String, BTreeSet<String>> {
    let resource = FluentResource::try_new(text.to_owned()).expect("a valid catalog");
    resource
        .entries()
        .filter_map(|entry| match entry {
            ast::Entry::Message(message) => {
                let mut params = BTreeSet::new();
                if let Some(pattern) = &message.value {
                    pattern_params(pattern, &mut params);
                }
                Some((message.id.name.to_owned(), params))
            }
            _ => None,
        })
        .collect()
}

/// The variables (`$name`) of a pattern, in its selectors and variants too.
fn pattern_params(pattern: &ast::Pattern<&str>, params: &mut BTreeSet<String>) {
    for element in &pattern.elements {
        if let ast::PatternElement::Placeable { expression } = element {
            expression_params(expression, params);
        }
    }
}

fn expression_params(expression: &ast::Expression<&str>, params: &mut BTreeSet<String>) {
    match expression {
        ast::Expression::Select { selector, variants } => {
            inline_params(selector, params);
            for variant in variants {
                pattern_params(&variant.value, params);
            }
        }
        ast::Expression::Inline(inline) => inline_params(inline, params),
    }
}

fn inline_params(inline: &ast::InlineExpression<&str>, params: &mut BTreeSet<String>) {
    match inline {
        ast::InlineExpression::VariableReference { id } => {
            params.insert(id.name.to_owned());
        }
        ast::InlineExpression::Placeable { expression } => expression_params(expression, params),
        // The catalogs use neither functions nor references to other messages.
        _ => {}
    }
}

/// The differences between two catalogs, each named by its file: the messages of one missing
/// from the other, and the messages whose parameters differ.
fn differences(first: (&str, &str), second: (&str, &str)) -> Vec<String> {
    let (first_file, first) = (first.0, messages(first.1));
    let (second_file, second) = (second.0, messages(second.1));
    let mut found = Vec::new();
    for (id, params) in &first {
        match second.get(id) {
            None => found.push(format!("`{id}` of {first_file} is not in {second_file}")),
            Some(other) if other != params => found.push(format!(
                "`{id}`: parameters {params:?} in {first_file}, {other:?} in {second_file}"
            )),
            Some(_) => {}
        }
    }
    for id in second.keys().filter(|id| !first.contains_key(*id)) {
        found.push(format!("`{id}` of {second_file} is not in {first_file}"));
    }
    found
}

/// Scenario "Catalogues complets", test 1: the same messages, with the same parameters.
#[test]
fn catalogs_have_the_same_messages() {
    let found = differences((FRENCH_FILE, FRENCH), (ENGLISH_FILE, ENGLISH));
    assert!(found.is_empty(), "{found:#?}");
}

/// Scenario "Message absent d'un catalogue": the difference names the message and the English
/// catalog.
#[test]
fn message_missing_from_a_catalog() {
    let french = format!("{FRENCH}\nonly-french = Seulement en français\n");
    let found = differences((FRENCH_FILE, &french), (ENGLISH_FILE, ENGLISH));
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        found[0].contains("only-french") && found[0].contains(ENGLISH_FILE),
        "{found:?}"
    );
    // A parameter of one catalog only.
    let english = ENGLISH.replace("filter-hint = Filter", "filter-hint = Filter { $x }");
    let found = differences((FRENCH_FILE, FRENCH), (ENGLISH_FILE, &english));
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].contains("filter-hint"), "{found:?}");
}

/// Test 2: every example renders without error in both languages, without the marks U+2068
/// and U+2069.
#[test]
fn samples_render_without_error() {
    let catalog = Catalog::new();
    for language in [TextLanguage::French, TextLanguage::English] {
        for message in Message::samples() {
            let text = catalog
                .render(language, &message)
                .unwrap_or_else(|e| panic!("{message:?} in {language:?}: {e:?}"));
            assert!(
                !text.contains(['\u{2068}', '\u{2069}']),
                "{message:?}: {text:?}"
            );
            assert!(!text.is_empty(), "{message:?}");
        }
    }
}

/// Test 3: the examples cite exactly the messages of the files, each once: a message of the
/// files that nothing uses is cited.
#[test]
fn every_message_is_used() {
    let samples: Vec<&str> = Message::samples().iter().map(Message::id).collect();
    let unique: BTreeSet<&str> = samples.iter().copied().collect();
    assert_eq!(samples.len(), unique.len(), "an example twice: {samples:?}");
    let in_files: BTreeSet<String> = messages(FRENCH).into_keys().collect();
    let unused: Vec<&String> = in_files
        .iter()
        .filter(|id| !unique.contains(id.as_str()))
        .collect();
    assert!(unused.is_empty(), "unused messages: {unused:?}");
    let unknown: Vec<&&str> = unique
        .iter()
        .filter(|id| !in_files.contains(**id))
        .collect();
    assert!(unknown.is_empty(), "not in the catalogs: {unknown:?}");
}

/// Scenarios "Un avertissement", "Plusieurs avertissements" and "Paramètre rendu", at the
/// level of the catalog: the singular for 1 (and 0 in French), nothing but the text.
#[test]
fn plurals_of_the_status_bar() {
    let catalog = Catalog::new();
    let text = |language, count| catalog.text(language, &Message::WarningCount { count });
    assert_eq!(text(TextLanguage::French, 1), "⚠ 1 avertissement");
    assert_eq!(text(TextLanguage::French, 0), "⚠ 0 avertissement");
    assert_eq!(text(TextLanguage::French, 3), "⚠ 3 avertissements");
    assert_eq!(text(TextLanguage::English, 1), "⚠ 1 warning");
    assert_eq!(text(TextLanguage::English, 0), "⚠ 0 warnings");
    assert_eq!(text(TextLanguage::English, 3), "⚠ 3 warnings");
}

/// Scenario "Suite d'une liste", at the level of the catalog.
#[test]
fn plurals_of_the_end_of_a_list() {
    let catalog = Catalog::new();
    let text = |language, count| catalog.text(language, &Message::MoreLines { count });
    assert_eq!(text(TextLanguage::French, 1), "… et 1 autre");
    assert_eq!(text(TextLanguage::French, 5), "… et 5 autres");
    assert_eq!(text(TextLanguage::English, 1), "… and 1 more");
    assert_eq!(text(TextLanguage::English, 5), "… and 5 more");
}

/// The frames of the warnings and errors (scenarios "Libellé manquant" and "Erreurs
/// nombreuses d'une source", at the level of the catalog).
#[test]
fn frames() {
    let catalog = Catalog::new();
    let missing = |language, lang| {
        catalog.text(
            language,
            &Message::MissingLabel {
                key: "Personne.prenom",
                lang,
            },
        )
    };
    assert_eq!(
        missing(TextLanguage::French, "fr"),
        "libellé manquant : `Personne.prenom` (fr)"
    );
    assert_eq!(
        missing(TextLanguage::English, "en"),
        "missing label: `Personne.prenom` (en)"
    );
    let more = |language, count| {
        catalog.text(
            language,
            &Message::MoreErrors {
                source: "personnes",
                count,
            },
        )
    };
    assert_eq!(
        more(TextLanguage::French, 5),
        "source `personnes` : 5 autres erreurs"
    );
    assert_eq!(
        more(TextLanguage::English, 5),
        "source `personnes`: 5 more errors"
    );
    assert_eq!(
        more(TextLanguage::English, 1),
        "source `personnes`: 1 more error"
    );
}

/// The language of the texts: French for a French language, whatever the region and the case;
/// English for any other.
#[test]
fn text_language_of_a_language() {
    for lang in ["fr", "fr-CA", "FR_be", "fr-FR"] {
        assert_eq!(TextLanguage::of(lang), TextLanguage::French, "{lang}");
    }
    for lang in ["en", "de", "en-GB", "fra", "C", ""] {
        assert_eq!(TextLanguage::of(lang), TextLanguage::English, "{lang}");
    }
}
