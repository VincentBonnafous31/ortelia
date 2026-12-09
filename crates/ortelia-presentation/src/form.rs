//! The form view: one object of a class, in a grid of labels and widgets that edit a working
//! copy of its values.
//!
//! [`FormView`] is built at the opening, and again at each change of language: the form of the
//! presentation of the class (or of its nearest super class that declares a form), or else one
//! field per attribute; the defaults resolved by `ortelia-config`, the labels looked up, the
//! cells placed in their [`Grid`]. At each frame, only the values of the object shown are read,
//! by [`FormRef`].
//!
//! A field gives two cells, its label then its widget; a group gives one cell, which holds a
//! grid of its own.
//!
//! An element may be shown under a condition (`visible`). The grid of the form keeps every cell,
//! so that their indices never change; the cells shown for the object shown, placed among
//! themselves, form a [`FormLayout`], computed again after each intent (`refresh_visibility`):
//! the object, its working copy or the document may have changed.
//!
//! The working copy keeps only the values the user changed (`edits`): a field not changed
//! shows the value of the document, at its current revision. The text of a number or of a date
//! being typed is kept as text (`typing`), and read when the field loses the focus. The targets
//! chosen in the list of a non-containment reference are kept apart (`link_edits`). The
//! document changes only at [`FormIntent::Apply`], in one transaction.

use std::sync::Arc;

use jiff::civil::Date;
use jiff::tz::Offset;
use ortelia_config::Align;
use ortelia_config::{
    CheckedApp, CheckedCell, CheckedElement, CheckedField, CheckedGrid, CheckedWidget, Labels,
    Shown, default_grid, default_link_widget, default_widget,
};
use ortelia_model::condition::{CheckedCondition, Evaluator};
use ortelia_model::document::{Document, OwnedValue, same_value};
use ortelia_model::metamodel::{AttrId, AttrType, ClassId, Model, RefId};
use ortelia_model::store::{LinkRef, ObjectId, Store};
use ortelia_model::validation::{Edits, Feature, Problem, Severity, validate_object};
use ortelia_model::value::Value;

use crate::Intent;
use crate::broker::Event;
use crate::format::{Conventions, Read, ValueFormat, default_align, is_reversible};
use crate::grid::{CellSpec, ColumnWidths, Grid, Placement};
use crate::labels::{LabelLookup, with_unit};
use crate::object_icon::{ObjectIcon, ObjectIcons};
use crate::object_label::ObjectLabels;
use crate::shown::link_text;
use crate::texts::{Catalog, Message, TextLanguage};
use crate::validation::{self, ValidationState};

/// The state of a form view: its forms, built at the opening, the object it shows, and the
/// working copy of its values.
#[derive(Debug)]
pub struct FormView {
    id: String,
    /// The class declared by the view; `None`: that of the object shown.
    class: Option<ClassId>,
    forms: Forms,
    object: Option<ObjectId>,
    /// The values of the working copy that differ from the object: one per attribute changed,
    /// searched linearly (a dozen fields). An absent value is [`OwnedValue::Unset`].
    edits: Vec<(AttrId, OwnedValue)>,
    /// The targets of the working copy that differ from the object: one per single
    /// non-containment reference changed, searched linearly; `None` for an empty reference. A
    /// target chosen is always an object, never an identifier kept.
    link_edits: Vec<(RefId, Option<ObjectId>)>,
    /// The text being typed in a number, date or date-time field, as typed: read when the field
    /// loses the focus. One field has the focus at a time.
    typing: Option<(AttrId, String)>,
    /// The objects of a `Select` received while the copy was modified: shown once the user
    /// applied or discarded the copy, in the dialog of the unapplied changes.
    pending: Option<Vec<ObjectId>>,
    /// The calendar open, if any: one at a time.
    calendar: Option<CalendarState>,
    /// `false`: the banner is removed (`"banner": false`).
    banner: bool,
    /// The labels and the icons of the objects the banner and the lists of references show;
    /// `None` if the view has neither.
    names: Option<ObjectNames>,
    /// The cells shown of the form of the object shown, placed; `None` without form.
    layout: Option<FormLayout>,
    /// The number of the intents that may have changed the working copy: all those of the
    /// form, except the typing in a field (`Type`), which counts when the field is left.
    copy_changes: u64,
    /// The object shown, the revision of the document and `copy_changes` when `layout` was
    /// computed: a change of any of them computes it again. `None` before the first time.
    layout_key: Option<(Option<ObjectId>, u64, u64)>,
}

/// How a form view names objects, in its banner and in the lists of its references: the
/// objects it can show, and those its lists can designate.
#[derive(Debug, Clone)]
struct ObjectNames {
    labels: ObjectLabels,
    icons: ObjectIcons,
}

/// An entry of the list of a reference: the value of the list closed, or one of its choices.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkEntry {
    pub target: LinkTarget,
    pub icon: Option<ObjectIcon>,
    /// The label of the object, as in the tree; the identifier, marked as not found, for an
    /// unresolved reference; empty for the empty entry.
    pub text: String,
    /// `true` for the entry of the target of the working copy.
    pub selected: bool,
}

/// What an entry of the list of a reference designates.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinkTarget {
    /// The identifier kept by an unresolved reference: choosing it changes nothing.
    Unresolved,
    /// No target: the empty entry of an optional reference.
    Empty,
    Object(ObjectId),
}

/// The banner of a form view: the icon and the label of the object shown, from the values of
/// the document (never those of the working copy). Both empty without object.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Banner {
    pub icon: Option<ObjectIcon>,
    pub label: Option<String>,
    /// The most severe problem of the document on the object: the mark its icon carries,
    /// until the copy is applied; `None` without problem.
    pub marked: Option<Severity>,
}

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
    problems: Vec<Problem>,
    store: &'a Store,
    texts: Option<(&'a Catalog, TextLanguage)>,
    validation: Option<FormValidation<'a>>,
}

impl FormProblemSet<'_> {
    /// The problems for the banner; `None` without problem, or for a form read without its
    /// texts.
    pub fn banner(&self) -> Option<FormProblems> {
        let ((catalog, language), validation) = (self.texts?, self.validation?);
        if self.problems.is_empty() {
            return None;
        }
        let model = self.store.model();
        let mut lookup = LabelLookup::quiet(validation.labels, model, validation.lang);
        let lines = self
            .problems
            .iter()
            .map(|p| validation::banner_line(catalog, language, &mut lookup, self.store, p))
            .collect();
        let counts = validation::Counts::of(self.problems.iter().map(|p| p.severity));
        Some(FormProblems {
            count: counts.total(),
            severity: counts.most_severe()?,
            summary: validation::count_text(catalog, language, counts)?,
            lines,
        })
    }

    /// The problems of the attribute of `field`; `None` without problem.
    pub fn field(&self, field: &FieldCell) -> Option<CellProblems> {
        self.of(Feature::Attribute(field.attr))
    }

    /// The problems of the reference of `cell`; `None` without problem.
    pub fn link(&self, cell: &LinkCell) -> Option<CellProblems> {
        self.of(Feature::Reference(cell.reference))
    }

    fn of(&self, feature: Feature) -> Option<CellProblems> {
        let ((catalog, language), validation) = (self.texts?, self.validation?);
        let problems: Vec<&Problem> = self
            .problems
            .iter()
            .filter(|p| p.feature == Some(feature))
            .collect();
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
struct FormValidation<'a> {
    state: &'a ValidationState,
    labels: &'a Labels,
    lang: &'a str,
}

