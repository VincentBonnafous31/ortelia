//! The label of an object: the text that names it, in the nodes of a tree (later in the lists
//! of references and the titles).
//!
//! It is declared by the presentation of the class of the object (`label`), or of its nearest
//! super class that declares a label: the value of one attribute, formatted as in a cell of a
//! table, or a template whose attributes are formatted in the same way. Without a label
//! declared, when the attribute has no value, or when no attribute of the template has one, the
//! label of the class.
//!
//! [`ObjectLabels`] prepares one rule per class, once, at the creation of the widget and at
//! each change of language: the label of a visible node is then a read and a formatting, with
//! no lookup of a label. Like a `Map<EClass, ILabelProvider>` whose providers are computed when
//! the application opens. A template was parsed and checked by `ortelia-config` when the
//! application opened: here it is only a list of texts and attributes.

use ortelia_config::{CheckedApp, CheckedLabel, CheckedPiece};
use ortelia_model::metamodel::{AttrId, ClassId, Model};
use ortelia_model::store::{ObjectId, Store};
use ortelia_model::value::Value;

use crate::format::{Conventions, ValueFormat, one_line};
use crate::labels::LabelLookup;

/// How the objects of one class are named.
#[derive(Debug, Clone)]
enum LabelRule {
    /// The value of `attr`, formatted as a cell; `class_label` when it has no value.
    Attribute {
        attr: AttrId,
        format: ValueFormat,
        class_label: String,
    },
    /// The texts and the values of a template, in the current language, concatenated; an
    /// attribute without a value gives an empty text. The template cites at least one attribute;
    /// `class_label` when none has a value.
    Template {
        pieces: Vec<RulePiece>,
        class_label: String,
    },
    /// The same text for every object: the label of the class, or the `#key#` of a template
    /// without a text in the current language.
    Class(String),
}

/// A piece of a template, ready to be rendered.
#[derive(Debug, Clone)]
enum RulePiece {
    Text(String),
    Attribute { attr: AttrId, format: ValueFormat },
}

/// The labels of the objects of a set of classes, in one language.
#[derive(Debug, Clone)]
pub(crate) struct ObjectLabels {
    /// The classes whose objects can be named, in the order their labels are looked up.
    classes: Vec<ClassId>,
    /// One rule per class of the model, by the index of the class; `None` for a class not in
    /// `classes`.
    rules: Vec<Option<LabelRule>>,
}

impl ObjectLabels {
    /// The labels of the objects of `classes`, in the language of `lookup`. The keys missing in
    /// this language are gathered by `lookup`: the label of each class, the key of each
    /// template, the labels of the literals of each attribute of a label that is an enum, and
    /// the texts of the values described of each attribute of a label.
    pub(crate) fn new(
        app: &CheckedApp,
        model: &Model,
        classes: Vec<ClassId>,
        lookup: &mut LabelLookup<'_>,
    ) -> ObjectLabels {
        let mut labels = ObjectLabels {
            classes,
            rules: Vec::new(),
        };
        labels.relabel(app, model, lookup);
        labels
    }

    /// Prepares the rules again, in the language of `lookup`.
    pub(crate) fn relabel(
        &mut self,
        app: &CheckedApp,
        model: &Model,
        lookup: &mut LabelLookup<'_>,
    ) {
        let conventions = Conventions::of(lookup.lang());
        // The format of an attribute of `class`, as in a cell: the default pattern of the
        // language for a date, the labels of the literals of an enum, the texts of the values
        // described by the attribute.
        let format_of = |class: ClassId, attr: AttrId, lookup: &mut LabelLookup<'_>| ValueFormat {
            conventions,
            pattern: None,
            literals: lookup.literals(model.attribute(attr).attr_type()),
            texts: lookup.value_texts(app.feature_of(model, class, attr)),
        };
        // The position of the current language among the languages of the application, where
        // the texts of a template are.
        let lang_index = app.languages.iter().position(|l| l == lookup.lang());
        let mut rules = vec![None; model.classes().len()];
        for &class in &self.classes {
            // Looked up only for a rule that may show it: a key missing there but never shown
            // is not reported.
            let class_label = |lookup: &mut LabelLookup<'_>| lookup.key(model.class(class).name());
            let rule = match app.label_of(model, class) {
                None => LabelRule::Class(class_label(lookup)),
                Some(&CheckedLabel::Attribute(attr)) => LabelRule::Attribute {
                    attr,
                    format: format_of(class, attr, lookup),
                    class_label: class_label(lookup),
                },
                Some(CheckedLabel::Template(template)) => {
                    let pieces = lang_index.and_then(|i| template.by_language[i].as_ref());
                    match pieces {
                        // No text in this language: `#key#`, and the key is missing.
                        None => LabelRule::Class(lookup.key(&template.key)),
                        // No attribute: the same text for every object, and the label of the
                        // class is never shown.
                        Some(pieces)
                            if !pieces
                                .iter()
                                .any(|p| matches!(p, CheckedPiece::Attribute(_))) =>
                        {
                            let text: String = pieces
                                .iter()
                                .map(|piece| match piece {
                                    CheckedPiece::Text(text) => one_line(text),
                                    CheckedPiece::Attribute(_) => String::new(),
                                })
                                .collect();
                            LabelRule::Class(text.trim().to_owned())
                        }
                        Some(pieces) => LabelRule::Template {
                            pieces: pieces
                                .iter()
                                .map(|piece| match piece {
                                    CheckedPiece::Text(text) => RulePiece::Text(one_line(text)),
                                    &CheckedPiece::Attribute(attr) => RulePiece::Attribute {
                                        attr,
                                        format: format_of(class, attr, lookup),
                                    },
                                })
                                .collect(),
                            class_label: class_label(lookup),
                        },
                    }
                }
            };
            rules[class.index()] = Some(rule);
        }
        self.rules = rules;
    }

    /// The label of `obj`, computed now from its current values.
    pub(crate) fn text(&self, store: &Store, obj: ObjectId) -> String {
        let class = store.class_of(obj);
        match &self.rules[class.index()] {
            Some(LabelRule::Attribute {
                attr,
                format,
                class_label,
            }) => match store.get(obj, *attr) {
                Value::Unset => class_label.clone(),
                value => format.text(value, false),
            },
            Some(LabelRule::Template {
                pieces,
                class_label,
            }) => {
                let mut label = String::new();
                let mut any_value = false;
                for piece in pieces {
                    match piece {
                        RulePiece::Text(text) => label.push_str(text),
                        RulePiece::Attribute { attr, format } => match store.get(obj, *attr) {
                            Value::Unset => {}
                            value => {
                                any_value = true;
                                label.push_str(&format.text(value, false));
                            }
                        },
                    }
                }
                if !any_value {
                    class_label.clone()
                } else {
                    label.trim().to_owned()
                }
            }
            Some(LabelRule::Class(label)) => label.clone(),
            // A class the widget does not show: its name, as it is.
            None => store.model().class(class).name().to_owned(),
        }
    }
}

#[cfg(test)]
mod tests;
