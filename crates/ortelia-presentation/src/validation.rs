//! The validation problems of the document, kept for its current revision, and their texts.
//!
//! [`ValidationState`] validates the document again only when its revision changed: a revision
//! changes at Apply, at a creation, a deletion or an integration, never while the user types.
//! The problems stay structured ([`Problem`]): they are rendered in the current language when
//! they are shown, so that a change of language validates nothing again.
//!
//! The same revision analyses the models of Ortelia that the document holds, as the editor of
//! models does (`ortelia_model::analysis`): their errors of compilation are problems among the
//! others, and the partial model compiled is kept for the analysis.

use std::collections::HashMap;
use std::ops::Range;
use std::sync::Arc;
use std::time::Instant;

use ortelia_config::Shown;
use ortelia_model::analysis::{Analysis, EditedModel, VisibleModels, analyze_with};
use ortelia_model::message::{ToUserMessage, UserMessage};
use ortelia_model::metamodel::{ClassId, Model, RefId, UnitFrom};
use ortelia_model::store::{ObjectId, Store};
use ortelia_model::validation::{
    Feature, Problem, ProblemKind, Severity, bound_message, validate_with,
};

use ortelia_service::app::AppContext;

use crate::configuration::{self, ConfigurationState};
use crate::format;
use crate::images::ImageFiles;
use crate::label_sync;
use crate::labels::LabelLookup;
use crate::prefill::EditedClasses;
use crate::shown::LINK_SEPARATOR;
use crate::texts::{Catalog, Message, TextLanguage};
use crate::tree::ancestors;
use crate::units;

/// The number of problems of each severity.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Counts {
    pub errors: usize,
    pub warnings: usize,
    pub infos: usize,
}

impl Counts {
    /// The counts of `severities`.
    pub(crate) fn of(severities: impl Iterator<Item = Severity>) -> Counts {
        let mut counts = Counts::default();
        for severity in severities {
            match severity {
                Severity::Error => counts.errors += 1,
                Severity::Warning => counts.warnings += 1,
                Severity::Info => counts.infos += 1,
            }
        }
        counts
    }

    pub(crate) fn total(&self) -> usize {
        self.errors + self.warnings + self.infos
    }

    /// The most severe present; `None` without problem.
    pub(crate) fn most_severe(&self) -> Option<Severity> {
        [
            (self.errors, Severity::Error),
            (self.warnings, Severity::Warning),
            (self.infos, Severity::Info),
        ]
        .into_iter()
        .find_map(|(count, severity)| (count > 0).then_some(severity))
    }
}

/// The problems of the document at one revision, with the indexes the views read at each frame.
#[derive(Debug, Default)]
pub(crate) struct ValidationState {
    /// The revision validated, and the changes of the files of images then (see
    /// [`ImageFiles::changes`]), which the check of the configuration reads; `None` before the
    /// first validation.
    validated: Option<(u64, u64)>,
    /// In the order of the document. Shared with the document of the problems, which keeps
    /// them as the keys of its objects: an `Arc`, like a `std::shared_ptr`, not a copy.
    problems: Arc<Vec<Problem>>,
    /// The problems of each object: contiguous in `problems`, since the walk visits an object
    /// once and gives all its problems together.
    by_object: HashMap<ObjectId, Range<usize>>,
    /// The objects that have a problem, and their containers up to the root, with the most
    /// severe problem of their branch: the rows of a tree that lead to a problem, folded or not.
    marked: HashMap<ObjectId, Severity>,
    /// The same, for the objects of each list: an object and one of its references.
    marked_lists: HashMap<(ObjectId, RefId), Severity>,
    counts: Counts,
    /// The number of errors of the models: those out of the configuration edited beside them.
    model_errors: usize,
    /// What the check says of the configuration edited, in the window of design.
    configuration: ConfigurationState,
    /// The analysis of the models of Ortelia of the document at this revision: the partial
    /// model compiled (`None` without such a model) and the class of each object `Class`. Its
    /// problems are moved into `problems`.
    analysis: Analysis,
    /// The number of validations: one per revision, and one more each time an image changed.
    pub(crate) validations: u64,
    /// The number of compilations of the models of the document, for the tests.
    #[cfg(test)]
    pub(crate) analyses: usize,
}

