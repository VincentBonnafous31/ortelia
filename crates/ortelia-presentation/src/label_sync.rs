//! The labels kept in line with the model edited, in the window of design (specification
//! `label-sync`).
//!
//! While the model is edited, the labels change in the transaction of the gesture: a label is
//! created with the first name of its element, its text follows a renaming as long as it is the
//! old name, and it is deleted with its element. For what exists already, the action `SyncLabels`
//! opens a dialog (see `sync`) that shows the gaps between the model and the labels ([`gaps`]),
//! and closes them in one transaction.
//!
//! The labels are objects of the document, of the classes of the model `ortelia:app`; their
//! elements are objects too, those of the model edited: nothing here compares names, except the
//! names cited between braces by a template.

use std::collections::{HashMap, HashSet};

use ortelia_config::rename_in_template;
use ortelia_model::analysis::{EditedModel, models_of};
use ortelia_model::document::Edit;
use ortelia_model::elements::named_elements;
use ortelia_model::message::UserMessage;
use ortelia_model::metamodel::{AttrId, BuiltinModel, ClassId, RefId};
use ortelia_model::naming::fits;
use ortelia_model::store::{LinkRef, ObjectId, Position, Store, StoreError};
use ortelia_model::validation::{Feature, Problem, ProblemKind, Severity};
use ortelia_model::value::Value;
use ortelia_service::app::AppContext;

use crate::configuration;
use crate::renames::{FollowedPath, Renaming};
use crate::shown::link_text;
use crate::sync::{
    self, ChosenGaps, Gap, Gaps, designates_or_awaits, is_ambiguous, missing, target,
};
use crate::view_config::free_name;

// --- The labels in the document ---

/// The object `labels` of the configuration edited, and the features of the classes of labels.
#[derive(Debug, Clone, Copy)]
pub(crate) struct LabelTree {
    labels: ObjectId,
    languages: RefId,
    items: RefId,
    element_label: ClassId,
    element: RefId,
    class: RefId,
    text_label: ClassId,
    texts: RefId,
    label_text: ClassId,
    lang: RefId,
    text: AttrId,
}

impl LabelTree {
    /// `None` without configuration, or if it has no object `labels`.
    fn of(store: &Store) -> Option<LabelTree> {
        let application = configuration::application(store)?;
        let model = store.model();
        let class = |name| model.builtin_class(BuiltinModel::App, name);
        let held = model
            .class(store.class_of(application))
            .reference("labels")?;
        let labels = *store.children(application, held).first()?;
        let labels_class = store.class_of(labels);
        let element_label = class("ElementLabel")?;
        let label_text = class("LabelText")?;
        Some(LabelTree {
            labels,
            languages: model.class(labels_class).reference("languages")?,
            items: model.class(labels_class).reference("items")?,
            element_label,
            element: model.class(element_label).reference("element")?,
            class: model.class(element_label).reference("class")?,
            text_label: class("TextLabel")?,
            texts: model.class(element_label).reference("texts")?,
            label_text,
            lang: model.class(label_text).reference("lang")?,
            text: model.class(label_text).attribute("text")?,
        })
    }

    /// The languages that have a code, in their order.
    fn languages(self, store: &Store) -> impl Iterator<Item = (ObjectId, &str)> {
        (store.children(self.labels, self.languages).iter())
            .filter_map(|&language| Some((language, store.identifier_of(language)?)))
            .filter(|(_, code)| !code.is_empty())
    }

    /// Gives `label` the text `text` in `language`.
    fn add_text(
        self,
        edit: &mut Edit<'_>,
        label: ObjectId,
        language: ObjectId,
        text: &str,
    ) -> Result<(), StoreError> {
        let obj = edit.create_child(label, self.texts, Position::End, self.label_text)?;
        edit.set_link(obj, self.lang, Some(language))?;
        edit.set(obj, self.text, Value::Str(text))
    }

    fn items(self, store: &Store) -> &[ObjectId] {
        store.children(self.labels, self.items)
    }

