//! The sets of presentations: the default set, made of the presentations of `app.json`, and the
//! named sets of `presentationSets`, each with its parent. A section is searched in a set, then
//! in its parent, up to the default set: the set comes before the class (see
//! [`CheckedApp::label_of`](crate::CheckedApp::label_of) and the other lookups).

use std::collections::HashMap;

use ortelia_model::metamodel::ClassId;

use crate::app::PresentationSetDef;
use crate::check::CheckedPresentation;
use crate::error::ConfigError;
use crate::location::Errors;

/// A set of presentations: an index in the sets of the application, wrapped (like a `ClassId`)
/// so that it is not mixed up with another number.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SetId(usize);

impl SetId {
    /// The default set: the presentations of `app.json`.
    pub const DEFAULT: SetId = SetId(0);

    /// The set of index `index` in the sets of the application: the default set, then the
    /// named sets in the order of `presentationSets`.
    pub(crate) fn of_index(index: usize) -> SetId {
        SetId(index)
    }

    /// The index of the set in `CheckedApp::sets`.
    pub(crate) fn index(self) -> usize {
        self.0
    }
}

/// A set of presentations, checked.
#[derive(Debug, Clone, PartialEq)]
pub struct CheckedSet {
    /// Its name; `None` for the default set.
    pub name: Option<String>,
    /// The set it extends; `None` for the default set only, the end of every chain.
    pub parent: Option<SetId>,
    /// Its presentations, by class.
    pub presentations: HashMap<ClassId, CheckedPresentation>,
}

/// The sets, from `set` up to the default set: `set`, its parent, and so on. The check makes the
/// chain end: an unknown parent or a cycle is an error, and the set then extends the default
/// set.
pub(crate) fn chain(sets: &[CheckedSet], set: SetId) -> impl Iterator<Item = &CheckedSet> {
    std::iter::successors(sets.get(set.index()), |s| {
        s.parent.and_then(|parent| sets.get(parent.index()))
    })
}

/// The names and the parents of the sets, checked before their presentations: the widgets and
/// the choosers cite a set by its name. Index 0 is the default set.
#[derive(Debug)]
pub(crate) struct SetNames {
    names: Vec<Option<String>>,
    parents: Vec<Option<SetId>>,
}

impl SetNames {
    /// Checks the names (each one once) and the parents (a declared set, without cycle) of the
    /// named sets. After an error, the set extends the default set: every chain ends.
    pub(crate) fn check(defs: &[PresentationSetDef], errors: &mut Errors<'_>) -> SetNames {
        let mut names = vec![None];
        for (index, def) in defs.iter().enumerate() {
            // Reported once, at the second declaration, as for a channel.
            if defs[..index].iter().filter(|d| d.name == def.name).count() == 1 {
                let errors = &mut errors.at(&format!("presentationSets[{index}]"));
                errors.push(
                    "name",
                    ConfigError::DuplicatePresentationSet {
                        set: def.name.clone(),
                    },
                );
            }
            names.push(Some(def.name.clone()));
        }
        let mut sets = SetNames {
            names,
            parents: vec![None],
        };
        for (index, def) in defs.iter().enumerate() {
            let errors = &mut errors.at(&format!("presentationSets[{index}]"));
            let parent = sets.resolve(def.extends.as_deref(), "extends", errors, || {
                ConfigError::UnknownParentSet {
                    set: def.name.clone(),
                    parent: def.extends.clone().unwrap_or_default(),
                }
            });
            sets.parents.push(Some(parent));
        }
        sets.break_cycles(errors);
        sets
    }

    /// Reports each cycle of parents once, from its first set in the order of the file, then
    /// makes each set of a cycle extend the default set.
    fn break_cycles(&mut self, errors: &mut Errors<'_>) {
        let mut in_cycle = vec![false; self.parents.len()];
        for start in 1..self.parents.len() {
            // The sets met from `start`, in order, until the default set or a set met again.
            let mut met = vec![start];
            let mut current = start;
            while let Some(parent) = self.parents[current].map(SetId::index)
                && parent != SetId::DEFAULT.index()
                && !met.contains(&parent)
            {
                met.push(parent);
                current = parent;
            }
            let closes = self.parents[current].map(SetId::index) == Some(start);
            // A cycle is reported by its smallest index only.
            if closes && met.iter().all(|&set| set >= start) {
                let mut cycle: Vec<String> = met.iter().map(|&set| self.name(set)).collect();
                cycle.push(self.name(start));
                let errors = &mut errors.at(&format!("presentationSets[{}]", start - 1));
                errors.push("extends", ConfigError::PresentationSetCycle { sets: cycle });
            }
            if closes {
                for &set in &met {
                    in_cycle[set] = true;
                }
            }
        }
        for (set, cut) in in_cycle.into_iter().enumerate() {
            if cut {
                self.parents[set] = Some(SetId::DEFAULT);
            }
        }
    }

    fn name(&self, index: usize) -> String {
        self.names[index].clone().unwrap_or_default()
    }

    /// The set named `name`: the first of that name.
    pub(crate) fn find(&self, name: &str) -> Option<SetId> {
        self.names
            .iter()
            .position(|n| n.as_deref() == Some(name))
            .map(SetId::of_index)
    }

    /// The set named `name` in the key `key`, the default set without a name. An unknown name is reported by the
    /// error that `unknown` gives, and the default set is taken: what cites it is checked
    /// further.
    pub(crate) fn resolve(
        &self,
        name: Option<&str>,
        key: &str,
        errors: &mut Errors<'_>,
        unknown: impl FnOnce() -> ConfigError,
    ) -> SetId {
        let Some(name) = name else {
            return SetId::DEFAULT;
        };
        self.find(name).unwrap_or_else(|| {
            errors.push(key, unknown());
            SetId::DEFAULT
        })
    }

    /// The name and the parent of each set, the default set first.
    pub(crate) fn parts(&self) -> impl Iterator<Item = (Option<String>, Option<SetId>)> + '_ {
        self.names.iter().cloned().zip(self.parents.iter().copied())
    }
}
