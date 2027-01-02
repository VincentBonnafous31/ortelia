//! The sections of a presentation written by Ortelia when their box is checked, in the window of
//! design (`"prefill": "ortelia:presentation"`, specification `presentation-editor`).
//!
//! A section is written as it applies to its class: a copy of the nearest one declared, by the
//! same rule as an application that runs (the set, then its parents, and in each one the class,
//! then its ancestors), else what the model gives. A section that neither gives is created empty.

use std::collections::HashMap;
use std::sync::Arc;

use ortelia_config::{CheckedWidget, Shown, default_widget_of};
use ortelia_model::draft::{Cutting, Draft};
use ortelia_model::metamodel::{AttrType, BuiltinModel, Class, ClassId, Model, RefId};
use ortelia_model::store::{ObjectId, Store};
use ortelia_model::value::Value;

use crate::configuration;
use crate::form::designated;

/// The model edited, as far as it compiles.
#[derive(Debug, Clone)]
pub(crate) struct EditedClasses {
    pub(crate) model: Arc<Model>,
    /// The class compiled from each object `Class` of the document.
    pub(crate) classes: Arc<HashMap<ObjectId, ClassId>>,
}

/// The working copy in which a section is created.
pub(crate) struct Copy<'a> {
    pub(crate) document: &'a Store,
    pub(crate) draft: &'a Draft,
    /// The object of the document whose content is the draft.
    pub(crate) shown: ObjectId,
    /// The set that the set shown extends in the working copy, if it was chosen there.
    pub(crate) extends: Option<Option<ObjectId>>,
}

/// The presentations of a set, and the store that holds them: the draft if it copies them.
struct SetRead<'a> {
    store: &'a Store,
    presentations: Vec<ObjectId>,
}

impl Copy<'_> {
    /// The presentation `obj` of the draft, where its class and its container are read: the holder of
    /// the draft stands for the object shown, without its links.
    fn place(&self, obj: ObjectId) -> (&Store, ObjectId) {
        if obj == self.draft.holder() {
            (self.document, self.shown)
        } else {
            (self.draft.store(), obj)
        }
    }

    /// The object `Class` of the presentation `obj` of the draft.
    fn class_of(&self, obj: ObjectId) -> Option<ObjectId> {
        let (store, obj) = self.place(obj);
        let reference = (store.model().class(store.class_of(obj))).reference("class")?;
        designated(self.document, store, obj, reference)
    }

    /// The set of the presentation `obj` of the draft, that is what holds it: this holder in the
    /// document, the reference of the presentations, and the other ones.
    fn own_set(&self, obj: ObjectId) -> Option<(ObjectId, RefId, SetRead<'_>)> {
        let in_draft = obj != self.draft.holder();
        let (store, obj) = self.place(obj);
        let (holder, list) = store.container(obj)?;
        let others = store.children(holder, list).iter().copied();
        let set = SetRead {
            store,
            presentations: others.filter(|&other| other != obj).collect(),
        };
        let holder = if in_draft {
            (holder == self.draft.holder()).then_some(self.shown)?
        } else {
            holder
        };
        Some((holder, list, set))
    }

    /// The set of the presentation `obj`, then the sets it takes its presentations from, down to the
    /// default one.
    fn sets(&self, obj: ObjectId) -> Vec<SetRead<'_>> {
        let document = self.document;
        let model = document.model();
        let of_document = |holder, list| SetRead {
            store: document,
            presentations: document.children(holder, list).to_vec(),
        };
        let (Some((default, items)), Some((holder, list, own))) =
            (default_set(document), self.own_set(obj))
        else {
            return Vec::new();
        };
        let named = model.builtin_class(BuiltinModel::App, "PresentationSet");
        let references = named.and_then(|class| {
            let class = model.class(class);
            Some((
                class.reference("extends")?,
                class.reference("presentations")?,
            ))
        });
        if list == items {
            return vec![own];
        }
        let Some((extends, presentations)) = references.filter(|r| r.1 == list) else {
            return Vec::new();
        };
        let mut sets = vec![own];
        let mut seen = vec![holder];
        let link = |obj| designated(document, document, obj, extends);
        let mut parent = self.extends.unwrap_or_else(|| link(holder));
        // A set that extends itself is an error of the configuration: each one is read once.
        while let Some(set) = parent.filter(|set| !seen.contains(set)) {
            seen.push(set);
            sets.push(of_document(set, presentations));
            parent = link(set);
        }
        sets.push(of_document(default, items));
        sets
    }

    /// The nearest section `section` declared for `class`, the class of the presentation `obj`,
    /// copied.
    fn nearest(&self, obj: ObjectId, class: ObjectId, section: RefId) -> Option<Cutting> {
        let document = self.document;
        let super_class =
            (document.model().class(document.class_of(class))).reference("superClass");
        let mut classes = vec![class];
        while let Some(parent) =
            super_class.and_then(|r| designated(document, document, *classes.last()?, r))
            && !classes.contains(&parent)
        {
            classes.push(parent);
        }
        let owner = section.owner();
        self.sets(obj).into_iter().find_map(|set| {
            let of = document.model().class(owner).reference("class")?;
            classes.iter().find_map(|&class| {
                let mut presentations = set.presentations.iter();
                let found = presentations.find(|&&obj| {
                    designated(document, set.store, obj, of) == Some(class)
                        && !set.store.children(obj, section).is_empty()
                })?;
                let section = set.store.children(*found, section)[0];
                Some(Cutting::of(set.store, section))
            })
        })
    }
}

