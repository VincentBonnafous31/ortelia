//! The validation problems of the document, kept for its current revision, and their texts.
//!
//! [`ValidationState`] validates the document again only when its revision changed: a revision
//! changes at Apply, at a creation, a deletion or an integration, never while the user types.
//! The problems stay structured ([`Problem`]): they are rendered in the current language when
//! they are shown, so that a change of language validates nothing again.

use std::collections::{HashMap, HashSet};
use std::ops::Range;
use std::time::Instant;

use ortelia_config::Shown;
use ortelia_model::document::Document;
use ortelia_model::message::ToUserMessage;
use ortelia_model::store::{ObjectId, Store};
use ortelia_model::validation::{Feature, Problem, Severity, validate};

use crate::labels::LabelLookup;
use crate::texts::{Catalog, Message, TextLanguage};
use crate::tree::ancestors;

/// The problems of the document at one revision, with the indexes the views read at each frame.
#[derive(Debug, Default)]
pub(crate) struct ValidationState {
    /// The revision validated; `None` before the first validation.
    revision: Option<u64>,
    /// In the order of the document.
    problems: Vec<Problem>,
    /// The problems of each object: contiguous in `problems`, since the walk visits an object
    /// once and gives all its problems together.
    by_object: HashMap<ObjectId, Range<usize>>,
    /// The objects that have a problem of severity `ERROR`, and their containers up to the
    /// root: the rows of a tree that lead to an error, folded or not.
    marked: HashSet<ObjectId>,
    error_count: usize,
    /// The number of validations, for the tests: one per revision.
    #[cfg(test)]
    pub(crate) validations: usize,
}

impl ValidationState {
    /// Validates the document if its revision changed since the last validation. `true` if it
    /// was validated.
    pub(crate) fn refresh(&mut self, document: &Document) -> bool {
        let revision = document.revision();
        if self.revision == Some(revision) {
            return false;
        }
        let start = Instant::now();
        let store = document.store();
        let problems = validate(store);
        self.revision = Some(revision);
        self.by_object.clear();
        self.marked.clear();
        self.error_count = 0;
        // The problems of an object follow one another, in the order of the document.
        let mut start_of_object = 0;
        for chunk in problems.chunk_by(|a, b| a.object == b.object) {
            let end = start_of_object + chunk.len();
            self.by_object.insert(chunk[0].object, start_of_object..end);
            start_of_object = end;
        }
        for problem in problems.iter().filter(|p| p.severity() == Severity::Error) {
            self.error_count += 1;
            mark_with_containers(&mut self.marked, store, problem.object);
        }
        self.problems = problems;
        #[cfg(test)]
        {
            self.validations += 1;
        }
        // Counts only: a problem may cite a value of the data.
        tracing::debug!(
            revision,
            problems = self.problems.len(),
            micros = start.elapsed().as_micros(),
            "document validated"
        );
        true
    }

    /// Every problem of the document, in its order.
    pub(crate) fn problems(&self) -> &[Problem] {
        &self.problems
    }

    /// The problems of `obj` in the document.
    pub(crate) fn of(&self, obj: ObjectId) -> &[Problem] {
        self.by_object
            .get(&obj)
            .map_or(&[], |range| &self.problems[range.clone()])
    }

    /// `true` if `obj` has a problem of severity `ERROR` in the document.
    pub(crate) fn has_error(&self, obj: ObjectId) -> bool {
        self.of(obj).iter().any(|p| p.severity() == Severity::Error)
    }

    /// `true` if `obj`, or one of its descendants, has a problem of severity `ERROR`.
    pub(crate) fn is_marked(&self, obj: ObjectId) -> bool {
        self.marked.contains(&obj)
    }

    /// The number of problems of severity `ERROR`.
    pub(crate) fn error_count(&self) -> usize {
        self.error_count
    }
}

/// Adds `obj` and its containers to `marked`, up to the first one already there: the cost is
/// bounded by the number of objects marked.
fn mark_with_containers(marked: &mut HashSet<ObjectId>, store: &Store, obj: ObjectId) {
    for obj in ancestors(store, obj) {
        if !marked.insert(obj) {
            return;
        }
    }
}

/// The label of the property of a problem on an object of `class`, as a field shows it.
pub(crate) fn feature_label(
    lookup: &mut LabelLookup<'_>,
    store: &Store,
    problem: &Problem,
) -> String {
    let class = store.class_of(problem.object);
    let shown = match problem.feature {
        Feature::Attribute(attr) => Shown::Attribute(attr),
        Feature::Reference(reference) => Shown::Link(reference),
    };
    lookup.shown(class, shown)
}

/// The message of `problem` in `language`.
pub(crate) fn message(catalog: &Catalog, language: TextLanguage, problem: &Problem) -> String {
    catalog.user_text(language, &problem.user_message())
}

/// The line of `problem` in the banner of a form: the label of its property and its message.
pub(crate) fn banner_line(
    catalog: &Catalog,
    language: TextLanguage,
    lookup: &mut LabelLookup<'_>,
    store: &Store,
    problem: &Problem,
) -> String {
    let feature = feature_label(lookup, store, problem);
    let message = message(catalog, language, problem);
    catalog.text(
        language,
        &Message::ValidationBannerLine {
            feature: &feature,
            message: &message,
        },
    )
}

/// The most severe of `severities`: `ERROR`, then `WARNING`, then `INFO`.
pub(crate) fn most_severe(severities: impl Iterator<Item = Severity>) -> Option<Severity> {
    let rank = |severity: &Severity| match severity {
        Severity::Error => 2,
        Severity::Warning => 1,
        Severity::Info => 0,
    };
    severities.max_by_key(rank)
}
