//! The names of the library of icons in the language of the texts (specification `icon-library`,
//! design D316): of its icons, of its themes and of its colours, the words by which a filter
//! finds an icon, and the name of the file that an icon gives.
//!
//! They are Fluent messages like the other texts of Ortelia, in a file of their own
//! (`locales/fr/icons.ftl`), read the first time a dialog offers the library: the run mode needs
//! none of them.

use std::sync::LazyLock;

use fluent_bundle::{FluentBundle, FluentResource};
use ortelia_service::library::{self, LibraryIcon};

use crate::fold::fold;
use crate::texts::{CatalogFile, TextLanguage, bundle};

const FRENCH: CatalogFile = CatalogFile {
    path: "locales/fr/icons.ftl",
    text: include_str!("../locales/fr/icons.ftl"),
};
const ENGLISH: CatalogFile = CatalogFile {
    path: "locales/en/icons.ftl",
    text: include_str!("../locales/en/icons.ftl"),
};

/// The attribute of the message of an icon that holds its other words.
const KEYWORDS: &str = "keywords";

/// The library of icons, named in one language.
#[derive(Debug)]
pub(crate) struct IconNames {
    /// The colours offered, in the order of [`library::COLORS`].
    pub(crate) colors: Vec<String>,
    /// The themes, in the order of the library.
    pub(crate) themes: Vec<String>,
    /// The icons of all the themes, in the same order.
    pub(crate) icons: Vec<IconName>,
}

/// An icon, with its name.
#[derive(Debug)]
pub(crate) struct IconName {
    pub(crate) icon: &'static LibraryIcon,
    /// The place of its theme.
    pub(crate) theme: usize,
    pub(crate) name: String,
    /// The folded words of its name and of its keywords.
    words: Vec<String>,
}

impl IconNames {
    /// The names in `language`, read at the first call for this language.
    pub(crate) fn of(language: TextLanguage) -> &'static IconNames {
        static IN_FRENCH: LazyLock<IconNames> =
            LazyLock::new(|| IconNames::read(TextLanguage::French));
        static IN_ENGLISH: LazyLock<IconNames> =
            LazyLock::new(|| IconNames::read(TextLanguage::English));
        match language {
            TextLanguage::French => &IN_FRENCH,
            TextLanguage::English => &IN_ENGLISH,
        }
    }

    fn read(language: TextLanguage) -> IconNames {
        let bundle = match language {
            TextLanguage::French => bundle("fr", &[FRENCH]),
            TextLanguage::English => bundle("en", &[ENGLISH]),
        };
        let name = |id: String| text(&bundle, &id, None).unwrap_or(id);
        let themes = &library::icons().themes;
        let mut icons = Vec::new();
        for (theme, group) in themes.iter().enumerate() {
            for icon in &group.icons {
                let id = format!("icon-{}", icon.id);
                let keywords = text(&bundle, &id, Some(KEYWORDS)).unwrap_or_default();
                let name = name(id);
                icons.push(IconName {
                    icon,
                    theme,
                    words: words(&format!("{name} {keywords}")),
                    name,
                });
            }
        }
        IconNames {
            colors: (library::COLORS.iter())
                .map(|(id, _)| name(format!("icon-color-{id}")))
                .collect(),
            themes: (themes.iter())
                .map(|theme| name(format!("icon-theme-{}", theme.id)))
                .collect(),
            icons,
        }
    }
}

impl IconName {
    /// `true` if each of `wanted`, the words of a filter, starts a word of the icon.
    pub(crate) fn matches(&self, wanted: &[String]) -> bool {
        (wanted.iter()).all(|start| self.words.iter().any(|word| word.starts_with(start)))
    }

    /// The name of the file of the icon: its name in ASCII letters and digits, any other sign
    /// replaced by `-`: `boite-a-outils.svg`.
    pub(crate) fn file(&self) -> String {
        let plain = plain(&self.name);
        let parts: Vec<&str> = plain
            .split(|c: char| !c.is_ascii_alphanumeric())
            .filter(|part| !part.is_empty())
            .collect();
        format!("{}.svg", parts.join("-"))
    }
}

/// `text` folded, its joined letters separated: `Œil` gives `oeil`.
fn plain(text: &str) -> String {
    fold(text).replace('œ', "oe").replace('æ', "ae")
}

/// The words of `text`, folded: its letters and digits, any other sign separating them.
pub(crate) fn words(text: &str) -> Vec<String> {
    plain(text)
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_owned)
        .collect()
}

/// The text of the message `id`, or of its attribute `attribute`; `None` if there is none, which
/// the tests refuse for a name.
fn text(
    bundle: &FluentBundle<FluentResource>,
    id: &str,
    attribute: Option<&str>,
) -> Option<String> {
    let message = bundle.get_message(id)?;
    let pattern = match attribute {
        Some(name) => message.get_attribute(name)?.value(),
        None => message.value()?,
    };
    // Plain texts, without parameter: no error can come from them.
    Some((bundle.format_pattern(pattern, None, &mut Vec::new())).into_owned())
}

#[cfg(test)]
mod tests;
