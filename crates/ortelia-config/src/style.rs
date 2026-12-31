//! The styles of an application (`styles`) and those of the objects of a class: a named style is
//! declared once, and cited by the section `style` of a presentation, for the rows of its
//! objects, by that of a column of a table, for its cells, or by that of a chart, for its points. A
//! section has a style by default, and rules, whose first true one replaces it.
//!
//! This layer checks the names, the colours and, by ortelia-model, the conditions; the style of
//! a cell is computed by ortelia-presentation.

use ortelia_model::condition::{CheckedCondition, ConditionDef, ConditionError};
use ortelia_model::metamodel::{ClassId, Model};
use serde::Deserialize;

use crate::color::Color;
use crate::declared::Cited;
use crate::error::{ConfigError, ConfigWarning};
use crate::icon::condition_errors;
use crate::location::{Errors, Warnings};

/// A style of the application: the look of the text of a cell, and its background. A key left out
/// says nothing.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct StyleDef {
    /// Its name, cited by the presentations; distinct from those of the other styles.
    pub name: String,
    /// The colour of the text, as in CSS: `#` then six hexadecimal digits. By default, black or
    /// white on a `backgroundColor`, the easier to read, else the colour of the theme.
    #[serde(default)]
    #[cfg_attr(
        feature = "json-schema",
        schemars(regex(pattern = r"^#[0-9a-fA-F]{6}$"))
    )]
    pub color: Option<String>,
    /// The colour of the background, as in CSS. By default, that of the table.
    #[serde(default)]
    #[cfg_attr(
        feature = "json-schema",
        schemars(regex(pattern = r"^#[0-9a-fA-F]{6}$"))
    )]
    pub background_color: Option<String>,
    #[serde(default)]
    pub bold: bool,
    #[serde(default)]
    pub italic: bool,
    #[serde(default)]
    pub underline: bool,
    /// `true`: a line through the text.
    #[serde(default)]
    pub strikethrough: bool,
    /// `true`: all the characters have the same width, and `bold` has no effect.
    #[serde(default)]
    pub monospace: bool,
}

/// The style of the objects of a class: at least one of its keys.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct StyleSectionDef {
    /// The name of the style when no rule holds. Absent: no style then.
    // `default` is a keyword of Rust: the field is renamed for serde only.
    #[serde(default, rename = "default")]
    pub default_style: Option<String>,
    /// Rules, in order: the style of the first one whose condition holds, alone.
    #[serde(default)]
    pub rules: Vec<StyleRuleDef>,
}

/// A rule of a style.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct StyleRuleDef {
    /// The condition, on the objects of the class.
    pub when: ConditionDef,
    /// The name of the style when it holds.
    pub style: String,
}

/// A style, checked. Its name only served to cite it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CheckedStyle {
    pub color: Option<Color>,
    pub background: Option<Color>,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub strikethrough: bool,
    pub monospace: bool,
}

/// A section `style`, checked.
// `PartialEq` without `Eq`: a condition may compare an `f64`.
#[derive(Debug, Clone, PartialEq)]
pub struct CheckedStyleSection {
    pub default_style: Option<CheckedStyle>,
    pub rules: Vec<(CheckedCondition, CheckedStyle)>,
}

/// What cites a style, for the errors.
#[derive(Debug, Clone, Copy)]
pub(crate) enum StyleHolder<'a> {
    /// The presentation of the class of this name.
    Class(&'a str),
    /// The view of this identifier.
    View(&'a str),
}

impl StyleHolder<'_> {
    /// The key at `location` cites the style `style`, which is not declared.
    fn unknown(self, location: String, style: &str) -> ConfigError {
        let style = style.to_owned();
        match self {
            StyleHolder::Class(class) => ConfigError::UnknownStyle {
                class: class.to_owned(),
                location,
                style,
            },
            StyleHolder::View(view) => ConfigError::UnknownViewStyle {
                view: view.to_owned(),
                location,
                style,
            },
        }
    }

    /// The condition of a rule is wrong.
    fn condition(self, error: ConditionError) -> ConfigError {
        match self {
            StyleHolder::Class(class) => ConfigError::Condition {
                class: class.to_owned(),
                error,
            },
            StyleHolder::View(view) => ConfigError::ViewCondition {
                view: view.to_owned(),
                error: Box::new(error),
            },
        }
    }

    /// The section at `location` has nothing.
    fn empty(self, location: &str) -> ConfigError {
        let location = location.to_owned();
        match self {
            StyleHolder::Class(class) => ConfigError::EmptyStyleSection {
                class: class.to_owned(),
                location,
            },
            StyleHolder::View(view) => ConfigError::EmptyViewStyle {
                view: view.to_owned(),
                location,
            },
        }
    }
}

