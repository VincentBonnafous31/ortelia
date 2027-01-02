//! Tests of the catalogs (specification `ui-texts`): complete, with the same parameters, every
//! message rendered without error nor invisible mark, and the plurals of each language.

use std::collections::{BTreeMap, BTreeSet};

use fluent_syntax::ast;

use ortelia_model::message::{MessageArg, UserMessage};

use super::*;

impl Message<'static> {
    /// An example of each variant. A variant missing here and in the files would escape the
    /// tests: `Message::id`, exhaustive, makes it visible at the review.
    fn samples() -> Vec<Message<'static>> {
        let mut samples = vec![
            Message::OpenFailed,
            Message::SourcesFailed,
            Message::Warnings,
            Message::Quit,
            Message::Continue,
            Message::Close,
            Message::MoreLines { count: 5 },
            Message::FilterHint,
            Message::ClearFilter,
            Message::ClearFilters,
            Message::PreparedFilter,
            Message::AllRows,
            Message::FilterColumn,
            Message::SearchValues,
            Message::AllValues,
            Message::MixedUnits,
            Message::BoundFrom,
            Message::BoundTo,
            Message::ResetColumns,
            Message::ChartName {
                value: "Valeur (°C)",
                period: "31/12/2026",
                count: 3,
            },
            Message::WarningCount { count: 3 },
            Message::PreviewModelErrors { count: 2 },
            Message::PreviewSourceModified {
                source: "personnes",
            },
            Message::PreviewLost { count: 9 },
            Message::PreviewStale,
            Message::PreviewLeftBehind,
            Message::ArrangeView { id: "personnes" },
            Message::ArrangeSplit { id: "principal" },
            Message::ArrangeTabs { id: "fiches" },
            Message::ArrangeInTab,
            Message::ArrangeInTabs,
            Message::ArrangeTabLeft,
            Message::ArrangeTabRight,
            Message::NewTabsPrefix,
            Message::NewWindowPrefix,
            Message::RemoveViewText { view: "personnes" },
            Message::ArrangeWindow,
            Message::ArrangeOtherWindow { title: "Fiches" },
            Message::ArrangeWindows,
            Message::ArrangeAddWindow,
            Message::ArrangeMoveTo,
            Message::ArrangeMainWindow,
            Message::ArrangeNewWindow,
            Message::ArrangeAdd,
            Message::ArrangeRight,
            Message::ArrangeLeft,
            Message::ArrangeAbove,
            Message::ArrangeBelow,
            Message::ArrangeConfigure,
            Message::ArrangeSideBySide,
            Message::ArrangeStacked,
            Message::ArrangeReverse,
            Message::ArrangeEqualize,
            Message::ArrangeKeepSize,
            Message::ArrangeBusy,
            Message::NewViewPrefix,
            Message::NewSplitPrefix,
            Message::SaveModel,
            Message::SaveModelText,
            Message::SaveBoth,
            Message::SaveModelOnly,
            Message::SaveData,
            Message::SaveDataText,
            Message::InvalidConfiguration,
            Message::InvalidConfigurationText,
            Message::SaveAnyway,
            Message::Repair,
            Message::ModelToFix,
            Message::FormFirst,
            Message::ValidationErrors { count: 2 },
            Message::ValidationWarnings { count: 2 },
            Message::ValidationInfos { count: 2 },
            Message::ValidationTitle,
            Message::ValidationLine {
                severity: "error",
                object: "Dupont",
                feature: "Nom",
                message: "valeur obligatoire absente",
            },
            Message::ValidationLineObject {
                severity: "warning",
                object: "Dupont",
                message: "prénom conseillé",
            },
            Message::ValidationBannerLine {
                feature: "Nom",
                message: "valeur obligatoire absente",
            },
            Message::MenuFile,
            Message::MenuView,
            Message::MenuLanguage,
            Message::QuantityName { name: "distance" },
            Message::UnitOfModel,
            Message::UnitDefault,
            Message::UnitList,
            Message::Save,
            Message::NewSourceAction,
            Message::OpenSourceAction,
            Message::ReloadSourceAction,
            Message::ToggleDesignAction,
            Message::DesignTitle { title: "Annuaire" },
            Message::SaveSourceAsAction,
            Message::SaveSourceFirst,
            Message::SaveSourceFirstText { source: "Modèle" },
            Message::SourceOpenFailed,
            Message::FilesOf { extension: "JSON" },
            Message::ExportAction { format: "CSV" },
            Message::SourceFileMissing {
                file: "/tmp/autre.model.json",
                source: "modele",
            },
            Message::DontSave,
            Message::SaveFailed,
            Message::UnsavedChanges,
            Message::UnsavedChangesText,
            Message::UnappliedChanges,
            Message::UnappliedChangesText,
            Message::ContentChanged,
            Message::ContentChangedText,
            Message::Apply,
            Message::Cancel,
            Message::Discard,
            Message::ContentClass,
            Message::ContentAdd,
            Message::ContentRemove,
            Message::ContentMoveUp,
            Message::ContentMoveDown,
            Message::ContentEnter,
            Message::ContentLeave,
            Message::MenuBarDefault,
            Message::MenuBarDefaultTip,
            Message::SelectNode,
            Message::SelectRowForm,
            Message::SelectObject,
            Message::NoOtherSetting,
            Message::ChooserChoose,
            Message::ChooserCancel,
            Message::ChooserOpen,
            Message::CreatorCreate,
            Message::ImageImport,
            Message::ImageEdit,
            Message::ImageNone,
            Message::ImageTabFolder,
            Message::ImageTabLibrary,
            Message::ImageTheme,
            Message::ImageAllThemes,
            Message::ImageColor,
            Message::ImageColorInvalid,
            Message::ImageBackground,
            Message::ImageBackgroundNone,
            Message::ImageBackgroundSquare,
            Message::ImageBackgroundDisc,
            Message::ImageNoIcon,
            Message::ImageCredits,
            Message::ImageWriteFailed {
                file: "usine.svg",
                error: "x",
            },
            Message::SvgFiles,
            Message::ImageImportFailed {
                file: "photo.svg",
                error: "illisible",
            },
            Message::ImageOpenFailed {
                file: "photo.svg",
                error: "illisible",
            },
            Message::SyncLabelsAction,
            Message::SyncLabels,
            Message::SyncApply,
            Message::SyncLabelsUpToDate,
            Message::SyncLabelsMissing { count: 2 },
            Message::SyncLabelsStray { count: 2 },
            Message::SyncLabelsUnused { count: 2 },
            Message::SyncPresentationsAction,
            Message::SyncPresentations,
            Message::SyncPresentationsUpToDate,
            Message::SyncPresentationsMissing { count: 2 },
            Message::SyncPresentationsStray { count: 2 },
            Message::SyncPresentationsAmbiguous { count: 2 },
            Message::ImportModelAction,
            Message::Calendar,
            Message::PreviousMonth,
            Message::NextMonth,
            Message::CalendarMonth,
            Message::CalendarYear,
            Message::ColorName { id: "blue" },
            Message::ColorLight { name: "bleu" },
            Message::ColorDark { name: "bleu" },
            Message::ColorOpen,
            Message::ColorShade,
            Message::ColorHue,
            Message::ColorOther,
            Message::ColorNone,
            Message::NoValue,
            Message::ValueTrue,
            Message::ValueFalse,
            Message::OperatorAmong,
            Message::TreeExpand,
            Message::TreeCollapse,
            Message::FollowSelection,
            Message::ExpandAll,
            Message::CollapseAll,
            Message::ProblemsSeverity,
            Message::ProblemsText,
            Message::ProblemsObject,
            Message::ProblemsFeature,
            Message::ProblemsLocation,
            Message::ProblemsError,
            Message::ProblemsWarning,
            Message::ProblemsInfo,
            Message::UnresolvedLink {
                identifier: "Personne",
            },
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
            Message::DeleteTitle,
            Message::DeleteButton,
            Message::DeleteOne { label: "Dupont" },
            Message::DeleteOneWithContent { label: "Annuaire" },
            Message::DeleteMany { count: 3 },
            Message::DeleteManyWithContent { count: 2 },
            Message::DeleteReferrers,
            Message::DeleteLabels { count: 2 },
            Message::DeletePresentations { count: 2 },
            Message::DeleteReferrer {
                label: "Référence personnes : Personne",
                feature: "Type",
            },
            Message::DeleteReferrerReadOnly {
                label: "a",
                feature: "Utilise",
            },
            Message::DeleteClearButton,
            Message::DeleteKeepButton,
            Message::KeyCtrl,
            Message::KeyShift,
            Message::KeyAlt,
            Message::KeyDelete,
            Message::KeyInsert,
        ];
        samples.extend(ViewText::samples().into_iter().map(Message::View));
        samples.extend(ImportText::samples().into_iter().map(Message::Import));
        samples
    }
}

