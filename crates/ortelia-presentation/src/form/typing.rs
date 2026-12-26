//! The fields of the conditions of the metamodel built into Ortelia, typed by the attribute that
//! their path designates (specification `typed-comparisons`, design D5): the value of a
//! comparison or of a value among is a number, a date, a list of `vrai` / `faux` or of the
//! names of the literals, and the list of the operators offers only those its type allows.
//!
//! This is the code of the presentation that knows the metamodel: it names the classes
//! `Compare`, `CompareAttributes`, `In` and `InValue` and their properties, found once in the
//! model of the application by [`Model::metamodel_class`] — never a class of an application that
//! only has the same name. An application that does not cite `ortelia:metamodel` has none of
//! them, and nothing here applies.
//!
//! The cells of a form stay built per class; the fields typed for an object are computed when
//! the layout of the form is, for the object shown and for each row of its contents, and
//! [`FormRef`](super::FormRef) gives them in place of the field of the class. The attribute
//! stays a `String`: a value read for the type is written back in the form of the data files.

use ortelia_config::CheckedApp;
use ortelia_model::condition::{CompareOp, in_allowed, resolve_attribute};
use ortelia_model::document::OwnedValue;
use ortelia_model::draft::Draft;
use ortelia_model::metamodel::{AttrId, AttrType, ClassId, Model, RefId};
use ortelia_model::store::{ObjectId, Store};
use ortelia_model::value::{Value, canonical_text, parse_storable};

use super::{FieldCell, FieldKind};
use crate::format::{ValueFormat, default_align};
use crate::validation::ValidationState;

/// How the value of a typed field is kept in its attribute `String`.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Typed {
    /// A number, a date or a date-time (`FieldCell::attr_type`), written as in the data files:
    /// `1.75`, `1985-03-12`.
    Data,
    /// One text of the data files per entry of the list, in its order: the names of the
    /// literals of an enum, or `true` and `false` for a boolean.
    Names(Vec<String>),
    /// The operators the type allows: the index of each one among the literals of the enum
    /// `CompareOp` of the model of the application, in the order of the list; and the labels of
    /// all the literals, for an operator the type does not allow, shown without being offered.
    /// `among`: the list ends with the entry « parmi », which changes the comparison into a
    /// value among (a `Compare` whose type allows an `In`).
    Operators {
        literals: Vec<u32>,
        labels: Vec<String>,
        among: bool,
    },
}

impl Typed {
    /// The value of the copy `stored` (a text of the attribute `String`, or a literal of
    /// `CompareOp`), as the typed field `field` shows it: a value of its type, an index in its
    /// list, or the text itself if it cannot be read.
    pub(crate) fn shown<'v>(
        &self,
        field: &FieldCell,
        store: &Store,
        stored: Value<'v>,
    ) -> Value<'v> {
        match (self, stored) {
            // The model only serves the enums, which `Data` never is.
            (Typed::Data, Value::Str(text)) => {
                parse_storable(store.model(), field.attr_type, text).unwrap_or(Value::Str(text))
            }
            (Typed::Names(names), Value::Str(text)) => names
                .iter()
                .position(|name| name == text)
                .and_then(|index| u32::try_from(index).ok())
                .map_or(Value::Str(text), Value::Enum),
            (Typed::Operators { literals, .. }, Value::Enum(literal)) => literals
                .iter()
                .position(|&allowed| allowed == literal)
                .and_then(|index| u32::try_from(index).ok())
                .map_or(Value::Unset, Value::Enum),
            (_, other) => other,
        }
    }

    /// The label of an operator that the type does not allow, shown in the closed list.
    pub(crate) fn hidden_operator(&self, stored: Value<'_>) -> Option<&str> {
        match (self, stored) {
            (
                Typed::Operators {
                    literals, labels, ..
                },
                Value::Enum(literal),
            ) if !literals.contains(&literal) => labels
                .get(usize::try_from(literal).ok()?)
                .map(String::as_str),
            _ => None,
        }
    }

    /// `true` if `value`, given by the list of the operators, is its entry « parmi ».
    pub(crate) fn is_among(&self, value: &OwnedValue) -> bool {
        match (self, value) {
            (
                Typed::Operators {
                    literals,
                    among: true,
                    ..
                },
                OwnedValue::Enum(index),
            ) => usize::try_from(*index).ok() == Some(literals.len()),
            _ => false,
        }
    }

    /// `true` for the list of the operators of a type that allows one operator only, `=`, and
    /// nothing else: the field is not shown, its value being `=`.
    pub(crate) fn single_operator(&self) -> bool {
        matches!(self, Typed::Operators { literals, among: false, .. } if literals.len() == 1)
    }

    /// The value to keep in the copy for `value`, given by the typed field: a value of its type
    /// written as a text of the data files, the text of an entry of a list, the literal of
    /// `CompareOp` of an operator. A text or an absent value is kept as is.
    pub(crate) fn stored(&self, value: OwnedValue) -> OwnedValue {
        match (self, value) {
            (_, value @ (OwnedValue::Unset | OwnedValue::Str(_))) => value,
            (Typed::Names(names), OwnedValue::Enum(index)) => usize::try_from(index)
                .ok()
                .and_then(|index| names.get(index))
                .map_or(OwnedValue::Unset, |name| OwnedValue::Str(name.clone())),
            (Typed::Operators { literals, .. }, OwnedValue::Enum(index)) => usize::try_from(index)
                .ok()
                .and_then(|index| literals.get(index))
                .map_or(OwnedValue::Unset, |&literal| OwnedValue::Enum(literal)),
            (_, value) => OwnedValue::Str(data_text(&value)),
        }
    }
}