/// What an interaction with a form asks, applied by the form of its view.
#[derive(Debug, Clone, PartialEq)]
pub enum FormIntent {
    /// The text of a field changed: kept as typed (number, date), or set at once (text).
    Type {
        attr: AttrId,
        text: String,
    },
    /// The field lost the focus, or Enter: the text typed is read.
    Commit {
        attr: AttrId,
    },
    /// A check box, a list, a radio button, or a day of the calendar gave a value.
    Set {
        attr: AttrId,
        value: OwnedValue,
    },
    /// The list of a non-containment reference gave a target, or `None`: its empty entry.
    Link {
        reference: RefId,
        target: Option<ObjectId>,
    },
    /// Writes the copy into the object, in one transaction.
    Apply,
    /// Brings the copy back to the values of the object.
    Cancel,
    /// Opens the calendar of a date field, on the month of its date.
    OpenCalendar {
        attr: AttrId,
    },
    /// Shows another month in the calendar open.
    ShowMonth {
        year: i16,
        month: i8,
    },
    CloseCalendar,
    /// The answer of the dialog of the unapplied changes.
    Resolve(Resolution),
}

/// The answer of the dialog of the unapplied changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Resolution {
    Apply,
    Discard,
}

/// The calendar open: the field it gives a date to, and the month shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct CalendarState {
    attr: AttrId,
    year: i16,
    /// 1 to 12.
    month: i8,
}

/// The forms of a form view, according to whether it declares its class.
#[derive(Debug)]
enum Forms {
    /// The class declared by the view, and its form: an object of another class is not shown.
    Declared(ClassId, FormGrid),
    /// No class declared: one form per concrete class of the model, in the order of the model;
    /// an object of any class is shown, in the form of its class.
    PerClass(Vec<(ClassId, FormGrid)>),
}

/// A grid of a form: what each cell holds, and what it asks of the grid; the cells shown for
/// an object are placed by its [`FormLayout`].
#[derive(Debug)]
pub struct FormGrid {
    pub cells: Vec<FormCell>,
    /// How the columns share the width left (see [`Grid::new`]).
    grow: Vec<f32>,
    /// What each cell asks of the grid, at the same index.
    specs: Vec<CellSpec>,
    /// The condition under which each cell is shown; `None`: always. The two cells of a field
    /// share the same, evaluated once.
    conditions: Vec<Option<Arc<CheckedCondition>>>,
}

/// The cells of a grid of a form shown for the object shown, placed among themselves as if the
/// others did not exist, and the layouts of the groups shown: what the interface draws. Indexed
/// like the cells of the [`FormGrid`].
#[derive(Debug, Clone, PartialEq)]
pub struct FormLayout {
    /// The cells shown only, placed in a flow.
    grid: Grid,
    /// For each cell of the form grid, its index in `grid`; `None` if it is hidden.
    shown: Vec<Option<usize>>,
    /// For each cell, the layout of its grid if it is a group shown.
    groups: Vec<Option<FormLayout>>,
}

impl FormLayout {
    /// The layout of `grid`: a cell is shown if it has no condition, or if `shows` holds for
    /// it. The cells of a hidden group are not looked at.
    fn of(grid: &FormGrid, shows: &mut dyn FnMut(&CheckedCondition) -> bool) -> FormLayout {
        let mut specs = Vec::new();
        let mut shown = Vec::with_capacity(grid.cells.len());
        let mut groups = Vec::with_capacity(grid.cells.len());
        // The last condition evaluated and its result: the widget of a field shares the
        // condition of its label.
        let mut last: Option<(&Arc<CheckedCondition>, bool)> = None;
        for (index, cell) in grid.cells.iter().enumerate() {
            let visible = match &grid.conditions[index] {
                None => true,
                Some(condition) => match last {
                    Some((previous, result)) if Arc::ptr_eq(previous, condition) => result,
                    _ => {
                        let result = shows(condition);
                        last = Some((condition, result));
                        result
                    }
                },
            };
            shown.push(visible.then(|| {
                specs.push(grid.specs[index]);
                specs.len() - 1
            }));
            groups.push(match cell {
                FormCell::Group { grid: inner, .. } if visible => {
                    Some(FormLayout::of(inner, shows))
                }
                _ => None,
            });
        }
        FormLayout {
            grid: Grid::new(grid.grow.clone(), &specs),
            shown,
            groups,
        }
    }

    /// The place of the cell `cell`; `None` if it is hidden (or beyond the grid).
    pub fn placement(&self, cell: usize) -> Option<Placement> {
        self.shown
            .get(cell)
            .copied()
            .flatten()
            .map(|index| self.grid.cells()[index])
    }

    /// The layout of the grid of the cell `cell`, a group shown; `None` for another cell.
    pub fn group(&self, cell: usize) -> Option<&FormLayout> {
        self.groups.get(cell)?.as_ref()
    }

    /// `true` if the widget of the field of `attr` is shown in `grid`, groups included.
    fn shows_field(&self, grid: &FormGrid, attr: AttrId) -> bool {
        grid.cells
            .iter()
            .enumerate()
            .any(|(index, cell)| match cell {
                FormCell::Widget(field) => field.attr == attr && self.placement(index).is_some(),
                FormCell::Group { grid: inner, .. } => self
                    .group(index)
                    .is_some_and(|layout| layout.shows_field(inner, attr)),
                _ => false,
            })
    }

    /// The widths of the columns (see [`Grid::widths`]), from `cell_min`, the minimum width of
    /// each cell shown, in the order of the cells.
    pub fn widths(&self, cell_min: &[f32], available: f32, spacing: f32) -> ColumnWidths {
        self.grid.widths(cell_min, available, spacing)
    }
}

/// What a cell of a form holds.
#[derive(Debug)]
pub enum FormCell {
    /// The label of a field, followed by the unit of its attribute.
    Label(String),
    /// The widget of a field.
    Widget(FieldCell),
    /// The field of a non-containment reference: a list of its targets, for a single
    /// reference, or the identifiers of its targets in a text field always disabled.
    Link(LinkCell),
    /// A group: its title, and its own grid. A `Box`, as for `ViewContent::Table`: a grid is
    /// much larger than the other variants.
    Group {
        title: Option<String>,
        grid: Box<FormGrid>,
    },
    Separator,
    /// A fixed text.
    Text(String),
}

/// The field of a non-containment reference: a list of its targets (`ComboBox`), or a text
/// that cannot be edited (`TextField`).
#[derive(Debug, Clone)]
pub struct LinkCell {
    reference: RefId,
    /// The index of the cell of its label, in the same grid.
    label_cell: usize,
    /// `true` for a list of the targets, `false` for a text.
    list: bool,
}

