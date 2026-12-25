//! The rule of qualified names, shared by the compilation of the models, the non-containment
//! references of the data and the names of the configuration.
//!
//! - The **full name** of an element is a list of segments: the identifiers of its identified
//!   containers, from the farthest to the nearest, then its own (`annuaire.Personne`). For a
//!   model, the names of the packages, then that of the class, enum or data type.
//! - A name read **resolves** to the element whose full name it is exactly; else to the single
//!   element whose full name ends with `.` and this name (`Personne`, `rh.Personne`). A name that
//!   fits several elements is **ambiguous**: it designates none of them.
//! - The **written form** of an element is the shortest suffix of its full name, taken at a
//!   boundary between segments, that resolves to it; for an object of a class with qualified
//!   names (`qualified` in its model), it keeps at least two segments (`Personne.nom`).
//!
//! Suffixes are taken between segments, never inside one: an identifier that holds a `.` is a
//! single segment.

use std::borrow::Cow;
use std::collections::HashMap;

use crate::metamodel::NameError;

/// The separator of the segments of a full name.
pub const SEPARATOR: char = '.';

/// Names for the log and the `Display` of the errors: `` `a`, `b` ``. The quotes and the comma
/// are common to both languages (names, not sentences).
pub fn quoted_list(names: &[String]) -> String {
    let quoted: Vec<String> = names.iter().map(|name| format!("`{name}`")).collect();
    quoted.join(", ")
}

/// What a name designates.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Resolved<T> {
    /// No element.
    None,
    /// A single element.
    One(T),
    /// Several elements: the name designates none of them. Those whose full name the name is, if
    /// there are some (a duplicate); else those whose full name it is a suffix of.
    Ambiguous(Vec<T>),
}

impl<T> Resolved<T> {
    /// The element designated, if a single one is.
    pub fn one(self) -> Option<T> {
        match self {
            Resolved::One(value) => Some(value),
            _ => None,
        }
    }
}

/// Zero, one or several values, without allocation for the first two: most names fit a single
/// element.
#[derive(Debug, Clone)]
enum Few<T> {
    None,
    One(T),
    Many(Vec<T>),
}

impl<T: Copy> Few<T> {
    fn push(&mut self, value: T) {
        *self = match std::mem::replace(self, Few::None) {
            Few::None => Few::One(value),
            Few::One(first) => Few::Many(vec![first, value]),
            Few::Many(mut values) => {
                values.push(value);
                Few::Many(values)
            }
        };
    }

    fn is_empty(&self) -> bool {
        matches!(self, Few::None)
    }

    fn resolved(&self) -> Resolved<T> {
        match self {
            Few::None => Resolved::None,
            Few::One(value) => Resolved::One(*value),
            Few::Many(values) => Resolved::Ambiguous(values.clone()),
        }
    }
}

/// The elements that a name may designate, by full name and by suffix.
#[derive(Debug, Clone)]
struct Entry<T> {
    /// The elements whose full name this is.
    exact: Few<T>,
    /// The elements whose full name ends with `.` and this.
    suffix: Few<T>,
}

/// An index of names: each value is kept under each suffix of its full name, taken at a boundary
/// between segments. Built once, then looked up many times.
///
/// The keys borrow the segments when they can (`'a`), as a `std::string_view` would: a full name
/// of one segment, and the last segment of any full name, cost no copy. Only the suffixes of two
/// segments or more are joined into a new text.
#[derive(Debug, Clone)]
pub struct NameIndex<'a, T> {
    entries: HashMap<Cow<'a, str>, Entry<T>>,
}

impl<T> Default for NameIndex<'_, T> {
    fn default() -> Self {
        NameIndex {
            entries: HashMap::new(),
        }
    }
}