    /// The labels of elements.
    fn element_labels(self, store: &Store) -> impl Iterator<Item = ObjectId> {
        (self.items(store).iter().copied())
            .filter(move |&item| store.class_of(item) == self.element_label)
    }

    /// The label is that of its element itself, and not for a subclass (`class`).
    fn is_plain(self, store: &Store, label: ObjectId, element: ObjectId) -> bool {
        match store.link(label, self.class) {
            None => true,
            Some(LinkRef::Object(class)) => store.container(element).is_some_and(|c| c.0 == class),
            Some(LinkRef::Unresolved(_)) => false,
        }
    }

    /// `true` if `obj` is an element that a label can name: a class, an attribute, a reference
    /// or a literal.
    fn can_name(self, store: &Store, obj: ObjectId) -> bool {
        let model = store.model();
        model.is_subclass_of(store.class_of(obj), model.reference(self.element).target())
    }
}

impl LabelTree {
    /// The labels of the configuration, if one can be created: `None` without configuration or
    /// language, or in a source in read-only mode.
    pub(crate) fn creatable(context: &AppContext) -> Option<LabelTree> {
        let store = context.document().store();
        let tree = LabelTree::of(store)?;
        tree.languages(store).next()?;
        context
            .can_create_in(tree.labels, tree.items)
            .then_some(tree)
    }

    /// Creates the label of `element`, whose text is `name` in every language.
    fn create_label(
        self,
        edit: &mut Edit<'_>,
        element: ObjectId,
        name: &str,
    ) -> Result<(), StoreError> {
        let languages: Vec<ObjectId> = (self.languages(edit.store()))
            .map(|(language, _)| language)
            .collect();
        let label =
            edit.create_child(self.labels, self.items, Position::End, self.element_label)?;
        edit.set_link(label, self.element, Some(element))?;
        for language in languages {
            self.add_text(edit, label, language, name)?;
        }
        Ok(())
    }

    /// Creates the label of each element that `top` contains, unless a label waits for it: its
    /// reference is resolved with the transaction. Its text is the one that `title` gives for the
    /// full name of the element, or else its name.
    pub(crate) fn create_under(
        self,
        edit: &mut Edit<'_>,
        top: ObjectId,
        title: impl Fn(&str) -> Option<String>,
    ) -> Result<(), StoreError> {
        let store = edit.store();
        let waiting: HashSet<&str> = (self.element_labels(store))
            .filter(|&label| store.link(label, self.class).is_none())
            .filter_map(|label| match store.link(label, self.element) {
                Some(LinkRef::Unresolved(name)) => Some(name),
                _ => None,
            })
            .collect();
        let is_awaited = |obj| {
            let full_name = store.full_name(obj).unwrap_or_default();
            waiting.iter().any(|name| fits(&full_name, name))
        };
        let elements: Vec<(ObjectId, String)> = (store.descendants(top).into_iter())
            .filter(|&obj| self.can_name(store, obj) && !is_awaited(obj))
            .filter_map(|obj| {
                let title = store.full_name(obj).and_then(|name| title(&name));
                Some((
                    obj,
                    title.or_else(|| Some(store.identifier_of(obj)?.to_owned()))?,
                ))
            })
            .collect();
        (elements.iter()).try_for_each(|(obj, name)| self.create_label(edit, *obj, name))
    }
}

/// The codes of the languages of the configuration edited, in their order.
pub(crate) fn language_codes(store: &Store) -> Vec<String> {
    let Some(tree) = LabelTree::of(store) else {
        return Vec::new();
    };
    tree.languages(store)
        .map(|(_, code)| code.to_owned())
        .collect()
}

