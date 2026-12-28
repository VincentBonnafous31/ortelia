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
//! grid of its own, and so do tabs, which hold one per tab, and a content shown in the form of
//! its object, whose grid is that of its class.
//!
//! An element may be shown under a condition (`visible`). The grid of the form keeps every cell,
//! so that their indices never change; the cells shown for the object shown, placed among
//! themselves, form a [`FormLayout`], computed again after each intent
//! ([`FormView::refresh_if_stale`]): the object, its working copy or the document may have
//! changed.
//!
//! The working copy keeps only the values the user changed (`edits`): a field not changed
//! shows the value of the document, at its current revision. The text of a number or of a date
//! being typed is kept as text (`typing`), and read when the field loses the focus. The targets
//! chosen in the list of a non-containment reference are kept apart (`link_edits`). The
//! document changes only at [`FormIntent::Apply`], in one transaction.

use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;

use jiff::civil::Date;
use jiff::tz::Offset;
use ortelia_config::Align;
use ortelia_config::{
    CheckedApp, CheckedCell, CheckedElement, CheckedField, CheckedGrid, CheckedWidget,
    ChooserSource, CitedChooser, CreatorId, ImageChooserId, Labels, SetId, Shown, deduced_form,
};
use ortelia_model::condition::{CheckedCondition, resolve_attribute};
use ortelia_model::document::{Document, OwnedValue, same_value};
use ortelia_model::draft::Draft;
use ortelia_model::metamodel::{AttrId, AttrType, ClassId, Model, RefId};
use ortelia_model::store::{LinkRef, ObjectId, Store};
use ortelia_model::validation::{Edits, Feature, Problem, ProblemKind, Severity, validate_object};
use ortelia_model::value::Value;

use crate::Intent;
use crate::broker::Event;
use crate::chooser::{
    self, Answer, ChooserButton, CurrentValue, FieldChooser, OpenField, TreeField,
};
use crate::creator::list_holders;
use crate::format::{Conventions, Read, ValueFormat, default_align, is_reversible};
use crate::grid::CellSpec;
use crate::image_chooser;
use crate::images::Images;
use crate::label_sync::Followed;
use crate::labels::{LabelLookup, with_unit};
use crate::menu::NodeBuilder;
use crate::menu_entries::LostEntries;
use crate::object_icon::ObjectIcon;
use crate::object_label::ObjectNames;
use crate::prefill::EditedClasses;
use crate::renames::{Follower, Renaming};
use crate::shown::link_text;
use crate::texts::{Catalog, Message, TextLanguage};
use crate::validation::{self, ValidationState};

mod content;
mod creation;
mod layout;
mod per_object;
mod table;
mod tree;
mod typing;
pub use content::{
    AddLine, ContentCell, ContentForm, ContentId, ContentLine, ContentPath, Owner, RowField,
    RowForm, RowLine, Slot,
};
use content::{ContentShown, GridFor, owned_intent};
pub(crate) use creation::CreatorEntry;
pub use creation::{CreationField, CreatorButton};
use layout::Placer;
pub use layout::{FormLayout, FormTab, TabsCell, TabsKey, TabsLayout};
pub(crate) use table::designated;
pub(crate) use table::next_number;
pub use table::{
    AddButton, DetailContent, RevealedRow, RowIcons, TableButtons, TableCell, TableColumn,
    TableDetail,
};
pub use tree::{
    ContentTree, DropMark, DropPlace, MenuBarButton, TreeAction, TreeArrow, TreeButtons,
    TreeDetail, TreePointer,
};
pub(crate) use typing::{TypingContext, TypingTexts};

/// The state of a form view: its forms, built at the opening, the object it shows, and the
/// working copy of its values.
#[derive(Debug)]
pub struct FormView {
    id: String,
    /// The class declared by the view; `None`: that of the object shown.
    class: Option<ClassId>,
    /// The set of presentations of its forms, descriptions, banner and lists.
    set: SetId,
    /// For the form of a creation dialog, what it creates.
    created: Option<creation::Created>,
    forms: Forms,
    object: Option<ObjectId>,
    /// The values of the working copy that differ from the object: one per attribute changed,
    /// searched linearly (a dozen fields). An absent value is [`OwnedValue::Unset`].
    edits: Vec<(AttrId, OwnedValue)>,
    /// The targets of the working copy that differ from the object: one per single
    /// non-containment reference changed, searched linearly; `None` for an empty reference. A
    /// target chosen is always an object, never an identifier kept.
    link_edits: Vec<(RefId, Option<ObjectId>)>,
    /// The text being typed in a number, date or date-time field, as typed, with the owner of
    /// the field: read when the field loses the focus. One field has the focus at a time.
    typing: Option<(Owner, AttrId, String)>,
    /// The cell of a content in columns whose value was removed: once it is left, its object is
    /// removed too (see [`FormView::leave_cell`]).
    emptied: Option<Owner>,
    /// What a `Select` received while the copy was modified asks to show: shown once the user
    /// applied or discarded the copy, in the dialog of the unapplied changes.
    pending: Option<Received>,
    /// The calendar open, if any: one at a time.
    calendar: Option<CalendarState>,
    /// `false`: the banner is removed (`"banner": false`).
    banner: bool,
    /// The labels and the icons of the objects that the banner, the lists of references and the
    /// tables with icons show; `None` if the view has none of them.
    names: Option<ObjectNames>,
    /// The cells shown of the form of the object shown, placed; `None` without form.
    layout: Option<FormLayout>,
    /// The current tab of the tabs in which one was chosen: not in the session state.
    tabs: Vec<(TabsKey, usize)>,
    /// The number of the intents that may have changed the working copy: all those of the
    /// form, except the typing in a field (`Type`), which counts when the field is left.
    copy_changes: u64,
    /// The object shown, the revision of the document, the number of its validations and
    /// `copy_changes` when `layout` was computed: a change of any of them computes it again.
    /// `None` before the first time.
    layout_key: Option<LayoutKey>,
    /// The draft of each content field whose content changed, by its reference (design D121).
    drafts: Vec<(RefId, Draft)>,
    /// The revision of the document up to which the drafts are known to copy the content of
    /// the document: a later transaction that changes a copied content gives its draft up
    /// (design D131).
    drafts_revision: u64,
    /// `true` once a draft was given up, until the application reads it to open its dialog.
    content_reset: bool,
    /// The form of each class whose objects a content shows in their form, built with the forms:
    /// one per class, even for a class that contains itself, and another one for its nodes in a
    /// tree.
    object_grids: Vec<(content::GridKey, FormGrid)>,
    /// The contents whose drafts were prepared for their rows without any change (design D368).
    prepared: Vec<RefId>,
    /// The tables of the object shown that have a row per object, found with the layout.
    per_object: Vec<per_object::PerObject>,
    /// Its tables that show the form of their row selected, those of `per_object` included.
    row_tables: Vec<table::RowTable>,
    /// The model edited, from which Ortelia fills the objects of some contents (see `prefill`).
    edited_classes: Option<EditedClasses>,
    /// The objects of these tables, at any depth, that have a problem, each with that of its row.
    faulty_rows: Vec<(ContentPath, Vec<(ContentId, ContentId)>)>,
    /// The references that a node of a tree shows, by the index of its class.
    tree_children: Vec<Vec<RefId>>,
    /// The classes of the nodes of each content shown in a tree, by its reference, with their
    /// labels.
    tree_classes: content::ClassChoices,
    /// The row form of each class that can appear in a content, built with the forms.
    rows: Vec<(ClassId, RowForm)>,
    /// The classes each reference of a content accepts, with their labels.
    classes: content::ClassChoices,
    /// The object of each content shown in its form, and the node selected of each tree, those of
    /// the tabs that are not current included, computed with `layout`; `true` for a node.
    contained: Vec<(ContentPath, ContentId, GridFor)>,
    /// The nodes folded and the node selected of each tree that has one of them.
    trees: Vec<tree::TreeState>,
    /// The nodes of each content shown in a tree, computed with `layout`.
    tree_lines: Vec<tree::TreeLines>,
    /// The node to show, if there was one.
    revealed_node: Option<table::Reveal>,
    /// The lines of each content field shown for the object shown, computed with `layout`.
    lines: Vec<(ContentPath, Vec<ContentLine>)>,
    /// Those of the contents that have a problem in the tabs that are not current: the title of
    /// these tabs and the banner tell it.
    hidden_lines: Vec<(ContentPath, Vec<ContentLine>)>,
    /// The columns of each content field shown in a table, computed with `layout`.
    columns: Vec<(ContentPath, Vec<TableColumn>)>,
    /// The filter, the sort and the row selected of each table that has one of them.
    tables: Vec<table::TableState>,
    /// `true` if a filter or a sort changed since the last refresh: out of the copy, it changes
    /// neither the lines nor the columns, only the rows that the tables show.
    tables_changed: bool,
    /// `true` if a text was typed since a field was last left.
    text_typed: bool,
    /// The object received that the form shows in line: its row is looked for by the next
    /// refresh.
    received: Option<ObjectId>,
    /// The section just created in the row of a table: its tab is shown by the next refresh.
    section_created: Option<ContentPath>,
    /// The object just created, shown or about to be: its first field takes the focus, once per
    /// number. Forgotten when the form shows another object or is edited.
    focus: Option<(ObjectId, u64)>,
    /// The row to show, if there was one.
    revealed: Option<table::Reveal>,
    /// The number of the changes of the texts of the contents (see
    /// [`FormRef::content_version`]).
    content_version: u64,
    /// The problems of the objects of the drafts that have some, by content field and object
    /// of the draft, computed with `layout`.
    draft_problems: HashMap<(RefId, ObjectId), Vec<Problem>>,
    /// The key of the layout for which they were computed: a layout computed again with the same
    /// one (a node folded or selected, another tab) keeps them.
    drafts_key: Option<LayoutKey>,
    /// The classes of the conditions of the metamodel built into Ortelia, if the model of the
    /// application holds it: their fields are typed by their path.
    conditions: Option<typing::Conditions>,
    /// The fields typed for the object shown and the objects of the rows, by owner, computed
    /// with `layout`: [`FormRef::field`] gives them in place of the fields of the class.
    typed: Vec<(Owner, FieldCell)>,
    /// The model of the analysis and the class of context of each condition, the object shown or
    /// that of a row, when `typed` was computed: the path chosen for a comparison is resolved
    /// with them, to put its operator back to `EQ`.
    typing_classes: Option<(Arc<Model>, OwnerClasses)>,
}

/// What an event asks to show: the object of the form, if there is only one, and the object
/// received that this one shows in line, if it is another.
#[derive(Debug)]
struct Received {
    object: Option<ObjectId>,
    line: Option<ObjectId>,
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
struct RowProblems<'a> {
    /// The content that shows it.
    path: &'a ContentPath,
    object: ContentId,
    /// For an object that a row of a table holds, in a cell or in its detail: this row, and the
    /// attribute that its cell shows, if it has one. The row gives its other problems.
    row: Option<(ContentId, Option<AttrId>)>,
    store: &'a Store,
    problems: &'a [Problem],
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
    fn is_empty(&self) -> bool {
        self.problems.is_empty() && self.rows.is_empty()
    }