/// The messages of a catalog, with the names of their parameters.
pub(crate) fn messages(text: &str) -> BTreeMap<String, BTreeSet<String>> {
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

/// The messages of all the files of a catalog, with the names of their parameters.
fn catalog_messages(files: &[CatalogFile]) -> BTreeMap<String, BTreeSet<String>> {
    files.iter().flat_map(|file| messages(file.text)).collect()
}

/// The messages that are in two files of a catalog, each with its two files.
fn duplicates(files: &[CatalogFile]) -> Vec<String> {
    let mut seen: BTreeMap<String, &str> = BTreeMap::new();
    let mut found = Vec::new();
    for file in files {
        for id in messages(file.text).into_keys() {
            match seen.get(&id) {
                Some(first) => found.push(format!("`{id}` is in {first} and {}", file.path)),
                None => {
                    seen.insert(id, file.path);
                }
            }
        }
    }
    found
}

/// The catalogs of the two languages, named by their folder.
const FRENCH_NAME: &str = "locales/fr";
const ENGLISH_NAME: &str = "locales/en";

/// The differences between two catalogs, each named by its folder: the messages of one missing
/// from the other, and the messages whose parameters differ.
fn differences(
    first: (&str, &BTreeMap<String, BTreeSet<String>>),
    second: (&str, &BTreeMap<String, BTreeSet<String>>),
) -> Vec<String> {
    let (first_file, first) = first;
    let (second_file, second) = second;
    let mut found = Vec::new();
    for (id, params) in first {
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
    let french = catalog_messages(&FRENCH);
    let english = catalog_messages(&ENGLISH);
    let found = differences((FRENCH_NAME, &french), (ENGLISH_NAME, &english));
    assert!(found.is_empty(), "{found:#?}");
}

/// Scenario "Message absent d'un catalogue": the difference names the message and the English
/// catalog.
#[test]
fn message_missing_from_a_catalog() {
    let english = catalog_messages(&ENGLISH);
    let mut french = catalog_messages(&FRENCH);
    french.insert("only-french".to_owned(), BTreeSet::new());
    let found = differences((FRENCH_NAME, &french), (ENGLISH_NAME, &english));
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        found[0].contains("only-french") && found[0].contains(ENGLISH_NAME),
        "{found:?}"
    );
    // A parameter of one catalog only.
    let french = catalog_messages(&FRENCH);
    let mut english = english;
    english
        .get_mut("filter-hint")
        .expect("filter-hint")
        .insert("x".to_owned());
    let found = differences((FRENCH_NAME, &french), (ENGLISH_NAME, &english));
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].contains("filter-hint"), "{found:?}");
}

