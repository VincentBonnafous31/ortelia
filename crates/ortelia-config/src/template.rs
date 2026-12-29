//! The templates of the labels of objects: a text where `{name}` stands for the value of an
//! attribute, `{{` and `}}` write a brace, and `<i>` and `</i>` surround a part in italics.
//! `Package : {name}`, `Classe : {name} <i><- {superClass}</i>`.
//!
//! A template is parsed and checked once, when the application opens, in each language where
//! its key has a text: a fault in the English text stops the opening, rather than showing up
//! when the user switches to English. The presentation layer then only concatenates texts and
//! formatted values.

use ortelia_model::metamodel::{AttrType, ClassId, Model};

use crate::error::ConfigError;
use crate::labels::Labels;
use crate::location::Errors;
use crate::shown::{Shown, resolve_shown};

/// The template of a label, checked in each language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckedTemplate {
    /// Its key in `labels`.
    pub key: String,
    /// One entry per language of `languages`, in their order; `None`: no text in it.
    pub by_language: Vec<Option<Vec<CheckedPart>>>,
}

/// A part of a checked template: between `<i>` and `</i>`, or outside them. A part may be empty.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckedPart {
    pub italic: bool,
    pub pieces: Vec<CheckedPiece>,
}

/// A piece of a checked template.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CheckedPiece {
    Text(String),
    /// An attribute of the class, inherited ones included, not a boolean, or a non-containment
    /// reference.
    Value(Shown),
}

/// Checks the template `key` of the label of `class`, in each language where it has a text:
/// readable, and each name an attribute of the class, not a boolean. Every error is reported;
/// `None` if one was found.
pub(crate) fn check_template(
    model: &Model,
    class: ClassId,
    key: &str,
    languages: &[String],
    labels: &Labels,
    errors: &mut Errors<'_>,
) -> Option<CheckedTemplate> {
    let error_count = errors.len();
    let class_name = || model.class(class).name().to_owned();
    let by_language = languages
        .iter()
        .map(|lang| {
            let text = labels.text(lang, key)?;
            let parts = match parse_parts(text) {
                Ok(parts) => parts,
                Err(error) => {
                    errors.push(
                        "text",
                        ConfigError::InvalidTemplate {
                            class: class_name(),
                            key: key.to_owned(),
                            lang: lang.clone(),
                            text: error.fragment,
                        },
                    );
                    return None;
                }
            };
            let mut checked = Vec::with_capacity(parts.len());
            for part in parts {
                let mut pieces = Vec::with_capacity(part.pieces.len());
                for piece in part.pieces {
                    match piece {
                        Piece::Text(text) => pieces.push(CheckedPiece::Text(text)),
                        Piece::Attribute(path) => match resolve_shown(model, class, &path) {
                            None => errors.push(
                                "text",
                                ConfigError::UnknownTemplateAttribute {
                                    class: class_name(),
                                    key: key.to_owned(),
                                    lang: lang.clone(),
                                    path,
                                },
                            ),
                            Some(Shown::Attribute(attr))
                                if model.attribute(attr).attr_type() == AttrType::Boolean =>
                            {
                                errors.push(
                                    "text",
                                    ConfigError::BooleanTemplateAttribute {
                                        class: class_name(),
                                        key: key.to_owned(),
                                        lang: lang.clone(),
                                        path,
                                    },
                                );
                            }
                            Some(shown) => pieces.push(CheckedPiece::Value(shown)),
                        },
                    }
                }
                checked.push(CheckedPart {
                    italic: part.italic,
                    pieces,
                });
            }
            Some(checked)
        })
        .collect();
    (errors.len() == error_count).then(|| CheckedTemplate {
        key: key.to_owned(),
        by_language,
    })
}

/// What opens a part in italics, and what closes it: any other `<` is a plain character.
const ITALIC_START: &str = "<i>";
const ITALIC_END: &str = "</i>";

/// A part of a template: between `<i>` and `</i>`, or outside them.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Part {
    italic: bool,
    pieces: Vec<Piece>,
}

/// A piece of a part of a template.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Piece {
    /// A text, the doubled braces already reduced to one.
    Text(String),
    /// The name between braces.
    Attribute(String),
}

/// What makes a template unreadable: its faulty part, from the brace that starts it (`{nom`,
/// `}`, `{}`), or the tag without its pair (`<i>`, `</i>`).
#[derive(Debug, Clone, PartialEq, Eq)]
struct TemplateError {
    fragment: String,
}

