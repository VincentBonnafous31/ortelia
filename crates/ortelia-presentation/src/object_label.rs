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
//! application opened: here it is only a list of texts, attributes and parts in italics.

use std::ops::Range;

use ortelia_config::{CheckedApp, CheckedLabel, CheckedPiece, SetId, Shown};
use ortelia_model::metamodel::{ClassId, Model};
use ortelia_model::store::{ObjectId, Store};
use ortelia_model::validation::Feature;

use crate::format::{Conventions, ValueFormat, one_line};
use crate::labels::LabelLookup;
use crate::object_icon::ObjectIcons;
use crate::shown::ShownFormat;

/// The label of an object, as a tree draws it: its text, and the parts of this text in italics.
/// Like a `StyledString` of JFace.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ObjectLabel {
    text: String,
    /// The byte ranges of `text` in italics, in their order and apart from each other: most
    /// often none, and then nothing is allocated.
    italics: Vec<Range<usize>>,
}

impl ObjectLabel {
    /// `text`, without italics.
    pub(crate) fn plain(text: String) -> ObjectLabel {
        ObjectLabel {
            text,
            italics: Vec::new(),
        }
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    /// `true` if a part of the text is in italics.
    pub fn has_italics(&self) -> bool {
        !self.italics.is_empty()
    }

    /// The text cut where the italics start and end, in its order: each part, and `true` if it
    /// is in italics.
    pub fn parts(&self) -> Vec<(&str, bool)> {
        let mut parts = Vec::new();
        let mut start = 0;
        for range in &self.italics {
            parts.push((&self.text[start..range.start], false));
            parts.push((&self.text[range.clone()], true));
            start = range.end;
        }
        parts.push((&self.text[start..], false));
        parts.retain(|(part, _)| !part.is_empty());
        parts
    }

    /// Adds `other` at the end, with its italics.
    pub(crate) fn append(&mut self, other: ObjectLabel) {
        let start = self.text.len();
        self.text.push_str(&other.text);
        let moved = |range: Range<usize>| start + range.start..start + range.end;
        self.italics.extend(other.italics.into_iter().map(moved));
    }

    /// Adds `text` at the end, without the spaces that would start the label.
    fn push(&mut self, text: &str) {
        let is_start = self.text.is_empty();
        self.text
            .push_str(if is_start { text.trim_start() } else { text });
    }

    /// Removes the spaces at the end.
    fn trim_end(&mut self) {
        let end = self.text.trim_end().len();
        self.text.truncate(end);
        self.italics.retain_mut(|range| {
            range.end = range.end.min(end);
            range.start < range.end
        });
    }
}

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
    /// attribute without a value gives an empty text. `class_label` when no attribute has a
    /// value; `None` for a template that cites none, whose text is always shown.
    Template {
        parts: Vec<RulePart>,
        class_label: Option<String>,
    },
    /// The same text for every object: the label of the class, or the `#key#` of a template
    /// without a text in the current language.
    Class(String),
}

/// A part of a template, ready to be rendered. In italics, it is absent when it cites attributes
/// and none has a value.
#[derive(Debug, Clone)]
struct RulePart {
    italic: bool,
    pieces: Vec<RulePiece>,
}

/// A piece of a template, ready to be rendered.
#[derive(Debug, Clone)]
enum RulePiece {
    Text(String),
    Value(ShownFormat),
}

/// The text of a template for `obj`, and `true` if one of its attributes has a value.
fn render(parts: &[RulePart], store: &Store, obj: ObjectId) -> (ObjectLabel, bool) {
    let mut label = ObjectLabel::default();
    let mut has_value = false;
    for part in parts {
        let start = label.text.len();
        let (mut cited, mut shown_values) = (0, 0);
        for piece in &part.pieces {
            match piece {
                RulePiece::Text(text) => label.push(text),
                RulePiece::Value(shown) => {
                    cited += 1;
                    if let Some(text) = shown.text(store, obj) {
                        shown_values += 1;
                        label.push(&text);
                    }
                }
            }
        }
        if part.italic {
            if cited > 0 && shown_values == 0 {
                label.text.truncate(start);
            }
            if label.text.len() > start {
                label.italics.push(start..label.text.len());
            }
        }
        has_value |= shown_values > 0;
    }
    label.trim_end();
    (label, has_value)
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
                    is_color: false,
                    // A label may hold the unit in full: it keeps that of the model.
                    conversion: None,
                    coordinate: None,
                    decimals: None,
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
            let class_label = |lookup: &mut LabelLookup<'_>| lookup.class_label(class);
            let rule = match app.label_of(model, self.set, class) {
                None => LabelRule::Class(class_label(lookup)),
                Some(&CheckedLabel::Value(shown)) => LabelRule::Value {
                    shown: format_of(class, shown, lookup),
                    class_label: class_label(lookup),
                },
                Some(CheckedLabel::Template(template)) => {
                    let parts = lang_index.and_then(|i| template.by_language[i].as_ref());
                    match parts {
                        // No text in this language: `#key#`, and the key is missing.
                        None => LabelRule::Class(lookup.key(&template.key)),
                        Some(parts) => {
                            let cites = (parts.iter().flat_map(|part| &part.pieces))
                                .any(|piece| matches!(piece, CheckedPiece::Value(_)));
                            let mut ready = |piece: &CheckedPiece| match piece {
                                CheckedPiece::Text(text) => RulePiece::Text(one_line(text)),
                                &CheckedPiece::Value(shown) => {
                                    RulePiece::Value(format_of(class, shown, lookup))
                                }
                            };
                            let parts = (parts.iter())
                                .map(|part| RulePart {
                                    italic: part.italic,
                                    pieces: part.pieces.iter().map(&mut ready).collect(),
                                })
                                .collect();
                            LabelRule::Template {
                                parts,
                                class_label: cites.then(|| class_label(lookup)),
                            }
                        }
                    }
                }
            };
            rules[class.index()] = Some(rule);
        }
        self.rules = rules;
    }

    /// The text of the label of `obj`, computed now from its current values: where italics are
    /// not shown.
    pub(crate) fn text(&self, store: &Store, obj: ObjectId) -> String {
        self.label(store, obj).text
    }

    /// The label of `obj`, computed now from its current values.
    pub(crate) fn label(&self, store: &Store, obj: ObjectId) -> ObjectLabel {
        let class = store.class_of(obj);
        let text = match &self.rules[class.index()] {
            Some(LabelRule::Value { shown, class_label }) => shown
                .text(store, obj)
                .unwrap_or_else(|| class_label.clone()),
            Some(LabelRule::Template { parts, class_label }) => {
                let (label, has_value) = render(parts, store, obj);
                match class_label {
                    Some(class_label) if !has_value => class_label.clone(),
                    _ => return label,
                }
            }
            Some(LabelRule::Class(label)) => label.clone(),
            // A class the widget does not show: its name, as it is.
            None => store.model().class(class).name().to_owned(),
        };
        ObjectLabel::plain(text)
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