impl ValidationState {
    /// Validates the document of `context` if its revision, or an image of `images`, changed since
    /// the last validation, with the errors of the compilation of its models of Ortelia, compiled once per revision,
    /// with the links of its sources of the imported models. `true` if it was validated.
    pub(crate) fn refresh(&mut self, context: &AppContext, images: &ImageFiles) -> bool {
        let document = context.document();
        let revision = document.revision();
        if self.validated == Some((revision, images.changes())) {
            return false;
        }
        let start = Instant::now();
        let store = document.store();
        let mut analysis = analyze_with(store, context.import_links());
        let compile_errors = analysis.problem_count();
        let mut added = std::mem::take(&mut analysis.problems);
        for problem in label_sync::problems(context) {
            added.entry(problem.object).or_default().push(problem);
        }
        let mut problems = validate_with(store, &added);
        self.counts = Counts::of(problems.iter().map(|p| p.severity));
        self.model_errors = self.counts.errors;
        self.configuration = ConfigurationState::default();
        if let Some(application) = configuration::application(store) {
            let inside = |p: &&Problem| ancestors(store, p.object).any(|obj| obj == application);
            let reported: Vec<&Problem> = (problems.iter())
                .filter(|p| p.severity == Severity::Error)
                .filter(inside)
                .collect();
            self.model_errors -= reported.len();
            let incomplete =
                (reported.iter()).any(|p| matches!(p.kind, ProblemKind::Required { .. }));
            let models = (analysis.whole()).filter(|_| self.model_errors == 0);
            let models = models.map(|edited| &*edited.model);
            // The files without image may have been corrected, or created.
            images.retry_failures();
            let checked = configuration::check(context, application, models, incomplete, images);
            self.configuration = checked.state;
            // Validated again only to put these problems at their place in the document.
            if !checked.problems.is_empty() {
                for (object, problems) in checked.problems {
                    added.entry(object).or_default().extend(problems);
                }
                problems = validate_with(store, &added);
                self.counts = Counts::of(problems.iter().map(|p| p.severity));
            }
        }
        // With the changes that this validation found.
        self.validated = Some((revision, images.changes()));
        self.by_object.clear();
        self.marked.clear();
        self.marked_lists.clear();
        // The problems of an object follow one another, in the order of the document.
        let mut start_of_object = 0;
        for chunk in problems.chunk_by(|a, b| a.object == b.object) {
            let end = start_of_object + chunk.len();
            self.by_object.insert(chunk[0].object, start_of_object..end);
            start_of_object = end;
        }
        for problem in &problems {
            mark_with_containers(
                &mut self.marked,
                &mut self.marked_lists,
                store,
                problem.object,
                problem.severity,
            );
        }
        self.problems = Arc::new(problems);
        self.validations += 1;
        #[cfg(test)]
        {
            self.analyses += usize::from(analysis.model.is_some());
        }
        // Counts only: a problem may cite a value of the data, and the names of a model edited
        // are data of the user.
        tracing::debug!(
            revision,
            problems = self.problems.len(),
            compile_errors,
            micros = start.elapsed().as_micros(),
            "document validated"
        );
        self.analysis = analysis;
        true
    }

    /// The partial model compiled from the models of Ortelia of the document at the revision
    /// validated; `None` without such a model.
    pub(crate) fn analysis_model(&self) -> Option<&Arc<Model>> {
        self.analysis.model.as_ref()
    }

    /// The models of the document, compiled whole, or the number of errors that prevent it: the
    /// errors of the validation count, since an element incomplete is left out of the analysis;
    /// those of the configuration edited beside them do not.
    pub(crate) fn edited_model(&self) -> Result<&EditedModel, usize> {
        match self.analysis.whole() {
            Some(model) if self.model_errors == 0 => Ok(model),
            // Without any model in the document, no problem may say it.
            _ => Err(self.model_errors.max(1)),
        }
    }

    /// `true` if an application would not open with the configuration edited.
    pub(crate) fn configuration_refused(&self) -> bool {
        matches!(self.configuration, ConfigurationState::Refused)
    }

    /// The errors of the configuration edited in the document of `store`, validated: why an
    /// application would not open with it.
    pub(crate) fn configuration_errors(&self, store: &Store) -> Vec<UserMessage> {
        let application = configuration::application(store);
        let inside = |p: &&Problem| ancestors(store, p.object).any(|obj| Some(obj) == application);
        (self.problems.iter())
            .filter(|p| p.severity == Severity::Error)
            .filter(inside)
            .map(ToUserMessage::user_message)
            .collect()
    }

    /// What the check says of the configuration edited.
    pub(crate) fn configuration(&self) -> &ConfigurationState {
        &self.configuration
    }

