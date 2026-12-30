//! Tests of the palette of a colour field.

use std::collections::BTreeSet;

use ortelia_config::Color;

use super::Palette;
use crate::texts::{Catalog, TextLanguage};

/// Scenarios « Rangées de la palette » and « Noms différents ».
#[test]
fn rows_and_names() {
    let catalog = Catalog::new();
    for (language, firsts) in [
        (
            TextLanguage::French,
            ["bleu clair", "bleu", "bleu foncé", "blanc"],
        ),
        (
            TextLanguage::English,
            ["light blue", "blue", "dark blue", "white"],
        ),
    ] {
        let palette = Palette::new(&catalog, language);
        let rows = palette.rows();
        let sizes: Vec<usize> = rows.iter().map(Vec::len).collect();
        assert_eq!(sizes, [11, 11, 11, 4]);
        let names: Vec<&str> = rows.iter().map(|row| &row[0].name[..]).collect();
        assert_eq!(names, firsts);
        let all: BTreeSet<&str> = rows.iter().flatten().map(|c| &c.name[..]).collect();
        assert_eq!(all.len(), 37, "{all:?}");
        assert_eq!(palette.plain(), rows[1]);
    }
}

/// Scenario « Contraste des teintes ».
#[test]
fn tints_are_readable() {
    let palette = Palette::new(&Catalog::new(), TextLanguage::English);
    for (row, text) in [(0, Color::BLACK), (2, Color::WHITE)] {
        for tint in &palette.rows()[row] {
            assert!(tint.color.contrast(text) >= 4.5, "{}", tint.name);
        }
    }
}