/// A value of a base type as the data files write it, as a `Compare` reads it back; empty for
/// none. An enum is not given here: it is a list of names.
fn data_text(value: &OwnedValue) -> String {
    canonical_text(&value.as_value()).unwrap_or_default()
}

/// The classes of the conditions of the metamodel built into Ortelia in the model of the
/// application, and the properties this module reads; found once, when the form is built.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Conditions {
    compare: Comparison,
    compare_attributes: Comparison,
    /// The second path of a `CompareAttributes`.
    other: AttrId,
    in_class: ClassId,
    in_path: AttrId,
    in_values: RefId,
    in_value: ClassId,
    in_value_value: AttrId,
}

/// A class of comparison: its path, its operator and, for a `Compare`, its value.
#[derive(Debug, Clone, Copy)]
struct Comparison {
    class: ClassId,
    path: AttrId,
    op: AttrId,
    value: Option<AttrId>,
}

impl Conditions {
    /// `None` if the model does not hold the metamodel built into Ortelia.
    pub(crate) fn of(model: &Model) -> Option<Conditions> {
        let class = |name: &str| model.metamodel_class(name);
        let attr = |class: ClassId, name: &str| model.class(class).attribute(name);
        let comparison = |name: &str, last: Option<&str>| -> Option<Comparison> {
            let class = class(name)?;
            Some(Comparison {
                class,
                path: attr(class, "path")?,
                op: attr(class, "op")?,
                value: match last {
                    Some(last) => Some(attr(class, last)?),
                    None => None,
                },
            })
        };
        let (in_class, in_value) = (class("In")?, class("InValue")?);
        let compare_attributes = comparison("CompareAttributes", None)?;
        Some(Conditions {
            compare: comparison("Compare", Some("value"))?,
            compare_attributes,
            other: attr(compare_attributes.class, "other")?,
            in_class,
            in_path: attr(in_class, "path")?,
            in_values: model.class(in_class).reference("values")?,
            in_value,
            in_value_value: attr(in_value, "value")?,
        })
    }

    /// The attribute of the path that types the fields of the condition `obj` of `store`, and
    /// whether it is that of the `In` that holds it (`obj` is a value among); `None` for
    /// another object.
    pub(crate) fn typing_path(&self, store: &Store, obj: ObjectId) -> Option<(AttrId, bool)> {
        let is = |class| store.model().is_subclass_of(store.class_of(obj), class);
        if is(self.in_value) {
            return Some((self.in_path, true));
        }
        if is(self.in_class) {
            return Some((self.in_path, false));
        }
        let comparisons = [self.compare, self.compare_attributes];
        let comparison = comparisons.into_iter().find(|c| is(c.class))?;
        Some((comparison.path, false))
    }