/// A message is in one file only of its catalog (the bundle would refuse it).
#[test]
fn no_message_in_two_files() {
    for files in [&FRENCH, &ENGLISH] {
        let found = duplicates(files);
        assert!(found.is_empty(), "{found:#?}");
    }
    let files = [
        CatalogFile {
            path: "a.ftl",
            text: "twice = A\n",
        },
        CatalogFile {
            path: "b.ftl",
            text: "twice = B\n",
        },
    ];
    let found = duplicates(&files);
    assert_eq!(found, ["`twice` is in a.ftl and b.ftl"]);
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
    // The texts of Ortelia are in the first file, `ui`.
    let in_files: BTreeSet<String> = messages(FRENCH[0].text).into_keys().collect();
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
    assert_eq!(
        text(TextLanguage::French, 1),
        "⚠ 1 avertissement de configuration"
    );
    assert_eq!(
        text(TextLanguage::French, 0),
        "⚠ 0 avertissement de configuration"
    );
    assert_eq!(
        text(TextLanguage::French, 3),
        "⚠ 3 avertissements de configuration"
    );
    assert_eq!(text(TextLanguage::English, 1), "⚠ 1 configuration warning");
    assert_eq!(text(TextLanguage::English, 0), "⚠ 0 configuration warnings");
    assert_eq!(text(TextLanguage::English, 3), "⚠ 3 configuration warnings");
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

/// Catalogs of test messages, for the rendering of the messages of the lower layers.
fn test_catalog() -> Catalog {
    let french = [CatalogFile {
        path: "test/fr.ftl",
        text: "test-text = classe `{ $class }`\n\
               test-count = { $count ->\n    [one] { $count } enfant\n   *[other] { $count } enfants\n}\n\
               test-list = clés permises : { $expected }\n\
               test-outer = fichier `{ $file }` : { $detail }\n\
               test-param = { $missing }\n",
    }];
    let english = [CatalogFile {
        path: "test/en.ftl",
        text: "test-text = class `{ $class }`\n\
               test-count = { $count ->\n    [one] { $count } child\n   *[other] { $count } children\n}\n\
               test-list = allowed keys: { $expected }\n\
               test-outer = file `{ $file }`: { $detail }\n\
               test-param = { $missing }\n",
    }];
    Catalog::of_files(&french, &english)
}

/// A text, a number with its plural, a list, and a nested message, in both languages.
#[test]
fn user_text_of_each_parameter() {
    let catalog = test_catalog();
    let fr = |message: &UserMessage| catalog.user_text(TextLanguage::French, message);
    let en = |message: &UserMessage| catalog.user_text(TextLanguage::English, message);
    let text = UserMessage::new("test-text").text("class", "Personne");
    assert_eq!(fr(&text), "classe `Personne`");
    assert_eq!(en(&text), "class `Personne`");
    for (count, french, english) in [(1, "1 enfant", "1 child"), (2, "2 enfants", "2 children")] {
        let message = UserMessage::new("test-count").count("count", count);
        assert_eq!(fr(&message), french);
        assert_eq!(en(&message), english);
    }
    let list = UserMessage::new("test-list").list("expected", &["model", "sources"]);
    assert_eq!(fr(&list), "clés permises : `model`, `sources`");
    let outer = UserMessage::new("test-outer")
        .text("file", "app.json")
        .message("detail", text);
    assert_eq!(fr(&outer), "fichier `app.json` : classe `Personne`");
    assert_eq!(en(&outer), "file `app.json`: class `Personne`");
}

/// A message or a parameter not found: an error, the identifier or Fluent's text shown.
#[test]
fn user_text_not_found() {
    let catalog = test_catalog();
    let unknown = UserMessage::new("test-unknown");
    let (text, errors) = catalog
        .render_user(TextLanguage::French, &unknown)
        .expect_err("an unknown message");
    assert_eq!(text, "test-unknown");
    assert!(errors[0].contains("test-unknown"), "{errors:?}");
    let missing = UserMessage::new("test-param");
    let (_, errors) = catalog
        .render_user(TextLanguage::English, &missing)
        .expect_err("a missing parameter");
    assert!(errors[0].contains("missing"), "{errors:?}");
    // An error of a nested message is an error of the message.
    let outer = UserMessage::new("test-outer")
        .text("file", "app.json")
        .message("detail", UserMessage::new("test-unknown"));
    let (text, _) = catalog
        .render_user(TextLanguage::French, &outer)
        .expect_err("a nested message unknown");
    assert_eq!(text, "fichier `app.json` : test-unknown");
}

/// The examples of the messages of the lower layers: one of each error, warning and diagnostic
/// that can be shown (specification `error-messages`).
fn lower_samples() -> Vec<UserMessage> {
    let mut samples = ortelia_model::message::samples();
    samples.extend(ortelia_config::message_samples());
    samples.extend(ortelia_service::message_samples());
    samples.extend(crate::label_sync::message_samples());
    samples
}

/// `message` and the messages nested in it, at any depth.
fn with_nested(message: &UserMessage) -> Vec<&UserMessage> {
    let mut all = vec![message];
    for (_, arg) in &message.args {
        if let MessageArg::Message(inner) = arg {
            all.extend(with_nested(inner));
        }
    }
    all
}

/// The problems of coverage of the messages of the lower layers: an example whose message is
/// not in a catalog, or whose parameters are not exactly those of the message; a message of the
/// files of the lower layers (`lower_ids`) that no example uses.
fn coverage(
    samples: &[UserMessage],
    catalogs: &[(&str, &BTreeMap<String, BTreeSet<String>>)],
    lower_ids: &BTreeSet<String>,
) -> Vec<String> {
    let mut found = Vec::new();
    let mut used = BTreeSet::new();
    for message in samples.iter().flat_map(with_nested) {
        used.insert(message.id);
        let params: BTreeSet<String> = message
            .args
            .iter()
            .map(|(name, _)| (*name).to_owned())
            .collect();
        for (name, catalog) in catalogs {
            match catalog.get(message.id) {
                None => found.push(format!("`{}` is not in {name}", message.id)),
                Some(in_catalog) => {
                    for param in params.symmetric_difference(in_catalog) {
                        found.push(format!(
                            "`{}` in {name}: parameter `{param}` not in both the example and the message",
                            message.id
                        ));
                    }
                }
            }
        }
    }
    for id in lower_ids.iter().filter(|id| !used.contains(id.as_str())) {
        found.push(format!("`{id}` is used by no example"));
    }
    found
}

/// The identifiers of the files of the lower layers (all but `ui`) of a catalog.
fn lower_ids(files: &[CatalogFile]) -> BTreeSet<String> {
    catalog_messages(&files[1..]).into_keys().collect()
}

/// Requirement "Chaque variante couverte par les deux catalogues": every example has its
/// message in both catalogs, with exactly its parameters; every message of the lower layers
/// has an example.
#[test]
fn messages_of_the_lower_layers_are_covered() {
    let french = catalog_messages(&FRENCH);
    let english = catalog_messages(&ENGLISH);
    let found = coverage(
        &lower_samples(),
        &[(FRENCH_NAME, &french), (ENGLISH_NAME, &english)],
        &lower_ids(&FRENCH),
    );
    assert!(found.is_empty(), "{found:#?}");
}

/// Every example renders without error in both languages, without the marks U+2068 and
/// U+2069.
#[test]
fn lower_samples_render_without_error() {
    let catalog = Catalog::new();
    for language in [TextLanguage::French, TextLanguage::English] {
        for message in lower_samples() {
            let text = catalog
                .render_user(language, &message)
                .unwrap_or_else(|e| panic!("{} in {language:?}: {e:?}", message.id));
            assert!(
                !text.contains(['\u{2068}', '\u{2069}']),
                "{}: {text:?}",
                message.id
            );
        }
    }
}

/// Scenarios "Message absent pour un genre d'erreur", "Message sans exemple" and "Paramètre
/// oublié", on test catalogs and examples.
#[test]
fn coverage_problems_are_found() {
    let catalog = |entries: &[(&str, &[&str])]| -> BTreeMap<String, BTreeSet<String>> {
        entries
            .iter()
            .map(|(id, params)| {
                let params = params.iter().map(|p| (*p).to_owned()).collect();
                ((*id).to_owned(), params)
            })
            .collect()
    };
    let ids =
        |list: &[&str]| -> BTreeSet<String> { list.iter().map(|id| (*id).to_owned()).collect() };
    let sample = UserMessage::new("config-test")
        .text("class", "Personne")
        .text("path", "nom");

    // The message in the English catalog only.
    let english = catalog(&[("config-test", &["class", "path"])]);
    let french = catalog(&[]);
    let found = coverage(
        std::slice::from_ref(&sample),
        &[(FRENCH_NAME, &french), (ENGLISH_NAME, &english)],
        &ids(&["config-test"]),
    );
    assert_eq!(found, ["`config-test` is not in locales/fr"]);

    // A message of both catalogs without example.
    let both = catalog(&[("config-test", &["class", "path"]), ("config-other", &[])]);
    let found = coverage(
        std::slice::from_ref(&sample),
        &[(FRENCH_NAME, &both), (ENGLISH_NAME, &both)],
        &ids(&["config-test", "config-other"]),
    );
    assert_eq!(found, ["`config-other` is used by no example"]);

    // The French message without the parameter `path`.
    let french = catalog(&[("config-test", &["class"])]);
    let english = catalog(&[("config-test", &["class", "path"])]);
    let found = coverage(
        std::slice::from_ref(&sample),
        &[(FRENCH_NAME, &french), (ENGLISH_NAME, &english)],
        &ids(&["config-test"]),
    );
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        found[0].contains("config-test")
            && found[0].contains(FRENCH_NAME)
            && found[0].contains("`path`"),
        "{found:?}"
    );
}