impl LinkCell {
    /// The reference shown.
    pub fn reference(&self) -> RefId {
        self.reference
    }

    /// `true` if the reference is chosen in a list (`ComboBox`), `false` if it is shown as a
    /// text that cannot be edited.
    pub fn list(&self) -> bool {
        self.list
    }

    /// The index of the cell of its label, in the same grid: the interface links the widget to
    /// it, for the accessibility.
    pub fn label_cell(&self) -> usize {
        self.label_cell
    }
}

/// The kind of the widget of a field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldKind {
    TextField,
    TextArea { rows: u32 },
    NumberField,
    CheckBox,
    ComboBox,
    RadioGroup,
    DateField,
    DateTimeField,
}

/// The widget of a field: the attribute it shows, and how.
#[derive(Debug)]
pub struct FieldCell {
    attr: AttrId,
    attr_type: AttrType,
    kind: FieldKind,
    /// The index of the cell of its label, in the same grid: the interface links the widget to
    /// it, for the accessibility.
    label_cell: usize,
    /// The alignment of its text: that of the type of its attribute, as in a table.
    align: Align,
    /// The pattern of a date (that of the widget if it is reversible, else none: the default
    /// of the language), the labels of the literals of an enum, the texts of the values
    /// described.
    format: ValueFormat,
    /// `false`: the description of the attribute makes its field read-only, in every form of
    /// the class.
    editable: bool,
}

impl FieldCell {
    pub fn kind(&self) -> FieldKind {
        self.kind
    }

    /// `true` for a field whose text is read when it loses the focus: a number, a date, a
    /// date-time. The text of a text field is the value itself.
    fn reads_on_commit(&self) -> bool {
        matches!(
            self.kind,
            FieldKind::NumberField | FieldKind::DateField | FieldKind::DateTimeField
        )
    }

    /// The index of the cell of the label of the field, in its grid.
    pub fn label_cell(&self) -> usize {
        self.label_cell
    }

    /// The alignment of the text of a text, number or date field.
    pub fn align(&self) -> Align {
        self.align
    }

    /// The labels of the literals of an enum, in their order; empty for another type.
    pub fn choices(&self) -> &[String] {
        &self.format.literals
    }
}

/// The value a widget shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FieldValue {
    /// The text of a text, number, date or date-time field; empty without value.
    Text(String),
    /// A check box; `None`: indeterminate, without value.
    Check(Option<bool>),
    /// The literal of an enum: its index, `None` without value, and its label, empty without
    /// value.
    Choice {
        selected: Option<usize>,
        text: String,
    },
}

impl FormView {
    /// The form view `id` of the class `class`; without `class`, of the class of the object
    /// shown. The forms are built by [`FormView::build_forms`], and their labels looked up: a
    /// missing label is reported at the opening, before any selection.
    pub(crate) fn new(
        app: &CheckedApp,
        id: &str,
        class: Option<ClassId>,
        banner: bool,
        model: &Model,
        lookup: &mut LabelLookup<'_>,
    ) -> FormView {
        let mut view = FormView {
            id: id.to_owned(),
            class,
            forms: Forms::PerClass(Vec::new()),
            object: None,
            edits: Vec::new(),
            link_edits: Vec::new(),
            typing: None,
            pending: None,
            calendar: None,
            banner,
            names: None,
            layout: None,
            copy_changes: 0,
            layout_key: None,
        };
        view.build_forms(app, model, lookup);
        let classes = view.named_classes(model);
        if !classes.is_empty() {
            view.names = Some(ObjectNames {
                icons: ObjectIcons::new(app, model, &classes),
                labels: ObjectLabels::new(app, model, classes, lookup),
            });
        }
        view
    }

    /// Builds the forms again in the language of `lookup`, as at the opening. A grid holds only
    /// definitions and texts: nothing is lost, and the object shown stays. The text being typed
    /// is read first, with the conventions of the language it was typed in.
    pub(crate) fn relabel(
        &mut self,
        app: &CheckedApp,
        model: &Model,
        store: &Store,
        lookup: &mut LabelLookup<'_>,
    ) {
        self.commit(store);
        self.build_forms(app, model, lookup);
        self.compute_layout(store);
        if let Some(names) = &mut self.names {
            names.labels.relabel(app, model, lookup);
        }
    }

    /// The concrete classes whose objects the view names: those it shows, if it has a banner,
    /// and those the lists of its references can designate. Empty without banner nor list: the
    /// directory prepares nothing more.
    fn named_classes(&self, model: &Model) -> Vec<ClassId> {
        let mut targets = Vec::new();
        match &self.forms {
            Forms::Declared(_, grid) => list_targets(grid, model, &mut targets),
            Forms::PerClass(forms) => {
                for (_, grid) in forms {
                    list_targets(grid, model, &mut targets);
                }
            }
        }
        model
            .classes()
            .iter()
            .filter(|c| !c.is_abstract())
            .map(|c| c.id())
            .filter(|&c| {
                (self.banner && self.shows_class(model, c))
                    || targets.iter().any(|&t| model.is_subclass_of(c, t))
            })
            .collect()
    }

    /// `true` if the view can show an object of the class `class`: of the class declared or of
    /// a subclass, or of any class.
    fn shows_class(&self, model: &Model, class: ClassId) -> bool {
        self.class
            .is_none_or(|declared| model.is_subclass_of(class, declared))
    }

    /// Builds the forms in the language of `lookup`.
    fn build_forms(&mut self, app: &CheckedApp, model: &Model, lookup: &mut LabelLookup<'_>) {
        self.forms = match self.class {
            Some(class) => Forms::Declared(class, form_of(app, model, class, lookup)),
            // A form per concrete class: an object always has a concrete class. A few dozens
            // in a real model.
            None => Forms::PerClass(
                model
                    .classes()
                    .iter()
                    .filter(|c| !c.is_abstract())
                    .map(|c| (c.id(), form_of(app, model, c.id(), lookup)))
                    .collect(),
            ),
        };
    }

    /// Applies an event received from another widget: its object if it has only one, and
    /// otherwise none. Nothing is sent back.
    ///
    /// While the copy is modified, an event that does not carry the object shown alone is kept
    /// for later ([`FormView::pending`]): the dialog of the unapplied changes asks what to do
    /// with the copy, and the view shows the objects of the last event kept once it is answered.
    pub(crate) fn receive(&mut self, event: &Event, store: &Store) {
        let form = self.read(store);
        let same_object = matches!(event.objects[..], [obj] if Some(obj) == form.object());
        if form.modified() && !same_object {
            self.pending = Some(event.objects.clone());
            return;
        }
        self.show(&event.objects);
    }

    /// Shows the object of `objects` if there is only one, else none: a selection kept for the
    /// dialog no longer applies. A new object gets a new copy: the changes of the previous one,
    /// the text being typed and the calendar are given up.
    fn show(&mut self, objects: &[ObjectId]) {
        let object = match objects {
            [object] => Some(*object),
            _ => None,
        };
        self.pending = None;
        if object != self.object {
            self.discard();
            self.calendar = None;
        }
        self.object = object;
    }