    /// The path of the condition `obj` of `store` that types its fields, with the fields it
    /// types: the operator of a comparison, the value of a `Compare` or of a value of an `In`
    /// (whose path is that of the `In` that holds it). `edits`: the values changed of `obj`
    /// in its working copy, which win over those of the store.
    fn typed_by<'s>(
        &self,
        store: &'s Store,
        obj: ObjectId,
        edits: &'s [(AttrId, OwnedValue)],
    ) -> Option<(&'s str, Fields)> {
        let model = store.model();
        let class = store.class_of(obj);
        let text = |of: ObjectId, attr: AttrId| {
            let edited = edits
                .iter()
                .find(|(a, _)| of == obj && *a == attr)
                .map(|(_, value)| value.as_value());
            match edited.unwrap_or_else(|| store.get(of, attr)) {
                Value::Str(text) => Some(text),
                _ => None,
            }
        };
        for comparison in [self.compare, self.compare_attributes] {
            if model.is_subclass_of(class, comparison.class) {
                let fields = Fields {
                    op: Some(comparison.op),
                    value: comparison.value,
                    // A `Compare`, not a comparison of two attributes, may become a value among.
                    among: comparison.value.is_some(),
                };
                return Some((text(obj, comparison.path)?, fields));
            }
        }
        if model.is_subclass_of(class, self.in_value) {
            let (container, reference) = store.container(obj)?;
            if reference != self.in_values {
                return None;
            }
            let fields = Fields {
                op: None,
                value: Some(self.in_value_value),
                among: false,
            };
            return Some((text(container, self.in_path)?, fields));
        }
        None
    }
}

impl Conditions {
    /// The names of the literals of the enum that the path of `obj` designates from `class` of
    /// `analysis`, if `obj` is an `In` whose path designates an enum.
    pub(crate) fn in_literals(
        &self,
        store: &Store,
        obj: ObjectId,
        analysis: &Model,
        class: ClassId,
    ) -> Option<Vec<String>> {
        if !store
            .model()
            .is_subclass_of(store.class_of(obj), self.in_class)
        {
            return None;
        }
        let Value::Str(path) = store.get(obj, self.in_path) else {
            return None;
        };
        match resolve_attribute(analysis, class, path).ok()?.attr_type {
            AttrType::Enum(id) => Some(analysis.enum_type(id).literals().to_vec()),
            _ => None,
        }
    }

    /// The texts of the values of the `In` `obj`, in their order.
    pub(crate) fn in_values(&self, store: &Store, obj: ObjectId) -> Vec<String> {
        store
            .children(obj, self.in_values)
            .iter()
            .filter_map(|&value| self.literal_value(store, value).map(str::to_owned))
            .collect()
    }