/// The text of the key `stem`, else of the first free one after it, with `texts`: a language and
/// its text. A text of this key that nothing cites is taken as it is. `None` without
/// configuration.
pub(crate) fn create_text(
    edit: &mut Edit<'_>,
    stem: &str,
    texts: &[(String, String)],
) -> Result<Option<ObjectId>, StoreError> {
    let store = edit.store();
    let Some(tree) = LabelTree::of(store) else {
        return Ok(None);
    };
    let find = |key: &str| {
        let mut items = tree.items(store).iter().copied();
        items.find(|&item| {
            store.class_of(item) == tree.text_label && store.identifier_of(item) == Some(key)
        })
    };
    if let Some(found) = find(stem)
        && store.referrers(&[found]).found.is_empty()
    {
        return Ok(Some(found));
    }
    let key = free_name(stem, |key| find(key).is_some());
    let languages: Vec<(ObjectId, &String)> = (tree.languages(store))
        .filter_map(|(obj, code)| {
            let (_, text) = texts.iter().find(|(language, _)| language == code)?;
            Some((obj, text))
        })
        .collect();
    let key_attr = (store.model().class(tree.text_label).attribute("key"))
        .expect("the key of a text of ortelia:app");
    let label = edit.create_child(tree.labels, tree.items, Position::End, tree.text_label)?;
    edit.set(label, key_attr, Value::Str(&key))?;
    for (language, text) in languages {
        tree.add_text(edit, label, language, text)?;
    }
    Ok(Some(label))
}

// --- With the edition of the model ---

/// The label to create, for the first name of an element.
#[derive(Debug)]
pub(crate) struct NewLabel {
    tree: LabelTree,
    element: ObjectId,
    name: String,
}

impl NewLabel {
    /// Creates it, in the transaction of the name.
    pub(crate) fn create(&self, edit: &mut Edit<'_>) -> Result<(), StoreError> {
        self.tree.create_label(edit, self.element, &self.name)
    }
}

/// What the labels make of `renaming`, read in the document before it is applied: the texts that
/// follow it are added to `paths`, and the label to create is given, for a first name.
pub(crate) fn follow(
    context: &AppContext,
    renaming: &Renaming,
    paths: &mut Vec<FollowedPath>,
) -> Option<NewLabel> {
    let store = context.document().store();
    let tree = LabelTree::of(store)?;
    let element = renaming.object;
    if renaming.name.is_empty()
        || !tree.can_name(store, element)
        || context.is_read_only(tree.labels)
    {
        return None;
    }
    let Some(old) = store.identifier_of(element).filter(|old| !old.is_empty()) else {
        // The first name.
        // A label may wait for this element: its reference is resolved with the transaction.
        let full_name = renaming.full_name(store);
        let mut labels = (tree.element_labels(store))
            .filter(|&label| designates_or_awaits(store, label, tree.element, element, &full_name));
        if labels.any(|label| tree.is_plain(store, label, element)) {
            return None;
        }
        return LabelTree::creatable(context).map(|tree| NewLabel {
            tree,
            element,
            name: renaming.name.clone(),
        });
    };
    // A text follows as long as it is the old name.
    let labels = tree
        .element_labels(store)
        .filter(|&label| target(store, label, tree.element) == Some(element));
    for &text in labels.flat_map(|label| store.children(label, tree.texts)) {
        if store.get(text, tree.text) == Value::Str(old) {
            paths.push(FollowedPath {
                object: text,
                attr: tree.text,
                text: renaming.name.clone(),
            });
        }
    }
    add_templates(store, tree, old, renaming, paths);
    None
}

/// Adds the templates that cite between braces the property renamed: those of the label of a
/// class that has it. A template that serves also a class where the old name is that of
/// another property is left as it is: changing it would repair a class and break the other.
fn add_templates(
    store: &Store,
    tree: LabelTree,
    old: &str,
    renaming: &Renaming,
    paths: &mut Vec<FollowedPath>,
) {
    if renaming.name.contains(['{', '}']) {
        return;
    }
    // For each template: whether each class it serves lets it follow.
    let mut templates: HashMap<ObjectId, bool> = HashMap::new();
    for (class, template) in templates_of(store) {
        let named = features_named(store, class, old);
        if named.is_empty() {
            continue;
        }
        let follows =
            named == [renaming.object] && features_named(store, class, &renaming.name).is_empty();
        let all = templates.entry(template).or_insert(true);
        *all &= follows;
    }
    for (template, _) in templates.into_iter().filter(|&(_, follows)| follows) {
        for &text in store.children(template, tree.texts) {
            if let Value::Str(written) = store.get(text, tree.text)
                && let Some(renamed) = rename_in_template(written, old, &renaming.name)
            {
                paths.push(FollowedPath {
                    object: text,
                    attr: tree.text,
                    text: renamed,
                });
            }
        }
    }
}