    /// Gives up the changes of the copy and the text being typed.
    fn discard(&mut self) {
        self.edits.clear();
        self.link_edits.clear();
        self.typing = None;
    }

    /// `true` if the view waits for the answer of the dialog of the unapplied changes.
    pub(crate) fn is_pending(&self) -> bool {
        self.pending.is_some()
    }

    /// Applies an intent of the form. `document` is changed by [`FormIntent::Apply`] only, and
    /// by a [`FormIntent::Resolve`] that applies.
    ///
    /// `read_only`: the object shown is in a source in read-only mode, no field can be edited.
    pub(crate) fn apply(&mut self, intent: FormIntent, read_only: bool, document: &mut Document) {
        let store = document.store();
        // A disabled widget emits nothing, but the presentation does not rely on the interface:
        // an intent that would change a read-only field (or any field of an object in read-only
        // mode), or a field the form does not show, or open its calendar, is ignored.
        let target = match &intent {
            FormIntent::Type { attr, .. }
            | FormIntent::Commit { attr }
            | FormIntent::Set { attr, .. }
            | FormIntent::OpenCalendar { attr } => Some(*attr),
            _ => None,
        };
        if let Some(attr) = target
            && self
                .read(store)
                .field(attr)
                .is_none_or(|field| !field.editable || read_only)
        {
            return;
        }
        // A choice is ignored unless it gives a living object of the target class, or nothing.
        if let FormIntent::Link { reference, target } = &intent
            && (read_only
                || self.read(store).link_list(*reference).is_none()
                || target.is_some_and(|obj| store.check_link_target(*reference, obj).is_err()))
        {
            return;
        }
        // The typing changes the copy at once for a text, but counts for the visibility when the
        // field is left: an element shown while the field has a value would otherwise vanish
        // under the cursor when its last character is erased.
        if !matches!(
            intent,
            FormIntent::Type { .. }
                | FormIntent::OpenCalendar { .. }
                | FormIntent::ShowMonth { .. }
                | FormIntent::CloseCalendar
        ) {
            self.copy_changes += 1;
        }
        match intent {
            FormIntent::Type { attr, text } => self.type_text(attr, text, store),
            FormIntent::Commit { attr } => {
                if self.typing.as_ref().is_some_and(|(a, _)| *a == attr) {
                    self.commit(store);
                }
            }
            FormIntent::Set { attr, value } => {
                self.commit(store);
                self.set(attr, value, store);
                if self.calendar.is_some_and(|c| c.attr == attr) {
                    self.calendar = None;
                }
            }
            FormIntent::Link { reference, target } => {
                self.commit(store);
                self.set_link(reference, target, store);
            }
            FormIntent::Apply => self.write(document),
            FormIntent::Cancel => self.discard(),
            FormIntent::OpenCalendar { attr } => self.open_calendar(attr, store),
            FormIntent::ShowMonth { year, month } => {
                if let Some(calendar) = &mut self.calendar
                    && (1..=12).contains(&month)
                {
                    calendar.year = year;
                    calendar.month = month;
                }
            }
            FormIntent::CloseCalendar => self.calendar = None,
            FormIntent::Resolve(resolution) => {
                let Some(objects) = self.pending.take() else {
                    return;
                };
                match resolution {
                    Resolution::Apply => self.write(document),
                    Resolution::Discard => self.discard(),
                }
                self.show(&objects);
            }
        }
    }

    /// A text typed in the field of `attr`: kept as typed for a number or a date, set at once
    /// for a text. A text typed in another field than the one being typed first commits it.
    fn type_text(&mut self, attr: AttrId, text: String, store: &Store) {
        if self.typing.as_ref().is_some_and(|(a, _)| *a != attr) {
            self.commit(store);
        }
        let Some(field) = self.read(store).field(attr) else {
            return;
        };
        if field.reads_on_commit() {
            self.typing = Some((attr, text));
        } else {
            let value = match field.format.read(field.attr_type, &text) {
                Read::Value(value) => value,
                Read::Empty | Read::Unreadable => OwnedValue::Unset,
            };
            self.set(attr, value, store);
        }
    }

    /// Reads the text being typed, if any: a readable text gives its value to the copy, a
    /// blank text removes it, and an unreadable text is given up.
    fn commit(&mut self, store: &Store) {
        let Some((attr, text)) = self.typing.take() else {
            return;
        };
        let read = {
            let form = self.read(store);
            let Some(field) = form.field(attr) else {
                return;
            };
            // The text of the copy put back unchanged is not read again: a pattern without the
            // seconds would otherwise change the value.
            if text == field.format.text(form.copy_value(attr), false) {
                return;
            }
            field.format.read(field.attr_type, &text)
        };
        match read {
            Read::Value(value) => self.set(attr, value, store),
            Read::Empty => self.set(attr, OwnedValue::Unset, store),
            Read::Unreadable => {}
        }
    }

    /// Gives `value` to `attr` in the copy: a value equal to that of the object is no longer a
    /// change. Nothing without an object shown.
    fn set(&mut self, attr: AttrId, value: OwnedValue, store: &Store) {
        let Some(object) = self.read(store).object() else {
            return;
        };
        self.edits.retain(|(a, _)| *a != attr);
        if !same_value(&store.get(object, attr), &value.as_value()) {
            self.edits.push((attr, value));
        }
    }

    /// Gives `target` to `reference` in the copy: a target equal to the link of the object is
    /// no longer a change (an unresolved reference always differs from a target chosen).
    /// Nothing without an object shown.
    fn set_link(&mut self, reference: RefId, target: Option<ObjectId>, store: &Store) {
        let Some(object) = self.read(store).object() else {
            return;
        };
        self.link_edits.retain(|(r, _)| *r != reference);
        // An unresolved reference never equals a target chosen, which is an object.
        if store.link(object, reference) != target.map(LinkRef::Object) {
            self.link_edits.push((reference, target));
        }
    }

    /// Writes the copy into the object shown: the text being typed is read first, then each
    /// value and each link that differs from the object is set, in one transaction, which
    /// `Edit` does not record if nothing changed. The copy is then that of the object.
    fn write(&mut self, document: &mut Document) {
        self.commit(document.store());
        let object = self.read(document.store()).object();
        let edits = std::mem::take(&mut self.edits);
        let link_edits = std::mem::take(&mut self.link_edits);
        let Some(object) = object else {
            return;
        };
        // The transaction is recorded when `edit` is dropped, at the end of the block (a guard,
        // like a `std::lock_guard`).
        let mut edit = document.edit();
        for (attr, value) in &edits {
            // A value read for the type of the attribute of a living object is always
            // accepted: an error is logged, without the value, and the next field applied.
            if let Err(error) = edit.set(object, *attr, value.as_value()) {
                // The English text of a store error names no value of the data.
                tracing::warn!(view = %self.id, %error, "a value of the form was not applied");
            }
        }
        for &(reference, target) in &link_edits {
            // A target chosen may have been deleted since: refused, and logged without data.
            if let Err(error) = edit.set_link(object, reference, target) {
                tracing::warn!(view = %self.id, %error, "a link of the form was not applied");
            }
        }
    }