/// Scenarios "Barre d'état en français et en anglais" and "Une erreur" (`ui-texts`), at the
/// level of the catalog, with the lines of the dialog and of the banner.
#[test]
fn texts_of_the_validation() {
    let catalog = Catalog::new();
    let count = |language, count| catalog.text(language, &Message::ValidationErrors { count });
    assert_eq!(count(TextLanguage::French, 1), "✖ 1 erreur");
    assert_eq!(count(TextLanguage::French, 2), "✖ 2 erreurs");
    assert_eq!(count(TextLanguage::English, 1), "✖ 1 error");
    assert_eq!(count(TextLanguage::English, 2), "✖ 2 errors");
    let line = |severity| Message::ValidationLine {
        severity,
        object: "Dupont",
        feature: "Nom",
        message: "m",
    };
    assert_eq!(
        catalog.text(TextLanguage::French, &line("error")),
        "✖ Dupont — Nom : m"
    );
    assert_eq!(
        catalog.text(TextLanguage::English, &line("warning")),
        "⚠ Dupont — Nom: m"
    );
    assert_eq!(
        catalog.text(TextLanguage::French, &line("info")),
        "ℹ Dupont — Nom : m"
    );
    // Scenario "Ligne d'un problème sans propriété".
    let object_line = Message::ValidationLineObject {
        severity: "warning",
        object: "Dupont",
        message: "m",
    };
    assert_eq!(
        catalog.text(TextLanguage::English, &object_line),
        "⚠ Dupont: m"
    );
    assert_eq!(
        catalog.text(TextLanguage::French, &object_line),
        "⚠ Dupont : m"
    );
    // Scenario "Titre de la boîte en anglais".
    assert_eq!(
        catalog.text(TextLanguage::English, &Message::ValidationTitle),
        "Validation problems"
    );
    assert_eq!(
        catalog.text(TextLanguage::French, &Message::ValidationTitle),
        "Problèmes de validation"
    );
    let banner = Message::ValidationBannerLine {
        feature: "Nom",
        message: "m",
    };
    assert_eq!(catalog.text(TextLanguage::French, &banner), "Nom : m");
    assert_eq!(catalog.text(TextLanguage::English, &banner), "Nom: m");
}

/// A decimal bound of the model takes the decimal separator of the language.
#[test]
fn decimal_bound_in_each_language() {
    let catalog = Catalog::new();
    let message = UserMessage::new("validation-min").decimal("min", 0.5);
    assert_eq!(
        catalog.user_text(TextLanguage::French, &message),
        "la valeur est inférieure au minimum 0,5"
    );
    assert_eq!(
        catalog.user_text(TextLanguage::English, &message),
        "value below the minimum 0.5"
    );
}