/// The templates of the configuration: for each label section of a presentation that cites a
/// text, the class of the presentation and the text.
fn templates_of(store: &Store) -> Vec<(ObjectId, ObjectId)> {
    let model = store.model();
    let found = || {
        let application = configuration::application(store)?;
        let section = model.builtin_class(BuiltinModel::App, "LabelSection")?;
        let text = model.class(section).reference("text")?;
        let templates = (store.descendants(application).into_iter())
            .filter(|&obj| store.class_of(obj) == section)
            .filter_map(|obj| {
                let (presentation, _) = store.container(obj)?;
                let class = model
                    .class(store.class_of(presentation))
                    .reference("class")?;
                Some((
                    target(store, presentation, class)?,
                    target(store, obj, text)?,
                ))
            })
            .collect();
        Some(templates)
    };
    found().unwrap_or_default()
}

/// The attributes and references of the class that the object `class` declares, inherited ones
/// included: read in the document, so that a model with errors has them too.
fn features_of(store: &Store, class: ObjectId) -> Vec<ObjectId> {
    let model = store.model();
    let mut features = Vec::new();
    // Against a cycle of super classes, an error of the model that the user may be correcting.
    let mut seen = HashSet::new();
    let mut current = Some(class);
    while let Some(class) = current.filter(|&class| seen.insert(class)) {
        let of = store.class_of(class);
        for key in ["attributes", "references"] {
            if let Some(held) = model.class(of).reference(key) {
                features.extend(store.children(class, held));
            }
        }
        current = model
            .class(of)
            .reference("superClass")
            .and_then(|r| target(store, class, r));
    }
    features
}

/// Those of these features that have the name `name`.
fn features_named(store: &Store, class: ObjectId, name: &str) -> Vec<ObjectId> {
    let mut features = features_of(store, class);
    features.retain(|&feature| store.identifier_of(feature) == Some(name));
    features
}

/// Those of `referrers`, objects and their references to objects about to be deleted, that are
/// labels of these objects: deleted with them. None in an application that does not edit a
/// configuration.
pub(crate) fn deleted_with(context: &AppContext, referrers: &[(ObjectId, RefId)]) -> Vec<ObjectId> {
    let store = context.document().store();
    let Some(class) = (store.model()).builtin_class(BuiltinModel::App, "ElementLabel") else {
        return Vec::new();
    };
    let mut labels: Vec<ObjectId> = (referrers.iter())
        .map(|&(obj, _)| obj)
        .filter(|&obj| store.class_of(obj) == class && !context.is_read_only(obj))
        .collect();
    // By its element and by its class: found twice, one after the other.
    labels.dedup();
    labels
}

// --- Problems of the window of design ---

/// What the window of design says of the labels, beyond what the opening would: the texts to
/// translate, and the messages of constraints without text. Nothing without configuration.
pub(crate) fn problems(context: &AppContext) -> Vec<Problem> {
    let store = context.document().store();
    if configuration::application(store).is_none() {
        return Vec::new();
    }
    let problem = |object, feature, severity, message| Problem {
        object,
        feature: Some(feature),
        position: 0,
        severity,
        kind: ProblemKind::Configuration(message),
    };
    let to_translate = (texts_to_translate(store).into_iter()).map(|(label, texts, languages)| {
        problem(
            label,
            texts,
            Severity::Info,
            to_translate_message(&languages),
        )
    });
    let without_text = (messages_without_text(context).into_iter()).map(|(obj, message, key)| {
        problem(obj, message, Severity::Warning, without_text_message(key))
    });
    to_translate.chain(without_text).collect()
}

