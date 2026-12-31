//! The choosers of `app.json`: a choice dialog, cited by the descriptions of properties
//! (`chooser` of a `features` entry), that shows a tree of the objects from a source and gives
//! back a dotted path or an object.
//!
//! The source is checked here when it is absolute; `.` (the object shown) and `..` (its
//! container) are found when the dialog opens, as is the container that an origin names.
//!
//! The choosers of the other kinds show images (`image_chooser`) or ask the system for a file
//! (`file_chooser`): all are declared in the same list, and cited by the same key.

use ortelia_model::condition::CheckedCondition;
use ortelia_model::metamodel::{AttrType, ClassId, Model, RefId};
use ortelia_model::validation::Feature;

use crate::app::{ChooserDef, ChooserResult, TreeChooserDef};
use crate::check::{Crossing, PathError, follow_segments, path_segments};
use crate::declared::Declared;
use crate::error::ConfigError;
use crate::file_chooser::{CheckedFileChooser, FileChooserId, check_file_chooser};
use crate::form::FillFault;
use crate::icon::condition_errors;
use crate::image_chooser::{CheckedImageChooser, ImageChooserId, check_image_chooser};
use crate::location::Errors;
use crate::object_list::{designates, holds_path};
use crate::sets::{SetId, SetNames};

/// A tree chooser: an index in [`CheckedApp::choosers`](crate::CheckedApp::choosers), wrapped like a
/// [`SetId`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ChooserId(pub(crate) usize);

impl ChooserId {
    pub fn index(self) -> usize {
        self.0
    }
}

/// The chooser that a description cites, by its kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CitedChooser {
    Tree(ChooserId),
    Image(ImageChooserId),
    File(FileChooserId),
}

/// The choosers of the application, once checked.
// One list per kind, rather than a list of an enum: what works on a tree chooser cannot be given
// another kind, and the compiler checks it, as separate classes would in Java.
#[derive(Debug)]
pub(crate) struct Choosers {
    cited: Declared<CitedChooser>,
    pub(crate) trees: Vec<CheckedChooser>,
    pub(crate) images: Vec<CheckedImageChooser>,
    pub(crate) files: Vec<CheckedFileChooser>,
}

impl Choosers {
    /// The chooser that the key `chooser` cites by `id`: as [`Declared::cited`].
    pub(crate) fn cited(
        &self,
        id: Option<&str>,
        errors: &mut Errors<'_>,
        model: &Model,
        feature: Feature,
        unknown: impl FnOnce(String) -> ConfigError,
        mismatch: impl FnOnce(String) -> ConfigError,
    ) -> Option<CitedChooser> {
        let fits = |cited: &CitedChooser| match *cited {
            CitedChooser::Tree(id) => fits(&self.trees[id.0], model, feature),
            // The object that designates the image, or the path of the file.
            CitedChooser::Image(id) => designates(model, feature, self.images[id.0].class),
            CitedChooser::File(_) => {
                matches!(feature, Feature::Attribute(attr) if holds_path(model, attr))
            }
        };
        let index = (self.cited).cited(id, "chooser", errors, fits, unknown, mismatch)?;
        Some(self.cited.checked[index])
    }

    /// The tree chooser `id`, if it answers by a path. `Ok(None)`: its declaration has an error,
    /// already reported.
    pub(crate) fn path_chooser(&self, id: &str) -> Result<Option<ChooserId>, FillFault> {
        let chooser = || id.to_owned();
        match self.cited.find(id) {
            Err(()) => Err(FillFault::UnknownChooser { chooser: chooser() }),
            Ok(None) => Ok(None),
            Ok(Some((_, &CitedChooser::Tree(tree))))
                if self.trees[tree.0].result == ChooserResult::Path =>
            {
                Ok(Some(tree))
            }
            Ok(Some(_)) => Err(FillFault::ChooserResult { chooser: chooser() }),
        }
    }
}

/// A tree chooser, checked.
#[derive(Debug, Clone, PartialEq)]
pub struct CheckedChooser {
    pub id: String,
    /// The set of presentations of its tree: children, labels, icons.
    pub set: SetId,
    /// The object at the top of its tree.
    pub source: ChooserSource,
    /// The classes that can be chosen, each with the condition its objects must meet; an object
    /// can be chosen if its class is one of them, or a subclass.
    pub selectable: Vec<(ClassId, Option<CheckedCondition>)>,
    pub result: ChooserResult,
}

/// The object at the top of the tree of a chooser.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChooserSource {
    /// `.`: the object shown by the form of the field.
    Shown,
    /// `..`: the container of the object shown.
    Container,
    /// `/` (empty) or `/r1/…/rn`: single containment references from the root.
    Absolute(Vec<RefId>),
    /// The nearest container of the object of the field, itself included, of one of these
    /// classes (or of a subclass), then the object that its single references reach.
    Origins(Vec<Origin>),
}

