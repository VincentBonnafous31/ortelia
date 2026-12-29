//! The prepared filters of a table view: conditions that the configuration declares under a name, of
//! which the user chooses one at most, as an answer to a question asked often. The table then shows
//! only the rows whose object meets the condition.

use ortelia_config::CheckedPreparedFilter;
use ortelia_model::condition::Evaluator;
use ortelia_model::store::{ObjectId, Store};
use ortelia_model::validation::Edits;

use crate::labels::LabelLookup;

/// A prepared filter, as the user interface lists it.
#[derive(Debug, Clone)]
pub struct PreparedFilter {
    declared: CheckedPreparedFilter,
    text: String,
}

impl PreparedFilter {
    /// Its label, in the language of the application.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// The answer of its condition for each of `objects`. One evaluator for all of them: a condition
    /// that compares an object to its neighbours counts these once.
    fn answers(&self, store: &Store, objects: &[ObjectId]) -> Vec<bool> {
        let filter = &self.declared;
        let mut evaluator = Evaluator::new(store);
        let meets = |&obj: &ObjectId| {
            // An object of another class does not have what the condition reads.
            store
                .model()
                .is_subclass_of(store.class_of(obj), filter.class)
                && evaluator.holds(&filter.condition, obj, &Edits::default())
        };
        objects.iter().map(meets).collect()
    }
}

/// The prepared filters of a table, and the one chosen.
#[derive(Debug, Default)]
pub(super) struct PreparedFilters {
    filters: Vec<PreparedFilter>,
    /// The place of the one chosen; `None`: every row.
    chosen: Option<usize>,
    /// Its answer for each object of the list, for the revision of the table; `None`: to compute.
    answers: Option<Vec<bool>>,
    /// The number of computations of `answers`, for the tests.
    #[cfg(test)]
    pub(super) computations: usize,
}

impl PreparedFilters {
    /// Without their texts, looked up by [`PreparedFilters::relabel`].
    pub(super) fn new(declared: &[CheckedPreparedFilter]) -> PreparedFilters {
        let filter = |declared: &CheckedPreparedFilter| PreparedFilter {
            declared: declared.clone(),
            text: String::new(),
        };
        PreparedFilters {
            filters: declared.iter().map(filter).collect(),
            chosen: declared.iter().position(|filter| filter.active),
            ..PreparedFilters::default()
        }
    }

    pub(super) fn relabel(&mut self, lookup: &mut LabelLookup<'_>) {
        for filter in &mut self.filters {
            filter.text = lookup.key(&filter.declared.label);
        }
    }

    pub(super) fn all(&self) -> &[PreparedFilter] {
        &self.filters
    }

    pub(super) fn chosen(&self) -> Option<usize> {
        self.chosen
    }

    /// Chooses the filter at `place`, or every row: `true` if the choice changed.
    pub(super) fn choose(&mut self, place: Option<usize>) -> bool {
        let is_known = place.is_none_or(|place| place < self.filters.len());
        if !is_known || place == self.chosen {
            return false;
        }
        self.chosen = place;
        self.answers = None;
        true
    }

    /// The list, or an object that a condition reads, changed.
    pub(super) fn forget_answers(&mut self) {
        self.answers = None;
    }

    /// Computes the answers of the filter chosen for `objects`, those of the list, if they are not
    /// known.
    pub(super) fn prepare(&mut self, store: &Store, objects: &[ObjectId]) {
        if let (Some(place), None) = (self.chosen, &self.answers) {
            self.answers = Some(self.filters[place].answers(store, objects));
            #[cfg(test)]
            {
                self.computations += 1;
            }
        }
    }

    /// Once [`PreparedFilters::prepare`] is called; `None` if every row is chosen.
    pub(super) fn answers(&self) -> Option<&[bool]> {
        self.answers.as_deref()
    }

    /// The name of the one chosen, for the session state: empty for every row, `None` for a table
    /// without prepared filter.
    pub(super) fn session(&self) -> Option<String> {
        let name = |place: usize| self.filters[place].declared.name.clone();
        (!self.filters.is_empty()).then(|| self.chosen.map(name).unwrap_or_default())
    }

    /// Restores the choice saved by [`PreparedFilters::session`]; a name that the table no longer
    /// has is ignored.
    pub(super) fn restore(&mut self, saved: Option<&str>) {
        let Some(name) = saved else {
            return;
        };
        let place = (self.filters.iter()).position(|filter| filter.declared.name == name);
        if place.is_some() || name.is_empty() {
            self.choose(place);
        }
    }
}

#[cfg(test)]
mod tests;