    /// Opens the calendar of `attr` on the month of the date of the copy, or of today in UTC
    /// without date. Closes the calendar of another field.
    fn open_calendar(&mut self, attr: AttrId, store: &Store) {
        let form = self.read(store);
        if form.object().is_none() {
            return;
        }
        let date = match form.copy_value(attr) {
            Value::Date(date) => date,
            // The only reading of the clock of the presentation.
            _ => Offset::UTC.to_datetime(jiff::Timestamp::now()).date(),
        };
        self.calendar = Some(CalendarState {
            attr,
            year: date.year(),
            month: date.month(),
        });
    }

    /// Computes again which cells of the form of the object shown are shown, with the working
    /// copy, if the object shown, the revision of the document or the copy changed since the
    /// last time: after each intent and at the beginning of each frame, a comparison only.
    pub(crate) fn refresh_if_stale(&mut self, document: &Document) {
        let key = Some((self.object, document.revision(), self.copy_changes));
        if self.layout_key != key {
            self.compute_layout(document.store());
            self.layout_key = key;
        }
    }

    /// Computes which cells of the form of the object shown are shown, with the working copy.
    /// Without object, a cell with a condition is hidden.
    fn compute_layout(&mut self, store: &Store) {
        let (object, form) = self.current(store);
        let layout = form.map(|form| match object {
            Some(obj) => {
                let edits = self.working_copy();
                // One evaluator for the whole form: the neighbours of a `Unique` are counted
                // once.
                let mut evaluator = Evaluator::new(store);
                FormLayout::of(form, &mut |condition| {
                    evaluator.holds(condition, obj, &edits)
                })
            }
            None => FormLayout::of(form, &mut |_| false),
        });
        // The calendar of a field hidden is closed: the interface no longer draws its button,
        // so nothing else would close it.
        if let (Some(calendar), Some(form), Some(layout)) = (self.calendar, form, &layout)
            && !layout.shows_field(form, calendar.attr)
        {
            self.calendar = None;
        }
        self.layout = layout;
    }

    /// The values and the links changed by the working copy, as conditions and validation read
    /// them.
    fn working_copy(&self) -> Edits<'_> {
        Edits {
            values: &self.edits,
            links: &self.link_edits,
        }
    }

    /// The form, as the user interface reads it.
    pub fn read<'a>(&'a self, store: &'a Store) -> FormRef<'a> {
        let (object, form) = self.current(store);
        FormRef {
            view: self,
            store,
            object,
            form,
            layout: form.and(self.layout.as_ref()),
            read_only: false,
            texts: None,
            validation: None,
        }
    }

    /// The object shown and its form: `None` for the object if there is none, if it was removed,
    /// or if it is not of the class of the view; `None` for the form without object and without
    /// class declared.
    fn current<'a>(&'a self, store: &Store) -> (Option<ObjectId>, Option<&'a FormGrid>) {
        // Checked at each read, that is at each frame: once removed, its identifier could name
        // another object.
        let alive = self.object.filter(|&obj| store.is_alive(obj));
        match &self.forms {
            // A declared class: its form, empty without object or with an object of another
            // class.
            Forms::Declared(class, form) => {
                let of_class =
                    |&obj: &ObjectId| store.model().is_subclass_of(store.class_of(obj), *class);
                (alive.filter(of_class), Some(form))
            }
            // The form of the class of the object, by a linear search on its exact class, at
            // each frame: a few dozen classes. No form without object.
            Forms::PerClass(forms) => {
                let form = alive.and_then(|obj| {
                    let class = store.class_of(obj);
                    forms.iter().find(|(c, _)| *c == class).map(|(_, f)| f)
                });
                (alive, form)
            }
        }
    }
}

/// Adds to `targets` the target class of each list of a reference in `grid`, groups included.
fn list_targets(grid: &FormGrid, model: &Model, targets: &mut Vec<ClassId>) {
    for cell in &grid.cells {
        match cell {
            FormCell::Link(link) if link.list => {
                targets.push(model.reference(link.reference).target());
            }
            FormCell::Group { grid, .. } => list_targets(grid, model, targets),
            _ => {}
        }
    }
}

/// The form of `class`: that of its presentation, or of its nearest super class that declares
/// one, or else the form deduced from the model.
fn form_of(
    app: &CheckedApp,
    model: &Model,
    class: ClassId,
    lookup: &mut LabelLookup<'_>,
) -> FormGrid {
    let deduced;
    let checked = match app.form_of(model, class) {
        Some(form) => form,
        None => {
            deduced = deduced_form(model, class);
            &deduced
        }
    };
    let mut builder = Builder {
        app,
        model,
        class,
        conventions: Conventions::of(lookup.lang()),
        lookup,
    };
    builder.grid(checked)
}

/// The form deduced from the model: one field per attribute, inherited ones first, with the
/// widget of its type, then one per non-containment reference, on the default grid. Then a
/// single path of code, as for a declared form.
fn deduced_form(model: &Model, class: ClassId) -> CheckedGrid {
    let field = |shown, widget| {
        CheckedElement::Field(CheckedField {
            shown,
            widget,
            label: None,
            label_cell: CheckedCell::ONE,
            cell: CheckedCell::ONE,
            visible: None,
        })
    };
    let class = model.class(class);
    let attributes = class.attributes().iter().map(|attribute| {
        field(
            Shown::Attribute(attribute.id()),
            default_widget(attribute.attr_type()),
        )
    });
    // Then the non-containment references: a list of the targets for a single one, a text of
    // the identifiers of its targets for a list.
    let links = class
        .references()
        .iter()
        .filter(|reference| !reference.is_containment())
        .map(|reference| field(Shown::Link(reference.id()), default_link_widget(reference)));
    CheckedGrid {
        grow: default_grid(),
        elements: attributes.chain(links).collect(),
    }
}

/// What the flattening of a checked grid needs.
struct Builder<'a, 'b> {
    app: &'a CheckedApp,
    model: &'a Model,
    class: ClassId,
    conventions: Conventions,
    lookup: &'a mut LabelLookup<'b>,
}

