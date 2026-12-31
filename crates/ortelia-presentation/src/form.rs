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

mod calendar;
mod cells;
mod choosing;
mod color;
mod content;
mod creation;
mod editing;
mod layout;
mod links;
mod looks;
mod opening;
mod per_object;
mod problems;
mod refresh;
mod row_texts;
mod sizes;
mod table;
mod tree;
mod typing;
mod units;
mod view;

use std::collections::HashMap;
use std::sync::Arc;

use ortelia_config::{CheckedApp, FormSide, SetId};
use ortelia_model::document::OwnedValue;
use ortelia_model::draft::Draft;
use ortelia_model::metamodel::{AttrId, ClassId, Model, RefId};
use ortelia_model::store::{ObjectId, Store};
use ortelia_model::validation::{Edits, Problem, Severity};

use crate::broker::Event;
use crate::format::ValueFormat;
use crate::images::Images;
use crate::kept_lists::KeptLists;
use crate::labels::LabelLookup;
use crate::menu::NodeBuilder;
use crate::object_icon::ObjectIcon;
use crate::object_label::ObjectNames;
use crate::prefill::EditedClasses;
use crate::texts::{Catalog, TextLanguage};
use calendar::CalendarState;
use cells::{OwnerClasses, cell_cites, form_of, grid_cites, list_targets};
use content::GridFor;
pub use content::{
    AddLine, ContentCell, ContentForm, ContentId, ContentLine, ContentPath, Owner, RowField,
    RowForm, RowLine, Slot,
};
pub(crate) use creation::CreatorEntry;
pub use creation::{CreationField, CreatorButton};
pub use layout::{FormLayout, FormTab, TabsCell, TabsKey, TabsLayout};
pub use looks::{RowIcons, RowStyles};
use problems::FormValidation;
pub use row_texts::RowTexts;
pub use table::{AddButton, RevealedRow, TableButtons, TableCell, TableColumn};
pub(crate) use table::{designated, next_number};
pub use tree::{
    ContentTree, DropMark, DropPlace, MenuBarButton, TreeAction, TreeArrow, TreeButtons,
    TreeDetail, TreePointer,
};
pub(crate) use typing::{TypingContext, TypingTexts};
pub use units::{UnitAfter, UnitChoice};

pub use calendar::{CalendarDay, CalendarViewModel};
pub use cells::{FieldCell, FieldKind, FieldValue, FormCell, FormGrid, LinkCell, UnitLabel};
pub use links::{LinkEntry, LinkTarget};
pub use problems::{CellProblems, FormProblemSet, FormProblems};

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
    typing: Option<Typing>,
    /// The cell of a content in columns whose value was removed: once it is left, its object is
    /// removed too (see [`FormView::leave_cell`]).
    emptied: Option<Owner>,
    /// What waits until the user applied or discarded the copy, in the dialog of the unapplied
    /// changes.
    pending: Option<Pending>,
    /// `true` if the view sends on a channel the objects of the rows that open.
    sends: bool,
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
    /// The draft of each content field whose content changed, by its reference.
    drafts: Vec<(RefId, Draft)>,
    /// The revision of the document up to which the drafts are known to copy the content of the
    /// document: a later transaction that changes a copied content gives its draft up.
    drafts_revision: u64,
    /// `true` once a draft was given up, until the application reads it to open its dialog.
    content_reset: bool,
    /// The lists whose objects are not deleted one by one, built with the forms.
    kept_lists: KeptLists,
    /// The form of each class whose objects a content shows in their form, built with the forms:
    /// one per class, even for a class that contains itself, and another one for its nodes in a
    /// tree.
    object_grids: Vec<(content::GridKey, FormGrid)>,
    /// The contents whose drafts were prepared for their rows without any change.
    prepared: Vec<RefId>,
    /// The tables of the object shown that have a row per object, found with the layout.
    per_object: Vec<per_object::PerObject>,
    /// The tables that show the form of their row selected, in the forms of other rows included,
    /// found with the layout.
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
    /// The sizes that the user gave to the lists shown with the form of their row.
    sizes: sizes::ListSizes,
    /// The units that the user chose for a field alone.
    units: units::FieldUnits,
    /// `true` if the unit of the coordinates changed: the texts are made again at the end of the
    /// intent, by [`FormView::relabel`].
    stale_texts: bool,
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
    /// The number of this view: another one once the design mode built it again.
    build: u64,
    /// The number of the changes of the texts of the contents (see
    /// [`FormRef::content_version`]).
    content_version: u64,
    /// What the conditions of its rows that compare them to their neighbours found, until the
    /// values change.
    answers: looks::KeptAnswers,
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