/// A class of containers, and the references from it to the source.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Origin {
    pub class: ClassId,
    pub path: Vec<RefId>,
}

/// Checks the choosers of every kind: each identifier once. Every error is reported; a chooser
/// with an error is left out. `root`: the class of the root, if correct.
pub(crate) fn check_choosers(
    defs: &[ChooserDef],
    model: &Model,
    root: Option<ClassId>,
    sets: &SetNames,
    errors: &mut Errors<'_>,
) -> Choosers {
    let mut choosers = Choosers {
        cited: Declared::new(),
        trees: Vec::new(),
        images: Vec::new(),
        files: Vec::new(),
    };
    for (index, def) in defs.iter().enumerate() {
        let id = || def.id().to_owned();
        let earlier = (defs[..index].iter())
            .filter(|d| d.id() == def.id())
            .count();
        let errors = &mut errors.at(&format!("choosers[{index}]"));
        // Reported once, at the second declaration; the first one stands.
        if earlier == 1 {
            errors.push("id", ConfigError::DuplicateChooser { chooser: id() });
        }
        if earlier > 0 {
            continue;
        }
        let cited = match def {
            ChooserDef::TreeChooser(def) => {
                check_tree_chooser(def, model, root, sets, errors).map(|checked| {
                    choosers.trees.push(checked);
                    CitedChooser::Tree(ChooserId(choosers.trees.len() - 1))
                })
            }
            ChooserDef::ImageChooser(def) => {
                check_image_chooser(def, model, root, errors).map(|checked| {
                    choosers.images.push(checked);
                    CitedChooser::Image(ImageChooserId(choosers.images.len() - 1))
                })
            }
            ChooserDef::FileChooser(def) => check_file_chooser(def, errors).map(|checked| {
                choosers.files.push(checked);
                CitedChooser::File(FileChooserId(choosers.files.len() - 1))
            }),
        };
        choosers.cited.add(id(), cited);
    }
    choosers
}

/// Checks a tree chooser: a declared set, a source, at least one selectable class, each a class
/// of the model with a condition checked against it. `None` after an error, every one reported,
/// or without root to check its source against.
fn check_tree_chooser(
    def: &TreeChooserDef,
    model: &Model,
    root: Option<ClassId>,
    sets: &SetNames,
    errors: &mut Errors<'_>,
) -> Option<CheckedChooser> {
    let id = || def.id.clone();
    let error_count = errors.len();
    let set = sets.resolve(
        def.presentations.as_deref(),
        "presentations",
        errors,
        || ConfigError::UnknownChooserSet {
            chooser: id(),
            set: def.presentations.clone().unwrap_or_default(),
        },
    );
    let source = match (&def.source, &def.origins[..]) {
        (Some(source), []) => check_source(def, source, model, root, errors),
        (None, [_, ..]) => check_origins(def, model, errors),
        _ => {
            errors.push_here(ConfigError::ChooserStart { chooser: id() });
            None
        }
    };
    if def.selectable.is_empty() {
        errors.push(
            "selectable",
            ConfigError::NoSelectableClass { chooser: id() },
        );
    }
    let mut selectable = Vec::new();
    for (position, entry) in def.selectable.iter().enumerate() {
        let unknown = || ConfigError::UnknownSelectableClass {
            chooser: id(),
            class: entry.class.clone(),
        };
        let class = {
            let errors = &mut errors.at(&format!("selectable[{position}]"));
            crate::check::find_class(model, &entry.class, "class", errors, unknown)
        };
        let Some(class) = class else {
            continue;
        };
        let when = entry.when.as_ref().and_then(|when| {
            let location = format!("selectable[{position}].when");
            let (condition, found) = condition_errors(model, class, when, &location);
            for (place, key, error) in found {
                errors.at(&place).push(
                    key,
                    ConfigError::ChooserCondition {
                        chooser: id(),
                        class: entry.class.clone(),
                        error: Box::new(error),
                    },
                );
            }
            condition
        });
        selectable.push((class, when));
    }
    let source = source.filter(|_| errors.len() == error_count)?;
    Some(CheckedChooser {
        id: id(),
        set,
        source,
        selectable,
        result: def.result,
    })
}

