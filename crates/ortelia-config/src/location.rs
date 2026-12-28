//! Where an error or a warning of the check of `app.json` is: the keys and the indices that lead
//! to the object at fault, then the key at fault. The design mode follows them down to the
//! object of the configuration it edits.

use std::fmt;

use crate::error::{ConfigError, ConfigWarning};

/// A place in `app.json`: `presentations[2].table.columns[1]`, key `path`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct Location {
    /// From the root to the object at fault; none for the root itself.
    pub steps: Vec<Step>,
    /// The key at fault of that object; `None`: the object as a whole.
    pub key: Option<String>,
}

/// A step from an object to one it holds: under a key, at an index if the key holds a list.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Step {
    pub key: String,
    pub index: Option<usize>,
}

impl Location {
    /// The key `key` of the object at `path` from the root: `model`, `window.menu[0]`.
    pub fn of(path: &str, key: &str) -> Location {
        Location {
            key: Some(key.to_owned()),
            ..Location::default().join(path)
        }
    }

    /// The object reached from this one by `path`, written `table.columns[1]`; empty for this
    /// object itself.
    fn join(&self, path: &str) -> Location {
        let mut steps = self.steps.clone();
        steps.extend(path.split('.').filter(|s| !s.is_empty()).map(|segment| {
            let indexed = (segment.strip_suffix(']'))
                .and_then(|s| s.split_once('['))
                .and_then(|(key, index)| Some((key, index.parse().ok()?)));
            match indexed {
                Some((key, index)) => Step {
                    key: key.to_owned(),
                    index: Some(index),
                },
                None => Step {
                    key: segment.to_owned(),
                    index: None,
                },
            }
        }));
        Location { steps, key: None }
    }
}

/// As it is written in the messages: `presentations[2].table.columns[1].path`.
impl fmt::Display for Location {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (position, step) in self.steps.iter().enumerate() {
            if position > 0 {
                write!(f, ".")?;
            }
            write!(f, "{}", step.key)?;
            if let Some(index) = step.index {
                write!(f, "[{index}]")?;
            }
        }
        match &self.key {
            Some(key) if self.steps.is_empty() => write!(f, "{key}"),
            Some(key) => write!(f, ".{key}"),
            None => Ok(()),
        }
    }
}

/// An error or a warning, and its place.
#[derive(Debug, Clone, PartialEq)]
pub struct Located<T> {
    pub at: Location,
    pub what: T,
}

/// The error or the warning alone: the place is for the design mode.
impl<T: fmt::Display> fmt::Display for Located<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.what.fmt(f)
    }
}

/// What the functions of the check report to: the list of what was found, and the current place,
/// which a new error takes. [`Report::at`] gives a report for a place further down, which adds to
/// the same list; it is dropped at the end of its block, and the place above is back.
// Like a C++ object that holds a reference to the vector: while the inner report lives, the
// compiler refuses the use of the outer one, so that no error gets a wrong place.
pub(crate) struct Report<'a, T> {
    found: &'a mut Vec<Located<T>>,
    at: Location,
}

pub(crate) type Errors<'a> = Report<'a, ConfigError>;
pub(crate) type Warnings<'a> = Report<'a, ConfigWarning>;

impl<'a, T> Report<'a, T> {
    /// A report at the root of `app.json`.
    pub(crate) fn new(found: &'a mut Vec<Located<T>>) -> Self {
        Report {
            found,
            at: Location::default(),
        }
    }

    /// A report at `path` from the current place: `table`, `columns[1]`, `form.elements[0]`.
    pub(crate) fn at(&mut self, path: &str) -> Report<'_, T> {
        Report {
            at: self.at.join(path),
            found: self.found,
        }
    }

    /// A report at `path` from the root: for an error found elsewhere than where it is.
    pub(crate) fn at_root(&mut self, path: &str) -> Report<'_, T> {
        Report {
            at: Location::default().join(path),
            found: self.found,
        }
    }

    /// Reports `what` about the key `key` of the object at the current place.
    pub(crate) fn push(&mut self, key: &str, what: T) {
        let at = Location {
            steps: self.at.steps.clone(),
            key: Some(key.to_owned()),
        };
        self.found.push(Located { at, what });
    }

    /// Reports `what` about the object at the current place as a whole.
    pub(crate) fn push_here(&mut self, what: T) {
        let at = self.at.clone();
        self.found.push(Located { at, what });
    }

    /// The number of errors found so far, everywhere.
    pub(crate) fn len(&self) -> usize {
        self.found.len()
    }

    /// Changes what was found from the position `start` of the list.
    pub(crate) fn wrap(&mut self, start: usize, wrap: impl Fn(T) -> T) {
        let last = self.found.split_off(start);
        self.found.extend(last.into_iter().map(|found| Located {
            at: found.at,
            what: wrap(found.what),
        }));
    }
}

#[cfg(test)]
mod tests;