    /// The problems of the object about one of `features`, and those of the objects of
    /// `contents`, as the banner writes them; `None` without problem.
    fn about(&self, features: &[Feature], contents: &[ContentPath]) -> Option<CellProblems> {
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

    fn matching(&self, keep: impl Fn(&Problem) -> bool) -> Option<CellProblems> {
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
    /// The choice or creation dialog of the field of `attr` gave a value: written as by `Set`,
    /// even in a field that cannot be typed in (`editable: false`), whose description cites a
    /// chooser or a creator. With the path of a file, `identifier` is that which its object
    /// receives, having none yet (design D339).
    Chosen {
        attr: AttrId,
        value: OwnedValue,
        identifier: Option<(AttrId, String)>,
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
    /// A field intent (`Type`, `Commit`, `Set`, `Link`, `OpenCalendar`) of `owner`, the object of
    /// a row of a content field or that of a cell of this row: this one is created by the first
    /// value it receives.
    Owned {
        owner: Owner,
        intent: Box<FormIntent>,
    },
    /// The text typed in the filter of the content of `path`.
    ContentFilter {
        path: ContentPath,
        text: String,
    },
    /// A click on the header of the column `column` of the table of `path`: sorts by it,
    /// ascending, then descending, then not at all. Only for a list without order.
    ContentSort {
        path: ContentPath,
        column: usize,
    },
    /// Makes current the tab of rank `tab` of the tabs `key`.
    ShowTab {
        key: TabsKey,
        tab: usize,
    },
    /// An action in the tree of the content of `path`.
    Tree {
        path: ContentPath,
        action: TreeAction,
    },
    /// Selects the row of key `row` ([`RowLine::key`]) of the table of `path`.
    ContentSelect {
        path: ContentPath,
        row: ContentId,
    },
    /// Chooses the class of the object of a row, or of an empty single reference; `None`: the
    /// empty entry, which removes the object of a single reference.
    ContentClass {
        field: RefId,
        slot: Slot,
        class: Option<ClassId>,
    },
    /// Adds an object of class `class` at the end of the list `reference` of `parent` (`None`:
    /// the object shown).
    ContentAdd {
        field: RefId,
        parent: Option<ContentId>,
        reference: RefId,
        class: ClassId,
    },
    /// Removes the object of a row of a list, with its content.
    ContentRemove {
        field: RefId,
        object: ContentId,
    },
    /// Moves the object of a row of an ordered list one place up (`up`) or down.
    ContentMove {
        field: RefId,
        object: ContentId,
        up: bool,
    },
    /// Checks (`on`) or unchecks the box of the literal `literal` of the row of a value among
    /// of an enum: adds its value, in the order of the literals, or removes it.
    ContentLiteral {
        field: RefId,
        object: ContentId,
        literal: String,
        on: bool,
    },
}

impl FormIntent {
    /// `true` for an intent that a field gives: it names its owner when it is that of a row.
    fn is_field_intent(&self) -> bool {
        matches!(
            self,
            FormIntent::Type { .. }
                | FormIntent::Commit { .. }
                | FormIntent::Set { .. }
                | FormIntent::Chosen { .. }
                | FormIntent::Link { .. }
                | FormIntent::OpenCalendar { .. }
        )
    }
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
    owner: Owner,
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
    /// The field of a containment reference: the objects of its content, in rows.
    Content(ContentCell),
    /// A group: its title, and its own grid. A `Box`, as for `ViewContent::Table`: a grid is
    /// much larger than the other variants.
    Group {
        title: Option<String>,
        grid: Box<FormGrid>,
    },
    /// Tabs, of which one is shown at a time.
    Tabs(TabsCell),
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
    /// The chooser cited by the description of the reference: a button follows the list.
    chooser: Option<FieldChooser>,
    /// The creator cited by the description of the reference: another button follows.
    creator: Option<CreatorId>,
}

impl LinkCell {
    /// The reference shown.
    pub fn reference(&self) -> RefId {
        self.reference
    }

    /// `true` if a button follows the list, which opens a choice dialog.
    pub fn has_chooser(&self) -> bool {
        self.chooser.is_some()
    }

    /// `true` if a button follows the list, which opens a creation dialog.
    pub fn has_creator(&self) -> bool {
        self.creator.is_some()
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
#[derive(Debug, Clone)]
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
    /// The chooser cited by the description of the attribute: a button follows the widget.
    chooser: Option<FieldChooser>,
    /// The creator cited by the description of the attribute: another button follows.
    creator: Option<CreatorId>,
    /// For a field of a condition of the metamodel typed by its path: how its value is kept in
    /// its attribute (see `typing`); `None` for a field of the class.
    typed: Option<typing::Typed>,
}

impl FieldCell {
    pub fn kind(&self) -> FieldKind {
        self.kind
    }

    /// `true` if a button follows the widget, which opens a choice dialog.
    pub fn has_chooser(&self) -> bool {
        self.chooser.is_some()
    }

    /// `true` if a button follows the widget, which opens a creation dialog.
    pub fn has_creator(&self) -> bool {
        self.creator.is_some()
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

impl Forms {
    fn grids(&self) -> Vec<&FormGrid> {
        match self {
            Forms::Declared(_, grid) => vec![grid],
            Forms::PerClass(forms) => forms.iter().map(|(_, grid)| grid).collect(),
        }
    }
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
        set: SetId,
        model: &Model,
        lookup: &mut LabelLookup<'_>,
    ) -> FormView {
        FormView::build(app, id, class, banner, set, None, model, lookup)
    }

    /// [`FormView::new`], or the form of a creation dialog, which creates `created`.
    #[allow(clippy::too_many_arguments)]
    fn build(
        app: &CheckedApp,
        id: &str,
        class: Option<ClassId>,
        banner: bool,
        set: SetId,
        created: Option<creation::Created>,
        model: &Model,
        lookup: &mut LabelLookup<'_>,
    ) -> FormView {
        let mut view = FormView {
            id: id.to_owned(),
            class,
            set,
            created,
            forms: Forms::PerClass(Vec::new()),
            object: None,
            edits: Vec::new(),
            link_edits: Vec::new(),
            typing: None,
            emptied: None,
            pending: None,
            calendar: None,
            banner,
            names: None,
            layout: None,
            tabs: Vec::new(),
            copy_changes: 0,
            layout_key: None,
            drafts: Vec::new(),
            drafts_revision: 0,
            content_reset: false,
            object_grids: Vec::new(),
            prepared: Vec::new(),
            per_object: Vec::new(),
            row_tables: Vec::new(),
            edited_classes: None,
            faulty_rows: Vec::new(),
            tree_children: Vec::new(),
            tree_classes: Vec::new(),
            trees: Vec::new(),
            tree_lines: Vec::new(),
            revealed_node: None,
            rows: Vec::new(),
            classes: Vec::new(),
            contained: Vec::new(),
            lines: Vec::new(),
            hidden_lines: Vec::new(),
            columns: Vec::new(),
            tables: Vec::new(),
            tables_changed: false,
            text_typed: false,
            received: None,
            section_created: None,
            focus: None,
            revealed: None,
            content_version: 0,
            draft_problems: HashMap::new(),
            drafts_key: None,
            conditions: typing::Conditions::of(model),
            typed: Vec::new(),
            typing_classes: None,
        };
        view.build_forms(app, model, lookup);
        let classes = view.named_classes(model);
        if !classes.is_empty() {
            view.names = Some(ObjectNames::new(app, model, set, classes, lookup));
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
        // Computed again by the next refresh, with the analysis and the texts of the language.
        self.layout_key = None;
        self.drafts_key = None;
        if let Some(names) = &mut self.names {
            names.relabel(app, model, lookup);
        }
    }

    /// The concrete classes whose objects the view names, or shows by their icon: those it shows,
    /// if it has a banner, those the lists of its references can designate, and those of its
    /// tables with icons. Empty without any of them: the directory prepares nothing more.
    fn named_classes(&self, model: &Model) -> Vec<ClassId> {
        let mut targets = Vec::new();
        for grid in self.grids() {
            list_targets(grid, model, &mut targets);
        }
        for (_, nodes) in &self.tree_classes {
            targets.extend(nodes.iter().map(|&(class, _)| class));
        }
        for (_, row) in &self.rows {
            for field in &row.fields {
                if let FormCell::Link(link) = &field.cell
                    && link.list
                {
                    targets.push(model.reference(link.reference).target());
                }
            }
            // The headers of the columns.
            let columns = row.contents.iter().filter_map(|c| c.columns.as_ref());
            targets.extend(columns.map(|c| model.reference(c.by).target()));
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

    /// The classes of the objects this view shows with a button that opens the chooser of index
    /// `chooser`, in a field of their form or in a line of one of its content fields: the source
    /// of the chooser (`.`, `..`) is found from them. A declared class stands for its
    /// subclasses.
    pub(crate) fn chooser_classes(&self, chooser: usize) -> Vec<ClassId> {
        // The content fields under which a line cites the chooser, at any depth: those whose
        // rows cite it, then those whose rows show one of these, until none is added.
        let mut citing: Vec<RefId> = Vec::new();
        loop {
            let found: Vec<RefId> = (self.classes.iter())
                .filter(|(reference, _)| !citing.contains(reference))
                .filter(|(_, classes)| {
                    let row = |class| self.rows.iter().find(|(c, _)| *c == class);
                    let mut rows = classes.iter().filter_map(|&(class, _)| row(class));
                    rows.any(|(_, row)| {
                        row.fields.iter().any(|f| cell_cites(&f.cell, chooser))
                            || row
                                .content_references()
                                .any(|inner| citing.contains(&inner))
                    }) || (classes.iter())
                        .flat_map(|(class, _)| &self.tree_children[class.index()])
                        .any(|shown| citing.contains(shown))
                })
                .map(|&(reference, _)| reference)
                .collect();
            if found.is_empty() {
                break;
            }
            citing.extend(found);
        }
        let cites = |grid: &FormGrid| {
            grid_cites(grid, chooser) || {
                let mut refs = Vec::new();
                content::content_references(grid, &mut refs);
                refs.iter().any(|reference| citing.contains(reference))
            }
        };
        match &self.forms {
            Forms::Declared(class, grid) => cites(grid).then_some(*class).into_iter().collect(),
            Forms::PerClass(forms) => forms
                .iter()
                .filter(|(_, grid)| cites(grid))
                .map(|&(class, _)| class)
                .collect(),
        }
    }

    /// Its forms, then those of the objects that its contents show in their form.
    fn grids(&self) -> Vec<&FormGrid> {
        let mut grids = self.forms.grids();
        grids.extend(self.object_grids.iter().map(|(_, grid)| grid));
        grids
    }

    /// The form of the objects of class `class` where `place` says.
    fn object_grid(&self, class: ClassId, place: &GridFor) -> Option<&FormGrid> {
        let found = (self.object_grids.iter()).find(|((c, kind), _)| *c == class && kind == place);
        found.map(|(_, grid)| grid)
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
            Some(class) if let Some(created) = self.created => {
                Forms::Declared(class, FormView::creation_grid(created))
            }
            Some(class) => Forms::Declared(
                class,
                form_of(app, model, self.set, class, false, &[], lookup),
            ),
            // A form per concrete class: an object always has a concrete class. A few dozens
            // in a real model.
            None => Forms::PerClass(
                model
                    .classes()
                    .iter()
                    .filter(|c| !c.is_abstract())
                    .map(|c| {
                        let form = form_of(app, model, self.set, c.id(), false, &[], lookup);
                        (c.id(), form)
                    })
                    .collect(),
            ),
        };
        self.tree_children = (model.classes().iter())
            .map(|class| app.tree_children(model, self.set, class.id()))
            .collect();
        let children = &self.tree_children;
        self.object_grids =
            content::object_grids(app, model, self.set, &self.forms.grids(), children, lookup);
        let grids = self.grids();
        (self.rows, self.classes) =
            content::row_forms(app, model, self.set, &grids, children, self.created, lookup);
        let mut tree_classes: content::ClassChoices = Vec::new();
        for grid in self.grids() {
            for tree in content::contents_of(grid).filter(|cell| cell.is_tree()) {
                let reference = tree.reference();
                if tree_classes.iter().all(|(known, _)| *known != reference) {
                    let classes = content::node_classes(model, &self.tree_children, reference);
                    let labels = classes.iter().map(|&c| (c, lookup.class(c))).collect();
                    tree_classes.push((reference, labels));
                }
            }
        }
        self.tree_classes = tree_classes;
        if self.created.is_some() {
            self.remove_dialog_buttons();
        }
    }

    /// Applies an event received from another widget: its object if it has only one, and
    /// otherwise none. Nothing is sent back.
    ///
    /// While the copy is modified, an event that does not carry the object shown alone is kept
    /// for later ([`FormView::pending`]): the dialog of the unapplied changes asks what to do
    /// with the copy, and the view shows the objects of the last event kept once it is answered.
    pub(crate) fn receive(&mut self, event: &Event, store: &Store) {
        let target = match event.objects[..] {
            [obj] => Some(obj),
            _ => None,
        };
        // An object shown in line in the form of an ancestor is shown by it.
        let object = target.map(|obj| {
            if store.is_alive(obj) {
                self.shown_for(store, obj)
            } else {
                obj
            }
        });
        let line = target.filter(|_| object != target);
        let received = Received { object, line };
        let form = self.read(store);
        let same_object = received.object.is_some() && received.object == form.object();
        if form.modified() && !same_object {
            self.pending = Some(received);
            return;
        }
        if same_object && received.line.is_some() {
            // Its row is about to be selected.
            self.leave_field(store);
        }
        self.show(&received);
    }

    /// Asks its first field to take the focus, if it shows `obj`, just created, or will once the
    /// dialog of the unapplied changes is answered.
    pub(crate) fn focus_created(&mut self, obj: ObjectId) {
        let pending = self.pending.as_ref().and_then(|received| received.object);
        if [self.object, pending].contains(&Some(obj)) {
            self.focus = Some((obj, table::next_number()));
        }
    }

    /// Shows the object of `received`, or none: a selection kept for the
    /// dialog no longer applies. A new object gets a new copy: the changes of the previous one,
    /// the text being typed, the calendar and the states of the tables are given up.
    fn show(&mut self, received: &Received) {
        self.pending = None;
        if received.object != self.object {
            self.discard();
            self.calendar = None;
            self.tables.clear();
            self.trees.clear();
        }
        self.received = received.line;
        self.object = received.object;
        self.focus.take_if(|(obj, _)| Some(*obj) != received.object);
    }

    /// Shows the object that `old`, the same form before the model of the application changed,
    /// showed, by its `image`, unless the form no longer shows its class. `old` has no change
    /// to apply: the conversion waited for it.
    pub(crate) fn carry(
        &mut self,
        old: &FormView,
        store: &Store,
        image: &dyn Fn(ObjectId) -> Option<ObjectId>,
    ) {
        let shows = |obj: &ObjectId| self.shows_class(store.model(), store.class_of(*obj));
        self.object = old.object.and_then(image).filter(shows);
        // Named by classes and ranks: a tab that no longer exists gives way to the first one.
        self.tabs.clone_from(&old.tabs);
    }

    /// Gives up the changes of the copy and the text being typed.
    fn discard(&mut self) {
        self.edits.clear();
        self.link_edits.clear();
        self.typing = None;
        self.emptied = None;
        self.drafts.clear();
        self.prepared.clear();
        self.reset_tables(|_| true);
        self.reset_trees(|_| true);
    }

    /// `true` if the view waits for the answer of the dialog of the unapplied changes.
    pub(crate) fn is_pending(&self) -> bool {
        self.pending.is_some()
    }

    /// Applies an intent of the form. `document` is changed by [`FormIntent::Apply`] only, and
    /// by a [`FormIntent::Resolve`] that applies.
    ///
    /// `read_only`: the object shown is in a source in read-only mode, no field can be edited.
    ///
    /// `followed`: what follows [`FormView::renaming`] in the document, written with the copy.
    pub(crate) fn apply(
        &mut self,
        intent: FormIntent,
        read_only: bool,
        document: &mut Document,
        followed: &Followed,
    ) {
        // The user is in the form already.
        if !matches!(intent, FormIntent::Resolve(_)) {
            self.focus = None;
        }
        // Before a new draft is copied: it copies the document at its current revision.
        self.drop_stale_drafts(document);
        let store = document.store();
        // A field intent of a row names its owner; another intent is that of the object shown.
        let (owner, intent) = match intent {
            FormIntent::Owned { owner, intent } => {
                // The object of a column may have been deleted since.
                let gone = matches!(owner, Owner::Cell { key, .. } if !store.is_alive(key));
                // Only a field intent, and nothing in a source in read-only mode.
                if read_only || gone || !intent.is_field_intent() {
                    return;
                }
                (self.translate_owner(owner), *intent)
            }
            // Not changes of the copy: possible in a source in read-only mode.
            FormIntent::ContentFilter { path, text } => {
                self.set_filter(&path, text);
                return;
            }
            FormIntent::ContentSort { path, column } => {
                // The value being typed counts: its field gives it only after this click.
                self.leave_field(store);
                self.sort_by(store, &path, column);
                return;
            }
            FormIntent::ShowTab { key, tab } => {
                self.leave_field(store);
                self.show_tab(key, tab);
                return;
            }
            FormIntent::Tree {
                path,
                action: action @ (TreeAction::Select { .. } | TreeAction::Toggle(_)),
            } => {
                self.browse_tree(&path, &action, store);
                return;
            }
            FormIntent::Tree { path, action } => {
                if read_only || self.read(store).object().is_none() {
                    return;
                }
                self.copy_changes += 1;
                self.leave_field(store);
                self.change_tree(&path, &action, store);
                return;
            }
            FormIntent::ContentSelect { path, row } => {
                self.select_row(store, &path, row);
                return;
            }
            intent @ (FormIntent::ContentClass { .. }
            | FormIntent::ContentAdd { .. }
            | FormIntent::ContentRemove { .. }
            | FormIntent::ContentMove { .. }
            | FormIntent::ContentLiteral { .. }) => {
                if read_only || self.read(store).object().is_none() {
                    return;
                }
                self.copy_changes += 1;
                self.leave_field(store);
                self.apply_structure(intent, store);
                return;
            }
            intent => (Owner::Shown, intent),
        };
        // A disabled widget emits nothing, but the presentation does not rely on the interface:
        // an intent that would change a read-only field (or any field of an object in read-only
        // mode), or a field the form does not show, or open its calendar, is ignored. The answer
        // of a dialog only needs a field that cites a chooser or a creator.
        let target = match &intent {
            FormIntent::Type { attr, .. }
            | FormIntent::Commit { attr }
            | FormIntent::Set { attr, .. }
            | FormIntent::Chosen { attr, .. }
            | FormIntent::OpenCalendar { attr } => Some(*attr),
            _ => None,
        };
        let (chosen, identifier) = match &intent {
            FormIntent::Chosen { identifier, .. } => (true, identifier.clone()),
            _ => (false, None),
        };
        if let Some(attr) = target
            && self
                .read(store)
                .owned(owner)
                .field(attr)
                .is_none_or(|field| {
                    read_only
                        || if chosen {
                            field.chooser.is_none() && field.creator.is_none()
                        } else {
                            !field.editable
                        }
                })
        {
            return;
        }
        // A choice is ignored unless it gives a living object of the target class, or nothing.
        if let FormIntent::Link { reference, target } = &intent
            && (read_only
                || self
                    .read(store)
                    .owned(owner)
                    .link_list(*reference)
                    .is_none()
                || target.is_some_and(|obj| store.check_link_target(*reference, obj).is_err()))
        {
            return;
        }
        // The typing changes the copy at once for a text, but counts for the visibility when the
        // field is left: an element shown while the field has a value would otherwise vanish
        // under the cursor when its last character is erased.
        let counts = match intent {
            FormIntent::Type { .. }
            | FormIntent::OpenCalendar { .. }
            | FormIntent::ShowMonth { .. }
            | FormIntent::CloseCalendar => false,
            // A field left as it was, by Tab from cell to cell, changes nothing.
            FormIntent::Commit { .. } => {
                std::mem::take(&mut self.text_typed) || self.emptied.is_some()
            }
            _ => true,
        };
        if counts {
            self.copy_changes += 1;
        }
        match intent {
            FormIntent::Type { attr, text } => self.type_text(owner, attr, text, store),
            FormIntent::Commit { attr } => {
                if self
                    .typing
                    .as_ref()
                    .is_some_and(|(o, a, _)| *o == owner && *a == attr)
                {
                    self.commit(store);
                }
                self.leave_cell(store);
            }
            FormIntent::Set { attr, value } | FormIntent::Chosen { attr, value, .. } => {
                self.commit(store);
                // The commit may have copied the content of the row.
                let owner = self.translate_owner(owner);
                let path = match (&value, chosen) {
                    (OwnedValue::Str(path), true) => Some(path.clone()),
                    _ => None,
                };
                self.set_value(owner, attr, value, store);
                let owner = self.translate_owner(owner);
                if let Some(path) = path {
                    self.reset_operator(owner, attr, &path, store);
                }
                if let Some((attr, name)) = identifier {
                    self.set_stored(owner, attr, OwnedValue::Str(name), store);
                }
                self.leave_cell(store);
                if self
                    .calendar
                    .is_some_and(|c| c.attr == attr && c.owner == owner)
                {
                    self.calendar = None;
                }
            }
            FormIntent::Link { reference, target } => {
                self.commit(store);
                match self.translate_owner(owner) {
                    Owner::Shown => self.set_link(reference, target, store),
                    Owner::Row { field, object } => {
                        self.set_row_link(field, object, reference, target, store);
                    }
                    // The cell of a content in columns has no list of a reference.
                    Owner::Cell { .. } => {}
                }
            }
            FormIntent::Apply => self.write(document, followed),
            FormIntent::Cancel => self.discard(),
            FormIntent::OpenCalendar { attr } => self.open_calendar(owner, attr, store),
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
                let Some(received) = self.pending.take() else {
                    return;
                };
                match resolution {
                    Resolution::Apply => self.write(document, followed),
                    Resolution::Discard => self.discard(),
                }
                self.show(&received);
            }
            // Handled above.
            FormIntent::Owned { .. }
            | FormIntent::ContentFilter { .. }
            | FormIntent::ContentSort { .. }
            | FormIntent::ContentSelect { .. }
            | FormIntent::Tree { .. }
            | FormIntent::ShowTab { .. }
            | FormIntent::ContentClass { .. }
            | FormIntent::ContentAdd { .. }
            | FormIntent::ContentRemove { .. }
            | FormIntent::ContentMove { .. }
            | FormIntent::ContentLiteral { .. } => {}
        }
    }

    /// A text typed in the field of `attr` of `owner`: kept as typed for a number or a date,
    /// set at once for a text. A text typed in another field than the one being typed first
    /// commits it.
    fn type_text(&mut self, owner: Owner, attr: AttrId, text: String, store: &Store) {
        if self
            .typing
            .as_ref()
            .is_some_and(|(o, a, _)| (*o, *a) != (owner, attr))
        {
            self.commit(store);
        }
        if self.emptied.is_some_and(|emptied| emptied != owner) {
            self.leave_cell(store);
        }
        self.text_typed = true;
        self.texts_changed();
        // The commit may have copied the content of the row.
        let owner = self.translate_owner(owner);
        let value = {
            let form = self.read(store).owned(owner);
            let Some(field) = form.field(attr) else {
                return;
            };
            match field.reads_on_commit() {
                true => None,
                false => Some(match field.format.read(field.attr_type, &text) {
                    Read::Value(value) => value,
                    Read::Empty | Read::Unreadable => OwnedValue::Unset,
                }),
            }
        };
        match value {
            None => self.typing = Some((owner, attr, text)),
            Some(value) => self.set_value(owner, attr, value, store),
        }
    }

    /// Reads the text being typed, if any: a readable text gives its value to the copy, a
    /// blank text removes it, and an unreadable text is given up. A cell emptied before is left.
    fn commit(&mut self, store: &Store) {
        self.read_typing(store);
        self.leave_cell(store);
    }

    /// Leaves the field being typed in, if any, before a change that may remove it from the
    /// window: it would never tell that it is left. What was typed counts, and the calendar open
    /// is closed.
    pub(crate) fn leave_field(&mut self, store: &Store) {
        let typed = std::mem::take(&mut self.text_typed);
        if typed || self.typing.is_some() || self.emptied.is_some() {
            self.copy_changes += 1;
        }
        self.commit(store);
        self.calendar = None;
    }

    fn read_typing(&mut self, store: &Store) {
        let Some((owner, attr, text)) = self.typing.take() else {
            return;
        };
        let read = {
            let form = self.read(store).owned(owner);
            let Some(field) = form.field(attr) else {
                return;
            };
            // The text of the copy put back unchanged is not read again: a pattern without the
            // seconds would otherwise change the value.
            if text == field.format.text(form.field_value(field), false) {
                return;
            }
            field.format.read(field.attr_type, &text)
        };
        match read {
            Read::Value(value) => self.set_value(owner, attr, value, store),
            Read::Empty => self.set_value(owner, attr, OwnedValue::Unset, store),
            Read::Unreadable => {}
        }
    }

    /// After the path `path` of a comparison was chosen in the field `attr` of `owner`, in the
    /// same change (design D6): puts `EQ` in its operator if the type of the new path does not
    /// allow it, and empties its value if it does not read as a value of that type; for a value
    /// among, removes the values that do not read.
    fn reset_operator(&mut self, owner: Owner, attr: AttrId, path: &str, store: &Store) {
        let (Some(conditions), Some((analysis, class))) =
            (self.conditions, self.typing_class(owner))
        else {
            return;
        };
        let analysis = analysis.clone();
        let form = self.read(store).owned(owner);
        let Some((target_store, obj)) = form.target() else {
            return;
        };
        // A value among: its values that no longer read are removed.
        if conditions.is_among_path(target_store, obj, attr) {
            if let Owner::Row { field, object } = owner {
                self.edit_content(field, Some(object), store, |draft, obj| {
                    conditions.drop_unreadable(draft, obj, (&analysis, class), path)
                });
            }
            return;
        }
        let Some(op) = conditions.operator_of_path(target_store, obj, attr) else {
            return;
        };
        let eq = typing::operator_reset(
            store.model(),
            op,
            form.copy_value(op),
            &analysis,
            class,
            path,
        );
        let empty = conditions
            .value_of_path(target_store, obj, attr)
            .filter(|&value| {
                typing::value_unreadable(form.copy_value(value), &analysis, class, path)
            });
        // The stored values themselves: the fields are still typed by the former path.
        if let Some(eq) = eq {
            self.set_stored(owner, op, eq, store);
        }
        if let Some(value) = empty {
            let owner = self.translate_owner(owner);
            self.set_stored(owner, value, OwnedValue::Unset, store);
        }
    }

    /// Gives `value` to `attr` of the object shown or of the object of a row; the value of a
    /// field typed by its path is kept as its attribute holds it (see `typing`).
    fn set_value(&mut self, owner: Owner, attr: AttrId, value: OwnedValue, store: &Store) {
        let typed = self
            .read(store)
            .owned(owner)
            .field(attr)
            .and_then(|f| f.typed.clone());
        let value = match typed {
            // The entry « parmi » of the operators: the row becomes a value among.
            Some(typed) if typed.is_among(&value) => {
                if let (Owner::Row { field, object }, Some(conditions)) = (owner, self.conditions) {
                    self.copy_changes += 1;
                    self.edit_content(field, Some(object), store, |draft, obj| {
                        conditions.change_to_among(draft, obj)
                    });
                }
                return;
            }
            Some(typed) => typed.stored(value),
            None => value,
        };
        self.set_stored(owner, attr, value, store);
    }

    /// Gives `value`, as its attribute holds it, to `attr` of `owner`.
    fn set_stored(&mut self, owner: Owner, attr: AttrId, value: OwnedValue, store: &Store) {
        match owner {
            Owner::Shown => self.set(attr, value, store),
            Owner::Row { field, object } => self.set_row(field, object, attr, value, store),
            Owner::Cell { .. } => self.set_cell(owner, attr, value, store),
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

    /// The change of the identifier of the object shown that `intent` applies, the text being
    /// typed read first; `None` if it applies nothing, or not that.
    pub(crate) fn renaming(&mut self, intent: &FormIntent, store: &Store) -> Option<Renaming> {
        match intent {
            FormIntent::Apply => {}
            FormIntent::Resolve(Resolution::Apply) if self.pending.is_some() => {}
            _ => return None,
        }
        self.commit(store);
        let object = self.read(store).object()?;
        let identifier = store.model().class(store.class_of(object)).identifier()?;
        let (_, value) = self.edits.iter().find(|(attr, _)| *attr == identifier)?;
        match value {
            OwnedValue::Str(name) if store.identifier_of(object) != Some(name) => Some(Renaming {
                object,
                name: name.clone(),
            }),
            _ => None,
        }
    }

    /// Follows a renaming about to be applied in the paths that the working copy holds: the
    /// values changed of the object shown, and every object of the contents changed, which
    /// replace their branch.
    pub(crate) fn follow_in_copy(&mut self, follower: &Follower<'_>) {
        let form = self.read(follower.store);
        let Some(shown) = form.object else {
            return;
        };
        let follow = |place: Place, attr: AttrId, text: &str| {
            let (store, obj) = form.at(place);
            follower.follow_attribute(store.class_of(obj), attr, text, |source| {
                form.source_from(place, source)
            })
        };
        let edits: Vec<Option<String>> = (self.edits.iter())
            .map(|(attr, value)| match value {
                OwnedValue::Str(text) => follow(Place::Document(shown), *attr, text),
                _ => None,
            })
            .collect();
        let mut in_drafts: Vec<(usize, ObjectId, AttrId, String)> = Vec::new();
        for (index, (field, draft)) in self.drafts.iter().enumerate() {
            let store = draft.store();
            let objects = draft
                .heads()
                .iter()
                .flat_map(|&head| store.descendants(head));
            for obj in objects {
                for attribute in store.model().class(store.class_of(obj)).attributes() {
                    let attr = attribute.id();
                    if let Value::Str(text) = store.get(obj, attr)
                        && let Some(text) = follow(Place::Draft(*field, obj), attr, text)
                    {
                        in_drafts.push((index, obj, attr, text));
                    }
                }
            }
        }
        for ((_, value), text) in self.edits.iter_mut().zip(edits) {
            if let Some(text) = text {
                *value = OwnedValue::Str(text);
            }
        }
        for (index, obj, attr, text) in in_drafts {
            if let Err(error) = self.drafts[index].1.set(obj, attr, Value::Str(&text)) {
                tracing::warn!(view = %self.id, %error, "a path did not follow a renaming");
            }
        }
    }

    /// Writes the copy into the object shown: the text being typed is read first, then each
    /// value and each link that differs from the object is set, in one transaction, which
    /// `Edit` does not record if nothing changed. The copy is then that of the object. What
    /// `followed` holds is written in the same transaction, but the paths of the copy, already
    /// followed there (see [`FormView::follow_in_copy`]).
    fn write(&mut self, document: &mut Document, followed: &Followed) {
        self.commit(document.store());
        let object = self.read(document.store()).object();
        self.drop_columns(document.store());
        // A draft prepared holds no change, and the others give a row without object to each
        // target.
        self.drop_prepared();
        self.strip_blank_rows();
        let places = self.table_places(document.store());
        let trees = self.tree_places(document.store());
        let edits = std::mem::take(&mut self.edits);
        let link_edits = std::mem::take(&mut self.link_edits);
        let drafts = std::mem::take(&mut self.drafts);
        let Some(object) = object else {
            return;
        };
        let entries = LostEntries::of(document.store(), object, &drafts);
        // The transaction is recorded when `edit` is dropped (a guard, like a
        // `std::lock_guard`).
        let mut edit = document.edit();
        // First, so that a path that the copy holds too, already followed there, wins.
        for path in &followed.paths {
            if let Err(error) = edit.set(path.object, path.attr, Value::Str(&path.text)) {
                tracing::warn!(view = %self.id, %error, "a path did not follow a renaming");
            }
        }
        // While they still designate their actions, which the drafts are about to replace.
        if let Err(error) = entries.remove(&mut edit) {
            tracing::warn!(view = %self.id, %error, "the entries of an action were not removed");
        }
        for &(reference, target) in &link_edits {
            // A target chosen may have been deleted since: refused, and logged without data.
            if let Err(error) = edit.set_link(object, reference, target) {
                tracing::warn!(view = %self.id, %error, "a link of the form was not applied");
            }
        }
        // Each content changed replaces its branch, and the references follow its objects
        // (design D275). Before the values: the drafts name their targets by full name, which a
        // new identifier of the object shown would change.
        let drafts = drafts.into_iter().map(|(_, draft)| draft).collect();
        if let Err(error) = edit.apply_drafts(object, drafts) {
            tracing::warn!(view = %self.id, %error, "the contents of the form were not applied");
        }
        for (attr, value) in &edits {
            // A value read for the type of the attribute of a living object is always
            // accepted: an error is logged, without the value, and the next field applied.
            if let Err(error) = edit.set(object, *attr, value.as_value()) {
                // The English text of a store error names no value of the data.
                tracing::warn!(view = %self.id, %error, "a value of the form was not applied");
            }
        }
        followed.create_label(&mut edit);
        drop(edit);
        // The contents of the form of a row or of a node are found by it: the tables that show one
        // come first, then the trees, then what these forms may hold.
        self.reselect_rows(document.store());
        let (rows, others) =
            (places.into_iter()).partition(|places| self.row_table(places.path()).is_some());
        self.restore_tables(document, rows);
        self.restore_trees(document.store(), trees);
        self.restore_tables(document, others);
    }

    /// Opens the calendar of `attr` of `owner` on the month of the date of the copy, or of
    /// today in UTC without date. Closes the calendar of another field.
    fn open_calendar(&mut self, owner: Owner, attr: AttrId, store: &Store) {
        let form = self.read(store).owned(owner);
        if form.object().is_none() || (owner != Owner::Shown && form.row.is_none()) {
            return;
        }
        let shown = form
            .field(attr)
            .map_or(Value::Unset, |field| form.field_value(field));
        let date = match shown {
            Value::Date(date) => date,
            // The only reading of the clock of the presentation.
            _ => Offset::UTC.to_datetime(jiff::Timestamp::now()).date(),
        };
        self.calendar = Some(CalendarState {
            owner,
            attr,
            year: date.year(),
            month: date.month(),
        });
    }

    /// Computes again which cells of the form of the object shown are shown, with the working
    /// copy, if the object shown, the revision of the document or the copy changed since the
    /// last time: after each intent and at the beginning of each frame, a comparison only.
    pub(crate) fn refresh_if_stale(&mut self, document: &Document, context: &TypingContext<'_>) {
        self.drop_stale_drafts(document);
        let validations = context.validation.validations;
        let key = Some((
            self.object,
            document.revision(),
            validations,
            self.copy_changes,
        ));
        // An object received may be in a tab that is not current.
        let changed = self.layout_key != key || self.received.is_some();
        if changed {
            self.prepare_rows(document.store(), context.validation);
            self.edited_classes = context.validation.analysis();
            if self.drafts_key != key {
                self.validate_drafts(document.store(), context.validation);
                self.drafts_key = key;
            }
            self.compute_layout(document.store(), context);
            self.compute_typed(document.store(), context);
            self.layout_key = key;
        }
        if changed || self.tables_changed {
            self.arrange_lines(document);
            self.tables_changed = false;
        }
        if changed {
            self.remember_rows(document.store());
        }
    }

    /// Computes the fields typed by their path for the object shown and the objects of the
    /// rows of its contents, with the lines just computed (see `typing`).
    fn compute_typed(&mut self, store: &Store, context: &TypingContext<'_>) {
        self.typed.clear();
        self.typing_classes = None;
        let Some(conditions) = &self.conditions else {
            return;
        };
        let (object, form) = self.current(store);
        let (Some(shown), Some(form)) = (object, form) else {
            return;
        };
        let Some(analysis) = context.validation.analysis_model() else {
            return;
        };
        let read = self.read(store);
        let rows = self.lines.iter().flat_map(|(path, lines)| {
            content::every_row(lines).map(|row| Owner::Row {
                field: path.root(),
                object: row.object,
            })
        });
        let contained = self
            .contained
            .iter()
            .map(|&(ref path, object, _)| Owner::Row {
                field: path.root(),
                object,
            });
        // The class of context of each condition, that of the object shown or of a row.
        let classes: OwnerClasses = std::iter::once(Owner::Shown)
            .chain(contained)
            .chain(rows)
            .filter_map(|owner| {
                let class = read.owned(owner).condition_class(conditions, context)?;
                Some((owner, class))
            })
            .collect();
        // No condition here: no field is typed by a path.
        if classes.is_empty() {
            return;
        }
        let class_of = |owner: Owner| class_of_owner(&classes, owner);
        // Computed apart, then stored: `form` and `conditions` borrow `self`.
        let new_lines: Vec<(ContentPath, Vec<ContentLine>)> = self
            .lines
            .iter()
            .map(|(path, lines)| {
                let field = path.root();
                let lines =
                    self.with_literals(store, shown, field, lines, conditions, analysis, &classes);
                (path.clone(), lines)
            })
            .collect();
        let mut typed = Vec::new();
        // The object shown, then those shown in their form.
        let mut forms = vec![(Owner::Shown, store, shown, self.edits.as_slice(), form)];
        for &(ref path, object, ref place) in &self.contained {
            let field = path.root();
            if let Some((held, obj)) = self.row_object(store, Some(shown), field, object)
                && let Some(grid) = self.object_grid(held.class_of(obj), place)
            {
                forms.push((Owner::Row { field, object }, held, obj, &[], grid));
            }
        }
        for (owner, held, obj, edits, grid) in forms {
            let Some(class) = class_of(owner) else {
                continue;
            };
            let fields = typing::typed_fields(
                conditions,
                (analysis, class),
                context.texts,
                held,
                obj,
                edits,
                form_fields(grid),
            );
            typed.extend(fields.into_iter().map(|field| (owner, field)));
        }
        let mut new_lines = new_lines;
        for (path, lines) in &mut new_lines {
            let field = path.root();
            content::change_rows(lines, &mut |row| {
                let (Some((row_store, obj)), Some(row_form)) = (
                    self.row_object(store, Some(shown), field, row.object),
                    content::row_form(&self.rows, row.class),
                ) else {
                    return;
                };
                let fields = row_form.fields.iter().filter_map(|f| match &f.cell {
                    FormCell::Widget(field) => Some(field),
                    _ => None,
                });
                let owner = Owner::Row {
                    field,
                    object: row.object,
                };
                let Some(class) = class_of(owner) else {
                    return;
                };
                for field in typing::typed_fields(
                    conditions,
                    (analysis, class),
                    context.texts,
                    row_store,
                    obj,
                    &[],
                    fields,
                ) {
                    // The only operator, `=`, is not shown (its value is `=`, see
                    // `reset_operator`).
                    if field
                        .typed
                        .as_ref()
                        .is_some_and(typing::Typed::single_operator)
                    {
                        row.fields.retain(|&index| {
                            !matches!(&row_form.fields[index].cell,
                                FormCell::Widget(f) if f.attr == field.attr)
                        });
                    }
                    typed.push((owner, field));
                }
            });
        }
        let analysis = analysis.clone();
        self.lines = new_lines;
        self.typed = typed;
        self.typing_classes = Some((analysis, classes));
    }

    /// The model of the analysis and the class of context of the condition of `owner`, computed
    /// with `typed`: a row copied since into the draft is named again by its copy.
    fn typing_class(&self, owner: Owner) -> Option<(&Arc<Model>, ClassId)> {
        let (analysis, classes) = self.typing_classes.as_ref()?;
        let owner = self.translate_owner(owner);
        let found = classes
            .iter()
            .find(|(o, _)| self.translate_owner(*o) == owner);
        found.map(|&(_, class)| (analysis, class))
    }

    /// The lines of a content in that of `reference` with the values among of an enum shown as
    /// boxes (design D7): the row of such an `In` gets one box per literal, checked if one of
    /// its values is that literal; the rows of those values, and its button that adds, are
    /// removed. A value that is no literal keeps its row.
    #[allow(clippy::too_many_arguments)]
    fn with_literals(
        &self,
        store: &Store,
        shown: ObjectId,
        reference: RefId,
        lines: &[ContentLine],
        conditions: &typing::Conditions,
        analysis: &Model,
        classes: &[(Owner, ClassId)],
    ) -> Vec<ContentLine> {
        let object = |id: ContentId| self.row_object(store, Some(shown), reference, id);
        let mut out = Vec::with_capacity(lines.len());
        // The literals of the `In` being walked, and the depth of its values.
        let mut current: Option<(Vec<String>, usize)> = None;
        for line in lines.iter().cloned() {
            let depth = line.depth();
            if current.as_ref().is_some_and(|(_, values)| depth < *values) {
                current = None;
            }
            if let Some((names, values_depth)) = &current
                && depth == *values_depth
            {
                let literal = match &line {
                    ContentLine::Row(row) => object(row.object)
                        .and_then(|(s, obj)| conditions.literal_value(s, obj))
                        .is_some_and(|value| names.iter().any(|name| name == value)),
                    // The boxes add the values.
                    ContentLine::Add(_) => true,
                    ContentLine::Empty { .. } => false,
                };
                if literal {
                    continue;
                }
            }
            match line {
                ContentLine::Row(mut row) => {
                    let names = object(row.object).and_then(|(s, obj)| {
                        let owner = Owner::Row {
                            field: reference,
                            object: row.object,
                        };
                        let class = class_of_owner(classes, owner)?;
                        let names = conditions.in_literals(s, obj, analysis, class)?;
                        let values = conditions.in_values(s, obj);
                        Some((names, values))
                    });
                    if let Some((names, values)) = names {
                        row.literals = Some(
                            names
                                .iter()
                                .map(|name| (name.clone(), values.iter().any(|v| v == name)))
                                .collect(),
                        );
                        current = Some((names, row.depth + 1));
                    }
                    for (_, lines) in &mut row.detail {
                        *lines = self.with_literals(
                            store, shown, reference, lines, conditions, analysis, classes,
                        );
                    }
                    out.push(ContentLine::Row(row));
                }
                other => out.push(other),
            }
        }
        out
    }

    /// Computes which cells of the form of the object shown are shown, with the working copy,
    /// and the lines of its contents. Without object, a cell with a condition is hidden.
    fn compute_layout(&mut self, store: &Store, context: &TypingContext<'_>) {
        self.place_cells(store);
        if let Some(obj) = self.received {
            // The nodes that show it, the outermost tree first: the form of a node may have
            // another one.
            while self.select_received(store, obj) {
                self.place_cells(store);
            }
            // The tabs that hold it are shown.
            if self.show_tabs_of(store, obj) {
                self.place_cells(store);
            }
        }
        if let Some(path) = self.section_created.take()
            && self.show_tabs_to(store, &path)
        {
            self.place_cells(store);
        }
        let form = self.read(store);
        let mut contents: Vec<ContentShown> = Vec::new();
        let mut contained: Vec<(ContentPath, ContentId, GridFor)> = Vec::new();
        let mut trees = Vec::new();
        // The calendar of a field hidden is closed: the interface no longer draws its button, so
        // nothing else would close it.
        let mut calendar_shown = false;
        if let (Some(grid), Some(layout)) = (form.form, form.layout) {
            for shown in form.cells_shown(grid, layout) {
                if let Some((path, cell)) = shown.content() {
                    if !cell.is_form() && !cell.is_tree() {
                        content::add_shown(&mut contents, path.clone(), cell, shown.around.hidden);
                    }
                    if let Some(kind) = cell.grid_for()
                        && contained.iter().all(|(other, ..)| *other != path)
                    {
                        if let Some((object, _)) = form.object_in(cell, &path, shown.around.place) {
                            contained.push((path.clone(), object.content_id(), kind));
                        }
                        if let (Some(head), Some(place)) = (cell.tree_head(), shown.around.place) {
                            trees.push(tree::TreeShown {
                                path,
                                place,
                                hidden: shown.around.hidden,
                                fill: head.fill.clone(),
                            });
                        }
                    }
                }
                calendar_shown |= self
                    .calendar
                    .is_some_and(|calendar| shown.is_drawn_field(calendar.owner, calendar.attr));
            }
        }
        let object = form.object;
        self.contained = contained;
        let marks = self.compute_contents(store, object, contents, context.validation);
        self.compute_trees(store, trees, &marks, context);
        match self.calendar {
            Some(CalendarState {
                owner: Owner::Row { field, object },
                attr,
                ..
            }) => calendar_shown |= self.shows_row_field(field, object, attr),
            Some(CalendarState {
                owner: Owner::Cell { field, row, .. },
                ..
            }) => calendar_shown = self.row_line(field, row).is_some(),
            _ => {}
        }
        if !calendar_shown {
            self.calendar = None;
        }
    }

    /// Places the cells of the form of the object shown, those of every tab.
    fn place_cells(&mut self, store: &Store) {
        self.follow_nodes(store);
        let form = self.read(store);
        let layout = (form.form).map(|grid| Placer::new(form).place(grid, form.place(), None));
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
            owner: Owner::Shown,
            row: None,
            creators: &[],
            menus: None,
            images: None,
        }
    }

    /// The text that names `obj`, which `reference` can designate, in a list or at the top of a
    /// column: its label, as in the tree, or for a class of qualified names the name that
    /// `reference` writes (`Personne.nom`), for its label does not say where it is.
    fn target_name(&self, store: &Store, reference: RefId, obj: ObjectId) -> String {
        let model = store.model();
        if model.class(store.class_of(obj)).is_qualified()
            && let Some(name) =
                (store.designations()).written(model.reference(reference).target(), obj)
        {
            return name.into_owned();
        }
        (self.names.as_ref()).map_or_else(String::new, |names| names.labels.text(store, obj))
    }

    /// The form the view shows for `obj`: that of the class declared, if `obj` is of it, or
    /// that of its class.
    fn grid_for(&self, store: &Store, obj: ObjectId) -> Option<&FormGrid> {
        let class = store.class_of(obj);
        match &self.forms {
            Forms::Declared(declared, form) => store
                .model()
                .is_subclass_of(class, *declared)
                .then_some(form),
            Forms::PerClass(forms) => forms.iter().find(|(c, _)| *c == class).map(|(_, f)| f),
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
            Forms::Declared(_, form) => (
                alive.filter(|&obj| self.grid_for(store, obj).is_some()),
                Some(form),
            ),
            // The form of the class of the object, by a linear search on its exact class, at
            // each frame: a few dozen classes. No form without object.
            Forms::PerClass(_) => (alive, alive.and_then(|obj| self.grid_for(store, obj))),
        }
    }
}

/// The objects of the document that the reference `reference` can designate: those of its target
/// class and of its subclasses, in the order of the document (a depth-first walk of the
/// containments from the root), each with `true` if `from` may designate it by the imports of its
/// model (see [`Analysis::visible`](ortelia_model::analysis::Analysis::visible)).
fn designable(
    store: &Store,
    validation: Option<&ValidationState>,
    from: ObjectId,
    reference: RefId,
) -> Vec<(ObjectId, bool)> {
    let model = store.model();
    let target = model.reference(reference).target();
    // The models that the model of `from` sees, found once for every object.
    let seen = validation.map(|state| state.visible_from(store, from));
    let Some(root) = store.root() else {
        return Vec::new();
    };
    (store.descendants(root).into_iter())
        .filter(|&obj| model.is_subclass_of(store.class_of(obj), target))
        .map(|obj| (obj, seen.is_none_or(|seen| seen.sees(store, obj))))
        .collect()
}

impl FormGrid {
    /// Its cells, each with the grid that holds it: those of a group or of tabs are in its place,
    /// those of the tabs that are not current included.
    fn every_cell(&self) -> impl Iterator<Item = (&FormGrid, &FormCell)> {
        // A stack of the grids being walked, not a recursion: an iterator has a single type.
        let mut walked = vec![(self, self.cells.iter())];
        std::iter::from_fn(move || {
            loop {
                let (grid, cells) = walked.last_mut()?;
                let grid: &FormGrid = grid;
                match cells.next() {
                    None => {
                        walked.pop();
                    }
                    Some(FormCell::Group { grid, .. }) => walked.push((&**grid, grid.cells.iter())),
                    Some(FormCell::Tabs(tabs)) => {
                        // The last one pushed is the first one walked.
                        walked.extend(
                            tabs.tabs
                                .iter()
                                .rev()
                                .map(|t| (&t.grid, t.grid.cells.iter())),
                        );
                    }
                    Some(cell) => return Some((grid, cell)),
                }
            }
        })
    }
}

/// Adds to `targets` the target class of each list of a reference in `grid`.
fn list_targets(grid: &FormGrid, model: &Model, targets: &mut Vec<ClassId>) {
    targets.extend(grid.every_cell().filter_map(|(_, cell)| {
        let reference = match cell {
            FormCell::Link(link) if link.list => link.reference,
            FormCell::Content(content) if content.has_row_icons() => content.reference(),
            _ => return None,
        };
        Some(model.reference(reference).target())
    }));
}

/// `true` if a field of `grid` has a button that opens the tree chooser of index `chooser`.
fn grid_cites(grid: &FormGrid, chooser: usize) -> bool {
    (grid.every_cell()).any(|(_, cell)| cell_cites(cell, chooser))
}

/// `true` if the field of `cell` has a button that opens the tree chooser of index `chooser`.
fn cell_cites(cell: &FormCell, chooser: usize) -> bool {
    let cited = match cell {
        FormCell::Widget(field) => field.chooser.as_ref(),
        FormCell::Link(link) => link.chooser.as_ref(),
        _ => None,
    };
    matches!(cited, Some(FieldChooser::Tree { id, .. }) if id.index() == chooser)
}

/// The form of `class`: that of its presentation, or of its nearest super class that declares
/// one, or else the form deduced from the model, with its containments if `contents`. The properties
/// `left_out` are not in it.
fn form_of(
    app: &CheckedApp,
    model: &Model,
    set: SetId,
    class: ClassId,
    contents: bool,
    left_out: &[Feature],
    lookup: &mut LabelLookup<'_>,
) -> FormGrid {
    let deduced;
    let checked = match app.form_of(model, set, class) {
        Some(form) => form,
        None => {
            deduced = deduced_form(model, class, contents);
            &deduced
        }
    };
    let mut builder = Builder {
        app,
        model,
        set,
        class,
        conventions: Conventions::of(lookup.lang()),
        lookup,
        tabs_count: 0,
        left_out,
    };
    builder.grid(checked)
}

/// What the flattening of a checked grid needs.
struct Builder<'a, 'b> {
    app: &'a CheckedApp,
    model: &'a Model,
    /// The set of presentations of the forms and of the descriptions.
    set: SetId,
    class: ClassId,
    conventions: Conventions,
    lookup: &'a mut LabelLookup<'b>,
    /// The number of elements `Tabs` built so far.
    tabs_count: usize,
    /// The properties left out of the grid: a tree shows their contents, or a table shows them.
    left_out: &'a [Feature],
}

impl Builder<'_, '_> {
    /// Flattens a checked grid into cells: two per field, one per other element.
    fn grid(&mut self, checked: &CheckedGrid) -> FormGrid {
        let mut cells = Vec::new();
        let mut specs = Vec::new();
        let mut conditions = Vec::new();
        for element in &checked.elements {
            match element {
                CheckedElement::Field(field) if self.left_out.contains(&field.shown.feature()) => {}
                CheckedElement::Field(field) => {
                    let label_cell = cells.len();
                    cells.push(FormCell::Label(self.label(field)));
                    specs.push(spec(&field.label_cell));
                    cells.push(match field.shown {
                        Shown::Attribute(attr) => {
                            FormCell::Widget(self.field(field, attr, label_cell))
                        }
                        Shown::Link(reference) => {
                            FormCell::Link(self.link(field, reference, label_cell))
                        }
                    });
                    specs.push(spec(&field.cell));
                    let visible = field.visible.clone().map(Arc::new);
                    conditions.extend([visible.clone(), visible]);
                }
                CheckedElement::Content(content)
                    if (self.left_out).contains(&Feature::Reference(content.reference)) => {}
                CheckedElement::Content(content) => {
                    let visible = content.visible.clone().map(Arc::new);
                    for (cell, spec) in self.content(content, checked.grow.len()) {
                        cells.push(cell);
                        specs.push(spec);
                        conditions.push(visible.clone());
                    }
                }
                CheckedElement::Group {
                    label,
                    grid,
                    cell,
                    visible,
                } => {
                    let inner = self.grid(grid);
                    // Everything it holds is left out: no empty frame.
                    if inner.cells.is_empty() && !grid.elements.is_empty() {
                        continue;
                    }
                    let title = label.as_deref().map(|key| self.lookup.key(key));
                    cells.push(FormCell::Group {
                        title,
                        grid: Box::new(inner),
                    });
                    specs.push(spec(cell));
                    conditions.push(visible.clone().map(Arc::new));
                }
                CheckedElement::Tabs {
                    tabs,
                    cell,
                    visible,
                } => {
                    cells.push(FormCell::Tabs(self.tabs(tabs)));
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
        let feature =
            self.app
                .feature_of(self.model, self.set, self.class, Feature::Attribute(attr));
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
            chooser: feature.and_then(|f| self.chooser(f.chooser)),
            creator: feature.and_then(|f| f.creator),
            typed: None,
        }
    }

    /// The field of a non-containment reference, with the chooser of its description.
    fn link(&self, field: &CheckedField, reference: RefId, label_cell: usize) -> LinkCell {
        let feature = self.app.feature_of(
            self.model,
            self.set,
            self.class,
            Feature::Reference(reference),
        );
        LinkCell {
            reference,
            label_cell,
            list: field.widget == CheckedWidget::ComboBox,
            chooser: feature.and_then(|f| self.chooser(f.chooser)),
            creator: feature.and_then(|f| f.creator),
        }
    }

    /// The chooser that a description cites, with the source of a tree.
    fn chooser(&self, cited: Option<CitedChooser>) -> Option<FieldChooser> {
        Some(match cited? {
            CitedChooser::Tree(id) => FieldChooser::Tree {
                id,
                source: self.app.chooser(id).source.clone(),
            },
            CitedChooser::Image(id) => FieldChooser::Image(id),
        })
    }
}

/// What a cell checked asks of the grid.
fn spec(cell: &CheckedCell) -> CellSpec {
    CellSpec {
        span: cell.span,
        new_row: cell.new_row,
    }
}

/// The classes of context of the conditions of a form: of the object shown, and of its rows.
type OwnerClasses = Vec<(Owner, ClassId)>;

/// The class of context of the condition of `owner`, among `classes`.
fn class_of_owner(classes: &[(Owner, ClassId)], owner: Owner) -> Option<ClassId> {
    let found = classes.iter().find(|(o, _)| *o == owner);
    found.map(|&(_, class)| class)
}

/// What the layout of a form depends on (see `FormView::layout_key`).
type LayoutKey = (Option<ObjectId>, u64, u64, u64);

/// Where an object of a form is, in its working copy: in the document, or in the draft of a
/// content field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Place {
    Document(ObjectId),
    Draft(RefId, ObjectId),
}

impl Place {
    /// The name of the object, in the content that holds it.
    fn content_id(self) -> ContentId {
        match self {
            Place::Document(obj) => ContentId::Document(obj),
            Place::Draft(_, obj) => ContentId::Draft(obj),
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
    /// The form of the object shown, or of the class of the view; for the object of a content
    /// shown in its form, that of its class.
    form: Option<&'a FormGrid>,
    /// Its cells shown, placed; `Some` with `form`, but for the object of a content, whose layout
    /// is in that of the object shown.
    layout: Option<&'a FormLayout>,
    /// The object shown is in the branch of a source in read-only mode: no field can be edited.
    read_only: bool,
    /// The catalog and the language of the texts of Ortelia, for the mark of a target not found; `None`:
    /// the identifier alone (a form read for an intent, not drawn).
    texts: Option<(&'a Catalog, TextLanguage)>,
    /// The problems of the document; `None`: those of the copy only.
    validation: Option<FormValidation<'a>>,
    /// Whose fields it reads: the object shown, or the object of a row.
    owner: Owner,
    /// The row form of the object of the row; `None` for the object shown.
    row: Option<&'a RowForm>,
    /// The creators of the application, for the buttons of creation; empty for a form read for
    /// an intent that opens none.
    creators: &'a [CreatorEntry],
    /// What the toolbars of its contents are made from; `None` for a form read for an intent.
    menus: Option<NodeBuilder<'a>>,
    /// The images of the objects named, and what the buttons of the image choosers need; `None`:
    /// only the icons declared, and no such button is active.
    images: Option<Images<'a>>,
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

    /// The same form, with the images of the objects that it names.
    pub(crate) fn images(self, images: Images<'a>) -> FormRef<'a> {
        FormRef {
            images: Some(images),
            ..self
        }
    }

    /// The same form, whose toolbars of contents are made by `menus`.
    pub(crate) fn menus(self, menus: Option<NodeBuilder<'a>>) -> FormRef<'a> {
        FormRef { menus, ..self }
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
    /// `Some` with [`FormRef::form`]; for the object of a content, see [`FormLayout::object`].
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
                icon: names.icons.icon(self.store, obj, self.images),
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
    fn problems_of(&self, field: RefId, object: ContentId) -> Option<(&'a Store, &'a [Problem])> {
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
        if !self.view.edits.is_empty()
            || !self.view.link_edits.is_empty()
            || self.view.changed_drafts().next().is_some()
        {
            return true;
        }
        match &self.view.typing {
            Some((owner, attr, text)) => {
                let form = self.owned(*owner);
                form.field(*attr)
                    .is_some_and(|field| *text != field.format.text(form.copy_value(*attr), false))
            }
            None => false,
        }
    }

    /// The first field of `attr` in the form, groups included; in the form of the row, for the
    /// object of a row.
    pub(crate) fn field(&self, attr: AttrId) -> Option<&'a FieldCell> {
        if let Some(typed) = self.typed_field(attr) {
            return Some(typed);
        }
        match self.owner {
            Owner::Shown => self.form.and_then(|grid| find_field(grid, attr)),
            Owner::Row { .. } | Owner::Cell { .. } => {
                self.row?.fields.iter().find_map(|f| match &f.cell {
                    FormCell::Widget(field) if field.attr == attr => Some(field),
                    _ => None,
                })
            }
        }
    }

    /// The store and the object whose fields this form reads: the object shown, or the object
    /// of the row or of the cell, in the document or in its draft.
    fn target(&self) -> Option<(&'a Store, ObjectId)> {
        match self.owner {
            Owner::Shown => self.object.map(|obj| (self.store, obj)),
            Owner::Row { field, object } => {
                self.view.row_object(self.store, self.object, field, object)
            }
            Owner::Cell {
                field,
                row,
                content,
                key,
            } => {
                let (store, row) = self.view.row_object(self.store, self.object, field, row)?;
                let columns = self.view.columns_of(store.class_of(row), content)?;
                let object = columns.designating(self.store, store, row, key)?;
                Some((store, object))
            }
        }
    }

    /// The value of `attr` in the copy: the value changed, else that of the object, read now
    /// in the store; absent without object.
    fn copy_value(&self, attr: AttrId) -> Value<'a> {
        if self.owner != Owner::Shown {
            // A row has no list of changes: its draft holds them.
            return match self.target() {
                Some((store, obj)) => store.get(obj, attr),
                None => Value::Unset,
            };
        }
        let Some(object) = self.object else {
            return Value::Unset;
        };
        match self.view.edits.iter().find(|(a, _)| *a == attr) {
            Some((_, value)) => value.as_value(),
            None => self.store.get(object, attr),
        }
    }

    /// The field that the interface draws for `field`, a field of the form of a class: the
    /// field typed by the path of a condition of the metamodel for this object, if there is one
    /// (a number, a date, a list), else `field` itself.
    pub fn shown_field<'f>(&self, field: &'f FieldCell) -> &'f FieldCell
    where
        'a: 'f,
    {
        self.typed_field(field.attr).unwrap_or(field)
    }

    /// The field of `attr` typed by the path of a condition for this object. The typed fields
    /// name their row as it was when they were computed: a row copied since into the draft is
    /// named again by its copy.
    fn typed_field(&self, attr: AttrId) -> Option<&'a FieldCell> {
        self.view
            .typed
            .iter()
            .find(|(owner, typed)| {
                typed.attr == attr && self.view.translate_owner(*owner) == self.owner
            })
            .map(|(_, typed)| typed)
    }

    /// The value of the field `field` in the copy, as its widget shows it: for a field typed
    /// by its path, read for its type (see `typing`).
    fn field_value(&self, field: &FieldCell) -> Value<'a> {
        let value = self.copy_value(field.attr);
        match &field.typed {
            Some(typed) => typed.shown(field, self.store, value),
            None => value,
        }
    }

    /// The value shown by the widget of a field: the text being typed, else the value of the
    /// copy; the empty value of the widget without object.
    pub fn value(&self, field: &FieldCell) -> FieldValue {
        let field = self.shown_field(field);
        if let Some((owner, attr, text)) = &self.view.typing
            && *owner == self.owner
            && *attr == field.attr
            && field.reads_on_commit()
        {
            return FieldValue::Text(text.clone());
        }
        if let Some(label) = field
            .typed
            .as_ref()
            .and_then(|typed| typed.hidden_operator(self.copy_value(field.attr)))
        {
            return FieldValue::Choice {
                selected: None,
                text: label.to_owned(),
            };
        }
        let value = self.field_value(field);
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
        self.target()
            .and_then(|(store, obj)| link_text(store, obj, cell.reference))
            .unwrap_or_default()
    }

    /// `true` if the list of `cell` can be changed: an object is shown, not in a source in
    /// read-only mode, and the reference is shown in a list.
    pub fn link_editable(&self, cell: &LinkCell) -> bool {
        self.editable() && cell.list && !self.read_only
    }

    /// The first list of `reference` in the form, groups included.
    fn link_list(&self, reference: RefId) -> Option<&'a LinkCell> {
        match self.owner {
            Owner::Shown => self.form.and_then(|grid| find_link_list(grid, reference)),
            Owner::Row { .. } | Owner::Cell { .. } => {
                self.row?.fields.iter().find_map(|f| match &f.cell {
                    FormCell::Link(link) if link.list && link.reference == reference => Some(link),
                    _ => None,
                })
            }
        }
    }

    /// The target of `reference` in the copy: the one chosen, else the link of the object, read
    /// now in the store; `None` without object or for an empty reference.
    fn copy_link(&self, reference: RefId) -> Option<LinkRef<'a>> {
        if let Owner::Row { .. } = self.owner {
            let (store, obj) = self.target()?;
            return match store.link(obj, reference) {
                // In a draft, the object of the document that the name kept designates, if any.
                Some(LinkRef::Unresolved(name)) => Some(
                    table::designated(self.store, store, obj, reference)
                        .map_or(LinkRef::Unresolved(name), LinkRef::Object),
                ),
                link => link,
            };
        }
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

    /// The entry of an object that `reference` can designate, with its icon and its name.
    fn object_entry(&self, reference: RefId, obj: ObjectId, selected: bool) -> LinkEntry {
        LinkEntry {
            target: LinkTarget::Object(obj),
            icon: (self.view.names.as_ref())
                .and_then(|names| names.icons.icon(self.store, obj, self.images)),
            text: self.view.target_name(self.store, reference, obj),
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
            Some(LinkRef::Object(obj)) => self.object_entry(cell.reference, obj, true),
            Some(LinkRef::Unresolved(identifier)) => self.unresolved_entry(identifier),
            None => Self::empty_entry(true),
        }
    }

    /// The text of [`FormRef::link_choice`], without looking for its icon.
    fn link_choice_text(&self, cell: &LinkCell) -> String {
        match self.copy_link(cell.reference) {
            Some(LinkRef::Object(obj)) => self.view.target_name(self.store, cell.reference, obj),
            Some(LinkRef::Unresolved(identifier)) => self.unresolved_entry(identifier).text,
            None => String::new(),
        }
    }

    /// The entries of the list of `cell` open: the unresolved reference of the copy, if any;
    /// the empty entry, for an optional reference; then the living objects of the target class
    /// and of its subclasses, in the order of the document (a depth-first walk of the
    /// containments from the root), that the object shown may designate by the imports of its
    /// model (see [`Analysis::visible`](ortelia_model::analysis::Analysis::visible)), the
    /// current target always. Computed only while the list is open. Empty without object.
    pub fn link_candidates(&self, cell: &LinkCell) -> Vec<LinkEntry> {
        let Some(shown) = self.object else {
            return Vec::new();
        };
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
        let validation = self.validation.map(|v| v.state);
        for (obj, visible) in designable(self.store, validation, shown, cell.reference) {
            let selected = current == Some(LinkRef::Object(obj));
            if selected || visible {
                entries.push(self.object_entry(cell.reference, obj, selected));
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

    /// The button of the chooser of `field`, if the description of its attribute cites one:
    /// active if an object is shown, not in a source in read-only mode, and the chooser has an
    /// object at the top of its tree, or a folder of images. A field that cannot be typed in
    /// (`editable: false`) keeps it: its value is then only chosen.
    pub fn chooser(&self, field: &FieldCell) -> Option<ChooserButton> {
        let ready = match field.chooser.as_ref()? {
            FieldChooser::Tree { source, .. } => self.chooser_source(source).is_some(),
            FieldChooser::Image(id) => self.images_located(*id),
        };
        Some(ChooserButton {
            enabled: self.content_editable() && ready,
            feature: Feature::Attribute(field.attr),
        })
    }

    /// The button of the chooser of the list of `cell`, as [`FormRef::chooser`]. An image that
    /// no object designates is declared by its choice: the list that receives this object must
    /// accept it too.
    pub fn link_chooser(&self, cell: &LinkCell) -> Option<ChooserButton> {
        let ready = match cell.chooser.as_ref()? {
            FieldChooser::Tree { source, .. } => self.chooser_source(source).is_some(),
            FieldChooser::Image(id) => self.images_located(*id) && self.can_declare_image(*id),
        };
        Some(ChooserButton {
            enabled: self.link_editable(cell) && ready,
            feature: Feature::Reference(cell.reference),
        })
    }

    /// `true` if the folder of the images of `chooser` is known.
    fn images_located(&self, chooser: ImageChooserId) -> bool {
        self.images.is_some_and(|images| {
            let chooser = images.context.app().image_chooser(chooser);
            image_chooser::base_folder(images.context, chooser).is_some()
        })
    }

    /// `true` if an object can be added to the list of `chooser`.
    fn can_declare_image(&self, chooser: ImageChooserId) -> bool {
        self.images.is_some_and(|images| {
            let chooser = images.context.app().image_chooser(chooser);
            let holders = list_holders(images.context, chooser.list());
            !holders.is_empty() && !self.edits_list(&holders)
        })
    }

    /// The intent of a click on `button`: opens the choice dialog of its field.
    pub fn chooser_intent(&self, button: &ChooserButton) -> Intent {
        Intent::OpenChooser {
            view: self.view.id.clone(),
            owner: self.owner,
            feature: button.feature,
        }
    }

    /// The object at the top of the tree of a chooser of source `source`: from the object shown,
    /// even for a field of a row, but for its origins, looked for from the object of the field.
    fn chooser_source(&self, source: &ChooserSource) -> Option<ObjectId> {
        let place = self.place().or_else(|| match self.owner {
            // The object of a cell does not exist before its first value: from the row that
            // would hold it.
            Owner::Cell { field, row, .. } => {
                let object = row;
                self.owned(Owner::Row { field, object }).place()
            }
            _ => None,
        })?;
        self.source_from(place, source)
    }

    /// The object of the document at the top of the tree of a chooser of source `source`, for a
    /// field of the object at `place`, in the working copy.
    fn source_from(&self, place: Place, source: &ChooserSource) -> Option<ObjectId> {
        let ChooserSource::Origins(origins) = source else {
            return chooser::source_object(self.store, self.object?, source);
        };
        let mut place = place;
        let origin = loop {
            let (store, obj) = self.at(place);
            match chooser::matching_origin(store.model(), origins, store.class_of(obj)) {
                Some(origin) => break origin,
                None => place = self.container(place)?,
            }
        };
        for &reference in &origin.path {
            place = self.step(place, reference)?;
        }
        match place {
            Place::Document(obj) => Some(obj),
            // An object of a draft is not in the document that the dialog shows.
            Place::Draft(..) => None,
        }
    }

    /// The place of the object whose fields this form reads.
    fn place(&self) -> Option<Place> {
        let (_, obj) = self.target()?;
        // A content copied has its objects in its draft only.
        let field = (self.owner.content_field()).filter(|&field| self.view.draft(field).is_some());
        Some(match field {
            Some(field) => Place::Draft(field, obj),
            None => Place::Document(obj),
        })
    }

    /// The store and the object of `place`.
    fn at(&self, place: Place) -> (&'a Store, ObjectId) {
        match place {
            Place::Document(obj) => (self.store, obj),
            Place::Draft(field, obj) => {
                let draft = self.view.draft(field).expect("the draft of the place");
                (draft.store(), obj)
            }
        }
    }

    /// The container of `place`: above a draft, the object shown.
    fn container(&self, place: Place) -> Option<Place> {
        let (store, obj) = self.at(place);
        let (parent, _) = store.container(obj)?;
        Some(match place {
            Place::Document(_) => Place::Document(parent),
            Place::Draft(field, _) => {
                if self.view.draft(field)?.holder() == parent {
                    Place::Document(self.object?)
                } else {
                    Place::Draft(field, parent)
                }
            }
        })
    }

    /// The object that the single reference `reference` of `place` reaches in the working copy.
    fn step(&self, place: Place, reference: RefId) -> Option<Place> {
        let (store, obj) = self.at(place);
        let shown = self.is_shown(place);
        if store.model().reference(reference).is_containment() {
            if shown && let Some(draft) = self.view.draft(reference) {
                let head = draft.heads().first()?;
                return Some(Place::Draft(reference, *head));
            }
            let child = *store.children(obj, reference).first()?;
            return Some(match place {
                Place::Document(_) => Place::Document(child),
                Place::Draft(field, _) => Place::Draft(field, child),
            });
        }
        let target = if shown {
            match self.owned(Owner::Shown).copy_link(reference)? {
                LinkRef::Object(target) => Some(target),
                LinkRef::Unresolved(_) => None,
            }
        } else {
            table::designated(self.store, store, obj, reference)
        };
        target.map(Place::Document)
    }

    /// The class of context of the condition of this form, in the model of the analysis: that
    /// compiled from the source of the chooser of its path (that of its `In` for a value among).
    /// `None` for another object.
    fn condition_class(
        &self,
        conditions: &typing::Conditions,
        context: &TypingContext<'_>,
    ) -> Option<ClassId> {
        let place = self.place()?;
        let (store, obj) = self.at(place);
        let (attr, of_container) = conditions.typing_path(store, obj)?;
        let place = if of_container {
            self.container(place)?
        } else {
            place
        };
        let (store, obj) = self.at(place);
        let model = store.model();
        let feature = Feature::Attribute(attr);
        let described =
            (context.app).feature_of(model, self.view.set, store.class_of(obj), feature);
        match described.and_then(|f| f.chooser) {
            Some(CitedChooser::Tree(id)) => {
                let source = self.source_from(place, &context.app.chooser(id).source)?;
                context.validation.class_of_object(source)
            }
            _ => typing::context_class(context, self.store, self.object?),
        }
    }

    /// The field of `feature` whose choice dialog opens, if its button is active: its chooser,
    /// and its value in the copy, as the field shows it.
    pub(crate) fn chooser_field(&self, feature: Feature) -> Option<OpenField> {
        let (chooser, button, current) = match self.labelled(feature)?.1 {
            FormCell::Widget(field) => {
                let text = match self.value(field) {
                    FieldValue::Text(text) => text,
                    _ => String::new(),
                };
                let button = self.chooser(field)?;
                (field.chooser.as_ref()?, button, CurrentValue::Text(text))
            }
            FormCell::Link(link) => {
                let target = match self.copy_link(link.reference) {
                    Some(LinkRef::Object(obj)) => Some(obj),
                    _ => None,
                };
                let button = self.link_chooser(link)?;
                (link.chooser.as_ref()?, button, CurrentValue::Target(target))
            }
            _ => return None,
        };
        if !button.enabled {
            return None;
        }
        Some(match chooser {
            FieldChooser::Tree { id, source } => OpenField::Tree(TreeField {
                chooser: *id,
                source: self.chooser_source(source)?,
                current,
                filter: self.path_filter(feature),
                from: self.object?,
            }),
            FieldChooser::Image(id) => OpenField::Image {
                chooser: *id,
                current,
            },
        })
    }

    /// The filter of the dialog of the field of `feature`: for the second path of a comparison
    /// of attributes, the attributes of the type of the first (design D8); `None` for another
    /// field, or if the first path designates no attribute.
    fn path_filter(&self, feature: Feature) -> Option<chooser::PathFilter> {
        let Feature::Attribute(attr) = feature else {
            return None;
        };
        let conditions = self.view.conditions.as_ref()?;
        let (analysis, class) = self.view.typing_class(self.owner)?;
        let (store, obj) = self.target()?;
        let path_attr = conditions.path_of_other(store, obj, attr)?;
        let Value::Str(path) = self.copy_value(path_attr) else {
            return None;
        };
        let attr_type = resolve_attribute(analysis, class, path).ok()?.attr_type;
        Some(chooser::PathFilter {
            analysis: analysis.clone(),
            class,
            attr_type,
        })
    }

    /// The label of the field of `feature`: the title of its choice dialog.
    pub(crate) fn field_label(&self, feature: Feature) -> Option<&'a str> {
        self.labelled(feature).map(|(label, _)| label)
    }

    /// The intents that write `answer` in the field of `feature`: the text of a path, even in a
    /// field that cannot be typed in, or the target chosen in the list, as the user would.
    pub(crate) fn answer_intents(&self, feature: Feature, answer: Answer) -> Vec<Intent> {
        match (self.labelled(feature).map(|(_, cell)| cell), answer) {
            (Some(FormCell::Widget(field)), Answer::Path(text)) => {
                vec![self.chosen_intent(field, text)]
            }
            (Some(FormCell::Link(link)), Answer::Object(obj)) => self
                .link_intent(link, LinkTarget::Object(obj))
                .into_iter()
                .collect(),
            _ => Vec::new(),
        }
    }

    /// The attribute that identifies the object of this form, if the object is of the class
    /// `class` and has no identifier yet in the copy.
    pub(crate) fn missing_identifier(&self, class: ClassId) -> Option<AttrId> {
        let (store, obj) = self.target()?;
        let model = store.model();
        let own = store.class_of(obj);
        let identifier = model.class(own).identifier()?;
        let empty = matches!(self.copy_value(identifier), Value::Unset | Value::Str(""));
        (empty && model.is_subclass_of(own, class)).then_some(identifier)
    }

    /// `true` if `name`, given as identifier to the object of this form, which has none in the
    /// copy, would be taken: see [`Store::is_name_taken`] and [`Draft::is_name_taken`]. The name
    /// that it has itself in the document is free.
    pub(crate) fn is_name_taken(&self, name: &str) -> bool {
        match (self.place(), self.object) {
            (Some(Place::Document(obj)), _) => {
                let Some((parent, _)) = self.store.container(obj) else {
                    return false;
                };
                self.store.identifier_of(obj) != Some(name)
                    && (self.store).is_name_taken(parent, self.store.class_of(obj), name)
            }
            (Some(Place::Draft(field, obj)), Some(parent)) => (self.view.draft(field))
                .is_some_and(|draft| draft.is_name_taken(self.store, parent, obj, name)),
            _ => false,
        }
    }

    /// The intent that writes the text `text`, answer of a choice dialog, in `field`. The file of
    /// an image also gives its identifier to an object without any.
    pub fn chosen_intent(&self, field: &FieldCell, text: String) -> Intent {
        let identifier = match (&field.chooser, self.images) {
            (Some(FieldChooser::Image(id)), Some(images)) => {
                let chooser = images.context.app().image_chooser(*id);
                image_chooser::identifier_given(*self, chooser, field.attr, &text)
            }
            _ => None,
        };
        self.intent(FormIntent::Chosen {
            attr: field.attr,
            value: OwnedValue::Str(text),
            identifier,
        })
    }

    /// The first field of `feature` of this form, groups included, with its label.
    fn labelled(&self, feature: Feature) -> Option<(&'a str, &'a FormCell)> {
        match self.owner {
            Owner::Shown => find_labelled(self.form?, feature),
            Owner::Row { .. } | Owner::Cell { .. } => self
                .row?
                .fields
                .iter()
                .find(|f| shows(&f.cell, feature))
                .map(|f| (f.label.as_str(), &f.cell)),
        }
    }

    /// The intent `intent` of this form.
    pub fn intent(&self, intent: FormIntent) -> Intent {
        Intent::form(&self.view.id, owned_intent(self.owner, intent))
    }

    /// The same form, that reads the fields of `owner`.
    pub(crate) fn owned(self, owner: Owner) -> FormRef<'a> {
        let owner = self.view.translate_owner(owner);
        let scoped = FormRef {
            owner,
            row: None,
            ..self
        };
        let row = match owner {
            Owner::Shown => None,
            Owner::Row { .. } => scoped
                .target()
                .and_then(|(store, obj)| content::row_form(&self.view.rows, store.class_of(obj))),
            // Even without object: the field of the cell is that of the object to create.
            Owner::Cell {
                field,
                row,
                content,
                ..
            } => (self.view)
                .row_object(self.store, self.object, field, row)
                .and_then(|(store, row)| self.view.columns_of(store.class_of(row), content))
                .map(|columns| &columns.form),
        };
        FormRef { row, ..scoped }
    }

    /// The form of the object of the row `row` of `cell`: its fields are read, and their
    /// intents made, as those of the object shown.
    pub fn row(&self, cell: &ContentCell, row: &RowLine) -> FormRef<'a> {
        self.owned(Owner::Row {
            field: self.content_field(cell),
            object: row.object,
        })
    }

    /// The lines of the content of `cell`, from top to bottom; none without object. In a source
    /// in read-only mode, without the buttons that add, remove or move. The rows that a table
    /// shows, filtered and sorted, are those of [`FormRef::table_rows`].
    pub fn content_lines(&self, cell: &ContentCell) -> Cow<'a, [ContentLine]> {
        if self.object.is_none() {
            return Cow::Borrowed(&[]);
        }
        self.readable(self.view.lines_of(&self.content_path(cell)).unwrap_or(&[]))
    }

    /// `lines`, without their buttons in a source in read-only mode.
    fn readable(&self, lines: &'a [ContentLine]) -> Cow<'a, [ContentLine]> {
        // Read every frame: borrowed, copied only for the read-only mode.
        if !self.read_only {
            return Cow::Borrowed(lines);
        }
        lines
            .iter()
            .filter(|line| !matches!(line, ContentLine::Add(_)))
            .cloned()
            .map(|mut line| {
                if let ContentLine::Row(row) = &mut line {
                    row.moves = None;
                    row.removable = false;
                }
                line
            })
            .collect()
    }

    /// The row form of `class`: the fields of a row.
    pub fn row_form(&self, class: ClassId) -> Option<&'a RowForm> {
        content::row_form(&self.view.rows, class)
    }

    /// The classes the containment reference `reference` accepts, in the order of the model,
    /// with their labels: the list of the classes of a row, and the button that adds.
    pub fn content_classes(&self, reference: RefId) -> &'a [(ClassId, String)] {
        self.view
            .classes
            .iter()
            .find(|(r, _)| *r == reference)
            .map_or(&[][..], |(_, classes)| classes)
    }

    /// `true` if the contents can be changed, and a value chosen in a choice dialog: an object
    /// is shown, not in a source in read-only mode.
    pub fn content_editable(&self) -> bool {
        self.editable() && !self.read_only
    }

    /// The intent of the choice of `class` (`None`: the empty entry) at `slot` of `cell`.
    pub fn class_intent(&self, cell: &ContentCell, slot: Slot, class: Option<ClassId>) -> Intent {
        self.intent(FormIntent::ContentClass {
            field: self.content_field(cell),
            slot,
            class,
        })
    }

    /// The intent of the button `add` of `cell`, for an object of class `class`.
    pub fn add_intent(&self, cell: &ContentCell, add: &AddLine, class: ClassId) -> Intent {
        self.intent(FormIntent::ContentAdd {
            field: self.content_field(cell),
            parent: add.parent,
            reference: add.reference,
            class,
        })
    }

    /// The intent of the button that removes the object of `row`.
    pub fn remove_intent(&self, cell: &ContentCell, row: &RowLine) -> Intent {
        self.intent(FormIntent::ContentRemove {
            field: self.content_field(cell),
            object: row.object,
        })
    }

    /// The intent of the button that moves the object of `row` up (`up`) or down.
    pub fn move_intent(&self, cell: &ContentCell, row: &RowLine, up: bool) -> Intent {
        self.intent(FormIntent::ContentMove {
            field: self.content_field(cell),
            object: row.object,
            up,
        })
    }

    /// The intent of a click on the box of the literal `literal` of `row`, a value among of an
    /// enum: checks it (`on`) or unchecks it.
    pub fn literal_intent(
        &self,
        cell: &ContentCell,
        row: &RowLine,
        literal: &str,
        on: bool,
    ) -> Intent {
        self.intent(FormIntent::ContentLiteral {
            field: self.content_field(cell),
            object: row.object,
            literal: literal.to_owned(),
            on,
        })
    }

    /// The intent of a text typed in a field.
    pub fn type_intent(&self, field: &FieldCell, text: String) -> Intent {
        self.intent(FormIntent::Type {
            attr: field.attr,
            text,
        })
    }

    /// The number of the request to give the focus to the first field, if the object shown was
    /// just created: it takes it once per number.
    pub fn focus_request(&self) -> Option<u64> {
        let (object, number) = self.view.focus?;
        (self.view.object == Some(object)).then_some(number)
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
        if self
            .view
            .calendar
            .is_some_and(|c| c.attr == field.attr && c.owner == self.owner)
        {
            self.intent(FormIntent::CloseCalendar)
        } else {
            self.intent(FormIntent::OpenCalendar { attr: field.attr })
        }
    }

    /// The calendar of the field, if it is the one open.
    pub fn calendar(&self, field: &FieldCell) -> Option<CalendarViewModel> {
        let field = self.shown_field(field);
        let state = self
            .view
            .calendar
            .filter(|c| c.attr == field.attr && c.owner == self.owner)?;
        self.object?;
        let first = Date::new(state.year, state.month, 1).ok()?;
        let selected = match self.field_value(field) {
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
            owner: self.owner,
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
    owner: Owner,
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
        Intent::form(&self.view, owned_intent(self.owner, intent))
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

/// The first list of `reference` in `grid`.
fn find_link_list(grid: &FormGrid, reference: RefId) -> Option<&LinkCell> {
    grid.every_cell().find_map(|(_, cell)| match cell {
        FormCell::Link(link) if link.list && link.reference == reference => Some(link),
        _ => None,
    })
}

/// `true` if `cell` is the widget or the list of `feature`.
fn shows(cell: &FormCell, feature: Feature) -> bool {
    match (cell, feature) {
        (FormCell::Widget(field), Feature::Attribute(attr)) => field.attr == attr,
        (FormCell::Link(link), Feature::Reference(reference)) => link.reference == reference,
        _ => false,
    }
}

/// The first field of `feature` in `grid`, with the text of its label.
fn find_labelled(grid: &FormGrid, feature: Feature) -> Option<(&str, &FormCell)> {
    grid.every_cell().find_map(|(grid, cell)| {
        let label_cell = match cell {
            FormCell::Widget(field) if shows(cell, feature) => field.label_cell,
            FormCell::Link(link) if shows(cell, feature) => link.label_cell,
            _ => return None,
        };
        match &grid.cells[label_cell] {
            FormCell::Label(text) => Some((text.as_str(), cell)),
            _ => None,
        }
    })
}

/// The fields of a grid, in its order.
fn form_fields(grid: &FormGrid) -> impl Iterator<Item = &FieldCell> {
    grid.every_cell().filter_map(|(_, cell)| match cell {
        FormCell::Widget(field) => Some(field),
        _ => None,
    })
}

/// The first field of `attr` in `grid`.
fn find_field(grid: &FormGrid, attr: AttrId) -> Option<&FieldCell> {
    form_fields(grid).find(|field| field.attr == attr)
}

#[cfg(test)]
pub(crate) mod tests;
