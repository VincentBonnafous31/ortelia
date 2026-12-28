//! The problems shown by a form: those of its object, of its fields and of the rows of its contents.

use std::borrow::Cow;
use std::collections::HashSet;
use std::rc::Rc;

use ortelia_config::Labels;
use ortelia_model::draft::Draft;
use ortelia_model::metamodel::{AttrId, ClassId, RefId};
use ortelia_model::store::Store;
use ortelia_model::validation::{Feature, Problem, ProblemKind, Severity, validate_object};

use super::cells::{FieldCell, FormCell, FormGrid, LinkCell};
use super::content::{
    ContentCell, ContentForm, ContentId, ContentLine, ContentPath, RowForm, RowLine, Slot,
};
use super::table::TableCell;
use super::{FormRef, content};
use crate::labels::LabelLookup;
use crate::texts::{Catalog, TextLanguage};
use crate::validation;
use crate::validation::ValidationState;

/// The problems of the object shown by a form, for its banner: those of the working copy for
/// the rules of the object itself, those of the document for the others.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormProblems {
    pub count: usize,
    /// The most severe: the colour of the numbers.
    pub severity: Severity,
    /// The numbers by severity, as the banner shows them: `✖ 1 erreur · ⚠ 1 avertissement`.
    pub summary: String,
    /// One line per problem: the label of its property, if it has one, and its message.
    pub lines: Vec<String>,
}

/// The problems of the property of a field, for the object shown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CellProblems {
    /// The most severe: the colour of the frame of the field.
    pub severity: Severity,
    /// Their messages, one per line.
    pub lines: Vec<String>,
}

/// The problems of the object shown by a form, validated once (`FormRef::problem_set`); their
/// texts are made only for what is drawn.
pub struct FormProblemSet<'a> {
    // Owned for the object shown (computed for the working copy), borrowed for a row.
    problems: Cow<'a, [Problem]>,
    store: &'a Store,
    /// The problems of the objects of the contents that have some, those of the tabs that are not
    /// current included. Shared, like a `std::shared_ptr`, with the sets of these objects.
    rows: Rc<[RowProblems<'a>]>,
    /// For an object of a content, the reference of the object shown that holds it.
    root: Option<RefId>,
    texts: Option<(&'a Catalog, TextLanguage)>,
    validation: Option<FormValidation<'a>>,
    /// The forms of the rows of the contents, by class.
    forms: &'a [(ClassId, RowForm)],
}

/// The problems of an object of a content: in the store of the document, or of its draft.
pub(super) struct RowProblems<'a> {
    /// The content that shows it.
    pub(super) path: &'a ContentPath,
    pub(super) object: ContentId,
    /// For an object that a row of a table holds, in a cell or in its detail: this row, and the
    /// attribute that its cell shows, if it has one. The row gives its other problems.
    pub(super) row: Option<(ContentId, Option<AttrId>)>,
    pub(super) store: &'a Store,
    pub(super) problems: &'a [Problem],
}

impl<'a> FormProblemSet<'a> {
    /// The problems for the banner: those of the object shown and of the objects of its
    /// contents; `None` without problem, or for a form read without its texts.
    pub fn banner(&self) -> Option<FormProblems> {
        let (catalog, language) = self.texts?;
        let all = self.listed(|_| true, |_| true);
        let counts = validation::Counts::of(all.iter().map(|(_, p)| p.severity));
        Some(FormProblems {
            count: counts.total(),
            severity: counts.most_severe()?,
            summary: validation::count_text(catalog, language, counts)?,
            lines: self.lines(&all)?,
        })
    }

