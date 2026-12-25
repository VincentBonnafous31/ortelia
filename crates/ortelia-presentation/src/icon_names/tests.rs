//! Tests of the names of the library of icons (specification `icon-library`): complete in both
//! languages, distinct, and the files they give.

use std::collections::BTreeSet;

use super::*;
use crate::texts::tests::messages;

const LANGUAGES: [(TextLanguage, CatalogFile); 2] = [
    (TextLanguage::French, FRENCH),
    (TextLanguage::English, ENGLISH),
];

fn named<'n>(names: &'n IconNames, id: &str) -> &'n IconName {
    let mut icons = names.icons.iter();
    icons.find(|icon| icon.icon.id == id).expect("an icon")
}

/// Scenario « Icône sans nom »: a name for each colour, theme and icon, and no other name.
#[test]
fn every_name_is_used() {
    let library = library::icons();
    let colors = library::COLORS
        .iter()
        .map(|(id, _)| format!("icon-color-{id}"));
    let themes = library.themes.iter();
    let icons = (themes.clone())
        .flat_map(|theme| &theme.icons)
        .map(|icon| format!("icon-{}", icon.id));
    let expected: BTreeSet<String> = colors
        .chain(themes.map(|theme| format!("icon-theme-{}", theme.id)))
        .chain(icons)
        .collect();
    for (_, file) in LANGUAGES {
        let found: BTreeSet<String> = messages(file.text).into_keys().collect();
        let differences: Vec<_> = expected.symmetric_difference(&found).collect();
        assert!(differences.is_empty(), "{}: {differences:?}", file.path);
    }
}

/// In a language, no two icons have the same name, nor names that give the same file; no name
/// is that of its message.
#[test]
fn names_and_files_are_distinct() {
    for (language, file) in LANGUAGES {
        let names = IconNames::of(language);
        assert_eq!(names.colors.len(), 11);
        assert_eq!((names.themes.len(), names.icons.len()), (15, 354));
        let mut seen = BTreeSet::new();
        for icon in &names.icons {
            assert!(!icon.name.starts_with("icon-"), "{}", icon.name);
            for text in [fold(&icon.name), icon.file()] {
                assert!(
                    text != ".svg" && seen.insert(text.clone()),
                    "{}: {text}",
                    file.path
                );
            }
        }
    }
}

/// Scenarios « Nom dans les deux langues », « Nom de plusieurs mots » and « Ligature ».
#[test]
fn names_and_files() {
    let french = IconNames::of(TextLanguage::French);
    let english = IconNames::of(TextLanguage::English);
    let factory = |names: &'static IconNames| &named(names, "building-factory").name[..];
    assert_eq!((factory(french), factory(english)), ("usine", "factory"));
    for (id, file) in [
        ("building-factory", "usine.svg"),
        ("toolbox", "boite-a-outils.svg"),
        ("eye", "oeil.svg"),
        ("uml-class-letter", "classe-c.svg"),
    ] {
        assert_eq!(named(french, id).file(), file);
    }
    assert_eq!(french.themes[..2], ["Personnes", "Lieux et bâtiments"]);
    assert_eq!(english.themes[..2], ["People", "Places and buildings"]);
    assert_eq!(
        (&french.colors[0][..], &english.colors[0][..]),
        ("bleu", "blue")
    );
}

/// The words of a filter start words of the name or of the keywords, in any order.
#[test]
fn words_that_find_an_icon() {
    let names = IconNames::of(TextLanguage::French);
    let found = |filter: &str| -> Vec<&str> {
        let wanted = words(filter);
        let icons = names.icons.iter().filter(|icon| icon.matches(&wanted));
        icons.map(|icon| &icon.name[..]).collect()
    };
    assert_eq!(found("indus"), ["usine"]);
    assert_eq!(found("RAD sat"), ["satellite radar"]);
    assert!(found("œil").contains(&"œil"));
    assert_eq!(found("oeil"), found("Œil"));
    assert!(found("warning").contains(&"avertissement"));
    let water = found("eau");
    assert!(
        water.contains(&"eau") && water.contains(&"goutte"),
        "{water:?}"
    );
    assert!(
        !water.contains(&"bateau") && !water.contains(&"tableau"),
        "{water:?}"
    );
    assert_eq!(found(" - ").len(), names.icons.len());
    let english = IconNames::of(TextLanguage::English);
    let wifi = named(english, "wifi-1");
    assert!(wifi.matches(&words("wifi")) && wifi.matches(&words("Wi-Fi")));
}
