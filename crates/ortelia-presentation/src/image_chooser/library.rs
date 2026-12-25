//! The tab « Bibliothèque » of the dialog of images (design D316 to D321): the icons of the
//! library built into Ortelia, of a theme and by the words of the filter, in the colour and on
//! the background chosen. The image of a cell is exactly the file that « Choisir » writes.

use std::cell::RefCell;
use std::collections::HashMap;

use ortelia_service::library::{self, Background, COLORS, Color};

use super::Grid;
use crate::UiTexts;
use crate::form::next_number;
use crate::icon_names::{IconName, IconNames, words};
use crate::images::FileImage;
use crate::texts::TextLanguage;

/// The backgrounds offered, in the order shown.
const BACKGROUNDS: [Background; 3] = [Background::None, Background::Square, Background::Disc];

/// What the user chose for the icons. The application keeps it from one dialog to the next, as
/// long as it is open, to make a series of icons of the same style.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct LibrarySettings {
    /// `None` for all the themes.
    theme: Option<usize>,
    color: Color,
    background: Background,
}

impl Default for LibrarySettings {
    fn default() -> LibrarySettings {
        let (_, color) = COLORS[0];
        LibrarySettings {
            theme: None,
            color,
            background: Background::None,
        }
    }
}

/// A setting of the library changed by the user, given by its place among those offered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LibraryIntent {
    /// 0 for all the themes.
    Theme(usize),
    Color(usize),
    /// The text of the field of the colour.
    ColorCode(String),
    Background(usize),
}

/// The tab, once shown.
#[derive(Debug)]
pub(super) struct LibraryTab {
    names: &'static IconNames,
    settings: LibrarySettings,
    /// The text of the field of the colour: another one than that of the settings while it is
    /// not a colour.
    code: String,
    /// The icons shown, by their place in the library.
    pub(super) grid: Grid,
    /// Grows when the images change.
    version: u64,
    /// The images already asked, by the place of their icon: those of the rows seen.
    images: RefCell<HashMap<usize, FileImage>>,
}

impl LibraryTab {
    pub(super) fn new(settings: LibrarySettings, language: TextLanguage) -> LibraryTab {
        LibraryTab {
            names: IconNames::of(language),
            settings,
            code: settings.color.to_string(),
            grid: Grid::default(),
            version: 0,
            images: RefCell::default(),
        }
    }

    /// The names in another language: the icon selected stays, unless the filter hides it.
    pub(super) fn rename(&mut self, language: TextLanguage, filter: &str) {
        self.names = IconNames::of(language);
        self.filter(filter);
    }

    /// Shows the icons of the theme chosen that `filter` keeps, from the first one.
    pub(super) fn filter(&mut self, filter: &str) {
        let wanted = words(filter);
        let theme = self.settings.theme;
        let icons = (self.names.icons.iter().enumerate())
            .filter(|(_, icon)| theme.is_none_or(|theme| icon.theme == theme))
            .filter(|(_, icon)| icon.matches(&wanted));
        self.grid.show(icons.map(|(place, _)| place).collect());
        self.grid.reveal = next_number();
    }

    /// Applies a setting, and returns them all; one that is not offered changes nothing.
    pub(super) fn apply(&mut self, intent: LibraryIntent, filter: &str) -> LibrarySettings {
        let former = self.settings;
        match intent {
            LibraryIntent::Theme(place) if place <= self.names.themes.len() => {
                self.settings.theme = place.checked_sub(1);
            }
            LibraryIntent::Color(place) if place < COLORS.len() => {
                (_, self.settings.color) = COLORS[place];
                self.code = self.settings.color.to_string();
            }
            LibraryIntent::ColorCode(code) => {
                if let Some(color) = Color::parse(&code) {
                    self.settings.color = color;
                }
                self.code = code;
            }
            LibraryIntent::Background(place) if place < BACKGROUNDS.len() => {
                self.settings.background = BACKGROUNDS[place];
            }
            LibraryIntent::Theme(_) | LibraryIntent::Color(_) | LibraryIntent::Background(_) => {}
        }
        if self.settings.theme != former.theme {
            self.filter(filter);
        }
        if (self.settings.color, self.settings.background) != (former.color, former.background) {
            self.version += 1;
        }
        self.settings
    }

    /// The icon selected, if the field holds a colour.
    fn chosen(&self) -> Option<&IconName> {
        let valid = Color::parse(&self.code).is_some();
        let place = self.grid.selected.filter(|_| valid)?;
        Some(&self.names.icons[place])
    }

