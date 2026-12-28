//! The templates of the labels of objects: a text where `{name}` stands for the value of an
//! attribute, and `{{` and `}}` write a brace. `Package : {name}`, `Attribut {name} : {type}`.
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
    pub by_language: Vec<Option<Vec<CheckedPiece>>>,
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
            let pieces = match parse(text) {
                Ok(pieces) => pieces,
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
            let mut checked = Vec::with_capacity(pieces.len());
            for piece in pieces {
                match piece {
                    Piece::Text(text) => checked.push(CheckedPiece::Text(text)),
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
                        Some(shown) => checked.push(CheckedPiece::Value(shown)),
                    },
                }
            }
            Some(checked)
        })
        .collect();
    (errors.len() == error_count).then(|| CheckedTemplate {
        key: key.to_owned(),
        by_language,
    })
}

/// A piece of a template.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Piece {
    /// A text, the doubled braces already reduced to one.
    Text(String),
    /// The name between braces.
    Attribute(String),
}

/// What makes a template unreadable: its faulty part, from the brace that starts it (`{nom`,
/// `}`, `{}`).
#[derive(Debug, Clone, PartialEq, Eq)]
struct TemplateError {
    fragment: String,
}

/// Parses a template into its pieces, in their order; two texts are never next to each other.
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
    let mut pieces = parse(text).ok()?;
    let mut found = false;
    for piece in &mut pieces {
        if let Piece::Attribute(name) = piece
            && name == old
        {
            new.clone_into(name);
            found = true;
        }
    }
    // Written back as it was read: a brace of a text is doubled again.
    found.then(|| {
        (pieces.iter())
            .map(|piece| match piece {
                Piece::Text(text) => text.replace('{', "{{").replace('}', "}}"),
                Piece::Attribute(name) => format!("{{{name}}}"),
            })
            .collect()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(s: &str) -> Piece {
        Piece::Text(s.to_owned())
    }

    fn attribute(s: &str) -> Piece {
        Piece::Attribute(s.to_owned())
    }

    fn error(template: &str) -> String {
        parse(template).expect_err("refused").fragment
    }

    #[test]
    fn texts_and_attributes() {
        assert_eq!(
            parse("Package : {name}"),
            Ok(vec![text("Package : "), attribute("name")])
        );
        assert_eq!(
            parse("Attribut {name} : {type}"),
            Ok(vec![
                text("Attribut "),
                attribute("name"),
                text(" : "),
                attribute("type")
            ])
        );
        assert_eq!(
            parse("{prenom} {nom}"),
            Ok(vec![attribute("prenom"), text(" "), attribute("nom")])
        );
        assert_eq!(parse("Tout l'annuaire"), Ok(vec![text("Tout l'annuaire")]));
        assert_eq!(parse(""), Ok(vec![]));
        assert_eq!(parse("{é}"), Ok(vec![attribute("é")]));
    }

    #[test]
    fn doubled_braces() {
        assert_eq!(
            parse("{{{nom}}}"),
            Ok(vec![text("{"), attribute("nom"), text("}")])
        );
        assert_eq!(parse("a {{b}} c"), Ok(vec![text("a {b} c")]));
        assert_eq!(parse("{{}}"), Ok(vec![text("{}")]));
    }

    /// Scenarios « Gabarit de l'annuaire » and « Accolades doublées » (`configuration-editor`).
    #[test]
    fn name_renamed() {
        let renamed = |text| rename_in_template(text, "prenom", "prenoms");
        assert_eq!(
            renamed("{prenom} {nom}").as_deref(),
            Some("{prenoms} {nom}")
        );
        assert_eq!(
            renamed("{{prenom}} {prenom}").as_deref(),
            Some("{{prenom}} {prenoms}")
        );
        assert_eq!(renamed("{nom} prenom {{prenom}}"), None);
        assert_eq!(renamed("{prenom"), None);
    }

    #[test]
    fn faulty_parts() {
        assert_eq!(error("{nom"), "{nom");
        assert_eq!(error("Classe : {name"), "{name");
        assert_eq!(error("a } b"), "}");
        assert_eq!(error("{nom}}"), "}");
        assert_eq!(error("{}"), "{}");
        assert_eq!(error("{nom{x}"), "{nom");
        assert_eq!(error("{"), "{");
    }
}