impl<'a, T: Copy + PartialEq> NameIndex<'a, T> {
    /// Adds `value`, of full name `segments` (at least one). A full name already present makes
    /// both values ambiguous by it: the caller that refuses a duplicate checks first with
    /// [`NameIndex::has_full_name`].
    pub fn insert(&mut self, segments: &[&'a str], value: T) {
        let Some(last) = segments.len().checked_sub(1) else {
            return;
        };
        for start in 0..=last {
            let key = if start == last {
                Cow::Borrowed(segments[last])
            } else {
                Cow::Owned(join(&segments[start..]))
            };
            let entry = self.entries.entry(key).or_insert(Entry {
                exact: Few::None,
                suffix: Few::None,
            });
            if start == 0 {
                entry.exact.push(value);
            } else {
                entry.suffix.push(value);
            }
        }
    }

    /// `true` if an element has `full_name` for full name.
    pub fn has_full_name(&self, full_name: &str) -> bool {
        self.entries
            .get(full_name)
            .is_some_and(|entry| !entry.exact.is_empty())
    }

    /// What `name` designates: the element whose full name it is, else the single element whose
    /// full name ends with it.
    pub fn resolve(&self, name: &str) -> Resolved<T> {
        match self.entries.get(name) {
            None => Resolved::None,
            Some(entry) if !entry.exact.is_empty() => entry.exact.resolved(),
            Some(entry) => entry.suffix.resolved(),
        }
    }

    /// The element that `name` designates; if it is ambiguous, the full names that fit, sorted,
    /// given by `full_name`.
    pub fn find(&self, name: &str, full_name: impl Fn(T) -> String) -> Result<T, NameError> {
        match self.resolve(name) {
            Resolved::One(value) => Ok(value),
            Resolved::None => Err(NameError::Unknown),
            Resolved::Ambiguous(candidates) => {
                let mut names: Vec<String> = candidates.into_iter().map(full_name).collect();
                names.sort();
                Err(NameError::Ambiguous(names))
            }
        }
    }

    /// `true` if `name` designates `value`, and it alone.
    pub fn designates(&self, name: &str, value: T) -> bool {
        matches!(self.resolve(name), Resolved::One(found) if found == value)
    }

    /// The written form of `value`, of full name `segments`: the shortest suffix of at least
    /// `min_segments` segments (the whole full name if it has fewer) that designates it. A value
    /// whose full name is taken twice has no such suffix: its full name, then.
    pub fn written<'s, S: AsRef<str>>(
        &self,
        segments: &'s [S],
        value: T,
        min_segments: usize,
    ) -> Cow<'s, str> {
        // The first suffix tried starts here, the next ones before it, down to the full name.
        let shortest = segments.len().saturating_sub(min_segments.max(1));
        for start in (0..=shortest).rev() {
            let suffix = match &segments[start..] {
                [] => Cow::Borrowed(""),
                [simple] => Cow::Borrowed(simple.as_ref()),
                several => Cow::Owned(join(several)),
            };
            if start == 0 || self.designates(&suffix, value) {
                return suffix;
            }
        }
        unreachable!("the full name is the last suffix tried")
    }

    /// The same index, its keys copied: for an index kept longer than the texts it was built
    /// from (that of a compiled model).
    pub fn into_owned(self) -> NameIndex<'static, T> {
        NameIndex {
            entries: self
                .entries
                .into_iter()
                .map(|(key, entry)| (Cow::Owned(key.into_owned()), entry))
                .collect(),
        }
    }
}

/// `true` if `name` is `full_name` or one of its suffixes: what it takes to designate the
/// element, if no other fits.
pub fn fits(full_name: &str, name: &str) -> bool {
    (full_name.strip_suffix(name))
        .is_some_and(|before| before.is_empty() || before.ends_with(SEPARATOR))
}