/// A label to translate in some languages: the label, its texts, the codes of these languages. A
/// text is missing there, or is still the name of the element, given when the label was created;
/// this name is a text like another in the first language.
fn texts_to_translate(store: &Store) -> Vec<(ObjectId, Feature, Vec<&str>)> {
    let Some(tree) = LabelTree::of(store) else {
        return Vec::new();
    };
    let languages: Vec<(ObjectId, &str)> = tree.languages(store).collect();
    let first = languages.first().map(|&(language, _)| language);
    let mut found = Vec::new();
    for &label in tree.items(store) {
        let name = (store.class_of(label) == tree.element_label)
            .then(|| target(store, label, tree.element))
            .flatten()
            .and_then(|element| store.identifier_of(element));
        let translated: Vec<ObjectId> = (store.children(label, tree.texts).iter())
            .filter_map(|&text| {
                let language = target(store, text, tree.lang)?;
                let Value::Str(written) = store.get(text, tree.text) else {
                    return None;
                };
                let named = Some(written) == name && Some(language) != first;
                (!written.is_empty() && !named).then_some(language)
            })
            .collect();
        let missing: Vec<&str> = (languages.iter())
            .filter(|(language, _)| !translated.contains(language))
            .map(|&(_, code)| code)
            .collect();
        if !missing.is_empty() {
            found.push((label, Feature::Reference(tree.texts), missing));
        }
    }
    found
}

/// The constraints of the models edited whose message is a key that no text of the configuration
/// has: the constraint, its message, the key.
fn messages_without_text(context: &AppContext) -> Vec<(ObjectId, Feature, &str)> {
    let store = context.document().store();
    let keys: HashSet<&str> = LabelTree::of(store).map_or_else(HashSet::new, |tree| {
        (tree.items(store).iter())
            .filter(|&&item| store.class_of(item) == tree.text_label)
            .filter_map(|&item| store.identifier_of(item))
            .collect()
    });
    let mut edited = models_of(store);
    edited.retain(|&model| !context.is_read_only(model));
    let mut found = messages_of(store, edited);
    found.retain(|(_, _, key)| !keys.contains(key));
    found
}

/// The messages of the constraints of `models`: the constraint, its message, the key.
fn messages_of(store: &Store, models: Vec<ObjectId>) -> Vec<(ObjectId, Feature, &str)> {
    let model = store.model();
    let Some((constraint, message)) = model
        .metamodel_class("Constraint")
        .and_then(|class| Some((class, model.class(class).attribute("message")?)))
    else {
        return Vec::new();
    };
    (models.into_iter())
        .flat_map(|model| store.descendants(model))
        .filter(|&obj| store.class_of(obj) == constraint)
        .filter_map(|obj| match store.get(obj, message) {
            Value::Str(key) if !key.is_empty() => Some((obj, Feature::Attribute(message), key)),
            _ => None,
        })
        .collect()
}

/// The problem of [`texts_to_translate`].
fn to_translate_message(languages: &[&str]) -> UserMessage {
    UserMessage::new("config-text-to-translate")
        .count("count", languages.len())
        .list("languages", languages)
}

/// The problem of [`messages_without_text`].
fn without_text_message(key: &str) -> UserMessage {
    UserMessage::new("config-constraint-message").text("key", key)
}

/// An example of each of these messages, for the tests of the catalogs.
#[cfg(test)]
pub(crate) fn message_samples() -> Vec<UserMessage> {
    vec![
        to_translate_message(&["en"]),
        without_text_message("age-positif"),
    ]
}

// --- The synchronization ---

