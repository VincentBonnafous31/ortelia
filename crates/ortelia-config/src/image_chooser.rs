//! The image choosers of `app.json`: a choice dialog that shows the images of a folder. The field
//! that opens it gets the object that designates the image, declared at the end of a list if
//! there is none, or the path of the file.
//!
//! Only the declaration is checked here: the folder is read by ortelia-service when the dialog
//! opens.

use ortelia_model::metamodel::{AttrId, AttrType, ClassId, Model, RefId};

use crate::app::ImageChooserDef;
use crate::error::{ConfigError, DeclarationKind};
use crate::location::Errors;
use crate::object_list::{ObjectList, split_list};

/// An image chooser: an index in
/// [`CheckedApp::image_choosers`](crate::CheckedApp::image_choosers), wrapped like a
/// [`SetId`](crate::SetId).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ImageChooserId(pub(crate) usize);

impl ImageChooserId {
    pub fn index(self) -> usize {
        self.0
    }
}

/// A library of images built into Ortelia, that a chooser cites by its reserved name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageLibrary {
    /// The icons, one pictogram each, drawn in the colour the user chooses.
    Icons,
}

impl ImageLibrary {
    /// The library of reserved name `name` (`ortelia:icons`), if there is one.
    pub fn by_name(name: &str) -> Option<ImageLibrary> {
        (name == ImageLibrary::Icons.name()).then_some(ImageLibrary::Icons)
    }

    /// The reserved name, prefix included.
    pub fn name(self) -> &'static str {
        match self {
            ImageLibrary::Icons => "ortelia:icons",
        }
    }
}

/// An image chooser, checked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckedImageChooser {
    pub id: String,
    /// The list of the objects that designate the images: single containment references from the
    /// root, then a containment list. Never empty.
    pub target: Vec<RefId>,
    /// The class of the objects that the dialog declares: concrete, with an identifier.
    pub class: ClassId,
    /// The attribute of `class`, of type text, that holds the path of the file, relative to the
    /// folder of the file of its source.
    pub file: AttrId,
    /// The folder of the images, relative to the same folder: parts joined by `/`, none of them
    /// `.` nor `..`.
    pub folder: String,
    /// The library that the dialog also offers.
    pub library: Option<ImageLibrary>,
}

impl CheckedImageChooser {
    /// The references from the root to the object that holds the list, and the list.
    pub fn list(&self) -> (&[RefId], RefId) {
        split_list(&self.target)
    }
}

/// Checks the chooser `def`: `None` after an error, every one reported, or without root to check
/// its list against. `root`: the class of the root, if correct.
pub(crate) fn check_image_chooser(
    def: &ImageChooserDef,
    model: &Model,
    root: Option<ClassId>,
    errors: &mut Errors<'_>,
) -> Option<CheckedImageChooser> {
    let error_count = errors.len();
    let list = ObjectList {
        kind: DeclarationKind::Chooser,
        id: &def.id,
        target: &def.target,
        class: &def.class,
    };
    let (target, class) = list.check(model, root, errors);
    let file = class.and_then(|class| {
        let attr = model.class(class).attribute(&def.file).filter(|&attr| {
            // The identifier names the object: a path would be refused there (it holds a point).
            model.attribute(attr).attr_type() == AttrType::String
                && model.class(class).identifier() != Some(attr)
        });
        if attr.is_none() {
            errors.push(
                "file",
                ConfigError::ImageAttribute {
                    chooser: def.id.clone(),
                    file: def.file.clone(),
                    class: def.class.clone(),
                },
            );
        }
        attr
    });
    if !is_inner_folder(&def.folder) {
        errors.push(
            "folder",
            ConfigError::ImageFolder {
                chooser: def.id.clone(),
                folder: def.folder.clone(),
            },
        );
    }
    let library = def.library.as_deref().and_then(|name| {
        let library = ImageLibrary::by_name(name);
        if library.is_none() {
            errors.push(
                "library",
                ConfigError::UnknownImageLibrary {
                    chooser: def.id.clone(),
                    library: name.to_owned(),
                },
            );
        }
        library
    });
    (errors.len() == error_count).then_some(CheckedImageChooser {
        id: def.id.clone(),
        target: target?,
        class: class?,
        file: file?,
        folder: def.folder.clone(),
        library,
    })
}

/// `true` if `folder` is a relative path that stays below its start, written the same way on
/// every system: parts joined by `/`, without `.`, `..`, a drive (`C:`) nor a `\`.
fn is_inner_folder(folder: &str) -> bool {
    !folder.contains(['\\', ':'])
        && (folder.split('/')).all(|part| !matches!(part, "" | "." | ".."))
}