    pub(super) fn can_choose(&self) -> bool {
        self.chosen().is_some()
    }

    /// The name and the content of the file to write for the icon selected.
    pub(super) fn chosen_file(&self) -> Option<(String, String)> {
        let icon = self.chosen()?;
        Some((icon.file(), self.svg(icon)))
    }

    fn svg(&self, icon: &IconName) -> String {
        let LibrarySettings {
            color, background, ..
        } = self.settings;
        library::icons().svg(icon.icon, color, background)
    }

    /// The icon shown at the place `cell`: its name, the name of its theme, its image, and
    /// whether it is selected.
    pub(super) fn cell(&self, cell: usize) -> (&str, &str, FileImage, bool) {
        let place = self.grid.shown[cell];
        let icon = &self.names.icons[place];
        let theme = &self.names.themes[icon.theme];
        let image = self.image(place);
        (&icon.name, theme, image, self.grid.selected == Some(place))
    }

    fn image(&self, place: usize) -> FileImage {
        let mut images = self.images.borrow_mut();
        let known = images.get(&place);
        if let Some(image) = known.filter(|image| image.version == self.version) {
            return image.clone();
        }
        let image = FileImage {
            // The same number in another colour: the interface then forgets the former one.
            number: known.map_or_else(next_number, |image| image.number),
            version: self.version,
            bytes: self.svg(&self.names.icons[place]).into_bytes().into(),
        };
        images.insert(place, image.clone());
        image
    }
}

/// The settings of the tab « Bibliothèque », as the interface reads them.
#[derive(Clone, Copy)]
pub struct ImageLibraryRef<'a> {
    pub(super) tab: &'a LibraryTab,
    pub(super) texts: &'a UiTexts,
}

/// A colour offered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImageColor<'a> {
    pub name: &'a str,
    /// Red, green, blue.
    pub rgb: [u8; 3],
    /// `true` for the colour of the images.
    pub selected: bool,
}

impl<'a> ImageLibraryRef<'a> {
    /// The label of the list of the themes.
    pub fn theme_text(&self) -> &'a str {
        &self.texts.image_theme
    }

    /// The themes, all of them together first.
    pub fn themes(&self) -> impl Iterator<Item = &'a str> + use<'a> {
        let all = self.texts.image_all_themes.as_str();
        std::iter::once(all).chain(self.tab.names.themes.iter().map(String::as_str))
    }

    /// The place of the theme chosen among [`ImageLibraryRef::themes`].
    pub fn theme(&self) -> usize {
        self.tab.settings.theme.map_or(0, |theme| theme + 1)
    }

    /// The label of the colours and of their field.
    pub fn color_text(&self) -> &'a str {
        &self.texts.image_color
    }

    /// The colours offered.
    pub fn colors(&self) -> impl Iterator<Item = ImageColor<'a>> + use<'a> {
        let tab = self.tab;
        (COLORS.iter().zip(&tab.names.colors)).map(|((_, color), name)| ImageColor {
            name,
            rgb: color.0,
            selected: *color == tab.settings.color,
        })
    }

    /// The text of the field of the colour, as it was typed.
    pub fn code(&self) -> &'a str {
        &self.tab.code
    }

    /// Why the text of the field is not a colour; `None` if it is one.
    pub fn code_error(&self) -> Option<&'a str> {
        let invalid = Color::parse(&self.tab.code).is_none();
        invalid.then_some(self.texts.image_color_invalid.as_str())
    }

    /// The label of the backgrounds.
    pub fn background_text(&self) -> &'a str {
        &self.texts.image_background
    }

    /// The backgrounds offered, and whether each is the one chosen.
    pub fn backgrounds(&self) -> impl Iterator<Item = (&'a str, bool)> + use<'a> {
        let (tab, texts) = (self.tab, self.texts);
        BACKGROUNDS.into_iter().map(move |background| {
            let name = match background {
                Background::None => &texts.image_background_none,
                Background::Square => &texts.image_background_square,
                Background::Disc => &texts.image_background_disc,
            };
            (name.as_str(), background == tab.settings.background)
        })
    }

    /// The origin of the icons, in a line.
    pub fn credits(&self) -> &'a str {
        &self.texts.image_credits
    }

    /// The notices of the projects they come from.
    pub fn notices(&self) -> &'static str {
        library::NOTICES
    }

    /// The text of the licences of these projects.
    pub fn licences(&self) -> &'static str {
        library::LICENCES
    }
}