    /// The partial model of the analysis, with the class compiled from each object `Class` of the
    /// document.
    pub(crate) fn analysis(&self) -> Option<EditedClasses> {
        Some(EditedClasses {
            model: Arc::clone(self.analysis.model.as_ref()?),
            classes: Arc::clone(self.analysis.classes()),
        })
    }

    /// The class of the model of the analysis compiled from the object `Class` `obj` of the
    /// document, at the revision validated (see [`Analysis::class_of_object`]).
    pub(crate) fn class_of_object(&self, obj: ObjectId) -> Option<ClassId> {
        self.analysis.class_of_object(obj)
    }

    /// `true` if `target` may be designated from `from`, by the imports of their models at the
    /// revision validated (see [`Analysis::visible`]): always without a source of the imported
    /// models.
    pub(crate) fn visible(&self, store: &Store, from: ObjectId, target: ObjectId) -> bool {
        self.analysis.visible(store, from, target)
    }

    /// The models that the model of `from` sees, to test many targets (`Analysis::visible_from`).
    pub(crate) fn visible_from(&self, store: &Store, from: ObjectId) -> VisibleModels<'_> {
        self.analysis.visible_from(store, from)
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

    /// The problems of the document, shared: the keys of the document of the problems.
    pub(crate) fn shared_problems(&self) -> &Arc<Vec<Problem>> {
        &self.problems
    }

    /// The positions in [`ValidationState::problems`] of the problems of `obj`: empty without
    /// problem.
    pub(crate) fn range_of(&self, obj: ObjectId) -> Range<usize> {
        self.by_object.get(&obj).cloned().unwrap_or_default()
    }

    /// The most severe problem of `obj` in the document; `None` without problem.
    pub(crate) fn severity_of(&self, obj: ObjectId) -> Option<Severity> {
        most_severe(self.of(obj).iter().map(|p| p.severity))
    }

    /// The most severe problem of `obj` and its descendants; `None` without problem.
    pub(crate) fn mark(&self, obj: ObjectId) -> Option<Severity> {
        self.marked.get(&obj).copied()
    }

    /// The most severe problem of the objects of the reference `list` of `obj` and of their
    /// descendants.
    pub(crate) fn mark_of_list(&self, obj: ObjectId, list: RefId) -> Option<Severity> {
        self.marked_lists.get(&(obj, list)).copied()
    }

    /// The number of problems of each severity.
    pub(crate) fn counts(&self) -> Counts {
        self.counts
    }
}

/// Marks `obj`, its containers and the lists between them with `severity`, up to the first one already marked with a
/// severity as grave: the containers above it are too. Each object is marked at most once per
/// severity, which bounds the cost.
fn mark_with_containers(
    marked: &mut HashMap<ObjectId, Severity>,
    lists: &mut HashMap<(ObjectId, RefId), Severity>,
    store: &Store,
    obj: ObjectId,
    severity: Severity,
) {
    for obj in ancestors(store, obj) {
        match marked.get(&obj) {
            Some(kept) if kept.gravity() >= severity.gravity() => return,
            _ => {
                marked.insert(obj, severity);
                if let Some(list) = store.container(obj) {
                    let kept = lists.entry(list).or_insert(severity);
                    // Maybe marked more gravely for another of its objects.
                    if severity.gravity() > kept.gravity() {
                        *kept = severity;
                    }
                }
            }
        }
    }
}

/// The labels of the properties of a problem, as their fields show them, separated like the
/// identifiers of a list of references (common to both languages); `None` for a problem on the
/// object as a whole.
pub(crate) fn feature_label(
    lookup: &mut LabelLookup<'_>,
    store: &Store,
    problem: &Problem,
) -> Option<String> {
    let class = store.class_of(problem.object);
    let mut label = |feature: &Feature| {
        let shown = match *feature {
            Feature::Attribute(attr) => Shown::Attribute(attr),
            Feature::Reference(reference) => Shown::Link(reference),
        };
        lookup.shown(class, shown)
    };
    // Usually one property: its label alone, without a list to join.
    let (first, others) = problem.features().split_first()?;
    let mut text = label(first);
    for feature in others {
        text.push_str(LINK_SEPARATOR);
        text.push_str(&label(feature));
    }
    Some(text)
}