    /// The text of the value `obj`, if it is a value of an `In`.
    pub(crate) fn literal_value<'s>(&self, store: &'s Store, obj: ObjectId) -> Option<&'s str> {
        if !store
            .model()
            .is_subclass_of(store.class_of(obj), self.in_value)
        {
            return None;
        }
        match store.get(obj, self.in_value_value) {
            Value::Str(text) => Some(text),
            _ => None,
        }
    }

    /// Checks (`on`) the box of `literal` of the `In` `obj` of `draft`: adds a value `literal`
    /// before the first value that is a later literal of `names` or no literal, so that the
    /// values stay in the order of the literals; or unchecks it: removes the values `literal`.
    /// `false` if nothing changed.
    pub(crate) fn toggle_literal(
        &self,
        draft: &mut Draft,
        obj: ObjectId,
        names: &[String],
        literal: &str,
        on: bool,
    ) -> bool {
        let Some(rank) = names.iter().position(|name| name == literal) else {
            return false;
        };
        let values: Vec<ObjectId> = draft.store().children(obj, self.in_values).to_vec();
        let texts: Vec<Option<String>> = values
            .iter()
            .map(|&value| self.literal_value(draft.store(), value).map(str::to_owned))
            .collect();
        let present = |text: &Option<String>| text.as_deref() == Some(literal);
        if !on {
            let mut removed = false;
            for (value, text) in values.iter().zip(&texts) {
                if present(text) {
                    removed |= draft.remove(*value);
                }
            }
            return removed;
        }
        if texts.iter().any(present) {
            return false;
        }
        let place = texts
            .iter()
            .position(|text| {
                text.as_deref()
                    .and_then(|text| names.iter().position(|name| name == text))
                    .is_none_or(|other| other > rank)
            })
            .unwrap_or(values.len());
        let Some(value) = draft.create(obj, self.in_values, self.in_value) else {
            return false;
        };
        if draft
            .set(value, self.in_value_value, Value::Str(literal))
            .is_err()
        {
            draft.remove(value);
            return false;
        }
        for _ in place..values.len() {
            draft.move_by(value, true);
        }
        true
    }

    /// The attribute of the first path of the comparison of attributes `obj` of `store`, if
    /// `attr` is its second path (`other`): the choice dialog of `other` offers only the
    /// attributes of the type of the first.
    pub(crate) fn path_of_other(
        &self,
        store: &Store,
        obj: ObjectId,
        attr: AttrId,
    ) -> Option<AttrId> {
        let class = store.class_of(obj);
        (attr == self.other
            && store
                .model()
                .is_subclass_of(class, self.compare_attributes.class))
        .then_some(self.compare_attributes.path)
    }

    /// The attribute of the operator of the comparison `obj` of `store`, if `attr` is its path.
    pub(crate) fn operator_of_path(
        &self,
        store: &Store,
        obj: ObjectId,
        attr: AttrId,
    ) -> Option<AttrId> {
        let class = store.class_of(obj);
        [self.compare, self.compare_attributes]
            .into_iter()
            .find(|c| c.path == attr && store.model().is_subclass_of(class, c.class))
            .map(|c| c.op)
    }

    /// `true` if `attr` is the path of the value among `obj` of `store`.
    pub(crate) fn is_among_path(&self, store: &Store, obj: ObjectId, attr: AttrId) -> bool {
        attr == self.in_path
            && store
                .model()
                .is_subclass_of(store.class_of(obj), self.in_class)
    }

    /// Removes from the value among `obj` of `draft` the values that do not read as a value of
    /// the type of the attribute that `path` designates from `class` of `analysis` (see
    /// [`value_unreadable`]). `false` if none was removed.
    pub(crate) fn drop_unreadable(
        &self,
        draft: &mut Draft,
        obj: ObjectId,
        (analysis, class): (&Model, ClassId),
        path: &str,
    ) -> bool {
        let unreadable: Vec<ObjectId> = draft
            .store()
            .children(obj, self.in_values)
            .iter()
            .copied()
            .filter(|&value| {
                let text = draft.store().get(value, self.in_value_value);
                value_unreadable(text, analysis, class, path)
            })
            .collect();
        let mut removed = false;
        for value in unreadable {
            removed |= draft.remove(value);
        }
        removed
    }

    /// The attribute of the value of the comparison `obj` of `store`, if `attr` is its path
    /// (a `Compare`; a comparison of attributes has no value).
    pub(crate) fn value_of_path(
        &self,
        store: &Store,
        obj: ObjectId,
        attr: AttrId,
    ) -> Option<AttrId> {
        let class = store.class_of(obj);
        (self.compare.path == attr && store.model().is_subclass_of(class, self.compare.class))
            .then_some(self.compare.value)
            .flatten()
    }
}

/// `true` if the value `current` of a comparison, a text of the data files, must be emptied
/// when its path becomes `path`: it does not read as a value of the type of the attribute that
/// `path` designates from `class` of `analysis` (`false` written for a boolean, given to an
/// enum). Kept if it reads (`2` from an integer to a decimal), if it is empty, or without type.
pub(crate) fn value_unreadable(
    current: Value<'_>,
    analysis: &Model,
    class: ClassId,
    path: &str,
) -> bool {
    let Value::Str(text) = current else {
        return false;
    };
    if text.is_empty() {
        return false;
    }
    resolve_attribute(analysis, class, path)
        .is_ok_and(|resolved| parse_storable(analysis, resolved.attr_type, text).is_none())
}

