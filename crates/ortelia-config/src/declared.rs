//! The declarations of `app.json` that others cite by identifier, once checked: the choosers and
//! the creators, cited by the descriptions of properties.

use std::collections::HashMap;

use crate::error::ConfigError;
use crate::location::Errors;

/// The declarations of a kind that have no error, in their order, and how an identifier finds
/// them. Generic over the checked declaration, like a small `Registry<T>` in Java.
#[derive(Debug)]
pub(crate) struct Declared<T> {
    pub(crate) checked: Vec<T>,
    /// For each identifier declared, the index of its declaration in `checked`, or `None` if it
    /// has an error (already reported).
    by_id: HashMap<String, Option<usize>>,
}

impl<T> Declared<T> {
    pub(crate) fn new() -> Declared<T> {
        Declared {
            checked: Vec::new(),
            by_id: HashMap::new(),
        }
    }

    /// Adds the declaration of identifier `id`; `None` if it has an error, already reported.
    pub(crate) fn add(&mut self, id: String, checked: Option<T>) {
        let index = checked.map(|checked| {
            self.checked.push(checked);
            self.checked.len() - 1
        });
        self.by_id.insert(id, index);
    }

    /// The declaration of identifier `id`, with its index: `Err(())` if no declaration has it,
    /// `Ok(None)` if it has an error already reported.
    pub(crate) fn find(&self, id: &str) -> Result<Option<(usize, &T)>, ()> {
        match self.by_id.get(id) {
            None => Err(()),
            Some(index) => Ok(index.map(|index| (index, &self.checked[index]))),
        }
    }

    /// The index of the declaration that the key `key` cites by `id`. Reports, by `unknown`, an
    /// identifier that no declaration has, and by `mismatch`, a declaration that `fits` refuses.
    pub(crate) fn cited(
        &self,
        id: Option<&str>,
        key: &str,
        errors: &mut Errors<'_>,
        fits: impl FnOnce(&T) -> bool,
        unknown: impl FnOnce(String) -> ConfigError,
        mismatch: impl FnOnce(String) -> ConfigError,
    ) -> Option<usize> {
        let id = id?;
        match self.find(id) {
            Err(()) => {
                errors.push(key, unknown(id.to_owned()));
                None
            }
            // An error of the declaration itself, already reported: the check fails anyway.
            Ok(None) => None,
            Ok(Some((index, checked))) => {
                if !fits(checked) {
                    errors.push(key, mismatch(id.to_owned()));
                }
                Some(index)
            }
        }
    }
}
