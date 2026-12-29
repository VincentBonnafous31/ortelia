//! The icon of an object: the icon by default of the section `icon` of the presentation of its
//! class, replaced by the icon of the first rule whose condition holds, and the decorations whose
//! conditions hold, each in its corner (specification `icons`).
//!
//! [`ObjectIcons`] looks up the section of each class once, at the creation of the widget, like
//! [`ObjectLabels`](crate::object_label::ObjectLabels): the icon of a visible row is then an
//! evaluation of a few conditions. Unlike a label, an icon does not depend on the language.
//!
//! [`CellIcons`] gives those of the cells of a column of a table, on the object of the row: the
//! icon of this object, or that of a section of the column.

use ortelia_config::{
    CheckedApp, CheckedColumnIcon, CheckedCondition, CheckedIconSection, Corner, IconId, SetId,
};
use ortelia_model::condition::{Evaluator, holds, reach};
use ortelia_model::metamodel::{ClassId, Model, RefId};
use ortelia_model::store::{ObjectId, Store};
use ortelia_model::validation::Edits;
use ortelia_model::value::Value;

use crate::images::{FileImage, Images};

/// The image of an icon.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IconImage {
    /// An icon declared: an index in [`AppState::icons`](crate::AppState::icons).
    Declared(IconId),
    /// The image of a file that the object designates.
    File(FileImage),
}

/// The icon of an object, for the interface: its icon, if any, and its decorations, in the order
/// of the presentation. Never both empty: an object without either has no `ObjectIcon`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObjectIcon {
    pub icon: Option<IconImage>,
    /// Their icons, and their corners.
    pub decorations: Vec<(IconId, Corner)>,
}

/// The icons of the objects of a set of classes.
#[derive(Debug, Clone)]
pub(crate) struct ObjectIcons {
    /// The different sections: the classes that inherit the same one share it, and with it what
    /// its conditions count among the neighbours of an object.
    sections: Vec<CheckedIconSection>,
    /// For each class of the model, the place of its section; `None` for a class without a
    /// section, or not among the classes of the widget.
    places: Vec<Option<usize>>,
}

impl ObjectIcons {
    /// The icons of the objects of `classes`: for each one, the section of its presentation or
    /// of its nearest super class that declares one, in the set `set` or its parents.
    pub(crate) fn new(
        app: &CheckedApp,
        model: &Model,
        set: SetId,
        classes: &[ClassId],
    ) -> ObjectIcons {
        let sections =
            (classes.iter()).filter_map(|&class| Some((class, app.icon_of(model, set, class)?)));
        ObjectIcons::of(model, sections)
    }

    /// The icons that `sections` gives for the objects of each class.
    fn of<'s>(
        model: &Model,
        sections: impl Iterator<Item = (ClassId, &'s CheckedIconSection)>,
    ) -> ObjectIcons {
        let mut icons = ObjectIcons {
            sections: Vec::new(),
            places: vec![None; model.classes().len()],
        };
        for (class, section) in sections {
            let known = icons.sections.iter().position(|other| other == section);
            icons.places[class.index()] = Some(known.unwrap_or(icons.sections.len()));
            if known.is_none() {
                icons.sections.push(section.clone());
            }
        }
        icons
    }

    /// The icon of `obj`, computed now from its values in `store` (not those of the working copy
    /// of a form, unless they are in `store`); `None` without an icon nor a decoration, so that
    /// the interface keeps no room for it. An attribute `image` comes first, if `images` has its
    /// file.
    pub(crate) fn icon(
        &self,
        store: &Store,
        obj: ObjectId,
        images: Option<Images<'_>>,
    ) -> Option<ObjectIcon> {
        let section = self.section(store, obj)?;
        section_icon(section, store, obj, images)
    }

    /// The same, for one of many objects of `store`, whose conditions `evaluator` reads.
    pub(crate) fn icon_among(
        &self,
        store: &Store,
        evaluator: &mut Evaluator<'_>,
        obj: ObjectId,
        images: Option<Images<'_>>,
    ) -> Option<ObjectIcon> {
        let section = self.section(store, obj)?;
        let chosen = Chosen::of(section, |c| evaluator.holds(c, obj, &Edits::default()));
        chosen.icon(section, store, obj, images)
    }

    /// `true` if the icon of `obj` depends on an object that it designates by a non-containment
    /// reference.
    pub(crate) fn follows_links(&self, store: &Store, obj: ObjectId) -> bool {
        let model = store.model();
        let links = |via: &[RefId]| via.iter().any(|&r| !model.reference(r).is_containment());
        self.section(store, obj).is_some_and(|section| {
            section.image.as_ref().is_some_and(|(via, _)| links(via))
                || conditions(section).any(|condition| condition.follows_links(model))
        })
    }

    /// The section that gives the icon of `obj`.
    fn section(&self, store: &Store, obj: ObjectId) -> Option<&CheckedIconSection> {
        let place = self.places[store.class_of(obj).index()]?;
        Some(&self.sections[place])
    }
}

/// The icons of the cells of a column of a table.
#[derive(Debug, Clone)]
pub(crate) struct CellIcons {
    icons: ObjectIcons,
    /// See [`CellIcons::prepare`].
    chosen: Option<ChosenRows>,
}

impl CellIcons {
    /// The icons that `declared` gives for the rows of each class, in the set `set`.
    pub(crate) fn new<'s>(
        app: &'s CheckedApp,
        model: &Model,
        set: SetId,
        declared: impl Iterator<Item = (ClassId, &'s CheckedColumnIcon)>,
    ) -> CellIcons {
        let sections = declared.filter_map(|(class, icon)| {
            let section = match icon {
                CheckedColumnIcon::Object => app.icon_of(model, set, class)?,
                CheckedColumnIcon::Conditional(section) => section,
            };
            Some((class, section))
        });
        CellIcons {
            icons: ObjectIcons::of(model, sections),
            chosen: None,
        }
    }

