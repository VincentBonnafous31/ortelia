//! The paths of `app.json` followed in the model, and the names of its classes.

use ortelia_model::fragment::Shape;
use ortelia_model::metamodel::{ClassId, Model, NameError, RefId};

use super::checked::TargetPath;
use crate::error::ConfigError;
use crate::location::Errors;

/// Why a path `/r1/…/rn` of the model cannot be followed.
pub(crate) enum PathError {
    /// Not `/r1/…/rn`: no leading `/`, or an empty segment.
    Invalid,
    UnknownSegment {
        segment: String,
        class: String,
    },
    ListTraversed {
        segment: String,
        class: String,
    },
    AbstractTraversed {
        segment: String,
        class: String,
    },
    /// A segment is a reference that does not contain its objects.
    NotContainment {
        segment: String,
        class: String,
    },
}

/// What a path may cross before its last reference.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Crossing {
    /// Single references to a concrete class: the application creates the missing objects.
    Creatable,
    /// Single references: one object at most is reached.
    Single,
    /// Any containment reference: the objects reached are gathered.
    Lists,
}

/// The segments of a path `/r1/…/rn`: `/annuaire/personnes` gives `annuaire` and `personnes`; an
/// empty segment (`//`, or a trailing `/`) is refused.
pub(crate) fn path_segments(path: &str) -> Result<Vec<&str>, PathError> {
    let path = path.strip_prefix('/').ok_or(PathError::Invalid)?;
    let segments: Vec<&str> = path.split('/').collect();
    if segments.iter().any(|s| s.is_empty()) {
        return Err(PathError::Invalid);
    }
    Ok(segments)
}

/// Follows a path `/r1/…/rn` of containment references from the class of the root, all the
/// references but the last being of those that `crossing` accepts. Gives the references.
pub(crate) fn follow(
    model: &Model,
    root: ClassId,
    path: &str,
    crossing: Crossing,
) -> Result<Vec<RefId>, PathError> {
    follow_segments(model, root, &path_segments(path)?, crossing)
}

/// [`follow`], for the segments of a path.
pub(crate) fn follow_segments(
    model: &Model,
    root: ClassId,
    segments: &[&str],
    crossing: Crossing,
) -> Result<Vec<RefId>, PathError> {
    let mut class = root;
    let mut refs = Vec::new();
    for (i, &segment) in segments.iter().enumerate() {
        let class_name = model.class(class).name().to_owned();
        let Some(id) = model.class(class).reference(segment) else {
            return Err(PathError::UnknownSegment {
                segment: segment.to_owned(),
                class: class_name,
            });
        };
        let reference = model.reference(id);
        if !reference.is_containment() {
            return Err(PathError::NotContainment {
                segment: segment.to_owned(),
                class: class_name,
            });
        }
        refs.push(id);
        if i + 1 == segments.len() {
            break;
        }
        if reference.is_many() && crossing != Crossing::Lists {
            return Err(PathError::ListTraversed {
                segment: segment.to_owned(),
                class: class_name,
            });
        }
        class = reference.target();
        if crossing == Crossing::Creatable && model.class(class).is_abstract() {
            return Err(PathError::AbstractTraversed {
                segment: segment.to_owned(),
                class: model.class(class).name().to_owned(),
            });
        }
    }
    Ok(refs)
}

/// Resolves the target of a source, from the class of the root.
pub(crate) fn resolve_target(
    model: &Model,
    root: ClassId,
    id: &str,
    target: &str,
) -> Result<TargetPath, ConfigError> {
    if target == "/" {
        return Ok(TargetPath {
            refs: Vec::new(),
            shape: Shape::root(root),
        });
    }
    // An intermediate object is created by the application when it opens, if no source
    // provides it: there must be one at most, of a known class.
    let refs = follow(model, root, target, Crossing::Creatable).map_err(|error| {
        let id = id.to_owned();
        match error {
            PathError::Invalid => ConfigError::InvalidTarget {
                source: id,
                target: target.to_owned(),
            },
            PathError::UnknownSegment { segment, class } => ConfigError::UnknownSegment {
                source: id,
                segment,
                class,
            },
            PathError::ListTraversed { segment, class } => ConfigError::ListTraversed {
                source: id,
                segment,
                class,
            },
            PathError::AbstractTraversed { segment, class } => ConfigError::AbstractTraversed {
                source: id,
                segment,
                class,
            },
            PathError::NotContainment { segment, class } => ConfigError::NotContainment {
                class,
                reference: segment,
            },
        }
    })?;
    let last = *refs.last().expect("at least one segment");
    Ok(TargetPath {
        refs,
        shape: Shape::of(model, last),
    })
}

/// The declared class of the object that holds the list `data`: the type of the reference before
/// the last one, or the class of the root.
pub(crate) fn holder_of(data: &[RefId], model: &Model, start: Option<ClassId>) -> Option<ClassId> {
    match data {
        [.., holder, _] => Some(model.reference(*holder).target()),
        _ => start,
    }
}

/// `true` if the path `data` of a list crosses another one: it gathers the lists of several objects.
pub(crate) fn crosses_list(data: &[RefId], model: &Model) -> bool {
    let mut crossed = data.iter().rev().skip(1);
    crossed.any(|&reference| model.reference(reference).is_many())
}

/// `true` if an object of `container`, or of one of its sub classes, can contain one of `class`,
/// directly or not.
pub(crate) fn can_contain(model: &Model, container: ClassId, class: ClassId) -> bool {
    // The classes whose objects can contain one of `class`, level after level.
    let mut reached = vec![class];
    let mut next = 0;
    while let Some(&contained) = reached.get(next) {
        next += 1;
        for holder in model.containers_of(contained) {
            if model.is_subclass_of(holder.id(), container) {
                return true;
            }
            if !reached.contains(&holder.id()) {
                reached.push(holder.id());
            }
        }
    }
    false
}

/// Finds the class named `name` in the key `key` of an object of `app.json`, by the rule of qualified names (see
/// [`ortelia_model::naming`]). An unknown name records the error `unknown()` (that of the key);
/// an ambiguous one, [`ConfigError::AmbiguousClass`] with the full names of the classes it fits.
pub(crate) fn find_class(
    model: &Model,
    name: &str,
    key: &str,
    errors: &mut Errors<'_>,
    unknown: impl FnOnce() -> ConfigError,
) -> Option<ClassId> {
    match model.find_class(name) {
        Ok(class) => Some(class),
        Err(NameError::Unknown) => {
            errors.push(key, unknown());
            None
        }
        Err(NameError::Ambiguous(candidates)) => {
            errors.push(
                key,
                ConfigError::AmbiguousClass {
                    class: name.to_owned(),
                    candidates,
                },
            );
            None
        }
    }
}