/// Parses a template into its parts, in their order: a `<i>` opens a part in italics, up to the
/// next `</i>`. One of them alone, or a `<i>` inside a part in italics, is refused.
fn parse_parts(text: &str) -> Result<Vec<Part>, TemplateError> {
    let mut parts = Vec::new();
    let mut rest = text;
    while let Some((before, after)) = rest.split_once(ITALIC_START) {
        let Some((inside, after)) = after.split_once(ITALIC_END) else {
            return Err(TemplateError {
                fragment: ITALIC_START.to_owned(),
            });
        };
        parts.push(parse_part(before, false)?);
        parts.push(parse_part(inside, true)?);
        rest = after;
    }
    parts.push(parse_part(rest, false)?);
    Ok(parts)
}

/// Parses the text of a part: a tag left in it has no pair.
fn parse_part(text: &str, italic: bool) -> Result<Part, TemplateError> {
    let tags = [ITALIC_START, ITALIC_END];
    if let Some(tag) = tags.into_iter().find(|tag| text.contains(tag)) {
        return Err(TemplateError {
            fragment: tag.to_owned(),
        });
    }
    let pieces = parse(text)?;
    Ok(Part { italic, pieces })
}

/// Parses the text of a part into its pieces, in their order; two texts are never next to each
/// other.
///
/// A `{` opens a name, up to the next `}`; `{{` and `}}` write a brace. A lone `}`, a `{` not
/// closed, an empty name or a `{` inside a name are refused.
fn parse(text: &str) -> Result<Vec<Piece>, TemplateError> {
    let mut pieces = Vec::new();
    let mut current = String::new();
    // `char_indices` gives the byte position of each character, for the slices of the faulty
    // part; `peekable` lets us look at the next character without consuming it.
    let mut chars = text.char_indices().peekable();
    while let Some((start, c)) = chars.next() {
        match c {
            '{' if chars.peek().is_some_and(|&(_, next)| next == '{') => {
                chars.next();
                current.push('{');
            }
            '}' if chars.peek().is_some_and(|&(_, next)| next == '}') => {
                chars.next();
                current.push('}');
            }
            '}' => {
                return Err(TemplateError {
                    fragment: "}".to_owned(),
                });
            }
            '{' => {
                // The name, up to the closing brace; another `{` or the end of the text first is
                // an error, which shows the text from the opening brace.
                let mut name = String::new();
                loop {
                    match chars.next() {
                        Some((_, '}')) => break,
                        Some((next, '{')) => {
                            return Err(TemplateError {
                                fragment: text[start..next].to_owned(),
                            });
                        }
                        Some((_, c)) => name.push(c),
                        None => {
                            return Err(TemplateError {
                                fragment: text[start..].to_owned(),
                            });
                        }
                    }
                }
                if name.is_empty() {
                    return Err(TemplateError {
                        fragment: "{}".to_owned(),
                    });
                }
                if !current.is_empty() {
                    pieces.push(Piece::Text(std::mem::take(&mut current)));
                }
                pieces.push(Piece::Attribute(name));
            }
            other => current.push(other),
        }
    }
    if !current.is_empty() {
        pieces.push(Piece::Text(current));
    }
    Ok(pieces)
}

/// The template `text` where the name `old` between braces is `new`; `None` if it does not cite
/// `old`, or cannot be read.
pub fn rename_in_template(text: &str, old: &str, new: &str) -> Option<String> {
    let mut parts = parse_parts(text).ok()?;
    let mut found = false;
    for piece in parts.iter_mut().flat_map(|part| &mut part.pieces) {
        if let Piece::Attribute(name) = piece
            && name == old
        {
            new.clone_into(name);
            found = true;
        }
    }
    found.then(|| parts.iter().map(written).collect())
}

/// The text that `part` was read from: a brace of a text is doubled again.
fn written(part: &Part) -> String {
    let text: String = (part.pieces.iter())
        .map(|piece| match piece {
            Piece::Text(text) => text.replace('{', "{{").replace('}', "}}"),
            Piece::Attribute(name) => format!("{{{name}}}"),
        })
        .collect();
    if part.italic {
        format!("{ITALIC_START}{text}{ITALIC_END}")
    } else {
        text
    }
}

#[cfg(test)]
mod tests;
