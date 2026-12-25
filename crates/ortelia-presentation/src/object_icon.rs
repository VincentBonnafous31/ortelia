//! The icon of an object: the icon by default of the section `icon` of the presentation of its
//! class, replaced by the icon of the first rule whose condition holds, and the decorations whose
//! conditions hold, each in its corner (specification `icons`).
//!
//! [`ObjectIcons`] looks up the section of each class once, at the creation of the widget, like
//! [`ObjectLabels`](crate::object_label::ObjectLabels): the icon of a visible row is then an
//! evaluation of a few conditions. Unlike a label, an icon does not depend on the language.

use ortelia_config::{CheckedApp, CheckedIconSection, Corner, IconId, SetId};
use ortelia_model::condition::{holds, reach};
use ortelia_model::metamodel::{ClassId, Model};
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
    /// One section per class of the model, by the index of the class; `None` for a class without
    /// a section, or not among the classes of the widget.
    sections: Vec<Option<CheckedIconSection>>,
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
        let mut sections = vec![None; model.classes().len()];
        for &class in classes {
            sections[class.index()] = app.icon_of(model, set, class).cloned();
        }
        ObjectIcons { sections }
    }

    /// The icon of `obj`, computed now from its current values in the document (not those of the
    /// working copy of a form); `None` without an icon nor a decoration, so that the interface
    /// keeps no room for it. An attribute `image` comes first, if `images` has its file.
    pub(crate) fn icon(
        &self,
        store: &Store,
        obj: ObjectId,
        images: Option<Images<'_>>,
    ) -> Option<ObjectIcon> {
        let section = self.sections[store.class_of(obj).index()].as_ref()?;
        let declared = || {
            (section.rules.iter())
                .find(|(condition, _)| holds(condition, store, obj, &Edits::default()))
                .map(|&(_, icon)| icon)
                .or(section.default_icon)
        };
        let icon = (image_of(section, store, obj, images).map(IconImage::File))
            .or_else(|| declared().map(IconImage::Declared));
        let decorations: Vec<(IconId, Corner)> = section
            .decorations
            .iter()
            .filter(|d| holds(&d.condition, store, obj, &Edits::default()))
            .map(|d| (d.icon, d.corner))
            .collect();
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
