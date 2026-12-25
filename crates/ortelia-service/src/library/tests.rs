//! Tests of the library of icons (specification `icon-library`): its content, the SVG of each
//! icon, and its colours.

use std::collections::HashSet;

use super::*;
use crate::test_apps::library_svg;

/// The background of the light theme; that of the dark one is [`DARK`].
const LIGHT: Color = Color([0xf8, 0xf8, 0xf8]);

/// Scenario « Contenu de la bibliothèque ».
#[test]
fn content() {
    let library = icons();
    let all: Vec<&LibraryIcon> = (library.themes.iter())
        .flat_map(|theme| &theme.icons)
        .collect();
    assert_eq!((library.themes.len(), all.len()), (15, 354));
    let ids: HashSet<&str> = all.iter().map(|icon| &icon.id[..]).collect();
    assert_eq!(ids.len(), all.len());
    assert_eq!(library.themes[0].id, "people");
    assert_eq!(library.themes[0].icons[0].id, "person");
}

/// Scenario « Images valides »: each image can be read as a file of an application, is a square
/// of 16, and its pictogram is drawn inside it.
#[test]
fn every_image_is_drawn() {
    let library = icons();
    let (_, blue) = COLORS[0];
    for icon in library.themes.iter().flat_map(|theme| &theme.icons) {
        for background in [Background::None, Background::Square, Background::Disc] {
            let text = library.svg(icon, blue, background);
            let tree = usvg::Tree::from_str(&text, &usvg::Options::default()).expect(&icon.id);
            assert_eq!((tree.size().width(), tree.size().height()), (16.0, 16.0));
            let shapes = tree.root().children();
            let count = if background == Background::None { 1 } else { 2 };
            assert_eq!(shapes.len(), count, "{text}");
            let pictogram = shapes.last().expect("a shape").abs_bounding_box();
            let half = match background {
                Background::None => 8.0,
                Background::Square => 6.0,
                Background::Disc => 5.5,
            };
            let range = (8.0 - half - 0.05)..(8.0 + half + 0.05);
            for side in [
                pictogram.left(),
                pictogram.top(),
                pictogram.right(),
                pictogram.bottom(),
            ] {
                assert!(range.contains(&side), "{}: {pictogram:?}", icon.id);
            }
            let large = pictogram.width().max(pictogram.height());
            assert!(large > half, "{}: {pictogram:?}", icon.id);
        }
    }
}

/// Scenario « Sans fond », for a pictogram of 16 units, then of 24, reduced.
#[test]
fn without_background() {
    let text = library_svg("person", "#2f7fd6", Background::None);
    assert_eq!(text.matches("<path fill=\"#2f7fd6\" d=\"M").count(), 1);
    assert!(
        !text.contains("<rect") && !text.contains("<circle"),
        "{text}"
    );
    let text = library_svg("satellite-variant", "#2f7fd6", Background::None);
    let scaled = "<path transform=\"scale(0.66667)\" fill=\"#2f7fd6\"";
    assert!(text.contains(scaled), "{text}");
}

/// Scenarios « Sur un disque » and « Fond clair »: a white pictogram, or a dark one on a light
/// background; the shape first, under the pictogram.
#[test]
fn on_a_background() {
    let disc = library_svg("person", "#2f7fd6", Background::Disc);
    let shape = disc.find("<circle cx=\"8\" cy=\"8\" r=\"8\" fill=\"#2f7fd6\"/>");
    let path = disc.find("<path transform=\"translate(2.5 2.5) scale(0.6875)\" fill=\"#ffffff\"");
    assert!(shape.is_some() && shape < path, "{disc}");
    let square = library_svg("person", "#ffe066", Background::Square);
    for part in [
        "<rect width=\"16\" height=\"16\" rx=\"3\" fill=\"#ffe066\"/>",
        "<path transform=\"translate(2 2) scale(0.75)\" fill=\"#1b1b1b\"",
    ] {
        assert!(square.contains(part), "{part}: {square}");
    }
}

/// Scenarios « Commentaire d'une image » and « Icône d'un autre jeu »; a drawing of Ortelia was
/// not modified. No comment holds `--`, which would end it.
#[test]
fn origin_in_a_comment() {
    let comment = |id: &str| {
        let text = library_svg(id, "#2f7fd6", Background::None);
        let start = text.find("<!--").expect("a comment") + 4;
        let end = text.find("-->").expect("its end");
        let comment = text[start..end].to_owned();
        assert!(!comment.contains("--"), "{comment}");
        comment
    };
    let modified = "modified for Ortelia";
    for (id, cited) in [
        (
            "person",
            &[
                "Fluent UI System Icons",
                "Microsoft Corporation",
                "MIT License",
                modified,
            ][..],
        ),
        (
            "space-station",
            &[
                "Material Design Icons",
                "Pictogrammers",
                "Apache License 2.0",
                modified,
            ],
        ),
        ("uml-class", &["of Ortelia, (c)"]),
    ] {
        let comment = comment(id);
        for part in [&[id][..], cited].concat() {
            assert!(comment.contains(part), "{part}: {comment}");
        }
    }
    assert!(!comment("uml-class").contains(modified));
}

/// Scenario « Notices incluses »: each project whose icons are used, and no other, with the
/// text of the licences.
#[test]
fn notices_of_the_sources() {
    let library = icons();
    let used: HashSet<&str> = (library.themes.iter())
        .flat_map(|theme| &theme.icons)
        .map(|icon| &icon.source[..])
        .collect();
    let declared: HashSet<&str> = library.sources.iter().map(|s| &s.id[..]).collect();
    assert_eq!(used, declared);
    for source in &library.sources {
        assert!(
            NOTICES.contains(&format!("\n{}\n", source.name)),
            "{}",
            source.name
        );
    }
    for part in [
        "Copyright (c) 2020 Microsoft Corporation",
        "Permission is hereby granted, free of charge",
        "TERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION",
    ] {
        assert!(LICENCES.contains(part), "{part}");
    }
}

/// Scenario « Contraste des couleurs »; and a white pictogram on each of them.
#[test]
fn colors_offered() {
    let ids: HashSet<&str> = COLORS.iter().map(|(id, _)| *id).collect();
    assert_eq!(ids.len(), COLORS.len());
    for (id, color) in COLORS {
        for other in [DARK, LIGHT, WHITE] {
            let contrast = color.contrast(other);
            assert!(contrast >= MIN_CONTRAST, "{id} on {other}: {contrast}");
        }
    }
    let extremes = WHITE.contrast(Color([0, 0, 0]));
    assert!((extremes - 21.0).abs() < 1e-9, "{extremes}");
}

/// The codes accepted, and how a colour is written.
#[test]
fn code_of_a_color() {
    let color = Color([0x1a, 0x2b, 0x3c]);
    for code in ["#1a2b3c", "1A2B3C", " #1a2B3c "] {
        assert_eq!(Color::parse(code), Some(color), "{code}");
    }
    for code in [
        "", "#", "#12", "#1a2b3", "#1a2b3c4", "+a2b3c", "é1a2b", "##1a2b3c", "1a 2b3",
    ] {
        assert_eq!(Color::parse(code), None, "{code}");
    }
    assert_eq!(color.to_string(), "#1a2b3c");
}