/// The styles of the application, while what cites them is checked.
pub(crate) struct StyleTable {
    /// Each with its name.
    styles: Cited<(String, CheckedStyle)>,
}

impl StyleTable {
    /// Checks the declared styles: each has a name, distinct from the others, and valid colours.
    pub(crate) fn new(defs: &[StyleDef], errors: &mut Errors<'_>) -> StyleTable {
        let mut styles = Cited::new();
        for (index, def) in defs.iter().enumerate() {
            let errors = &mut errors.at(&format!("styles.items[{index}]"));
            if def.name.is_empty() {
                errors.push("name", ConfigError::EmptyStyleName);
            }
            let style = check_style(def, errors);
            if styles.add(&def.name, (def.name.clone(), style)) {
                let style = def.name.clone();
                errors.push("name", ConfigError::DuplicateStyle { style });
            }
        }
        StyleTable { styles }
    }

    /// Checks the section `def` for the objects of `class`: each style declared, each condition
    /// checked against the class. `location` is its place from that of `errors`, which is that of
    /// `holder`: `style`, or that of the style of a column. Every error is reported; `None` if
    /// there is one.
    pub(crate) fn check_section(
        &mut self,
        holder: StyleHolder<'_>,
        model: &Model,
        class: ClassId,
        def: &StyleSectionDef,
        location: &str,
        errors: &mut Errors<'_>,
    ) -> Option<CheckedStyleSection> {
        if def.default_style.is_none() && def.rules.is_empty() {
            errors.at(location).push_here(holder.empty(location));
            return None;
        }
        let error_count = errors.len();
        let default_style = def.default_style.as_deref().and_then(|name| {
            let errors = &mut errors.at(location);
            self.cite(holder, location, "default", name, errors)
        });
        let mut rules = Vec::new();
        for (i, rule) in def.rules.iter().enumerate() {
            let place = format!("{location}.rules[{i}]");
            let errors_here = &mut errors.at(&place);
            let style = self.cite(holder, &place, "style", &rule.style, errors_here);
            let when = format!("{place}.when");
            let (condition, found) = condition_errors(model, class, &rule.when, &when);
            for (place, key, error) in found {
                errors.at(&place).push(key, holder.condition(error));
            }
            rules.extend(condition.zip(style));
        }
        (errors.len() == error_count).then_some(CheckedStyleSection {
            default_style,
            rules,
        })
    }

    /// The style `name`, now cited; if there is none, an error on the key `key` of the object at
    /// `place` in `holder`, where `errors` is.
    pub(crate) fn cite(
        &mut self,
        holder: StyleHolder<'_>,
        place: &str,
        key: &str,
        name: &str,
        errors: &mut Errors<'_>,
    ) -> Option<CheckedStyle> {
        let Some((_, &(_, style))) = self.styles.cite(name) else {
            errors.push(key, holder.unknown(format!("{place}.{key}"), name));
            return None;
        };
        Some(style)
    }

    /// The warnings of the styles that nothing cites, in the order of the file.
    pub(crate) fn warnings(&self, warnings: &mut Warnings<'_>) {
        for (index, (name, _)) in self.styles.unused() {
            let warnings = &mut warnings.at(&format!("styles.items[{index}]"));
            let style = name.clone();
            warnings.push("name", ConfigWarning::UnusedStyle { style });
        }
    }
}

/// Checks the colours of the style `def`; a wrong one is reported, and left out.
fn check_style(def: &StyleDef, errors: &mut Errors<'_>) -> CheckedStyle {
    let mut color = |key: &str, code: &Option<String>| {
        let code = code.as_deref()?;
        let color = Color::from_css(code);
        if color.is_none() {
            errors.push(
                key,
                ConfigError::InvalidColor {
                    style: def.name.clone(),
                    code: code.to_owned(),
                },
            );
        }
        color
    };
    CheckedStyle {
        color: color("color", &def.color),
        background: color("backgroundColor", &def.background_color),
        bold: def.bold,
        italic: def.italic,
        underline: def.underline,
        strikethrough: def.strikethrough,
        monospace: def.monospace,
    }
}