impl Builder<'_, '_> {
    /// Flattens a checked grid into cells: two per field, one per other element.
    fn grid(&mut self, checked: &CheckedGrid) -> FormGrid {
        let mut cells = Vec::new();
        let mut specs = Vec::new();
        let mut conditions = Vec::new();
        let spec = |cell: &CheckedCell| CellSpec {
            span: cell.span,
            new_row: cell.new_row,
        };
        for element in &checked.elements {
            match element {
                CheckedElement::Field(field) => {
                    let label_cell = cells.len();
                    cells.push(FormCell::Label(self.label(field)));
                    specs.push(spec(&field.label_cell));
                    cells.push(match field.shown {
                        Shown::Attribute(attr) => {
                            FormCell::Widget(self.field(field, attr, label_cell))
                        }
                        Shown::Link(reference) => FormCell::Link(LinkCell {
                            reference,
                            label_cell,
                            list: field.widget == CheckedWidget::ComboBox,
                        }),
                    });
                    specs.push(spec(&field.cell));
                    let visible = field.visible.clone().map(Arc::new);
                    conditions.extend([visible.clone(), visible]);
                }
                CheckedElement::Group {
                    label,
                    grid,
                    cell,
                    visible,
                } => {
                    let title = label.as_deref().map(|key| self.lookup.key(key));
                    cells.push(FormCell::Group {
                        title,
                        grid: Box::new(self.grid(grid)),
                    });
                    specs.push(spec(cell));
                    conditions.push(visible.clone().map(Arc::new));
                }
                CheckedElement::Separator { cell, visible } => {
                    cells.push(FormCell::Separator);
                    specs.push(spec(cell));
                    conditions.push(visible.clone().map(Arc::new));
                }
                CheckedElement::Text {
                    label,
                    cell,
                    visible,
                } => {
                    cells.push(FormCell::Text(self.lookup.key(label)));
                    specs.push(spec(cell));
                    conditions.push(visible.clone().map(Arc::new));
                }
            }
        }
        FormGrid {
            grow: checked.grow.clone(),
            cells,
            specs,
            conditions,
        }
    }

    /// The label of a field: the text of its key, or the label of its attribute, then the unit.
    fn label(&mut self, field: &CheckedField) -> String {
        let label = match &field.label {
            Some(key) => self.lookup.key(key),
            None => self.lookup.shown(self.class, field.shown),
        };
        match field.shown {
            Shown::Attribute(attr) => with_unit(label, self.model.attribute(attr).unit()),
            Shown::Link(_) => label,
        }
    }

    /// The widget of a field; the labels of the literals of an enum and the texts of the values
    /// described by the attribute are looked up here.
    fn field(&mut self, field: &CheckedField, attr: AttrId, label_cell: usize) -> FieldCell {
        let (kind, pattern) = match &field.widget {
            CheckedWidget::TextField => (FieldKind::TextField, None),
            CheckedWidget::TextArea { rows } => (FieldKind::TextArea { rows: *rows }, None),
            CheckedWidget::NumberField => (FieldKind::NumberField, None),
            CheckedWidget::CheckBox => (FieldKind::CheckBox, None),
            CheckedWidget::ComboBox => (FieldKind::ComboBox, None),
            CheckedWidget::RadioGroup => (FieldKind::RadioGroup, None),
            CheckedWidget::Date(pattern) => (FieldKind::DateField, pattern.clone()),
            CheckedWidget::DateTime(pattern) => (FieldKind::DateTimeField, pattern.clone()),
        };
        let attr_type = self.model.attribute(attr).attr_type();
        // One pattern to show and to read a date: one types what one sees. A pattern that could
        // not be read back (`MMMM yyyy`, `dd/MM/yy`) gives way to that of the language.
        let with_time = kind == FieldKind::DateTimeField;
        let pattern = pattern.filter(|p| is_reversible(p, with_time));
        let feature = self.app.feature_of(self.model, self.class, attr);
        FieldCell {
            attr,
            attr_type,
            kind,
            label_cell,
            align: default_align(attr_type),
            format: ValueFormat {
                conventions: self.conventions,
                pattern,
                literals: self.lookup.literals(attr_type),
                texts: self.lookup.value_texts(feature),
            },
            editable: feature.is_none_or(|f| f.editable),
        }
    }
}

/// A form, as the user interface reads it: the form and the store of the values.
#[derive(Clone, Copy)]
pub struct FormRef<'a> {
    view: &'a FormView,
    store: &'a Store,
    /// The object shown, checked once by `FormView::read`.
    object: Option<ObjectId>,
    /// The form of the object shown, or of the class of the view.
    form: Option<&'a FormGrid>,
    /// Its cells shown, placed; `Some` with `form`.
    layout: Option<&'a FormLayout>,
    /// The object shown is in the branch of a source in read-only mode: no field can be edited.
    read_only: bool,
    /// The catalog and the language of the texts of Ortelia, for the mark of a target not found; `None`:
    /// the identifier alone (a form read for an intent, not drawn).
    texts: Option<(&'a Catalog, TextLanguage)>,
    /// The problems of the document; `None`: those of the copy only.
    validation: Option<FormValidation<'a>>,
}