/// The operator that replaces `current`, a literal of `CompareOp` of `model` (the model of the
/// application), when the path of its comparison becomes `path` (design D6): `EQ` if the type
/// of the attribute that `path` designates from `class` of `analysis` does not allow `current`;
/// `None` if it does, or without type.
pub(crate) fn operator_reset(
    model: &Model,
    op: AttrId,
    current: Value<'_>,
    analysis: &Model,
    class: ClassId,
    path: &str,
) -> Option<OwnedValue> {
    let AttrType::Enum(id) = model.attribute(op).attr_type() else {
        return None;
    };
    let names = model.enum_type(id);
    let attr_type = resolve_attribute(analysis, class, path).ok()?.attr_type;
    let allowed = match current {
        Value::Enum(literal) => usize::try_from(literal)
            .ok()
            .and_then(|literal| names.literals().get(literal))
            .and_then(|name| CompareOp::by_name(name))
            .is_some_and(|op| op.allowed_for(attr_type)),
        // An operator absent becomes `=` too: its field may be hidden (one operator only).
        _ => false,
    };
    if allowed {
        return None;
    }
    names.literal(CompareOp::Eq.name()).map(OwnedValue::Enum)
}

impl Conditions {
    /// Changes the comparison `obj` of `draft` into a value among of the same path, its value,
    /// if it has one, as its first value (the entry « parmi » of the list of the operators).
    /// `false` if `obj` is not a `Compare`, or if the draft refuses the class.
    pub(crate) fn change_to_among(&self, draft: &mut Draft, obj: ObjectId) -> bool {
        let model = draft.store().model();
        let Some(value) = self.compare.value else {
            return false;
        };
        if !model.is_subclass_of(draft.store().class_of(obj), self.compare.class) {
            return false;
        }
        let text = match draft.store().get(obj, value) {
            Value::Str(text) => text.to_owned(),
            _ => String::new(),
        };
        let Ok(among) = draft.change_class(obj, self.in_class) else {
            return false;
        };
        if !text.is_empty()
            && let Some(first) = draft.create(among, self.in_values, self.in_value)
            && draft
                .set(first, self.in_value_value, Value::Str(&text))
                .is_err()
        {
            draft.remove(first);
        }
        true
    }
}

/// The fields of a condition that its path types.
struct Fields {
    op: Option<AttrId>,
    value: Option<AttrId>,
    /// `true` if the comparison may become a value among, by its list of operators.
    among: bool,
}

/// What the typing needs beyond the form: the analysis of the models of the document, and
/// texts in the current language.
#[derive(Clone, Copy)]
pub(crate) struct TypingContext<'a> {
    pub(crate) validation: &'a ValidationState,
    pub(crate) texts: TypingTexts<'a>,
    /// The application, for its choosers: the path of a condition starts from the
    /// source of its chooser.
    pub(crate) app: &'a CheckedApp,
    /// The trees of its choosers.
    pub(crate) choosers: &'a [crate::chooser::ChooserTree],
}

/// The texts of the typed fields in the current language: `vrai` and `faux` of a boolean, and
/// the entry « parmi » of the list of the operators.
#[derive(Clone, Copy)]
pub(crate) struct TypingTexts<'a> {
    pub(crate) booleans: [&'a str; 2],
    pub(crate) among: &'a str,
}

/// The class of context of a condition whose path has no chooser, in a form that shows `shown`:
/// the class of the model of the analysis compiled from the first object `Class` that holds it.
/// `None` without model of the analysis, or out of a class compiled.
pub(crate) fn context_class(
    context: &TypingContext<'_>,
    store: &Store,
    shown: ObjectId,
) -> Option<ClassId> {
    crate::tree::ancestors(store, shown).find_map(|obj| context.validation.class_of_object(obj))
}

/// The fields of `fields` that the path of the condition `obj` of `store` types, from the class
/// `class` of the model of the analysis: none for another object, for a path that designates no
/// attribute, or for a text (a text field already).
pub(crate) fn typed_fields<'f>(
    conditions: &Conditions,
    (analysis, class): (&Model, ClassId),
    texts: TypingTexts<'_>,
    store: &Store,
    obj: ObjectId,
    edits: &[(AttrId, OwnedValue)],
    fields: impl Iterator<Item = &'f FieldCell>,
) -> Vec<FieldCell> {
    let Some((path, typed)) = conditions.typed_by(store, obj, edits) else {
        return Vec::new();
    };
    let Ok(resolved) = resolve_attribute(analysis, class, path) else {
        return Vec::new();
    };
    let attr_type = resolved.attr_type;
    fields
        .filter_map(|field| {
            if Some(field.attr) == typed.value {
                value_field(field, attr_type, analysis, texts.booleans)
            } else if Some(field.attr) == typed.op {
                let among = (typed.among && in_allowed(attr_type)).then_some(texts.among);
                operator_field(field, attr_type, store.model(), among)
            } else {
                None
            }
        })
        .collect()
}