/// The gaps between the labels of the document of `context` and its models, `model`.
pub(crate) fn gaps(context: &AppContext, model: &EditedModel) -> Gaps {
    let store = context.document().store();
    let Some(tree) = LabelTree::of(store) else {
        return Gaps::default();
    };
    let element_class = store.model().reference(tree.element).target();
    let names = store.designations();
    // An ambiguous name is to be corrected: its label names something, and has its texts.
    let ambiguous = |label, reference| is_ambiguous(store, names, label, reference);
    let mut stray = Vec::new();
    // The labels that count: the element, and the subclass that the label is for.
    let mut named: HashSet<(ObjectId, Option<ObjectId>)> = HashSet::new();
    for label in tree.element_labels(store) {
        let kept = named_by(store, tree, label).is_some_and(|key| named.insert(key));
        if !kept && !ambiguous(label, tree.element) && !ambiguous(label, tree.class) {
            let line = label_name(store, tree, label);
            stray.push(Gap {
                object: label,
                line,
            });
        }
    }

    let lacking = (named_elements(&model.model).into_iter())
        .filter_map(|element| model.elements.get(element))
        .filter(|&object| !named.contains(&(object, None)));
    let missing = missing(context, element_class, lacking);

    let unused = (unused_texts(store, tree).into_iter())
        .map(|object| Gap {
            object,
            line: store.identifier_of(object).unwrap_or_default().to_owned(),
        })
        .collect();
    Gaps::new(missing, stray, unused)
}

/// The texts that no object designates and that no constraint has for message: those of the
/// warning of the check, but found even when the configuration has errors, which hide the
/// warnings.
fn unused_texts(store: &Store, tree: LabelTree) -> Vec<ObjectId> {
    let texts: Vec<ObjectId> = (tree.items(store).iter().copied())
        .filter(|&item| store.class_of(item) == tree.text_label)
        .collect();
    let mut cited: HashSet<ObjectId> = HashSet::new();
    for (obj, reference) in store.referrers(&texts).found {
        for link in store.links(obj, reference) {
            if let LinkRef::Object(target) = link {
                cited.insert(target);
            }
        }
    }
    let messages = messages_of(store, models_of(store));
    let keys: HashSet<&str> = messages.into_iter().map(|(_, _, key)| key).collect();
    (texts.into_iter())
        .filter(|text| !cited.contains(text))
        .filter(|&text| {
            store
                .identifier_of(text)
                .is_none_or(|key| !keys.contains(key))
        })
        .collect()
}

/// What `label` names: its element, and the subclass it is for, if any. `None` if it designates
/// nothing, or a property that its class does not have.
fn named_by(
    store: &Store,
    tree: LabelTree,
    label: ObjectId,
) -> Option<(ObjectId, Option<ObjectId>)> {
    let element = target(store, label, tree.element)?;
    if tree.is_plain(store, label, element) {
        return Some((element, None));
    }
    let class = target(store, label, tree.class)?;
    (features_of(store, class).contains(&element)).then_some((element, Some(class)))
}

/// How the dialog names a label: by its element, as the configuration writes it, and its class;
/// by its first text without element.
fn label_name(store: &Store, tree: LabelTree, label: ObjectId) -> String {
    let written = |reference| link_text(store, label, reference);
    match (written(tree.element), written(tree.class)) {
        (Some(element), Some(class)) => format!("{element} ({class})"),
        (Some(element), None) => element,
        (None, _) => (store.children(label, tree.texts).iter())
            .find_map(|&text| match store.get(text, tree.text) {
                Value::Str(text) => Some(text.to_owned()),
                _ => None,
            })
            .unwrap_or_default(),
    }
}

/// Creates the labels missing and deletes those in excess, of the groups checked, in one
/// transaction.
pub(crate) fn synchronize(context: &mut AppContext, gaps: &ChosenGaps) {
    let Some(tree) = LabelTree::creatable(context) else {
        return;
    };
    sync::close(context, gaps, |edit, element| {
        let name = edit.store().identifier_of(element).map(str::to_owned);
        name.map_or(Ok(()), |name| tree.create_label(edit, element, &name))
    });
}

#[cfg(test)]
mod tests;
