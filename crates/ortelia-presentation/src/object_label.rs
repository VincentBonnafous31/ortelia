//! The label of an object: the text that names it, in the nodes of a tree (later in the lists
//! of references and the titles).
//!
//! It is declared by the presentation of the class of the object (`label`), or of its nearest
//! super class that has a presentation: the value of one attribute, formatted as in a cell of a
//! table. Without a label declared, or when the attribute has no value, the label of the class.
//!
//! [`ObjectLabels`] prepares one rule per class, once, at the creation of the widget and at
//! each change of language: the label of a visible node is then a read and a formatting, with
//! no lookup of a label. Like a `Map<EClass, ILabelProvider>` whose providers are computed when
//! the application opens.

use ortelia_config::CheckedApp;
use ortelia_model::metamodel::{AttrId, ClassId, Model};
use ortelia_model::store::{ObjectId, Store};
use ortelia_model::value::Value;

use crate::format::{Conventions, ValueFormat};
use crate::labels::LabelLookup;
use crate::nearest_presentation;

/// How the objects of one class are named.
#[derive(Debug, Clone)]
enum LabelRule {
    /// The value of `attr`, formatted as a cell; `class_label` when it has no value.
    Attribute {
        attr: AttrId,
        format: ValueFormat,
        class_label: String,
    },
    /// The label of the class.
    Class(String),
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
    /// this language are gathered by `lookup`: the label of each class, and the labels of the
    /// literals of each attribute of a label that is an enum.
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
        let mut rules = vec![None; model.classes().len()];
        for &class in &self.classes {
            let class_label = lookup.key(model.class(class).name());
            let label = nearest_presentation(app, model, class).and_then(|p| p.label);
            rules[class.index()] = Some(match label {
                Some(attr) => LabelRule::Attribute {
                    attr,
                    format: ValueFormat {
                        conventions,
                        // The default pattern of the language for a date.
                        pattern: None,
                        literals: lookup.literals(model.attribute(attr).attr_type()),
                    },
                    class_label,
                },
                None => LabelRule::Class(class_label),
            });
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
            Some(LabelRule::Class(label)) => label.clone(),
            // A class the widget does not show: its name, as it is.
            None => store.model().class(class).name().to_owned(),
        }
    }
}

#[cfg(test)]
mod tests;