/// The segments joined by the separator: a full name, or one of its suffixes.
pub fn join<S: AsRef<str>>(segments: &[S]) -> String {
    let mut text = String::new();
    for (index, segment) in segments.iter().enumerate() {
        if index > 0 {
            text.push(SEPARATOR);
        }
        text.push_str(segment.as_ref());
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An index of the elements `names`, each the value of its position.
    fn index<'a>(names: &[&'a [&'a str]]) -> NameIndex<'a, usize> {
        let mut index = NameIndex::default();
        for (value, segments) in names.iter().enumerate() {
            index.insert(segments, value);
        }
        index
    }

    #[test]
    fn a_unique_simple_name_designates_its_element() {
        let index = index(&[&["annuaire", "Personne"], &["annuaire", "Annuaire"]]);
        assert_eq!(index.resolve("Personne"), Resolved::One(0));
        assert_eq!(index.resolve("annuaire.Personne"), Resolved::One(0));
        assert_eq!(index.resolve("Inconnu"), Resolved::None);
        // Suffixes are taken between segments only.
        assert_eq!(index.resolve("ersonne"), Resolved::None);
        assert_eq!(index.resolve("annuaire"), Resolved::None);
    }

    #[test]
    fn a_partly_qualified_name_lifts_an_ambiguity() {
        let index = index(&[&["annuaire", "Personne"], &["societe", "rh", "Personne"]]);
        assert_eq!(index.resolve("rh.Personne"), Resolved::One(1));
        assert_eq!(index.resolve("societe.rh.Personne"), Resolved::One(1));
        assert_eq!(index.resolve("annuaire.Personne"), Resolved::One(0));
    }

    #[test]
    fn an_exact_full_name_comes_first() {
        // The base type `String` and a data type `annuaire.String`.
        let index = index(&[&["String"], &["annuaire", "String"]]);
        assert_eq!(index.resolve("String"), Resolved::One(0));
        assert_eq!(index.resolve("annuaire.String"), Resolved::One(1));
    }

    #[test]
    fn two_elements_of_a_same_name_make_it_ambiguous() {
        let index = index(&[&["annuaire", "Personne"], &["rh", "Personne"]]);
        assert_eq!(index.resolve("Personne"), Resolved::Ambiguous(vec![0, 1]));
        assert_eq!(index.resolve("rh.Personne"), Resolved::One(1));
        // A same full name twice: a duplicate, ambiguous by its full name.
        let duplicate = super::tests::index(&[&["a", "X"], &["a", "X"]]);
        assert!(duplicate.has_full_name("a.X"));
        assert!(!duplicate.has_full_name("X"));
        assert_eq!(duplicate.resolve("a.X"), Resolved::Ambiguous(vec![0, 1]));
    }

    #[test]
    fn the_written_form_is_the_shortest_suffix_that_designates() {
        let alone = index(&[&["annuaire", "Personne"]]);
        assert_eq!(alone.written(&["annuaire", "Personne"], 0, 1), "Personne");
        assert!(matches!(
            alone.written(&["annuaire", "Personne"], 0, 1),
            Cow::Borrowed(_)
        ));

        let segments: [&[&str]; 3] = [
            &["annuaire", "Personne"],
            &["societe", "rh", "Personne"],
            &["autre", "rh", "Personne"],
        ];
        let homonyms = index(&segments);
        assert_eq!(homonyms.written(segments[0], 0, 1), "annuaire.Personne");
        assert_eq!(homonyms.written(segments[1], 1, 1), "societe.rh.Personne");
        assert_eq!(homonyms.written(segments[2], 2, 1), "autre.rh.Personne");

        // A duplicate keeps its full name.
        let duplicate = index(&[&["a", "X"], &["a", "X"]]);
        assert_eq!(duplicate.written(&["a", "X"], 0, 1), "a.X");
        let duplicate = index(&[&["X"], &["X"]]);
        assert_eq!(duplicate.written(&["X"], 1, 1), "X");
    }

    #[test]
    fn a_written_form_keeps_its_minimal_number_of_segments() {
        let segments: [&[&str]; 4] = [
            &["annuaire", "Personne", "nom"],
            &["annuaire", "Personne"],
            &["Seul"],
            &["annuaire", "Personne", "prenom"],
        ];
        let alone = index(&segments);
        assert_eq!(alone.written(segments[0], 0, 2), "Personne.nom");
        assert_eq!(alone.written(segments[1], 1, 1), "Personne");
        // A name of fewer segments is written whole.
        assert_eq!(alone.written(segments[2], 2, 2), "Seul");
        // The short name still designates.
        assert_eq!(alone.resolve("nom"), Resolved::One(0));

        let segments: [&[&str]; 2] = [&["annuaire", "Personne", "nom"], &["rh", "Personne", "nom"]];
        let homonyms = index(&segments);
        assert_eq!(homonyms.written(segments[1], 1, 2), "rh.Personne.nom");
    }

    #[test]
    fn an_identifier_with_a_dot_is_one_segment() {
        let index = index(&[&["v", "1.2"]]);
        assert_eq!(index.resolve("1.2"), Resolved::One(0));
        assert_eq!(index.resolve("2"), Resolved::None);
        assert_eq!(index.written(&["v", "1.2"], 0, 1), "1.2");
    }

    #[test]
    fn an_owned_index_resolves_the_same() {
        let names = [String::from("rh"), String::from("Personne")];
        let owned = {
            let segments: Vec<&str> = names.iter().map(String::as_str).collect();
            let mut index = NameIndex::default();
            index.insert(&segments, 7);
            index.into_owned()
        };
        assert_eq!(owned.resolve("Personne"), Resolved::One(7));
        assert_eq!(owned.resolve("rh.Personne"), Resolved::One(7));
    }
}