    /// The icons of the objects of a list of `class`, in the set `set`.
    pub(crate) fn of_objects(
        app: &CheckedApp,
        model: &Model,
        set: SetId,
        class: ClassId,
    ) -> CellIcons {
        let classes: Vec<ClassId> = (model.concrete_classes_of(class))
            .map(|class| class.id())
            .collect();
        CellIcons {
            icons: ObjectIcons::new(app, model, set, &classes),
            chosen: None,
        }
    }

    /// For the objects `objects` of the list, at a new revision: if a condition compares an
    /// object to its neighbours, keeps what the conditions choose for each of them. Evaluated one
    /// by one, each would read the whole list again. The other icons are computed when they are
    /// asked, for the rows shown only.
    pub(crate) fn prepare(&mut self, store: &Store, objects: &[ObjectId]) {
        self.chosen = self.choose_all(store, objects);
    }

    fn choose_all(&self, store: &Store, objects: &[ObjectId]) -> Option<ChosenRows> {
        let mut conditions = self.icons.sections.iter().flat_map(conditions);
        if !conditions.any(CheckedCondition::reads_neighbours) {
            return None;
        }
        let mut evaluator = Evaluator::new(store);
        let mut chosen = ChosenRows::default();
        for &obj in objects {
            chosen.push(match self.icons.section(store, obj) {
                Some(section) => {
                    Chosen::of(section, |c| evaluator.holds(c, obj, &Edits::default()))
                }
                None => Chosen::default(),
            });
        }
        Some(chosen)
    }

    /// `true` if [`CellIcons::prepare`] kept something.
    #[cfg(test)]
    pub(crate) fn is_prepared(&self) -> bool {
        self.chosen.is_some()
    }

    /// The icon of the row of `obj`, the object at `position` of the list.
    pub(crate) fn icon(
        &self,
        store: &Store,
        obj: ObjectId,
        position: usize,
        images: Option<Images<'_>>,
    ) -> Option<ObjectIcon> {
        let section = self.icons.section(store, obj)?;
        match &self.chosen {
            Some(chosen) => (chosen.at(position).clone()).icon(section, store, obj, images),
            None => section_icon(section, store, obj, images),
        }
    }
}

/// What the conditions choose for each object of a list. The rows share a few different choices.
#[derive(Debug, Clone, Default)]
struct ChosenRows {
    choices: Vec<Chosen>,
    /// For each object, the index of its choice in `choices`.
    rows: Vec<u32>,
}

impl ChosenRows {
    fn push(&mut self, chosen: Chosen) {
        let known = self.choices.iter().position(|c| *c == chosen);
        let index = known.unwrap_or_else(|| {
            self.choices.push(chosen);
            self.choices.len() - 1
        });
        self.rows.push(index as u32);
    }

    fn at(&self, position: usize) -> &Chosen {
        &self.choices[self.rows[position] as usize]
    }
}

/// What the conditions of a section choose for an object: the icon of its first rule that holds,
/// or its default, and its decorations that hold.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Chosen {
    icon: Option<IconId>,
    decorations: Vec<(IconId, Corner)>,
}

impl Chosen {
    /// What `section` chooses; `holds` evaluates a condition for the object.
    fn of(
        section: &CheckedIconSection,
        mut holds: impl FnMut(&CheckedCondition) -> bool,
    ) -> Chosen {
        let rule = section.rules.iter().find(|(condition, _)| holds(condition));
        let icon = rule.map(|&(_, icon)| icon).or(section.default_icon);
        let decorations = (section.decorations.iter())
            .filter(|d| holds(&d.condition))
            .map(|d| (d.icon, d.corner))
            .collect();
        Chosen { icon, decorations }
    }

    /// The icon of `obj`: the image of its file, if `section` has one for it, comes before the
    /// icon chosen. `None` without an icon nor a decoration.
    fn icon(
        self,
        section: &CheckedIconSection,
        store: &Store,
        obj: ObjectId,
        images: Option<Images<'_>>,
    ) -> Option<ObjectIcon> {
        let image = image_of(section, store, obj, images).map(IconImage::File);
        let icon = image.or(self.icon.map(IconImage::Declared));
        let decorations = self.decorations;
        (icon.is_some() || !decorations.is_empty()).then_some(ObjectIcon { icon, decorations })
    }
}

/// The icon that `section` gives to `obj`, computed now.
fn section_icon(
    section: &CheckedIconSection,
    store: &Store,
    obj: ObjectId,
    images: Option<Images<'_>>,
) -> Option<ObjectIcon> {
    let chosen = Chosen::of(section, |c| holds(c, store, obj, &Edits::default()));
    chosen.icon(section, store, obj, images)
}

/// The conditions of `section`.
fn conditions(section: &CheckedIconSection) -> impl Iterator<Item = &CheckedCondition> {
    let rules = section.rules.iter().map(|(condition, _)| condition);
    rules.chain(section.decorations.iter().map(|d| &d.condition))
}

/// The image of the file that the attribute `image` of `section` gives for `obj`.
fn image_of(
    section: &CheckedIconSection,
    store: &Store,
    obj: ObjectId,
    images: Option<Images<'_>>,
) -> Option<FileImage> {
    let (via, attr) = section.image.as_ref()?;
    let holder = reach(store, obj, via, &Edits::default())?;
    let Value::Str(file) = store.get(holder, *attr) else {
        return None;
    };
    images?.of(holder, file)
}

#[cfg(test)]
mod tests;
