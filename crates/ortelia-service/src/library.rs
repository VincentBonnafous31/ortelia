//! The library of icons built into Ortelia, of reserved name `ortelia:icons` (specification
//! `icon-library`): pictograms by themes, each a single path without colour, and the SVG that one
//! gives in a colour, on a background.
//!
//! The pictograms are in `builtin/icons/library.json`, included in the executable and parsed the
//! first time they are asked for: the run mode never needs them. An icon is named by its
//! identifier only; the names shown are texts of the presentation.
//!
//! An image chosen in the library is written as a file of the application, by
//! [`add_image`](crate::images::add_image): nothing here is needed to draw it later.

use std::sync::LazyLock;

use ortelia_config::Color;
use serde::Deserialize;

/// The library, as its file describes it.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Library {
    /// The projects that the icons come from.
    pub sources: Vec<IconSource>,
    /// The themes, in the order shown; each icon is in one of them only.
    pub themes: Vec<IconTheme>,
}

/// A project that icons come from.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IconSource {
    pub id: String,
    pub name: String,
    /// Its authors and its licence, in a few words, written in each image.
    pub notice: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IconTheme {
    pub id: String,
    pub icons: Vec<LibraryIcon>,
}

/// A pictogram of the library.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LibraryIcon {
    /// Its identifier in its project, unique in the library.
    pub id: String,
    /// The identifier of its [`IconSource`].
    source: String,
    /// The side of the square that the path is drawn in.
    size: u32,
    /// The data of its path (`d`).
    path: String,
}

/// The source of the pictograms drawn for Ortelia itself.
const OWN_SOURCE: &str = "ortelia";

/// The icons `ortelia:icons`, parsed at the first call.
pub fn icons() -> &'static Library {
    // Computed once, at its first use, whatever the thread: the singleton with a lazy holder of
    // Java, or a local static variable of C++.
    static ICONS: LazyLock<Library> = LazyLock::new(|| {
        serde_json::from_str(include_str!("../builtin/icons/library.json"))
            .expect("the library built into Ortelia")
    });
    &ICONS
}

/// The notices of the projects that the icons come from.
pub const NOTICES: &str = include_str!("../builtin/icons/NOTICE.txt");

/// The text of their licences, each under the name of its project.
pub const LICENCES: &str = concat!(
    "--- Fluent UI System Icons ---\n\n",
    include_str!("../builtin/icons/LICENSE-FLUENT"),
    "\n--- Material Design Icons ---\n",
    include_str!("../../../LICENSE-APACHE")
);

/// The colour of a pictogram on a background too light for a white one: that of the background
/// of the dark theme.
const DARK: Color = Color([0x1b, 0x1b, 0x1b]);

/// The contrast from which a pictogram can be told from its background: that asked by WCAG 2
/// for a graphical object.
const MIN_CONTRAST: f64 = 3.0;

/// The colours offered, readable on both themes; the first one is the default.
pub const COLORS: [(&str, Color); 11] = [
    ("blue", Color([0x2f, 0x7f, 0xd6])),
    ("cyan", Color([0x0e, 0x8e, 0xa6])),
    ("green", Color([0x2f, 0x9a, 0x57])),
    ("olive", Color([0x7d, 0x94, 0x10])),
    ("ochre", Color([0xb5, 0x85, 0x0c])),
    ("orange", Color([0xd9, 0x69, 0x1e])),
    ("red", Color([0xd6, 0x45, 0x45])),
    ("pink", Color([0xcf, 0x4a, 0x98])),
    ("purple", Color([0x91, 0x61, 0xd3])),
    ("brown", Color([0xa0, 0x71, 0x4a])),
    ("grey", Color([0x7f, 0x88, 0x93])),
];

/// What is behind the pictogram.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Background {
    /// Nothing: the pictogram has the colour chosen.
    None,
    /// A square with round corners, of the colour chosen.
    Square,
    /// A disc of the colour chosen.
    Disc,
}

/// The side of the images, in the units of their `viewBox`.
const SIDE: f64 = 16.0;

impl Library {
    /// The SVG of `icon`, one of this library, in the colour `color` on `background`: the same
    /// three always give the same text.
    pub fn svg(&self, icon: &LibraryIcon, color: Color, background: Background) -> String {
        let source = self.sources.iter().find(|source| source.id == icon.source);
        let source = source.expect("a source of the library");
        // The Apache License asks for it.
        let modified = match icon.source == OWN_SOURCE {
            true => "",
            false => ", modified for Ortelia",
        };
        let readable = match color.contrast(Color::WHITE) >= MIN_CONTRAST {
            true => Color::WHITE,
            false => DARK,
        };
        // The part of the side that the pictogram takes, its colour, and the shape behind it.
        let (part, fill, shape) = match background {
            Background::None => (1.0, color, String::new()),
            Background::Square => (
                0.75,
                readable,
                format!("  <rect width=\"16\" height=\"16\" rx=\"3\" fill=\"{color}\"/>\n"),
            ),
            Background::Disc => (
                0.6875,
                readable,
                format!("  <circle cx=\"8\" cy=\"8\" r=\"8\" fill=\"{color}\"/>\n"),
            ),
        };
        let mut steps = Vec::new();
        let margin = SIDE * (1.0 - part) / 2.0;
        if margin > 0.0 {
            steps.push(format!("translate({margin} {margin})"));
        }
        let scale = rounded(part * SIDE / f64::from(icon.size));
        if scale != 1.0 {
            steps.push(format!("scale({scale})"));
        }
        let transform = match steps.is_empty() {
            true => String::new(),
            false => format!(" transform=\"{}\"", steps.join(" ")),
        };
        format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"16\" height=\"16\" viewBox=\"0 0 16 16\">\n  \
             <!-- \"{id}\" of {name}, {notice}{modified} -->\n\
             {shape}  <path{transform} fill=\"{fill}\" d=\"{path}\"/>\n</svg>\n",
            id = icon.id,
            name = source.name,
            notice = source.notice,
            path = icon.path,
        )
    }
}

/// `value` with five decimals at most: two thirds would have sixteen.
fn rounded(value: f64) -> f64 {
    (value * 1e5).round() / 1e5
}

#[cfg(test)]
mod tests;
