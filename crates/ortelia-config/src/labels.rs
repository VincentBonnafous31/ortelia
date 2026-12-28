//! The labels of `app.json`: checked against the model, then gathered in lookup tables.
//!
//! Two kinds: the label of an element of the model (a class, an attribute or a reference, a
//! literal), whose name is resolved once, here, by the rule of qualified names; and a text cited
//! by its key (title of the window or of a group, label of an action, template…).
//! The lookup itself, with the inheritance and the `#key#` of a missing label, belongs to the
//! presentation layer.

use std::collections::{HashMap, HashSet};

use ortelia_model::elements::{Element, ElementNames};
use ortelia_model::metamodel::{ClassId, Model, NameError};
use ortelia_model::naming::SEPARATOR;

use crate::app::{ElementLabelDef, LabelItem, LabelText};
use crate::error::{ConfigError, ConfigWarning};
use crate::location::{Errors, Warnings};

/// The labels of an application, by language.
//
// `HashMap`s in memory: the rule "no dictionaries" is about the file formats, which are lists
// of objects; a lookup table inside the program is another matter.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Labels {
    by_lang: HashMap<String, LanguageLabels>,
}

/// What an element label names: the element, and the subclass it is for. `None` for the label of
/// an attribute or a reference in the class that declares it, of a class and of a literal.
type ElementKey = (Element, Option<ClassId>);

/// The key of the label of `element` shown with `class`: that of its own class is the label
/// without class.
fn element_key(element: Element, class: Option<ClassId>) -> ElementKey {
    let subclass = class.filter(|&class| element.declaring_class() != Some(class));
    (element, subclass)
}

/// The labels of an application in a language.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct LanguageLabels {
    elements: HashMap<ElementKey, String>,
    texts: HashMap<String, String>,
}

impl Labels {
    /// The labels of elements of a model in a single language `lang`: those that Ortelia gives to
    /// a document of its own (the headers of the table of the problems), looked up like those of
    /// `app.json`.
    pub fn of_elements(lang: &str, labels: impl IntoIterator<Item = (Element, String)>) -> Labels {
        let labels = LanguageLabels {
            elements: (labels.into_iter())
                .map(|(element, text)| ((element, None), text))
                .collect(),
            texts: HashMap::new(),
        };
        Labels {
            by_lang: HashMap::from([(lang.to_owned(), labels)]),
        }
    }

    /// The text of key `key` in the language `lang`, if there is one.
    pub fn text(&self, lang: &str, key: &str) -> Option<&str> {
        self.by_lang.get(lang)?.texts.get(key).map(String::as_str)
    }

    /// The label of `element` in the language `lang`, if it has one. `class`: the label that this
    /// class gives to an attribute or a reference it has; `None`, or the class that declares it,
    /// for that of the element itself.
    pub fn element(&self, lang: &str, element: Element, class: Option<ClassId>) -> Option<&str> {
        let elements = &self.by_lang.get(lang)?.elements;
        elements
            .get(&element_key(element, class))
            .map(String::as_str)
    }
}