/// Checks the source of a chooser: `.`, `..`, `/`, or single containment references from the
/// class of the root, as the data of a tree. `None` after an error, or without root to check an
/// absolute source against.
fn check_source(
    def: &TreeChooserDef,
    source: &str,
    model: &Model,
    root: Option<ClassId>,
    errors: &mut Errors<'_>,
) -> Option<ChooserSource> {
    let chooser = || def.id.clone();
    match source {
        "." => return Some(ChooserSource::Shown),
        ".." => return Some(ChooserSource::Container),
        "/" => return Some(ChooserSource::Absolute(Vec::new())),
        _ => {}
    }
    // The objects shown are not created by the dialog: an abstract type can be traversed.
    let refs = match (path_segments(source), root) {
        // Wrong whatever the root: reported even without one.
        (Err(error), _) => Err(error),
        (Ok(_), None) => return None,
        (Ok(segments), Some(root)) => follow_segments(model, root, &segments, Crossing::Single),
    };
    let error = match refs {
        Ok(refs) => {
            let last = model.reference(*refs.last().expect("at least one segment"));
            if !last.is_many() {
                return Some(ChooserSource::Absolute(refs));
            }
            ConfigError::ChooserSourceList {
                chooser: chooser(),
                segment: last.name().to_owned(),
            }
        }
        Err(PathError::Invalid) => ConfigError::InvalidChooserSource {
            chooser: chooser(),
            source: source.to_owned(),
        },
        Err(PathError::UnknownSegment { segment, class }) => {
            ConfigError::UnknownChooserSourceSegment {
                chooser: chooser(),
                segment,
                class,
            }
        }
        Err(PathError::ListTraversed { segment, .. }) => ConfigError::ChooserSourceList {
            chooser: chooser(),
            segment,
        },
        Err(PathError::AbstractTraversed { .. }) => unreachable!("abstract types are allowed"),
        Err(PathError::NotContainment { segment, class }) => ConfigError::NotContainment {
            class,
            reference: segment,
        },
    };
    errors.push("source", error);
    None
}

/// Checks the origins of a chooser: each a class of the model, named once, and a path of single
/// references from it. `None` after an error.
fn check_origins(
    def: &TreeChooserDef,
    model: &Model,
    errors: &mut Errors<'_>,
) -> Option<ChooserSource> {
    let error_count = errors.len();
    let mut origins: Vec<Origin> = Vec::new();
    for (index, origin) in def.origins.iter().enumerate() {
        let errors = &mut errors.at(&format!("origins[{index}]"));
        let unknown = || ConfigError::UnknownOriginClass {
            chooser: def.id.clone(),
            class: origin.class.clone(),
        };
        let Some(class) = crate::check::find_class(model, &origin.class, "class", errors, unknown)
        else {
            continue;
        };
        if origins.iter().any(|o| o.class == class) {
            let error = ConfigError::DuplicateOrigin {
                chooser: def.id.clone(),
                class: origin.class.clone(),
            };
            errors.push("class", error);
            continue;
        }
        match origin_path(def, origin.path.as_deref(), class, model) {
            Ok(path) => origins.push(Origin { class, path }),
            Err(error) => errors.push("path", error),
        }
    }
    (errors.len() == error_count).then_some(ChooserSource::Origins(origins))
}

/// The references of the path `path` of an origin of class `class`: single ones, contained or
/// not. None without path.
fn origin_path(
    def: &TreeChooserDef,
    path: Option<&str>,
    class: ClassId,
    model: &Model,
) -> Result<Vec<RefId>, ConfigError> {
    let mut references = Vec::new();
    let mut owner = class;
    for segment in path.iter().flat_map(|path| path.split('.')) {
        let Some(id) = model.class(owner).reference(segment) else {
            return Err(ConfigError::UnknownChooserSourceSegment {
                chooser: def.id.clone(),
                segment: segment.to_owned(),
                class: model.class(owner).name().to_owned(),
            });
        };
        let reference = model.reference(id);
        if reference.is_many() {
            return Err(ConfigError::ChooserSourceList {
                chooser: def.id.clone(),
                segment: segment.to_owned(),
            });
        }
        references.push(id);
        owner = reference.target();
    }
    Ok(references)
}

/// `true` if `chooser` can describe the property `feature`: a path an attribute of type text,
/// an `Objects` a single non-containment reference whose target class is that of each
/// selectable class or one of its super classes.
fn fits(chooser: &CheckedChooser, model: &Model, feature: Feature) -> bool {
    let reference = match feature {
        Feature::Attribute(attr) => {
            return chooser.result != ChooserResult::Objects
                && model.attribute(attr).attr_type() == AttrType::String;
        }
        Feature::Reference(reference) => model.reference(reference),
    };
    chooser.result == ChooserResult::Objects
        && !reference.is_containment()
        && !reference.is_many()
        && chooser
            .selectable
            .iter()
            .all(|&(class, _)| model.is_subclass_of(class, reference.target()))
}