/// What waits for the answer of the dialog of the unapplied changes.
#[derive(Debug)]
enum Pending {
    /// To show what a `Select` received asks.
    Show(Received),
    /// To open the row selected of the table of this path (see `opening`).
    Open(ContentPath),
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

/// The text being typed in a field of `attr` of `owner`, not read yet.
#[derive(Debug)]
struct Typing {
    owner: Owner,
    attr: AttrId,
    text: String,
    /// See [`FormIntent::Type`].
    format: Option<Box<ValueFormat>>,
}

/// What an interaction with a form asks, applied by the form of its view.
#[derive(Debug, Clone, PartialEq)]
pub enum FormIntent {
    /// The text of a field changed: kept as typed (number, date), or set at once (text). `format`
    /// is that of the field where it is typed, which reads it: an attribute may have several
    /// fields, in different units. `None`: that of the first one.
    Type {
        attr: AttrId,
        text: String,
        format: Option<Box<ValueFormat>>,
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
    /// receives, having none yet.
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
    /// Gives the size `size`, in points, to the list of `reference` shown with the form of its row
    /// on the side `side`; `None`: the size it starts with.
    ResizeList {
        reference: RefId,
        side: FormSide,
        size: Option<f32>,
    },
    /// Shows the value of `attr` in the unit of name `unit` in the fields of this view that have a
    /// list of units, instead of `former`, the one chosen before; `None`: the unit by default. For a
    /// coordinate, all those of the view.
    ChooseUnit {
        attr: AttrId,
        former: Option<String>,
        unit: Option<String>,
    },
    /// Selects the row of key `row` ([`RowLine::key`]) of the table of `path`; with `reveal`, the
    /// interface scrolls to it.
    ContentSelect {
        path: ContentPath,
        row: ContentId,
        reveal: bool,
    },
    /// Selects the row of key `row` of the table of `path`, whose rows open, and sends its object on
    /// the channel of the view.
    ContentOpen {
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

/// The forms of a form view, according to whether it declares its class.
#[derive(Debug)]
enum Forms {
    /// The class declared by the view, and its form: an object of another class is not shown.
    Declared(ClassId, FormGrid),
    /// No class declared: one form per concrete class of the model, in the order of the model;
    /// an object of any class is shown, in the form of its class.
    PerClass(Vec<(ClassId, FormGrid)>),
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
            sends: false,
            calendar: None,
            banner,
            names: None,
            layout: None,
            tabs: Vec::new(),
            copy_changes: 0,
            layout_key: None,
            build: table::next_number(),
            drafts: Vec::new(),
            drafts_revision: 0,
            content_reset: false,
            kept_lists: KeptLists::default(),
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
            sizes: sizes::ListSizes::default(),
            units: units::FieldUnits::default(),
            stale_texts: false,
            tables_changed: false,
            text_typed: false,
            received: None,
            section_created: None,
            focus: None,
            revealed: None,
            content_version: 0,
            answers: looks::KeptAnswers::default(),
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
        lookup.show_coordinates(self.units.coordinates());
        self.build_forms(app, model, lookup);
        lookup.show_coordinates(None);
        self.stale_texts = false;
        // Computed again by the next refresh, with the analysis and the texts of the language.
        self.layout_key = None;
        self.drafts_key = None;
        if let Some(names) = &mut self.names {
            names.relabel(app, model, lookup);
        }
    }

    /// `true` if [`FormView::relabel`] is to be called: the coordinates are shown in another unit.
    pub(crate) fn has_stale_texts(&self) -> bool {
        self.stale_texts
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
    fn object_grid(&self, class: ClassId, place: GridFor) -> Option<&FormGrid> {
        let found = (self.object_grids.iter()).find(|((c, kind), _)| *c == class && *kind == place);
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
        let mut senders = app.channels.iter().flat_map(|channel| &channel.senders);
        self.sends = self.created.is_none() && senders.any(|sender| *sender == self.id);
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
        self.kept_lists = KeptLists::new(app, model, self.set);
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
        // The conditions are known by their address.
        self.forget_answers();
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
    pub(crate) fn receive(&mut self, event: &Event, store: &Store) -> bool {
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
        let shows =
            object.is_some_and(|obj| store.is_alive(obj) && self.grid_for(store, obj).is_some());
        let received = Received { object, line };
        let form = self.read(store);
        let same_object = received.object.is_some() && received.object == form.object();
        if form.modified() && !same_object {
            self.pending = Some(Pending::Show(received));
            return shows;
        }
        if same_object && received.line.is_some() {
            // Its row is about to be selected.
            self.leave_field(store);
        }
        self.show(&received);
        shows
    }

    /// Asks its first field to take the focus, if it shows `obj`, just created, or will once the
    /// dialog of the unapplied changes is answered.
    pub(crate) fn focus_created(&mut self, obj: ObjectId) {
        let pending = match &self.pending {
            Some(Pending::Show(received)) => received.object,
            Some(Pending::Open(_)) | None => None,
        };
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

/// What the layout of a form depends on (see `FormView::layout_key`).
type LayoutKey = (Option<ObjectId>, u64, u64, u64);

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
    /// The images of the objects named, and what the buttons of the image and file choosers need;
    /// `None`: only the icons declared, and no such button is active.
    images: Option<Images<'a>>,
}

#[cfg(test)]
pub(crate) mod tests;
