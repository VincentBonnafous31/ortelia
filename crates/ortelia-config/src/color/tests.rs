//! Tests of the colours: the codes accepted, and the text readable on a background.

use super::*;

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

/// Scenarios "Couleur valide" and "Couleurs refusées": only what CSS and the schema accept.
#[test]
fn code_of_a_style() {
    let color = Color::from_css("#FFE0e0").expect("a colour");
    assert_eq!(color, Color([255, 224, 224]));
    for code in ["red", "#fff", "ff0000", "#ff00zz", " #ff0000", ""] {
        assert_eq!(Color::from_css(code), None, "{code}");
    }
}

/// A colour between two others.
#[test]
fn mix_of_two_colors() {
    let red = Color([200, 0, 0]);
    assert_eq!(red.mixed(Color::WHITE, 0.0), red);
    assert_eq!(red.mixed(Color::WHITE, 1.0), Color::WHITE);
    assert_eq!(red.mixed(Color::BLACK, 0.4), Color([120, 0, 0]));
}

/// Scenarios "Fond clair" and "Fond foncé".
#[test]
fn text_readable_on_a_background() {
    for (background, text) in [
        ("#ffe0e0", Color::BLACK),
        ("#8b0000", Color::WHITE),
        ("#ffffff", Color::BLACK),
        ("#000000", Color::WHITE),
    ] {
        let background = Color::from_css(background).expect("a colour");
        assert_eq!(background.readable_text(), text, "{background}");
        // The contrast that WCAG 2 asks for a text: one of the two always has it.
        assert!(background.contrast(text) >= 4.5, "{background}");
    }
}
