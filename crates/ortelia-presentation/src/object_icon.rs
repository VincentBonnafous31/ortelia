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
use ortelia_model::condition::{Evaluator, reach};
use ortelia_model::metamodel::{ClassId, Model, RefId};
use ortelia_model::store::{ObjectId, Store};
use ortelia_model::validation::Edits;
use ortelia_model::value::Value;

use crate::images::{FileImage, Images};
use crate::sections::{ClassSections, ListSections, Section, choice, choice_among};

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
pub(crate) struct ObjectIcons(ClassSections<CheckedIconSection>);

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
        ObjectIcons(ClassSections::new(model, sections))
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
        let section = self.0.of(store, obj)?;
        choice(section, store, obj).icon(section, store, obj, images)
    }

    /// The same, for one of many objects of `store`, whose conditions `evaluator` reads.
    pub(crate) fn icon_among(
        &self,
        store: &Store,
        evaluator: &mut Evaluator<'_>,
        obj: ObjectId,
        images: Option<Images<'_>>,
    ) -> Option<ObjectIcon> {
        icon_among(self.0.of(store, obj)?, store, evaluator, obj, images)
    }

    /// `true` if the icon of `obj` depends on an object that it designates by a non-containment
    /// reference.
    pub(crate) fn follows_links(&self, store: &Store, obj: ObjectId) -> bool {
        let section = self.0.of(store, obj);
        section.is_some_and(|section| section.follows_links(store.model()))
    }
}

/// The icons of the cells of a column of a table.
#[derive(Debug, Clone)]
pub(crate) struct CellIcons(ListSections<CheckedIconSection>);

impl CellIcons {
    /// The icons that `declared` gives for the rows of each class, in the set `set`.
    pub(crate) fn new<'s>(
        app: &'s CheckedApp,
        model: &Model,
        set: SetId,
        declared: impl Iterator<Item = (ClassId, &'s CheckedColumnIcon)>,
    ) -> CellIcons {
        let sections = declared.filter_map(|(class, icon)| {
            Some((class, column_section(app, model, set, class, icon)?))
        });
        CellIcons(ListSections::new(ClassSections::new(model, sections)))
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
        let ObjectIcons(sections) = ObjectIcons::new(app, model, set, &classes);
        CellIcons(ListSections::new(sections))
    }

    /// See [`ListSections::prepare`]. The other icons are computed when they are asked, for the
    /// rows shown only.
    pub(crate) fn prepare(&mut self, store: &Store, objects: &[ObjectId]) {
        self.0.prepare(store, objects);
    }

    #[cfg(test)]
    pub(crate) fn is_prepared(&self) -> bool {
        self.0.is_prepared()
    }

    /// The icon of the row of `obj`, the object at `position` of the list.
    pub(crate) fn icon(
        &self,
        store: &Store,
        obj: ObjectId,
        position: usize,
        images: Option<Images<'_>>,
    ) -> Option<ObjectIcon> {
        let (section, chosen) = self.0.chosen(store, obj, position)?;
        chosen.icon(section, store, obj, images)
    }
}

/// The section that gives the icon `icon` of a column for the objects of `class`, in the set `set`:
/// that of these objects, or its own.
pub(crate) fn column_section<'s>(
    app: &'s CheckedApp,
    model: &Model,
    set: SetId,
    class: ClassId,
    icon: &'s CheckedColumnIcon,
) -> Option<&'s CheckedIconSection> {
    match icon {
        CheckedColumnIcon::Object => app.icon_of(model, set, class),
        CheckedColumnIcon::Conditional(section) => Some(section),
    }
}

/// The icon that `section` gives to `obj`, one of many objects of `store`, whose conditions
/// `evaluator` reads.
pub(crate) fn icon_among(
    section: &CheckedIconSection,
    store: &Store,
    evaluator: &mut Evaluator<'_>,
    obj: ObjectId,
    images: Option<Images<'_>>,
) -> Option<ObjectIcon> {
    choice_among(section, evaluator, obj).icon(section, store, obj, images)
}

impl Section for CheckedIconSection {
    type Choice = Chosen;

    fn conditions(&self) -> impl Iterator<Item = &CheckedCondition> {
        let rules = self.rules.iter().map(|(condition, _)| condition);
        rules.chain(self.decorations.iter().map(|d| &d.condition))
    }

    fn choose(&self, mut holds: impl FnMut(&CheckedCondition) -> bool) -> Chosen {
        let rule = self.rules.iter().find(|(condition, _)| holds(condition));
        let icon = rule.map(|&(_, icon)| icon).or(self.default_icon);
        let decorations = (self.decorations.iter())
            .filter(|d| holds(&d.condition))
            .map(|d| (d.icon, d.corner))
            .collect();
        Chosen { icon, decorations }
    }

    fn follows_links(&self, model: &Model) -> bool {
        let link = |&r: &RefId| !model.reference(r).is_containment();
        (self.image.as_ref()).is_some_and(|(via, _)| via.iter().any(link))
            || self
                .conditions()
                .any(|condition| condition.follows_links(model))
    }
}

/// What the conditions of a section choose for an object: the icon of its first rule that holds,
/// or its default, and its decorations that hold.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Chosen {
    icon: Option<IconId>,
    decorations: Vec<(IconId, Corner)>,
}

impl Chosen {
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
