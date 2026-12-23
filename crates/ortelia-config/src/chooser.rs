//! The choosers of `app.json` (design D136): a choice dialog, cited by the descriptions of
//! properties (`chooser` of a `features` entry), that shows a tree of the objects from a source
//! and gives back a dotted path or an object.
//!
//! The source is checked here when it is absolute; `.` (the object shown) and `..` (its
//! container) are found when the dialog opens.

use std::collections::HashMap;

use ortelia_model::condition::CheckedCondition;
use ortelia_model::metamodel::{AttrType, ClassId, Model, RefId};
use ortelia_model::validation::Feature;

use crate::app::{ChooserDef, ChooserResult, ConfigError};
use crate::check::{PathError, follow_segments, path_segments};
use crate::icon::condition_errors;
use crate::location::Errors;
use crate::sets::{SetId, SetNames};

/// A chooser: an index in [`CheckedApp::choosers`](crate::CheckedApp::choosers), wrapped like a
/// [`SetId`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ChooserId(usize);

impl ChooserId {
    pub fn index(self) -> usize {
        self.0
    }
}

/// A chooser, checked.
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
}

/// The choosers checked, and how the descriptions find them by identifier.
#[derive(Debug, Default)]
pub(crate) struct Choosers {
    pub(crate) checked: Vec<CheckedChooser>,
    /// For each identifier, its chooser among `checked`, or `None` if it has an error (already
    /// reported).
    by_id: HashMap<String, Option<ChooserId>>,
}

impl Choosers {
    /// The chooser of identifier `id`: `Err(())` if no chooser has it, `Ok(None)` if it has an
    /// error already reported.
    pub(crate) fn find(&self, id: &str) -> Result<Option<(ChooserId, &CheckedChooser)>, ()> {
        match self.by_id.get(id) {
            None => Err(()),
            Some(None) => Ok(None),
            Some(Some(chooser)) => Ok(Some((*chooser, &self.checked[chooser.index()]))),
        }
    }
}

/// Checks the choosers: each identifier once, a declared set, a source, at least one selectable
/// class, each a class of the model with a condition checked against it. Every error is
/// reported; a chooser with an error is left out. `root`: the class of the root, if correct.
pub(crate) fn check_choosers(
    defs: &[ChooserDef],
    model: &Model,
    root: Option<ClassId>,
    sets: &SetNames,
    errors: &mut Errors<'_>,
) -> Choosers {
    let mut choosers = Choosers::default();
    for (index, def) in defs.iter().enumerate() {
        let id = || def.id.clone();
        let earlier = defs[..index].iter().filter(|d| d.id == def.id).count();
        let errors = &mut errors.at(&format!("choosers[{index}]"));
        // Reported once, at the second declaration; the first one stands.
        if earlier == 1 {
            errors.push("id", ConfigError::DuplicateChooser { chooser: id() });
        }
        if earlier > 0 {
            continue;
        }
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
        let source = check_source(def, model, root, errors);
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
        let checked = match source {
            Some(source) if errors.len() == error_count => {
                choosers.checked.push(CheckedChooser {
                    id: id(),
                    set,
                    source,
                    selectable,
                    result: def.result,
                });
                Some(ChooserId(choosers.checked.len() - 1))
            }
            _ => None,
        };
        choosers.by_id.insert(id(), checked);
    }
    choosers
}

/// Checks the source of a chooser: `.`, `..`, `/`, or single containment references from the
/// class of the root, as the data of a tree. `None` after an error, or without root to check an
/// absolute source against.
fn check_source(
    def: &ChooserDef,
    model: &Model,
    root: Option<ClassId>,
    errors: &mut Errors<'_>,
) -> Option<ChooserSource> {
    let chooser = || def.id.clone();
    match def.source.as_str() {
        "." => return Some(ChooserSource::Shown),
        ".." => return Some(ChooserSource::Container),
        "/" => return Some(ChooserSource::Absolute(Vec::new())),
        _ => {}
    }
    // The objects shown are not created by the dialog: an abstract type can be traversed.
    let refs = match (path_segments(&def.source), root) {
        // Wrong whatever the root: reported even without one.
        (Err(error), _) => Err(error),
        (Ok(_), None) => return None,
        (Ok(segments), Some(root)) => follow_segments(model, root, &segments, true),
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
            source: def.source.clone(),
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

/// `true` if `chooser` can describe the property `feature`: a `Path` an attribute of type text,
/// an `Objects` a single non-containment reference whose target class is that of each
/// selectable class or one of its super classes.
pub(crate) fn fits(chooser: &CheckedChooser, model: &Model, feature: Feature) -> bool {
    let reference = match feature {
        Feature::Attribute(attr) => {
            return chooser.result == ChooserResult::Path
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