impl<'a> FormRef<'a> {
    /// The identifier of the view: a key for the state the interface keeps.
    pub fn id(&self) -> &'a str {
        &self.view.id
    }

    /// The same form, whose fields cannot be edited if `read_only`: the object shown is in the
    /// branch of a source in read-only mode, which the application knows.
    pub(crate) fn read_only(self, read_only: bool) -> FormRef<'a> {
        FormRef { read_only, ..self }
    }

    /// The same form, whose texts of Ortelia are rendered by `catalog` in `language`.
    pub(crate) fn texts(self, catalog: &'a Catalog, language: TextLanguage) -> FormRef<'a> {
        FormRef {
            texts: Some((catalog, language)),
            ..self
        }
    }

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

    /// The grid of the form: that of the class of the view, empty without object; without
    /// class, that of the class of the object shown, and `None` without object: nothing to
    /// draw.
    pub fn form(&self) -> Option<&'a FormGrid> {
        self.form
    }

    /// The cells of the form shown for the object shown, placed: what the interface draws.
    /// `Some` with [`FormRef::form`].
    pub fn layout(&self) -> Option<&'a FormLayout> {
        self.layout
    }

    /// The object shown: `None` without object, or if it was removed from the document, or if
    /// it is not of the class of the view.
    pub fn object(&self) -> Option<ObjectId> {
        self.object
    }

    /// The banner of the view, computed now from the values of the document; `None` if the
    /// view has no banner (`"banner": false`). Empty without object shown.
    pub fn banner(&self) -> Option<Banner> {
        if !self.view.banner {
            return None;
        }
        // Prepared whenever the banner is shown.
        let names = self.view.names.as_ref()?;
        Some(match self.object {
            Some(obj) => Banner {
                icon: names.icons.icon(self.store, obj),
                label: Some(names.labels.text(self.store, obj)),
                marked: self.validation.and_then(|v| v.state.severity_of(obj)),
            },
            None => Banner {
                icon: None,
                label: None,
                marked: None,
            },
        })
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
        if let Some(validation) = self.validation {
            // A global problem of the document is dropped when the copy changes its property:
            // Apply will tell. A global problem without property (a constraint without
            // `feature`) stays until Apply, as the document has it.
            let edited = |problem: &Problem| match problem.feature {
                Some(Feature::Reference(reference)) => {
                    self.view.link_edits.iter().any(|(r, _)| *r == reference)
                }
                Some(Feature::Attribute(attr)) => self.view.edits.iter().any(|(a, _)| *a == attr),
                None => false,
            };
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
            problems: self.object_problems(),
            store: self.store,
            texts: self.texts,
            validation: self.validation,
        }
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

    /// `true` if the widgets can be edited: an object is shown.
    pub fn editable(&self) -> bool {
        self.object.is_some()
    }

    /// `true` if the widget of `field` can be edited: an object is shown, not in a source in
    /// read-only mode, and the description of its attribute does not make it read-only.
    pub fn field_editable(&self, field: &FieldCell) -> bool {
        self.editable() && field.editable && !self.read_only
    }

    /// `true` if the copy differs from the object, or if the text being typed differs from the
    /// text of the value of the copy: the buttons Apply and Cancel are then active.
    pub fn modified(&self) -> bool {
        if self.object.is_none() {
            return false;
        }
        if !self.view.edits.is_empty() || !self.view.link_edits.is_empty() {
            return true;
        }
        match &self.view.typing {
            Some((attr, text)) => self
                .field(*attr)
                .is_some_and(|field| *text != field.format.text(self.copy_value(*attr), false)),
            None => false,
        }
    }

    /// The first field of `attr` in the form, groups included.
    pub(crate) fn field(&self, attr: AttrId) -> Option<&'a FieldCell> {
        self.form.and_then(|grid| find_field(grid, attr))
    }

    /// The value of `attr` in the copy: the value changed, else that of the object, read now
    /// in the store; absent without object.
    fn copy_value(&self, attr: AttrId) -> Value<'a> {
        let Some(object) = self.object else {
            return Value::Unset;
        };
        match self.view.edits.iter().find(|(a, _)| *a == attr) {
            Some((_, value)) => value.as_value(),
            None => self.store.get(object, attr),
        }
    }

    /// The value shown by the widget of a field: the text being typed, else the value of the
    /// copy; the empty value of the widget without object.
    pub fn value(&self, field: &FieldCell) -> FieldValue {
        if let Some((attr, text)) = &self.view.typing
            && *attr == field.attr
            && field.reads_on_commit()
        {
            return FieldValue::Text(text.clone());
        }
        let value = self.copy_value(field.attr);
        match field.kind {
            FieldKind::CheckBox => FieldValue::Check(match value {
                Value::Bool(b) => Some(b),
                _ => None,
            }),
            FieldKind::ComboBox | FieldKind::RadioGroup => FieldValue::Choice {
                selected: match value {
                    Value::Enum(index) => usize::try_from(index).ok(),
                    _ => None,
                },
                text: field.format.text(value, false),
            },
            FieldKind::TextArea { .. } => FieldValue::Text(field.format.text(value, true)),
            _ => FieldValue::Text(field.format.text(value, false)),
        }
    }

    /// The text of the field of a reference: the identifiers of its targets in the document,
    /// joined by `, `; empty without object, or for an empty reference.
    pub fn link_text(&self, cell: &LinkCell) -> String {
        self.object
            .and_then(|obj| link_text(self.store, obj, cell.reference))
            .unwrap_or_default()
    }

    /// `true` if the list of `cell` can be changed: an object is shown, not in a source in
    /// read-only mode, and the reference is shown in a list.
    pub fn link_editable(&self, cell: &LinkCell) -> bool {
        self.editable() && cell.list && !self.read_only
    }

    /// The first list of `reference` in the form, groups included.
    fn link_list(&self, reference: RefId) -> Option<&'a LinkCell> {
        self.form.and_then(|grid| find_link_list(grid, reference))
    }

    /// The target of `reference` in the copy: the one chosen, else the link of the object, read
    /// now in the store; `None` without object or for an empty reference.
    fn copy_link(&self, reference: RefId) -> Option<LinkRef<'a>> {
        let object = self.object?;
        // A target chosen, then deleted before Apply, gives way to the link of the document:
        // Apply would refuse it.
        match self.view.link_edits.iter().find(|(r, _)| *r == reference) {
            Some((_, Some(target))) if !self.store.is_alive(*target) => {
                self.store.link(object, reference)
            }
            Some((_, target)) => target.map(LinkRef::Object),
            None => self.store.link(object, reference),
        }
    }

    /// The entry of an object, with its icon and its label, as in the tree.
    fn object_entry(&self, obj: ObjectId, selected: bool) -> LinkEntry {
        let (icon, text) = match &self.view.names {
            Some(names) => (
                names.icons.icon(self.store, obj),
                names.labels.text(self.store, obj),
            ),
            None => (None, String::new()),
        };
        LinkEntry {
            target: LinkTarget::Object(obj),
            icon,
            text,
            selected,
        }
    }

    /// The entry of an unresolved reference: its identifier, marked as not found (`form-unresolved-link`).
    fn unresolved_entry(&self, identifier: &str) -> LinkEntry {
        let text = match self.texts {
            Some((catalog, language)) => {
                catalog.text(language, &Message::UnresolvedLink { identifier })
            }
            None => identifier.to_owned(),
        };
        LinkEntry {
            target: LinkTarget::Unresolved,
            icon: None,
            text,
            selected: true,
        }
    }

    fn empty_entry(selected: bool) -> LinkEntry {
        LinkEntry {
            target: LinkTarget::Empty,
            icon: None,
            text: String::new(),
            selected,
        }
    }

    /// The value of the list of `cell` closed: the target of the copy, an unresolved
    /// reference, or the empty entry for an empty reference or without object. Read at each
    /// frame: a link and two readings.
    pub fn link_choice(&self, cell: &LinkCell) -> LinkEntry {
        match self.copy_link(cell.reference) {
            Some(LinkRef::Object(obj)) => self.object_entry(obj, true),
            Some(LinkRef::Unresolved(identifier)) => self.unresolved_entry(identifier),
            None => Self::empty_entry(true),
        }
    }

    /// The entries of the list of `cell` open: the unresolved reference of the copy, if any;
    /// the empty entry, for an optional reference; then the living objects of the target class
    /// and of its subclasses, in the order of the document (a depth-first walk of the
    /// containments from the root). Computed only while the list is open. Empty without object.
    pub fn link_candidates(&self, cell: &LinkCell) -> Vec<LinkEntry> {
        if self.object.is_none() {
            return Vec::new();
        }
        let current = self.copy_link(cell.reference);
        let mut entries = Vec::new();
        if let Some(LinkRef::Unresolved(identifier)) = current {
            entries.push(self.unresolved_entry(identifier));
        }
        let model = self.store.model();
        // No empty entry for a reference whose lower bound is 1.
        if !model.reference(cell.reference).is_required() {
            entries.push(Self::empty_entry(current.is_none()));
        }
        let target = model.reference(cell.reference).target();
        if let Some(root) = self.store.root() {
            for obj in self.store.descendants(root) {
                if model.is_subclass_of(self.store.class_of(obj), target) {
                    let selected = current == Some(LinkRef::Object(obj));
                    entries.push(self.object_entry(obj, selected));
                }
            }
        }
        entries
    }

    /// The intent of the choice of the entry `target` in the list of `cell`; `None` for the
    /// entry of an unresolved reference, which changes nothing.
    pub fn link_intent(&self, cell: &LinkCell, target: LinkTarget) -> Option<Intent> {
        let target = match target {
            LinkTarget::Unresolved => return None,
            LinkTarget::Empty => None,
            LinkTarget::Object(obj) => Some(obj),
        };
        Some(self.intent(FormIntent::Link {
            reference: cell.reference,
            target,
        }))
    }

    /// The intent `intent` of this form.
    pub fn intent(&self, intent: FormIntent) -> Intent {
        Intent::form(&self.view.id, intent)
    }

    /// The intent of a text typed in a field.
    pub fn type_intent(&self, field: &FieldCell, text: String) -> Intent {
        self.intent(FormIntent::Type {
            attr: field.attr,
            text,
        })
    }

    /// The intent of a field that loses the focus, or of Enter.
    pub fn commit_intent(&self, field: &FieldCell) -> Intent {
        self.intent(FormIntent::Commit { attr: field.attr })
    }

    /// The intent of a click on a check box: the next value, true for an indeterminate box.
    pub fn toggle_intent(&self, field: &FieldCell) -> Intent {
        let next = !matches!(self.copy_value(field.attr), Value::Bool(true));
        self.intent(FormIntent::Set {
            attr: field.attr,
            value: OwnedValue::Bool(next),
        })
    }

    /// The intent of the choice of a literal of an enum, by its index; `None`: the empty
    /// entry of a list, which removes the value.
    pub fn choose_intent(&self, field: &FieldCell, literal: Option<usize>) -> Intent {
        let value = literal
            .and_then(|i| u32::try_from(i).ok())
            .map_or(OwnedValue::Unset, OwnedValue::Enum);
        self.intent(FormIntent::Set {
            attr: field.attr,
            value,
        })
    }

    /// The intent of the button of the calendar of a date field: opens it, or closes it if it
    /// is open.
    pub fn calendar_button_intent(&self, field: &FieldCell) -> Intent {
        if self.view.calendar.is_some_and(|c| c.attr == field.attr) {
            self.intent(FormIntent::CloseCalendar)
        } else {
            self.intent(FormIntent::OpenCalendar { attr: field.attr })
        }
    }

    /// The calendar of the field, if it is the one open.
    pub fn calendar(&self, field: &FieldCell) -> Option<CalendarViewModel> {
        let state = self.view.calendar.filter(|c| c.attr == field.attr)?;
        self.object?;
        let first = Date::new(state.year, state.month, 1).ok()?;
        let selected = match self.copy_value(field.attr) {
            Value::Date(date) if date.year() == state.year && date.month() == state.month => {
                Some(date.day())
            }
            _ => None,
        };
        // Monday first: the first day of the month goes in the column of its day of the week.
        let offset = usize::try_from(first.weekday().to_monday_zero_offset()).unwrap_or(0);
        let mut weeks = Vec::new();
        let mut week = [None; 7];
        let mut column = offset;
        for day in 1..=first.days_in_month() {
            week[column] = Some(CalendarDay {
                day,
                selected: selected == Some(day),
            });
            column += 1;
            if column == 7 {
                weeks.push(std::mem::take(&mut week));
                column = 0;
            }
        }
        if column > 0 {
            weeks.push(week);
        }
        let mut years: Vec<i16> = (FIRST_YEAR..=LAST_YEAR).collect();
        if !years.contains(&state.year) {
            years.push(state.year);
            years.sort_unstable();
        }
        let conventions = field.format.conventions;
        let neighbour = |date: Option<Date>| {
            date.map(|d| {
                self.intent(FormIntent::ShowMonth {
                    year: d.year(),
                    month: d.month(),
                })
            })
        };
        Some(CalendarViewModel {
            view: self.view.id.clone(),
            attr: field.attr,
            year: state.year,
            month: state.month,
            month_names: conventions.months(),
            years,
            weekdays: conventions.short_weekdays(),
            weeks,
            previous: neighbour(first.checked_sub(jiff::Span::new().months(1)).ok()),
            next: neighbour(first.checked_add(jiff::Span::new().months(1)).ok()),
        })
    }
}