    /// The problems of the object that `own` accepts, then those of the objects of the contents
    /// that `content` accepts, each with the store of its object.
    fn listed(
        &self,
        own: impl Fn(&Problem) -> bool,
        content: impl Fn(&ContentPath) -> bool,
    ) -> Vec<(&Store, &Problem)> {
        let own = self.problems.iter().filter(|p| own(p));
        // An object is listed once, even if two contents show it.
        let mut listed = HashSet::new();
        let held = (self.rows.iter().filter(|row| content(row.path)))
            .filter(move |row| listed.insert((row.path.root(), row.object)));
        own.map(|p| (self.store, p))
            .chain(held.flat_map(|row| row.problems.iter().map(|p| (row.store, p))))
            .collect()
    }

    /// The lines of `problems` in the banner: the label of their property, and their message.
    fn lines(&self, problems: &[(&Store, &Problem)]) -> Option<Vec<String>> {
        let ((catalog, language), validation) = (self.texts?, self.validation?);
        let model = self.store.model();
        let mut lookup = LabelLookup::quiet(validation.labels, model, validation.lang);
        let lines = (problems.iter())
            .map(|(store, p)| validation::banner_line(catalog, language, &mut lookup, store, p))
            .collect();
        Some(lines)
    }

    /// `true` if neither the object nor those of its contents have any problem.
    pub(super) fn is_empty(&self) -> bool {
        self.problems.is_empty() && self.rows.is_empty()
    }

    /// The problems of the object about one of `features`, and those of the objects of
    /// `contents`, as the banner writes them; `None` without problem.
    pub(super) fn about(
        &self,
        features: &[Feature],
        contents: &[ContentPath],
    ) -> Option<CellProblems> {
        let problems = self.listed(
            |p| {
                p.features()
                    .iter()
                    .any(|feature| features.contains(feature))
            },
            |path| contents.contains(path),
        );
        Some(CellProblems {
            severity: validation::most_severe(problems.iter().map(|(_, p)| p.severity))?,
            lines: self.lines(&problems)?,
        })
    }

    /// The problems about the attribute of `field` (a constraint is about each of its
    /// properties); `None` without problem.
    pub fn field(&self, field: &FieldCell) -> Option<CellProblems> {
        self.matching(|p| p.is_about(Feature::Attribute(field.attr)))
    }

    /// The problems about the reference of `cell`; `None` without problem.
    pub fn link(&self, cell: &LinkCell) -> Option<CellProblems> {
        self.matching(|p| p.is_about(Feature::Reference(cell.reference)))
    }

    /// The problems of the object of a row (see [`FormProblemSet::row`]) that go on the list of
    /// its classes: those of the object as a whole, and of its containment references.
    pub fn class_list(&self) -> Option<CellProblems> {
        self.matching(|p| self.about_object(p))
    }

    /// `true` if `problem` is about its object as a whole, or about one of its contents.
    fn about_object(&self, problem: &Problem) -> bool {
        let model = self.store.model();
        let containment = |feature: &Feature| match *feature {
            Feature::Reference(reference) => model.reference(reference).is_containment(),
            Feature::Attribute(_) => false,
        };
        problem.features().is_empty() || problem.features().iter().any(containment)
    }

    /// The problems that go on the row `row` of a table: those of its object that no cell
    /// shows, those of the objects of its contents in columns that have no cell, or are not about
    /// the value of their cell, and those of the objects of its detail.
    pub fn table_row(&self, cell: &ContentCell, row: &RowLine) -> Option<CellProblems> {
        // In the form of the object shown, a table may have columns chosen: the other properties
        // have no cell, nor has a column that the form of this row does not show.
        let columns = (cell.head()).map_or(&[][..], |head| &head.columns);
        let chosen = self.root.is_none() && !columns.is_empty();
        let form = content::row_form(self.forms, row.class);
        let has_cell = |feature: &Feature| {
            columns.iter().flatten().any(|c| c == feature)
                && form.is_some_and(|form| {
                    (row.fields.iter()).any(|&i| form.fields[i].feature() == Some(*feature))
                })
        };
        let without_cell = |p: &Problem| chosen && !p.features().iter().any(has_cell);
        let mut problems: Vec<&Problem> = Vec::new();
        for held in self.held(cell) {
            problems.extend(held.problems.iter().filter(|p| match held.row {
                None => held.object == row.object && (self.about_object(p) || without_cell(p)),
                Some((holder, shown)) => {
                    let in_cell = shown.is_some_and(|attr| p.is_about(Feature::Attribute(attr)));
                    holder == row.object && !in_cell
                }
            }));
        }
        self.described(&problems)
    }