/// The field of a value, typed by `attr_type`; `None` for a text.
fn value_field(
    field: &FieldCell,
    attr_type: AttrType,
    analysis: &Model,
    booleans: [&str; 2],
) -> Option<FieldCell> {
    let (kind, typed, literals) = match attr_type {
        AttrType::String => return None,
        AttrType::Int | AttrType::Float => (FieldKind::NumberField, Typed::Data, Vec::new()),
        AttrType::Date => (FieldKind::DateField, Typed::Data, Vec::new()),
        AttrType::DateTime => (FieldKind::DateTimeField, Typed::Data, Vec::new()),
        AttrType::Boolean => (
            FieldKind::ComboBox,
            Typed::Names(vec!["true".to_owned(), "false".to_owned()]),
            booleans.map(str::to_owned).to_vec(),
        ),
        // The enum is one of the model of the analysis: its literals are shown by their names.
        AttrType::Enum(id) => {
            let names = analysis.enum_type(id).literals().to_vec();
            (FieldKind::ComboBox, Typed::Names(names.clone()), names)
        }
    };
    Some(FieldCell {
        // A list keeps the type of the attribute; its index is converted by `Typed`.
        attr_type: match typed {
            Typed::Data => attr_type,
            _ => field.attr_type,
        },
        kind,
        align: default_align(attr_type),
        format: ValueFormat {
            conventions: field.format.conventions,
            // The pattern of the language: the attribute `String` has no date pattern.
            pattern: None,
            literals,
            texts: Vec::new(),
        },
        typed: Some(typed),
        ..field.clone()
    })
}

/// The list of the operators, reduced to those `attr_type` allows; `None` if it allows them
/// all, or if the operator is not a literal of `CompareOp` of `model`.
fn operator_field(
    field: &FieldCell,
    attr_type: AttrType,
    model: &Model,
    among: Option<&str>,
) -> Option<FieldCell> {
    let AttrType::Enum(id) = field.attr_type else {
        return None;
    };
    let names = model.enum_type(id);
    let literals: Vec<u32> = CompareOp::allowed(attr_type)
        .filter_map(|op| names.literal(op.name()))
        .collect();
    if literals.len() == names.literals().len() && among.is_none() {
        return None;
    }
    let labels = field.format.literals.clone();
    let shown = literals
        .iter()
        .filter_map(|&literal| labels.get(usize::try_from(literal).ok()?).cloned())
        .chain(among.map(str::to_owned))
        .collect();
    Some(FieldCell {
        format: ValueFormat {
            literals: shown,
            ..field.format.clone()
        },
        typed: Some(Typed::Operators {
            literals,
            labels,
            among: among.is_some(),
        }),
        ..field.clone()
    })
}

#[cfg(test)]
mod tests {
    use ortelia_model::metamodel::Model;

    use super::Conditions;

    /// Scenario "Classe homonyme d'une application": a class `Compare` of an application that
    /// does not cite `ortelia:metamodel` types nothing.
    #[test]
    fn homonym_class_of_an_application() {
        let text = r#"{ "formatVersion": "0.9", "packages": [ { "name": "p", "classes": [
            { "name": "Compare", "attributes": [
                { "name": "path", "type": "String" },
                { "name": "op", "type": "String" },
                { "name": "value", "type": "String" } ] },
            { "name": "In", "attributes": [ { "name": "path", "type": "String" } ] },
            { "name": "InValue", "attributes": [ { "name": "value", "type": "String" } ] },
            { "name": "CompareAttributes", "attributes": [
                { "name": "path", "type": "String" },
                { "name": "op", "type": "String" } ] } ] } ] }"#;
        let model = Model::load_texts("a.model.json", &[("a.model.json", text)]).expect("model");
        assert!(Conditions::of(&model).is_none());
        let metamodel = Model::load_texts("ortelia:metamodel", &[]).expect("metamodel");
        assert!(Conditions::of(&metamodel).is_some());
    }
}