/// The first and the last year of the list of the years of the calendar.
const FIRST_YEAR: i16 = 1900;
const LAST_YEAR: i16 = 2100;

/// A calendar, as the interface draws it: a month, the lists to choose another one, and the
/// days in weeks.
#[derive(Debug, Clone, PartialEq)]
pub struct CalendarViewModel {
    view: String,
    attr: AttrId,
    pub year: i16,
    /// 1 to 12.
    pub month: i8,
    /// The full names of the months, January first, in the language of the field.
    pub month_names: &'static [&'static str; 12],
    /// The years of the list: 1900 to 2100, and the year shown if it is out of them.
    pub years: Vec<i16>,
    /// The abbreviated names of the days, Monday first: the headers of the columns.
    pub weekdays: &'static [&'static str; 7],
    /// The weeks of the month, Monday first; `None`: a day of another month, not shown.
    pub weeks: Vec<[Option<CalendarDay>; 7]>,
    /// The intents of the buttons « mois précédent » and « mois suivant »; `None` out of the
    /// range of the dates.
    pub previous: Option<Intent>,
    pub next: Option<Intent>,
}

/// A day of the calendar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CalendarDay {
    /// 1 to 31.
    pub day: i8,
    /// `true` for the day of the date of the copy.
    pub selected: bool,
}

impl CalendarViewModel {
    fn intent(&self, intent: FormIntent) -> Intent {
        Intent::form(&self.view, intent)
    }

    /// The intent of the choice of the month `month` (1 to 12) in the list of the months.
    pub fn month_intent(&self, month: i8) -> Intent {
        self.intent(FormIntent::ShowMonth {
            year: self.year,
            month,
        })
    }

    /// The intent of the choice of the year `year` in the list of the years.
    pub fn year_intent(&self, year: i16) -> Intent {
        self.intent(FormIntent::ShowMonth {
            year,
            month: self.month,
        })
    }

    /// The intent of a click on the day `day` of the month shown: the date of the copy.
    pub fn day_intent(&self, day: i8) -> Intent {
        let value =
            Date::new(self.year, self.month, day).map_or(OwnedValue::Unset, OwnedValue::Date);
        self.intent(FormIntent::Set {
            attr: self.attr,
            value,
        })
    }

    /// The intent of the closing of the calendar without choice: Escape, a click outside.
    pub fn close_intent(&self) -> Intent {
        self.intent(FormIntent::CloseCalendar)
    }
}

/// The first list of `reference` in `grid`, groups included.
fn find_link_list(grid: &FormGrid, reference: RefId) -> Option<&LinkCell> {
    grid.cells.iter().find_map(|cell| match cell {
        FormCell::Link(link) if link.list && link.reference == reference => Some(link),
        FormCell::Group { grid, .. } => find_link_list(grid, reference),
        _ => None,
    })
}

/// The first field of `attr` in `grid`, groups included.
fn find_field(grid: &FormGrid, attr: AttrId) -> Option<&FieldCell> {
    grid.cells.iter().find_map(|cell| match cell {
        FormCell::Widget(field) if field.attr == attr => Some(field),
        FormCell::Group { grid, .. } => find_field(grid, attr),
        _ => None,
    })
}

#[cfg(test)]
pub(crate) mod tests;
