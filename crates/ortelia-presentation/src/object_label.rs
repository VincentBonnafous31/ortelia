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

use ortelia_config::{CheckedApp, CheckedLabel, CheckedPiece, SetId, Shown};
use ortelia_model::metamodel::{ClassId, Model};
use ortelia_model::store::{ObjectId, Store};
use ortelia_model::validation::Feature;

use crate::format::{Conventions, ValueFormat, one_line};
use crate::labels::LabelLookup;
use crate::object_icon::ObjectIcons;
use crate::shown::ShownFormat;

/// How the objects of one class are named.
#[derive(Debug, Clone)]
enum LabelRule {
    /// The value of an attribute, formatted as a cell, or the identifiers of the targets of a
    /// reference; `class_label` when it has no value.
    Value {
        shown: ShownFormat,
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
    Value(ShownFormat),
}

/// The labels of the objects of a set of classes, in one language.
#[derive(Debug, Clone)]
pub(crate) struct ObjectLabels {
    /// The set of presentations whose labels and descriptions name the objects.
    set: SetId,
    /// The classes whose objects can be named, in the order their labels are looked up.
    classes: Vec<ClassId>,
    /// One rule per class of the model, by the index of the class; `None` for a class not in
    /// `classes`.
    rules: Vec<Option<LabelRule>>,
}

impl ObjectLabels {
    /// The labels of the objects of `classes`, declared in the set `set` or its parents, in the
    /// language of `lookup`. The keys missing in
    /// this language are gathered by `lookup`: the label of each class, the key of each
    /// template, the labels of the literals of each attribute of a label that is an enum, and
    /// the texts of the values described of each attribute of a label.
    pub(crate) fn new(
        app: &CheckedApp,
        model: &Model,
        set: SetId,
        classes: Vec<ClassId>,
        lookup: &mut LabelLookup<'_>,
    ) -> ObjectLabels {
        let mut labels = ObjectLabels {
            set,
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
        let format_of = |class: ClassId, shown: Shown, lookup: &mut LabelLookup<'_>| match shown {
            Shown::Attribute(attr) => ShownFormat::Attribute {
                attr,
                format: ValueFormat {
                    conventions,
                    pattern: None,
                    literals: lookup.literals(model.attribute(attr).attr_type()),
                    texts: lookup.value_texts(app.feature_of(
                        model,
                        self.set,
                        class,
                        Feature::Attribute(attr),
                    )),
                },
            },
            Shown::Link(reference) => ShownFormat::Link(reference),
        };
        // The position of the current language among the languages of the application, where
        // the texts of a template are.
        let lang_index = app.languages.iter().position(|l| l == lookup.lang());
        let mut rules = vec![None; model.classes().len()];
        for &class in &self.classes {
            // Looked up only for a rule that may show it: a key missing there but never shown
            // is not reported.
            let class_label = |lookup: &mut LabelLookup<'_>| lookup.key(model.class(class).name());
            let rule = match app.label_of(model, self.set, class) {
                None => LabelRule::Class(class_label(lookup)),
                Some(&CheckedLabel::Value(shown)) => LabelRule::Value {
                    shown: format_of(class, shown, lookup),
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
                            if !pieces.iter().any(|p| matches!(p, CheckedPiece::Value(_))) =>
                        {
                            let text: String = pieces
                                .iter()
                                .map(|piece| match piece {
                                    CheckedPiece::Text(text) => one_line(text),
                                    CheckedPiece::Value(_) => String::new(),
                                })
                                .collect();
                            LabelRule::Class(text.trim().to_owned())
                        }
                        Some(pieces) => LabelRule::Template {
                            pieces: pieces
                                .iter()
                                .map(|piece| match piece {
                                    CheckedPiece::Text(text) => RulePiece::Text(one_line(text)),
                                    &CheckedPiece::Value(shown) => {
                                        RulePiece::Value(format_of(class, shown, lookup))
                                    }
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
            Some(LabelRule::Value { shown, class_label }) => shown
                .text(store, obj)
                .unwrap_or_else(|| class_label.clone()),
            Some(LabelRule::Template {
                pieces,
                class_label,
            }) => {
                let mut label = String::new();
                let mut any_value = false;
                for piece in pieces {
                    match piece {
                        RulePiece::Text(text) => label.push_str(text),
                        RulePiece::Value(shown) => {
                            if let Some(text) = shown.text(store, obj) {
                                any_value = true;
                                label.push_str(&text);
                            }
                        }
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

/// How a widget names objects: their labels and their icons, prepared by class in a set of
/// presentations. A form names the objects it shows and those its lists designate, a choice
/// dialog the objects of its tree.
#[derive(Debug, Clone)]
pub(crate) struct ObjectNames {
    pub(crate) labels: ObjectLabels,
    pub(crate) icons: ObjectIcons,
}

impl ObjectNames {
    /// The names of the objects of `classes`, in the set `set`, in the language of `lookup`.
    pub(crate) fn new(
        app: &CheckedApp,
        model: &Model,
        set: SetId,
        classes: Vec<ClassId>,
        lookup: &mut LabelLookup<'_>,
    ) -> ObjectNames {
        ObjectNames {
            icons: ObjectIcons::new(app, model, set, &classes),
            labels: ObjectLabels::new(app, model, set, classes, lookup),
        }
    }

    /// The labels in the language of `lookup`; an icon does not depend on the language.
    pub(crate) fn relabel(
        &mut self,
        app: &CheckedApp,
        model: &Model,
        lookup: &mut LabelLookup<'_>,
    ) {
        self.labels.relabel(app, model, lookup);
    }
}

#[cfg(test)]
mod tests;