/// The message of `problem` in `language`: the label of the message of its constraint if the
/// model gives one (`#key#` if the application lacks it), else the text of Ortelia.
/// `unit` gives the name of the unit of its object, if it is read in the data.
pub(crate) fn message<'n>(
    catalog: &Catalog,
    language: TextLanguage,
    lookup: &mut LabelLookup<'_>,
    problem: &Problem,
    unit: impl FnOnce(UnitFrom) -> Option<&'n str>,
) -> String {
    match &problem.kind {
        ProblemKind::Constraint {
            message: Some(key), ..
        } => lookup.key(key),
        _ => catalog.user_text(language, &user_message(lookup, problem, unit)),
    }
}

/// The message of Ortelia for `problem`: a bound is given in the unit shown by `lookup`, with its
/// symbol, and accepted when it is typed in this unit. `unit`: see [`message`].
pub(crate) fn user_message<'n>(
    lookup: &LabelLookup<'_>,
    problem: &Problem,
    unit: impl FnOnce(UnitFrom) -> Option<&'n str>,
) -> UserMessage {
    let (bound, is_max) = match problem.kind {
        ProblemKind::Min { min } => (min, false),
        ProblemKind::Max { max } => (max, true),
        _ => return problem.user_message(),
    };
    let shown = problem.feature.map(|feature| {
        let name = lookup.unit_from(feature).and_then(unit);
        lookup.bound_unit(feature, name)
    });
    let shown = shown.unwrap_or_default();
    let bound = (shown.conversion).map_or(bound, |conversion| {
        format::quoted_bound(conversion, bound, is_max)
    });
    bound_message(bound, is_max, shown.symbol)
}

/// The line of `problem` in the banner of a form: the label of its property, if it has one,
/// and its message. `unit`: see [`message`].
pub(crate) fn banner_line<'n>(
    catalog: &Catalog,
    language: TextLanguage,
    lookup: &mut LabelLookup<'_>,
    store: &Store,
    problem: &Problem,
    unit: impl FnOnce(UnitFrom) -> Option<&'n str>,
) -> String {
    let message = message(catalog, language, lookup, problem, unit);
    match feature_label(lookup, store, problem) {
        Some(feature) => catalog.text(
            language,
            &Message::ValidationBannerLine {
                feature: &feature,
                message: &message,
            },
        ),
        // A problem on the object as a whole: its message alone.
        None => message,
    }
}

/// The line of `problem` in the dialog of the validation problems: the mark of its severity,
/// the label of its object, of its property if it has one, and its message.
pub(crate) fn dialog_line(
    catalog: &Catalog,
    language: TextLanguage,
    lookup: &mut LabelLookup<'_>,
    store: &Store,
    object: &str,
    problem: &Problem,
) -> String {
    let unit = |from| units::name_in(store, problem.object, from);
    let message = message(catalog, language, lookup, problem, unit);
    let severity = severity_name(problem.severity);
    match feature_label(lookup, store, problem) {
        Some(feature) => catalog.text(
            language,
            &Message::ValidationLine {
                severity,
                object,
                feature: &feature,
                message: &message,
            },
        ),
        None => catalog.text(
            language,
            &Message::ValidationLineObject {
                severity,
                object,
                message: &message,
            },
        ),
    }
}

/// The name of a severity, on which the catalogs select its mark.
fn severity_name(severity: Severity) -> &'static str {
    match severity {
        Severity::Error => "error",
        Severity::Warning => "warning",
        Severity::Info => "info",
    }
}

/// The numbers of problems as the status bar and the banner show them: one part per severity
/// present, the most severe first (`✖ 1 erreur · ⚠ 2 avertissements`); `None` without
/// problem.
pub(crate) fn count_text(
    catalog: &Catalog,
    language: TextLanguage,
    counts: Counts,
) -> Option<String> {
    // The message of each severity, built from its number.
    type CountMessage = fn(usize) -> Message<'static>;
    let parts: [(usize, CountMessage); 3] = [
        (counts.errors, |count| Message::ValidationErrors { count }),
        (counts.warnings, |count| Message::ValidationWarnings {
            count,
        }),
        (counts.infos, |count| Message::ValidationInfos { count }),
    ];
    let mut text = String::new();
    for (count, message) in parts {
        if count == 0 {
            continue;
        }
        // The separator is common to both languages, like those of the lists of technical names.
        if !text.is_empty() {
            text.push_str(" · ");
        }
        text.push_str(&catalog.text(language, &message(count)));
    }
    (!text.is_empty()).then_some(text)
}

/// The most severe of `severities`: `ERROR`, then `WARNING`, then `INFO`.
pub(crate) fn most_severe(severities: impl Iterator<Item = Severity>) -> Option<Severity> {
    severities.max_by_key(|severity| severity.gravity())
}