/// The object that holds the presentations of the default set, and its list.
pub(crate) fn default_set(store: &Store) -> Option<(ObjectId, RefId)> {
    let application = configuration::application(store)?;
    let model = store.model();
    let held = (model.class(store.class_of(application))).reference("presentations")?;
    let holder = *store.children(application, held).first()?;
    let items = model.class(store.class_of(holder)).reference("items")?;
    Some((holder, items))
}

/// The paths that the model gives to a section, and where they are written in it.
#[derive(Default)]
pub(crate) struct Paths {
    /// The list of the section, and the class of its objects, each with a path; `None` for a
    /// section with a path of its own.
    list: Option<(&'static str, &'static str)>,
    /// Each path, with the class of the widget written with it: that of a date, whose format is
    /// then the only thing left to choose.
    paths: Vec<(String, Option<&'static str>)>,
}

/// What the section `section` written for a class starts with.
pub(crate) enum Prefilled {
    /// The section that the class has without it.
    Inherited(Cutting),
    /// What the model gives.
    Deduced(Paths),
}

/// What the section `section` of the presentation `presentation` of the draft starts with.
pub(crate) fn section(
    copy: &Copy<'_>,
    edited: Option<&EditedClasses>,
    presentation: ObjectId,
    section: RefId,
) -> Prefilled {
    let Some(class) = copy.class_of(presentation) else {
        return Prefilled::Deduced(Paths::default());
    };
    if let Some(cutting) = copy.nearest(presentation, class, section) {
        return Prefilled::Inherited(cutting);
    }
    let compiled = edited.and_then(|edited| {
        let class = *edited.classes.get(&class)?;
        Some((&*edited.model, edited.model.class(class)))
    });
    let name = copy.document.model().reference(section).name();
    Prefilled::Deduced(
        compiled.map_or_else(Paths::default, |(model, class)| paths(model, class, name)),
    )
}

/// The paths that the model gives to the section of name `section` of the class `class`.
fn paths(model: &Model, class: &Class, section: &str) -> Paths {
    let attributes = || (class.attributes().iter()).map(|a| (a.name().to_owned(), None));
    let fields = || {
        class.attributes().iter().map(|a| {
            let widget = match default_widget_of(model, Shown::Attribute(a.id())) {
                CheckedWidget::Date(_) => Some("DateField"),
                CheckedWidget::DateTime(_) => Some("DateTimeField"),
                _ => None,
            };
            (a.name().to_owned(), widget)
        })
    };
    let references = |contained: bool| {
        (class.references().iter())
            .filter(move |r| r.is_containment() == contained)
            .map(|r| (r.name().to_owned(), None))
    };
    let (list, paths) = match section {
        "table" => (Some(("columns", "Column")), attributes().collect()),
        "form" => {
            let paths = fields().chain(references(false)).collect();
            (Some(("elements", "Field")), paths)
        }
        "tree" => (Some(("children", "TreeChild")), references(true).collect()),
        "label" => {
            let text = || {
                (class.attributes().iter())
                    .find(|a| a.single_type() == Some(AttrType::String))
                    .map(|a| a.id())
            };
            let named = class.identifier().or_else(text);
            let named = named.map(|attr| (model.attribute(attr).name().to_owned(), None));
            (None, named.into_iter().collect())
        }
        _ => return Paths::default(),
    };
    Paths { list, paths }
}

impl Paths {
    /// Writes them in the section `obj` of `draft`, just created.
    pub(crate) fn write(&self, model: &Model, draft: &mut Draft, obj: ObjectId) {
        let class = model.class(draft.store().class_of(obj));
        // A table starts with a filter and a counter, whatever the model gives.
        if model.builtin_class(BuiltinModel::App, "TableSection") == Some(class.id()) {
            for option in ["filter", "counter"].map(|name| class.attribute(name)) {
                let set = draft.set(obj, option.expect("an option"), Value::Bool(true));
                set.expect("an option is a boolean");
            }
        }
        let item = self.list.and_then(|(list, item)| {
            Some((
                class.reference(list)?,
                model.builtin_class(BuiltinModel::App, item)?,
            ))
        });
        for (text, widget) in &self.paths {
            let holder = match item {
                Some((list, item)) => draft.create(obj, list, item),
                None => Some(obj),
            };
            let Some(holder) = holder else { continue };
            let path = model
                .class(draft.store().class_of(holder))
                .attribute("path");
            if let Some(path) = path {
                let set = draft.set(holder, path, Value::Str(text));
                set.expect("a path is a text");
            }
            let widget = widget.and_then(|widget| {
                let holder_class = model.class(draft.store().class_of(holder));
                Some((
                    holder_class.reference("widget")?,
                    model.builtin_class(BuiltinModel::App, widget)?,
                ))
            });
            if let Some((reference, widget)) = widget {
                draft.create(holder, reference, widget);
            }
        }
    }
}