    /// The problems of the object of the row `row` of `cell`, for its fields and its list of
    /// the classes.
    pub fn row(&self, cell: &ContentCell, row: &RowLine) -> FormProblemSet<'a> {
        self.object(cell, Some(row.object))
    }

    /// The problems that go on the box of `cell`, a content shown in its form as `shown`, or on the
    /// list of its classes: those of its empty reference, or of its object, as a whole or about
    /// one of its contents that has no box of its own.
    pub fn content(&self, cell: &ContentCell, shown: &ContentForm<'_>) -> Option<CellProblems> {
        let grid = shown.object.as_ref().and_then(FormRef::form);
        let boxed = |problem: &Problem| {
            (grid.into_iter().flat_map(FormGrid::every_cell)).any(|(_, inner)| match inner {
                FormCell::Content(inner) if inner.is_form() => {
                    problem.is_about(Feature::Reference(inner.reference()))
                }
                _ => false,
            })
        };
        let empty = Feature::Reference(cell.reference());
        let object = self.content_object(cell, shown.slot);
        let own = self.problems.iter().filter(|p| p.is_about(empty));
        let held = (object.problems.iter()).filter(|p| self.about_object(p) && !boxed(p));
        self.described(&own.chain(held).collect::<Vec<_>>())
    }

    /// The problems of the object of the cell `shown` of a table of `cell`, for its field.
    pub fn table_cell(&self, cell: &ContentCell, shown: &TableCell<'_>) -> FormProblemSet<'a> {
        self.object(cell, shown.object)
    }

    /// The reference of the object shown whose content holds that of `cell`.
    fn root(&self, cell: &ContentCell) -> RefId {
        self.root.unwrap_or_else(|| cell.reference())
    }

    /// The objects that have a problem in the content of the object shown that holds `cell`.
    fn held(&self, cell: &ContentCell) -> impl Iterator<Item = &RowProblems<'a>> {
        let root = self.root(cell);
        self.rows.iter().filter(move |r| r.path.root() == root)
    }

    /// The problems of the object that `cell`, a content shown in its form, shows: for the fields
    /// of this form.
    pub fn content_object(&self, cell: &ContentCell, slot: Slot) -> FormProblemSet<'a> {
        match slot {
            Slot::Object(object) => self.object(cell, Some(object)),
            Slot::Empty { .. } => self.object(cell, None),
        }
    }

    fn object(&self, cell: &ContentCell, object: Option<ContentId>) -> FormProblemSet<'a> {
        let found = self.held(cell).find(|r| Some(r.object) == object);
        FormProblemSet {
            problems: Cow::Borrowed(found.map_or(&[], |r| r.problems)),
            store: found.map_or(self.store, |r| r.store),
            rows: self.rows.clone(),
            root: Some(self.root(cell)),
            texts: self.texts,
            validation: self.validation,
            forms: self.forms,
        }
    }

    pub(super) fn matching(&self, keep: impl Fn(&Problem) -> bool) -> Option<CellProblems> {
        let problems: Vec<&Problem> = self.problems.iter().filter(|p| keep(p)).collect();
        self.described(&problems)
    }

    /// The severity and the messages of `problems`; `None` without problem.
    fn described(&self, problems: &[&Problem]) -> Option<CellProblems> {
        let ((catalog, language), validation) = (self.texts?, self.validation?);
        let severity = validation::most_severe(problems.iter().map(|p| p.severity))?;
        let model = self.store.model();
        let mut lookup = LabelLookup::quiet(validation.labels, model, validation.lang);
        Some(CellProblems {
            severity,
            lines: problems
                .iter()
                .map(|p| validation::message(catalog, language, &mut lookup, p))
                .collect(),
        })
    }
}