/// Checks the labels, and builds the lookup tables. A label that does not fit the model is only a
/// warning, so that a class renamed in design mode does not block the application. `cited`: the
/// keys of the texts that `app.json` and the constraints of the model cite.
pub(crate) fn check_labels(
    items: &[LabelItem],
    languages: &[String],
    model: &Model,
    cited: &HashSet<&str>,
    errors: &mut Errors<'_>,
    warnings: &mut Warnings<'_>,
) -> Labels {
    check_label_languages(items, languages, errors);
    let mut labels = Labels::default();
    let names = ElementNames::new(model);
    let mut elements: HashSet<ElementKey> = HashSet::new();
    let mut keys: HashSet<&str> = HashSet::new();
    for (index, item) in items.iter().enumerate() {
        let place = format!("labels.items[{index}]");
        let errors = &mut errors.at(&place);
        let warnings = &mut warnings.at(&place);
        match item {
            LabelItem::ElementLabel(label) => {
                let key = match resolve(label, &names, model) {
                    Ok(key) => key,
                    Err((key, warning)) => {
                        warnings.push(key, warning);
                        continue;
                    }
                };
                // `insert` gives false for a value already there.
                if !elements.insert(key) {
                    // The first one is kept. Not an error: two names may come to designate the
                    // same element by a change of the model alone (a homonym deleted).
                    warnings.push(
                        "element",
                        ConfigWarning::DuplicateElementLabel {
                            element: label.element.clone(),
                        },
                    );
                    continue;
                }
                for LabelText { lang, text } in &label.texts {
                    let language = labels.by_lang.entry(lang.clone()).or_default();
                    language.elements.insert(key, text.clone());
                }
            }
            LabelItem::TextLabel(label) => {
                let key = &label.key;
                if key.is_empty() || key.contains(SEPARATOR) {
                    errors.push("key", ConfigError::TextKey { key: key.clone() });
                    continue;
                }
                if !keys.insert(key) {
                    errors.push("key", ConfigError::DuplicateText { key: key.clone() });
                    continue;
                }
                if !cited.contains(key.as_str()) {
                    warnings.push("key", ConfigWarning::UnusedText { key: key.clone() });
                }
                for LabelText { lang, text } in &label.texts {
                    let language = labels.by_lang.entry(lang.clone()).or_default();
                    language.texts.insert(key.clone(), text.clone());
                }
            }
        }
    }
    labels
}

/// The languages of the texts: each one is in `languages` (reported once per language: a language
/// taken away would give an error per label), and once in a label.
fn check_label_languages(items: &[LabelItem], languages: &[String], errors: &mut Errors<'_>) {
    let mut undeclared: HashSet<&str> = HashSet::new();
    for (label, item) in items.iter().enumerate() {
        let texts = item.texts();
        for (index, LabelText { lang, .. }) in texts.iter().enumerate() {
            let errors = &mut errors.at(&format!("labels.items[{label}].texts[{index}]"));
            if !languages.contains(lang) && undeclared.insert(lang) {
                errors.push(
                    "lang",
                    ConfigError::UndeclaredLabelLanguage {
                        lang: lang.clone(),
                        label: item.name().to_owned(),
                    },
                );
            }
            // Reported once, at the second text of the language.
            if texts[..index].iter().filter(|t| t.lang == *lang).count() == 1 {
                errors.push(
                    "lang",
                    ConfigError::DuplicateLabelLanguage {
                        label: item.name().to_owned(),
                        lang: lang.clone(),
                    },
                );
            }
        }
    }
}

/// What `label` names in the model, or the key at fault and why it names nothing.
fn resolve(
    label: &ElementLabelDef,
    names: &ElementNames<'_>,
    model: &Model,
) -> Result<ElementKey, (&'static str, ConfigWarning)> {
    let unknown = || ConfigWarning::UnknownElementLabel {
        element: label.element.clone(),
        class: label.class.clone(),
    };
    let warning = |name: &str, error: NameError| match error {
        NameError::Unknown => unknown(),
        NameError::Ambiguous(candidates) => ConfigWarning::AmbiguousElementLabel {
            name: name.to_owned(),
            candidates,
        },
    };
    let element = (names.find(&label.element))
        .map_err(|error| ("element", warning(&label.element, error)))?;
    let Some(class_name) = &label.class else {
        return Ok(element_key(element, None));
    };
    let class =
        (model.find_class(class_name)).map_err(|error| ("class", warning(class_name, error)))?;
    // Only an attribute or a reference is inherited.
    let declaring = element
        .declaring_class()
        .ok_or_else(|| ("class", unknown()))?;
    if !model.is_subclass_of(class, declaring) {
        return Err(("class", unknown()));
    }
    Ok(element_key(element, Some(class)))
}