/// What a form reads of the validation: the problems of the document, and the labels of the
/// properties in the current language.
#[derive(Debug, Clone, Copy)]
pub(super) struct FormValidation<'a> {
    pub(super) state: &'a ValidationState,
    labels: &'a Labels,
    lang: &'a str,
}

impl<'a> FormRef<'a> {
    /// The same form, which reads the problems of the document in `state` and names the
    /// properties by the labels of `lang`.
    pub(crate) fn validation(
        self,
        state: &'a ValidationState,
        labels: &'a Labels,
        lang: &'a str,
    ) -> FormRef<'a> {
        FormRef {
            validation: Some(FormValidation {
                state,
                labels,
                lang,
            }),
            ..self
        }
    }

    /// The problems of the object shown, computed now: those of its working copy for the rules
    /// of the object itself (required value, facets; a text being typed in a number or a date
    /// is not a value yet), and those of the document for the others (duplicate identifier,
    /// unresolved reference), unless the copy changed the property: Apply will tell. Empty
    /// without object.
    fn object_problems(&self) -> Vec<Problem> {
        let Some(obj) = self.object else {
            return Vec::new();
        };
        let edits = self.view.working_copy();
        let mut problems = validate_object(self.store, obj, &edits);
        // A content copied is validated in its draft: its number of objects is that of the
        // draft. A constraint that reads it is evaluated on the document, which no longer
        // tells: its problem waits for Apply.
        let drafted = |reference: RefId| self.view.changed_draft(reference).is_some();
        let drafted_feature =
            |feature: &Feature| matches!(*feature, Feature::Reference(r) if drafted(r));
        problems.retain(|p| !p.features().iter().any(drafted_feature));
        let model = self.store.model();
        for (reference, draft) in self.view.changed_drafts() {
            let lower_bound = model.reference(*reference).lower_bound();
            if draft.heads().len() < lower_bound {
                problems.push(Problem {
                    object: obj,
                    feature: Some(Feature::Reference(*reference)),
                    position: 0,
                    severity: Severity::Error,
                    kind: ProblemKind::Required { lower_bound },
                });
            }
        }
        if let Some(validation) = self.validation {
            // A global problem of the document is dropped when the copy changes its property:
            // Apply will tell. A global problem without property (a constraint whose condition
            // reads no property) stays until Apply, as the document has it.
            let edited_feature = |feature: &Feature| {
                drafted_feature(feature)
                    || match *feature {
                        Feature::Reference(reference) => edits.link(reference).is_some(),
                        Feature::Attribute(attr) => edits.value(attr).is_some(),
                    }
            };
            let edited = |problem: &Problem| problem.features().iter().any(edited_feature);
            problems.extend(
                validation
                    .state
                    .of(obj)
                    .iter()
                    .filter(|p| p.is_global() && !edited(p))
                    .cloned(),
            );
        }
        problems
    }

    /// The problems of the object shown, validated once: the interface asks it once per image,
    /// then reads the banner and each field from it.
    pub fn problem_set(&self) -> FormProblemSet<'a> {
        FormProblemSet {
            problems: Cow::Owned(self.object_problems()),
            store: self.store,
            rows: self.row_problems().into(),
            root: None,
            texts: self.texts,
            validation: self.validation,
            forms: &self.view.rows,
        }
    }

    /// No problem: for a creation dialog in which nothing was typed yet.
    pub(crate) fn no_problem_set(&self) -> FormProblemSet<'a> {
        FormProblemSet {
            problems: Cow::Borrowed(&[]),
            store: self.store,
            rows: Rc::new([]),
            root: None,
            texts: self.texts,
            validation: self.validation,
            forms: &self.view.rows,
        }
    }

    /// The problems of the objects of the contents, shown in their form or in rows: those of the
    /// validation of the document for a content not copied, those of the draft otherwise.
    fn row_problems(&self) -> Vec<RowProblems<'a>> {
        let mut found = Vec::new();
        if self.object.is_none() {
            return found;
        }
        for &(ref path, object, _) in &self.view.contained {
            found.extend(self.problems_in(path, object, None));
        }
        for (path, lines) in self.view.lines.iter().chain(&self.view.hidden_lines) {
            for row in lines.iter().filter_map(ContentLine::row) {
                // The row selected may be shown in its form too.
                let contained = &self.view.contained;
                if !(contained.iter()).any(|(p, object, _)| p == path && *object == row.object) {
                    found.extend(self.problems_in(path, row.object, None));
                }
                self.cell_problems(path, row, &mut found);
                let holder = Some((row.object, None));
                for inner in row.detail_rows() {
                    found.extend(self.problems_in(path, inner.object, holder));
                }
            }
        }
        // The other objects of the trees, and of the tables with a row per object: the nodes and the
        // rows that are not selected, and what they hold.
        let trees = (self.view.tree_lines.iter()).map(|lines| (&lines.path, &lines.faulty));
        if trees.len() > 0 || !self.view.faulty_rows.is_empty() {
            let known: HashSet<(RefId, ContentId)> =
                (found.iter()).map(|r| (r.path.root(), r.object)).collect();
            for (path, faulty) in trees {
                let others = faulty
                    .iter()
                    .filter(|&&obj| !known.contains(&(path.root(), obj)));
                found.extend(others.filter_map(|&obj| self.problems_in(path, obj, None)));
            }
            // What a row holds is on the row: no cell shows it.
            for (path, faulty) in &self.view.faulty_rows {
                let others =
                    (faulty.iter()).filter(|(obj, _)| !known.contains(&(path.root(), *obj)));
                found.extend(
                    others.filter_map(|&(obj, row)| self.problems_in(path, obj, Some((row, None)))),
                );
            }
        }
        found
    }

    /// The problems of `object`, shown by the content `path`; `holder`: see
    /// [`RowProblems::row`].
    fn problems_in(
        &self,
        path: &'a ContentPath,
        object: ContentId,
        holder: Option<(ContentId, Option<AttrId>)>,
    ) -> Option<RowProblems<'a>> {
        let (store, problems) = self.problems_of(path.root(), object)?;
        Some(RowProblems {
            path,
            object,
            row: holder,
            store,
            problems,
        })
    }

    /// The problems of the object `object` of the content `field`, in the document or in the
    /// draft; `None` without problem.
    pub(super) fn problems_of(
        &self,
        field: RefId,
        object: ContentId,
    ) -> Option<(&'a Store, &'a [Problem])> {
        let (store, problems) = match object {
            ContentId::Document(obj) => (self.store, self.validation?.state.of(obj)),
            ContentId::Draft(obj) => {
                let problems = self.view.draft_problems.get(&(field, obj))?;
                // The problems of a draft prepared are those of the document.
                let store = (self.view.changed_draft(field)).map_or(self.store, Draft::store);
                (store, problems.as_slice())
            }
        };
        (!problems.is_empty()).then_some((store, problems))
    }

    /// The problems of the object shown, for the banner (see [`FormProblemSet::banner`]).
    #[cfg(test)]
    pub(crate) fn problems(&self) -> Option<FormProblems> {
        self.problem_set().banner()
    }

    /// The problems of the attribute of `field` (see [`FormProblemSet::field`]).
    #[cfg(test)]
    pub(crate) fn field_problems(&self, field: &FieldCell) -> Option<CellProblems> {
        self.problem_set().field(field)
    }

    /// The problems of the reference of `cell` (see [`FormProblemSet::link`]).
    #[cfg(test)]
    pub(crate) fn link_problems(&self, cell: &LinkCell) -> Option<CellProblems> {
        self.problem_set().link(cell)
    }
}
