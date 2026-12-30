//! The content field of a form: the objects of a containment reference of the object shown, in
//! rows, each with the list of its class, its fields and its buttons (specification
//! `form-contents`).
//!
//! The rows are read in the document as long as the content has not changed: showing a content
//! copies nothing. The first change of a content (a class chosen, an object added, removed or
//! moved, a value) copies it into a [`Draft`], and changes the draft; Apply grafts each draft in
//! place of its branch, in the transaction of the other values.
//!
//! An object of a row is named by a [`ContentId`]: its identifier in the document, or in the
//! draft, which has a store of its own. An identifier of the document received while the draft
//! exists is translated by the draft ([`FormView::translate`]).

use std::collections::HashMap;
use std::sync::Arc;

use ortelia_config::{
    CheckedApp, CheckedColumn, CheckedContentField, CheckedContentWidget, CheckedElement,
    CheckedField, CheckedGrid, CheckedMenuEntry, CheckedStyleSection, CheckedWidget, FormSide,
    SetId, Shown, TableOptions, default_widget, default_widget_of,
};
use ortelia_model::condition::{CheckedCondition, Evaluator};
use ortelia_model::document::{Change, Document, OwnedValue, Target};
use ortelia_model::draft::Draft;
use ortelia_model::metamodel::{AttrId, ClassId, Model, RefId};
use ortelia_model::store::{ObjectId, Store};
use ortelia_model::validation::{Edits, Feature, Severity, validate_in_draft};

use super::cells::{Builder, checked_form, spec};
use super::choosing::Place;
use super::creation::Created;
use super::layout::{Around, Placer};
use super::table::{ColumnsContent, designated};
use super::tree::{TreeFill, TreeHead};
use super::{CalendarState, FormCell, FormGrid, FormIntent, FormRef, FormView, form_of};
use crate::Intent;
use crate::format::Conventions;
use crate::grid::CellSpec;
use crate::labels::LabelLookup;
use crate::prefill::{self, Prefilled};
use crate::table::SortCriteria;
use crate::validation::ValidationState;

/// An object of a content: in the document while its content has not changed, in the draft of
/// the content after. A sum type, like a `std::variant` in C++: an identifier of the document
/// never passes for one of the draft, whose store starts at zero.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ContentId {
    Document(ObjectId),
    Draft(ObjectId),
}

impl ContentId {
    /// The object `obj` of the same store.
    pub(super) fn beside(self, obj: ObjectId) -> ContentId {
        match self {
            ContentId::Document(_) => ContentId::Document(obj),
            ContentId::Draft(_) => ContentId::Draft(obj),
        }
    }
}

/// A content of the object shown, by the references that lead to it: that of the object shown
/// first, then those of the objects shown in a form in its place. Each one but the last is
/// single: the path designates one content.
///
/// It changes neither when the content is copied in a draft, nor when Apply replaces its objects:
/// what is kept under it needs no translation, as it would under the identifier of an object.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ContentPath(Vec<RefId>);

impl ContentPath {
    /// The reference of the object shown: that of the draft that holds the content.
    pub(super) fn root(&self) -> RefId {
        self.0[0]
    }

    /// The reference that holds the objects of the content.
    pub(super) fn reference(&self) -> RefId {
        self.0[self.0.len() - 1]
    }

    pub(super) fn references(&self) -> &[RefId] {
        &self.0
    }

    /// `true` if it leads to a content of an object of the content `other`.
    pub(super) fn is_under(&self, other: &ContentPath) -> bool {
        self.0.len() > other.0.len() && self.0.starts_with(&other.0)
    }

    /// The references from `top` to `obj`, both of `store`; `None` if `top` does not contain it.
    pub(super) fn of(store: &Store, top: ObjectId, obj: ObjectId) -> Option<ContentPath> {
        let mut references = Vec::new();
        let mut current = obj;
        while current != top {
            let (parent, reference) = store.container(current)?;
            references.push(reference);
            current = parent;
        }
        references.reverse();
        (!references.is_empty()).then_some(ContentPath(references))
    }

    /// The content `reference` of the object of the content `path`, or of the object shown.
    pub(super) fn under(path: Option<&ContentPath>, reference: RefId) -> ContentPath {
        let mut references = path.map_or_else(Vec::new, |path| path.0.clone());
        references.push(reference);
        ContentPath(references)
    }
}

/// Where a class is chosen in a content: the object of a row, or the empty single reference
/// `reference` of `parent` (`None`: the object shown).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Slot {
    Object(ContentId),
    Empty {
        parent: Option<ContentId>,
        reference: RefId,
    },
}

/// Who a field of a form belongs to: the object shown, the object of a row of the content field
/// of the reference `field`, or that of a cell of this row. The text being typed and the calendar
/// open are kept under it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Owner {
    Shown,
    Row {
        field: RefId,
        object: ContentId,
    },
    /// The object that designates `key` in the content `content`, in columns, of the row `row`:
    /// named by its place, for it may not exist yet.
    Cell {
        field: RefId,
        row: ContentId,
        content: RefId,
        key: ObjectId,
    },
}

impl Owner {
    /// The content field of a row or of a cell.
    pub(super) fn content_field(self) -> Option<RefId> {
        match self {
            Owner::Shown => None,
            Owner::Row { field, .. } | Owner::Cell { field, .. } => Some(field),
        }
    }
}

/// A content shown in the form of its object (widget `ContentForm`), as the interface draws it:
/// its box or the list of its classes, then the form of its object.
pub struct ContentForm<'a> {
    /// The intent of a click on the box, for a reference of a single class: creates the object, or
    /// removes it with its content. `None`: the list of the classes takes its place.
    pub toggle: Option<Intent>,
    /// Where the class is chosen.
    pub slot: Slot,
    /// The class of the object; `None` without object.
    pub class: Option<ClassId>,
    /// The form of the object, whose cells are placed by [`super::FormLayout::object`]; `None`
    /// without object.
    pub object: Option<FormRef<'a>>,
}

/// The widget of a content field: the containment reference whose objects it shows, and how.
#[derive(Debug, Clone)]
pub struct ContentCell {
    reference: RefId,
    display: Display,
    /// For a table or a tree, where the form of its object selected is; `None`: no such form.
    form_side: Option<FormSide>,
}

/// How a content field shows its objects.
#[derive(Debug, Clone)]
enum Display {
    Rows,
    /// In a table, with what it has around its rows (widget `ContentTable`).
    Table(TableHead),
    /// Its only object in the form of its class (widget `ContentForm`), under this label;
    /// `prefill`: Ortelia fills the object that its box creates.
    Form {
        label: String,
        prefill: bool,
    },
    /// In a tree (widget `ContentTree`).
    Tree(TreeHead),
}

/// What a table has around its rows.
#[derive(Debug, Clone, Default)]
pub(super) struct TableHead {
    /// Its label: it has no cell of its own, the table being as wide as the form.
    label: String,
    /// Those of the section `table` that speaks for its list.
    pub(super) options: TableOptions,
    /// The sorts that the sections `table` give to its list: the first one that has a column is its
    /// first sort, as in a view.
    pub(super) first_sorts: Vec<SortCriteria>,
    /// The entries after its buttons, as declared.
    pub(super) toolbar: Vec<CheckedMenuEntry>,
    /// For a table with a row per object, the reference of its rows that designates them.
    pub(super) row_per: Option<RefId>,
}

impl ContentCell {
    /// The table of `reference` alone, for the form of a creation dialog.
    pub(super) fn table(reference: RefId) -> ContentCell {
        ContentCell {
            reference,
            display: Display::Table(TableHead::default()),
            form_side: None,
        }
    }

    /// The containment reference shown.
    pub fn reference(&self) -> RefId {
        self.reference
    }

    /// The label of a table or of a form, to draw above it; `None` for a content shown in rows,
    /// whose label is the cell before it.
    pub fn label(&self) -> Option<&str> {
        match &self.display {
            Display::Rows => None,
            Display::Table(head) => Some(&head.label),
            Display::Form { label, .. } => Some(label),
            Display::Tree(head) => Some(&head.label),
        }
    }

    /// What the table has around its rows; `None` for a content that is not in a table.
    pub(super) fn head(&self) -> Option<&TableHead> {
        match &self.display {
            Display::Table(head) => Some(head),
            _ => None,
        }
    }

    /// `true` for a content shown in a table.
    pub fn is_table(&self) -> bool {
        self.head().is_some()
    }

    /// `true` for a content whose object is shown in its form (see [`FormRef::content_form`]).
    pub fn is_form(&self) -> bool {
        matches!(self.display, Display::Form { .. })
    }

    /// `true` if Ortelia fills the object that its box creates (see `prefill`).
    pub(super) fn is_prefilled(&self) -> bool {
        matches!(self.display, Display::Form { prefill: true, .. })
    }

    /// For a table with a row per object, the reference of its rows that designates them.
    pub(crate) fn row_per(&self) -> Option<RefId> {
        self.head()?.row_per
    }

    /// For a table or a tree, where the form of its object selected is; `None`: no such form.
    pub fn form_side(&self) -> Option<FormSide> {
        self.form_side
    }

    /// `true` for a table with the form of its row selected (see [`FormRef::row_detail`]).
    pub fn has_row_form(&self) -> bool {
        self.is_table() && self.form_side.is_some()
    }

    /// `true` for a tree with the form of its node selected (see [`FormRef::tree_detail`]).
    pub fn has_node_form(&self) -> bool {
        self.is_tree() && self.form_side.is_some()
    }

    /// Which form of their class its objects are shown in, if they are.
    pub(super) fn grid_for(&self) -> Option<GridFor> {
        match &self.display {
            Display::Form { .. } => Some(GridFor::Content),
            Display::Tree(_) => self.form_side.map(|_| GridFor::Node),
            Display::Table(head) => self.form_side.map(|_| GridFor::Row(head.row_per)),
            Display::Rows => None,
        }
    }

    /// `true` for a content shown in a tree (see [`FormRef::content_tree`]).
    pub fn is_tree(&self) -> bool {
        self.tree_head().is_some()
    }

    /// What the tree has above its nodes; `None` for a content that is not in a tree.
    pub(super) fn tree_head(&self) -> Option<&TreeHead> {
        match &self.display {
            Display::Tree(head) => Some(head),
            _ => None,
        }
    }

    /// `true` for a table whose rows begin with the icon of their object: it has a column for
    /// them, before the others (see [`FormRef::row_icons`]).
    pub fn has_row_icons(&self) -> bool {
        self.head().is_some_and(|table| table.options.object_icon)
    }

    /// `true` for a table that shows the headers of its columns.
    pub fn has_header(&self) -> bool {
        self.head().is_some_and(|table| table.options.header)
    }

    /// `true` if the user changes the width of the columns of this table.
    pub fn is_resizable(&self) -> bool {
        self.head().is_some_and(|table| table.options.resizable)
    }
}

/// The form of a row, for one class: the fields of the form of the class one after the other,
/// groups flattened, without separator nor fixed text, then its content fields apart. Built at
/// the opening, and again at each change of language.
#[derive(Debug, Default)]
pub struct RowForm {
    /// Those of the form, then those of the columns of `section`.
    pub fields: Vec<RowField>,
    /// The content fields.
    pub(super) contents: Vec<RowContent>,
    /// The fields and the content fields, in the order of the form.
    pub(super) order: Vec<RowPart>,
    /// The columns that the section `table` of the class gives to a table; `None`: the fields of
    /// the form.
    pub(super) section: Option<RowSection>,
    /// The section `style` of the class, for the rows of a table.
    pub(super) style: Option<Arc<CheckedStyleSection>>,
}

/// What the section `table` of its class gives to the rows of a table.
#[derive(Debug)]
pub(super) struct RowSection {
    /// The index of the field of its first column: the others follow it.
    pub(super) first: usize,
    /// The width of each column, in points; `None`: that of its texts.
    pub(super) widths: Vec<Option<f32>>,
}

/// A field or a content field of a row form, by its index among them.
#[derive(Debug, Clone, Copy)]
pub(super) enum RowPart {
    Field(usize),
    Content(usize),
}

/// A content field of a row.
#[derive(Debug)]
pub(super) struct RowContent {
    pub(super) reference: RefId,
    /// Its label, empty if it is never shown (see [`Builder::label_contents`]), and the key of
    /// the one declared by the field.
    pub(super) label: String,
    pub(super) key: Option<String>,
    /// The conditions under which it is shown: that of the field and those of its groups, all
    /// of which must hold.
    visible: Vec<Arc<CheckedCondition>>,
    /// For the widget `ContentColumns`: its objects are cells of the row in a table.
    pub(super) columns: Option<ColumnsContent>,
    /// For the widget `ContentForm`: the cell of its box, a column of a table with a row per
    /// object.
    pub(super) check: Option<FormCell>,
}

impl RowContent {
    /// `true` for a list: a button adds to it.
    fn is_list(&self, model: &Model) -> bool {
        model.reference(self.reference).is_many()
    }
}

impl RowForm {
    fn push_field(&mut self, field: RowField) {
        self.order.push(RowPart::Field(self.fields.len()));
        self.fields.push(field);
    }

    fn push_content(&mut self, content: RowContent) {
        self.order.push(RowPart::Content(self.contents.len()));
        self.contents.push(content);
    }

    /// Removes the buttons that open a dialog after its fields.
    pub(super) fn remove_buttons(&mut self) {
        let columns = self.contents.iter_mut().filter_map(|c| c.columns.as_mut());
        let cells = columns.flat_map(|c| &mut c.form.fields);
        for field in self.fields.iter_mut().chain(cells) {
            match &mut field.cell {
                FormCell::Widget(field) => (field.chooser, field.creator) = (None, None),
                FormCell::Link(link) => (link.chooser, link.creator) = (None, None),
                _ => {}
            }
        }
    }

    /// The references that its content fields show.
    pub(super) fn content_references(&self) -> impl Iterator<Item = RefId> + '_ {
        self.contents.iter().map(|content| content.reference)
    }

    /// The indices of the fields that a row shows: in a table (`table`), those of the columns of
    /// the section, if there is one, else those of the form.
    pub(super) fn fields_in(&self, table: bool) -> std::ops::Range<usize> {
        let all = self.fields.len();
        match &self.section {
            Some(section) if table => section.first..all,
            Some(section) => 0..section.first,
            None => 0..all,
        }
    }
}

/// A field of a row: its label, then its widget.
#[derive(Debug)]
pub struct RowField {
    /// Its label, with its unit.
    pub label: String,
    /// Its label alone, for a column that it shares with a field of another unit.
    pub(super) bare_label: String,
    /// The key of the label declared by the field: two classes share a column by it.
    pub(super) key: Option<String>,
    /// A [`FormCell::Widget`] or a [`FormCell::Link`].
    pub cell: FormCell,
    /// The conditions under which it is shown: that of the field and those of its groups.
    visible: Vec<Arc<CheckedCondition>>,
    /// The style of its cells, that of the column of the section `table` for which it was made.
    pub(super) style: Option<Arc<CheckedStyleSection>>,
}

impl RowField {
    /// The property it shows.
    pub(super) fn feature(&self) -> Option<Feature> {
        match &self.cell {
            FormCell::Widget(field) => Some(Feature::Attribute(field.attr)),
            FormCell::Link(link) => Some(Feature::Reference(link.reference)),
            _ => None,
        }
    }
}

/// A line of a content, as the interface draws it, from top to bottom.
#[derive(Debug, Clone, PartialEq)]
pub enum ContentLine {
    /// An object of the content.
    Row(RowLine),
    /// An empty single reference: a row whose list of the classes has the empty entry chosen.
    Empty {
        parent: Option<ContentId>,
        reference: RefId,
        depth: usize,
    },
    /// The button that adds an object at the end of a list.
    Add(AddLine),
}

impl ContentLine {
    /// The row of an object; `None` for another line.
    pub fn row(&self) -> Option<&RowLine> {
        match self {
            ContentLine::Row(row) => Some(row),
            _ => None,
        }
    }

    /// The depth of the line in the content: its shift.
    pub fn depth(&self) -> usize {
        match self {
            ContentLine::Row(row) => row.depth,
            ContentLine::Empty { depth, .. } => *depth,
            ContentLine::Add(add) => add.depth,
        }
    }
}

/// The row of an object of a content.
#[derive(Debug, Clone, PartialEq)]
pub struct RowLine {
    pub object: ContentId,
    /// Its object as the interface names its widgets: that of the document it is a copy of,
    /// once the content is copied. The copy at the first change keeps the focus and the cursor,
    /// and another object never gets what was typed in this row.
    pub key: ContentId,
    /// 0 for an object of the reference of the field, 1 for an object it contains, and so on.
    pub depth: usize,
    pub class: ClassId,
    /// The containment reference that holds the object.
    pub reference: RefId,
    /// The indices of the fields of the row form of its class shown for the object.
    pub fields: Vec<usize>,
    /// In a table, the indices of its contents that are cells shown for the object.
    pub(super) contents: Vec<usize>,
    /// `true` for the object of a single reference: its list of the classes has the empty
    /// entry, which removes it.
    pub single: bool,
    /// The buttons that move it up and down, active or not; `None` out of an ordered list.
    pub moves: Option<(bool, bool)>,
    /// `true` for the object of a list: its button removes it.
    pub removable: bool,
    /// For a value among of an enum (a condition `In` of the metamodel), one box per literal,
    /// in their order: its name, and `true` if one of the values is this literal. The rows of
    /// those values are not shown. `None` for any other row.
    pub literals: Option<Vec<(String, bool)>>,
}

/// The button that adds an object at the end of a list.
#[derive(Debug, Clone, PartialEq)]
pub struct AddLine {
    /// The object that holds the list; `None`: the object shown.
    pub parent: Option<ContentId>,
    pub reference: RefId,
    /// The label of the list, if the object that holds it shows several of them in its row: one
    /// button under the other.
    pub label: Option<String>,
    pub depth: usize,
    /// `true` if the list holds as many objects as its upper bound: the button is disabled.
    pub full: bool,
}

/// The classes a containment reference accepts: its type and its concrete subclasses, in the
/// order of the model, with their labels.
pub(super) type ClassChoices = Vec<(RefId, Vec<(ClassId, String)>)>;

/// The content cells of `grid`.
pub(super) fn contents_of(grid: &FormGrid) -> impl Iterator<Item = &ContentCell> {
    grid.every_cell().filter_map(|(_, cell)| match cell {
        FormCell::Content(content) => Some(content),
        _ => None,
    })
}

impl<'a> FormRef<'a> {
    /// The content of `cell`, a cell of this form shown in the form of its object.
    pub fn content_form(&self, cell: &ContentCell) -> ContentForm<'a> {
        let (field, reference) = (self.content_field(cell), cell.reference);
        let place = self.place();
        let object = place.and_then(|place| self.step(place, reference));
        let class = object.map(|object| {
            let (store, obj) = self.at(object);
            store.class_of(obj)
        });
        let slot = match object {
            Some(object) => Slot::Object(object.content_id()),
            None => Slot::Empty {
                parent: (self.owner != Owner::Shown)
                    .then_some(place)
                    .flatten()
                    .map(Place::content_id),
                reference,
            },
        };
        let toggle = match self.content_classes(reference) {
            [(only, _)] => {
                let chosen = class.is_none().then_some(*only);
                Some(self.class_intent(cell, slot, chosen))
            }
            _ => None,
        };
        let form = object.zip(class).map(|(object, class)| FormRef {
            form: self.view.object_grid(class, GridFor::Content),
            layout: None,
            ..self.owned(Owner::Row {
                field,
                object: object.content_id(),
            })
        });
        ContentForm {
            toggle,
            slot,
            class,
            object: form,
        }
    }
}

/// Adds to `refs` the reference of each content cell of `grid`.
pub(super) fn content_references(grid: &FormGrid, refs: &mut Vec<RefId>) {
    for content in contents_of(grid) {
        if !refs.contains(&content.reference) {
            refs.push(content.reference);
        }
    }
}

/// Where the form of an object is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum GridFor {
    /// Under the box of its content.
    Content,
    /// Beside the tree whose node it is: without the contents that the tree shows.
    Node,
    /// Beside the table whose row it is: without the properties that the table shows, or without
    /// this reference only for a table with a row per object that it designates.
    Row(Option<RefId>),
}

/// The class of an object shown in its form, and where.
pub(super) type GridKey = (ClassId, GridFor);

/// The concrete classes of the nodes of a tree of the reference `reference`, in the order of the
/// model; `children`: the references that a node shows, by the index of its class.
pub(super) fn node_classes(
    model: &Model,
    children: &[Vec<RefId>],
    reference: RefId,
) -> Vec<ClassId> {
    let target = |reference: RefId| model.reference(reference).target();
    let reached = crate::tree::reachable_classes(model, [target(reference)], |class| {
        let shown = children[class.index()].iter();
        shown.map(|&r| (target(r), true)).collect()
    });
    (model.classes().iter().map(|class| class.id()))
        .filter(|class| reached.contains(class))
        .collect()
}

/// The forms of the classes whose objects a content of `grids` shows in their form, those that
/// these forms show themselves included; `children`: see [`node_classes`]. Without form
/// declared, that of a class is deduced from the model with its containments, as in a row:
/// nothing else would show them.
pub(super) fn object_grids(
    app: &CheckedApp,
    model: &Model,
    set: SetId,
    grids: &[&FormGrid],
    children: &[Vec<RefId>],
    lookup: &mut LabelLookup<'_>,
) -> Vec<(GridKey, FormGrid)> {
    let mut classes: Vec<GridKey> = Vec::new();
    let reached = |grid: &FormGrid, classes: &mut Vec<GridKey>| {
        for content in contents_of(grid) {
            let Some(place) = content.grid_for() else {
                continue;
            };
            let shown = match place {
                GridFor::Node => node_classes(model, children, content.reference),
                GridFor::Content | GridFor::Row(_) => {
                    let target = model.reference(content.reference).target();
                    model.concrete_classes_of(target).map(|c| c.id()).collect()
                }
            };
            for key in shown.into_iter().map(|class| (class, place)) {
                if !classes.contains(&key) {
                    classes.push(key);
                }
            }
        }
    };
    for grid in grids {
        reached(grid, &mut classes);
    }
    // A worklist: a class that contains itself is met once.
    let mut built: Vec<(GridKey, FormGrid)> = Vec::new();
    while let Some(&(class, place)) = classes.get(built.len()) {
        let left_out = match place {
            GridFor::Node => (children[class.index()].iter())
                .map(|&reference| Feature::Reference(reference))
                .collect(),
            GridFor::Row(Some(by)) => vec![Feature::Reference(by)],
            GridFor::Row(None) => table_features(app, model, set, class),
            GridFor::Content => Vec::new(),
        };
        let grid = form_of(app, model, set, class, true, &left_out, lookup);
        reached(&grid, &mut classes);
        built.push(((class, place), grid));
    }
    built
}

/// The row forms of the classes that can appear in the contents of `grids`, nested contents
/// included, and the classes each of these references accepts; for that of `created`, the class
/// created only.
pub(super) fn row_forms(
    app: &CheckedApp,
    model: &Model,
    set: SetId,
    grids: &[&FormGrid],
    children: &[Vec<RefId>],
    created: Option<Created>,
    lookup: &mut LabelLookup<'_>,
) -> (Vec<(ClassId, RowForm)>, ClassChoices) {
    let mut forms: Vec<(ClassId, RowForm)> = Vec::new();
    let mut choices = Vec::new();
    let mut refs = Vec::new();
    for grid in grids {
        content_references(grid, &mut refs);
    }
    // The nodes of the trees, whose lists no form may show.
    let trees = (grids.iter().flat_map(|grid| contents_of(grid))).filter(|cell| cell.is_tree());
    for class in trees.flat_map(|tree| node_classes(model, children, tree.reference)) {
        for &reference in &children[class.index()] {
            if !refs.contains(&reference) {
                refs.push(reference);
            }
        }
    }
    // The classes of the rows of the tables.
    let in_table: Vec<ClassId> = (grids.iter().flat_map(|grid| contents_of(grid)))
        .filter(|content| content.is_table())
        .flat_map(|table| model.concrete_classes_of(model.reference(table.reference).target()))
        .map(|class| class.id())
        .collect();
    // A worklist: the references of the nested contents are added as their classes are met.
    let mut next = 0;
    while let Some(&reference) = refs.get(next) {
        next += 1;
        let target = model.reference(reference).target();
        let classes: Vec<ClassId> = match created {
            Some(created) if created.list == reference => vec![created.class],
            _ => model.concrete_classes_of(target).map(|c| c.id()).collect(),
        };
        choices.push((
            reference,
            classes.iter().map(|&c| (c, lookup.class(c))).collect(),
        ));
        for class in classes {
            if forms.iter().any(|(c, _)| *c == class) {
                continue;
            }
            // The dialog that creates an object asks for every field of its form.
            let kind = RowsOf {
                table: in_table.contains(&class),
                section: created.is_none(),
            };
            let form = row_form_of(app, model, set, class, kind, lookup);
            for inner in form.content_references() {
                if !refs.contains(&inner) {
                    refs.push(inner);
                }
            }
            forms.push((class, form));
        }
    }
    (forms, choices)
}

/// The row form of `class`: from the form of its presentation, or of its nearest super class
/// that declares one, or else from the form deduced from the model, with its containments.
fn row_form_of(
    app: &CheckedApp,
    model: &Model,
    set: SetId,
    class: ClassId,
    kind: RowsOf,
    lookup: &mut LabelLookup<'_>,
) -> RowForm {
    let checked = &checked_form(app, model, set, class, true);
    let mut builder = Builder {
        app,
        model,
        set,
        class,
        conventions: Conventions::of(lookup.lang()),
        lookup,
        tabs_count: 0,
        left_out: &[],
    };
    let mut form = RowForm::default();
    builder.flatten(checked, &[], &mut form);
    builder.label_contents(&mut form, kind.table);
    if kind.table {
        form.style = app.style_of(model, set, class).cloned();
    }
    if kind.table
        && kind.section
        && let Some(columns) = declared_columns(app, model, set, class)
    {
        builder.add_section(&columns, checked, &mut form);
    }
    form
}

/// What the rows of a class can be.
#[derive(Clone, Copy)]
struct RowsOf {
    /// `true` if a table can show them.
    table: bool,
    /// `true` if the columns of a table are those of the section `table` of the class.
    section: bool,
}

/// The columns shown that the section `table` declares for the rows of `class`; `None`: the fields
/// of its form give them.
fn declared_columns<'a>(
    app: &'a CheckedApp,
    model: &Model,
    set: SetId,
    class: ClassId,
) -> Option<Vec<&'a CheckedColumn>> {
    let section = app.table_of(model, set, class)?;
    let columns = section.declared_columns()?.iter();
    Some(columns.filter(|column| !column.hidden).collect())
}

/// The properties of an object of `class` that a table shows: the columns of its section, or else
/// the fields of its form; then its contents in columns.
fn table_features(app: &CheckedApp, model: &Model, set: SetId, class: ClassId) -> Vec<Feature> {
    fn add(grid: &CheckedGrid, fields: bool, found: &mut Vec<Feature>) {
        for element in &grid.elements {
            match element {
                CheckedElement::Field(field) if fields => found.push(field.shown.feature()),
                CheckedElement::Content(content) if content.in_columns() => {
                    found.push(Feature::Reference(content.reference));
                }
                element => (element.grids().into_iter()).for_each(|grid| add(grid, fields, found)),
            }
        }
    }
    let columns = declared_columns(app, model, set, class);
    let mut found: Vec<Feature> = (columns.iter().flatten())
        .map(|column| column.shown.feature())
        .collect();
    let form = checked_form(app, model, set, class, true);
    add(&form, columns.is_none(), &mut found);
    found
}

/// The field of `grid` that shows `shown`, the first one, groups and tabs included, with the
/// conditions of these groups and its own.
fn field_of(grid: &CheckedGrid, shown: Shown) -> Option<(CheckedField, Vec<&CheckedCondition>)> {
    grid.elements.iter().find_map(|element| match element {
        CheckedElement::Field(field) if field.shown == shown => {
            Some((field.clone(), field.visible.iter().collect()))
        }
        CheckedElement::Group { visible, .. } | CheckedElement::Tabs { visible, .. } => {
            let found = (element.grids().into_iter()).find_map(|grid| field_of(grid, shown));
            found.map(|(field, mut conditions)| {
                conditions.extend(visible);
                (field, conditions)
            })
        }
        _ => None,
    })
}

impl Builder<'_, '_> {
    /// Adds the fields and the content fields of `checked` to `form`, groups and tabs flattened,
    /// each with `conditions` and its own condition.
    fn flatten(
        &mut self,
        checked: &CheckedGrid,
        conditions: &[Arc<CheckedCondition>],
        form: &mut RowForm,
    ) {
        let with = |visible: &Option<CheckedCondition>| {
            let mut all = conditions.to_vec();
            all.extend(visible.clone().map(Arc::new));
            all
        };
        for element in &checked.elements {
            match element {
                CheckedElement::Field(field) => {
                    let field = self.row_field(field, with(&field.visible));
                    form.push_field(field);
                }
                CheckedElement::Content(content) => {
                    form.push_content(RowContent {
                        reference: content.reference,
                        label: String::new(),
                        key: content.label.clone(),
                        visible: with(&content.visible),
                        columns: self.columns_content(content),
                        check: match content.widget {
                            CheckedContentWidget::Form { prefill } => {
                                Some(FormCell::Content(ContentCell {
                                    reference: content.reference,
                                    display: Display::Form {
                                        label: String::new(),
                                        prefill,
                                    },
                                    form_side: None,
                                }))
                            }
                            _ => None,
                        },
                    });
                }
                CheckedElement::Group { visible, .. } | CheckedElement::Tabs { visible, .. } => {
                    let conditions = with(visible);
                    for grid in element.grids() {
                        self.flatten(grid, &conditions, form);
                    }
                }
                CheckedElement::Separator { .. } | CheckedElement::Text { .. } => {}
            }
        }
    }

    /// A field of a row, shown under the conditions `visible`.
    fn row_field(&mut self, field: &CheckedField, visible: Vec<Arc<CheckedCondition>>) -> RowField {
        let cell = match field.shown {
            Shown::Attribute(attr) => FormCell::Widget(self.field(field, attr, 0)),
            Shown::Link(reference) => FormCell::Link(self.link(field, reference, 0)),
        };
        RowField {
            label: self.label(field),
            bare_label: self.bare_label(field),
            key: field.label.clone(),
            cell,
            visible,
            style: None,
        }
    }

    /// Adds to `form` a field per column of `columns`: that of `checked`, the form of the class, for
    /// the same property, or one without option; with the format and the style of the column.
    fn add_section(
        &mut self,
        columns: &[&CheckedColumn],
        checked: &CheckedGrid,
        form: &mut RowForm,
    ) {
        let first = form.fields.len();
        for column in columns {
            let (mut field, visible) = field_of(checked, column.shown).unwrap_or_else(|| {
                let widget = default_widget_of(self.model, column.shown);
                (
                    CheckedField::with_defaults(column.shown, widget),
                    Vec::new(),
                )
            });
            if let (Some(format), CheckedWidget::Date(pattern) | CheckedWidget::DateTime(pattern)) =
                (&column.format, &mut field.widget)
            {
                *pattern = Some(format.clone());
            }
            let visible = visible.into_iter().cloned().map(Arc::new).collect();
            let mut field = self.row_field(&field, visible);
            field.style.clone_from(&column.style);
            form.fields.push(field);
        }
        form.section = Some(RowSection {
            first,
            // Widths of a few hundred points: exact in an `f32`.
            #[allow(clippy::cast_precision_loss)]
            widths: (columns.iter())
                .map(|column| column.width.map(|width| width as f32))
                .collect(),
        });
    }

    /// Gives their label to the contents of `form` that show it: those that are cells of a row of a
    /// table, in a header; elsewhere the lists that follow one another, on their button that adds. The label of another content is not looked up: it would be reported missing
    /// without being shown anywhere.
    fn label_contents(&mut self, form: &mut RowForm, in_table: bool) {
        let model = self.model;
        let several = form.contents.iter().filter(|c| c.is_list(model)).count() > 1;
        for content in &mut form.contents {
            let in_header = in_table && (content.columns.is_some() || content.check.is_some());
            if in_header || (several && content.is_list(model)) {
                content.label = self.content_label(content.key.as_deref(), content.reference);
            }
        }
    }

    /// The label of a content field: the text of its key, or the label of its reference.
    fn content_label(&mut self, key: Option<&str>, reference: RefId) -> String {
        match key {
            Some(key) => self.lookup.key(key),
            None => self.lookup.reference(self.class, reference),
        }
    }

    /// The columns that a content field of a row gives in a table, with the widget
    /// `ContentColumns`: the field of a cell is that of the attribute it shows, with its
    /// default widget and its description in the class of the objects of the content.
    fn columns_content(&mut self, content: &CheckedContentField) -> Option<ColumnsContent> {
        let CheckedContentWidget::Columns { class, by, value } = content.widget else {
            return None;
        };
        let widget = default_widget(self.model.attribute(value).attr_type());
        let field = CheckedField::with_defaults(Shown::Attribute(value), widget);
        let row = std::mem::replace(&mut self.class, class);
        let field = self.row_field(&field, Vec::new());
        self.class = row;
        let mut form = RowForm::default();
        form.push_field(field);
        Some(ColumnsContent {
            reference: content.reference,
            class,
            by,
            value,
            form,
        })
    }

    /// The cells of a content field, with what they ask of a grid of `columns` columns: its label,
    /// then its rows; or a table or a form, alone on its row, which shows its label itself.
    pub(super) fn content(
        &mut self,
        content: &CheckedContentField,
        columns: usize,
    ) -> Vec<(FormCell, CellSpec)> {
        let label = self.content_label(content.label.as_deref(), content.reference);
        let cell = |display| {
            FormCell::Content(ContentCell {
                reference: content.reference,
                display,
                form_side: content.form_side,
            })
        };
        let target = self.model.reference(content.reference).target();
        let display = match &content.widget {
            CheckedContentWidget::Table { toolbar, row_per } => Display::Table(TableHead {
                label,
                options: (self.app.list_table(self.model, self.set, target))
                    .map(|table| table.options)
                    .unwrap_or_default(),
                first_sorts: (self.app.list_tables(self.model, self.set, target))
                    .map(|table| table.sort.clone())
                    .collect(),
                toolbar: toolbar.clone(),
                row_per: *row_per,
            }),
            CheckedContentWidget::Form { prefill } => Display::Form {
                label,
                prefill: *prefill,
            },
            CheckedContentWidget::Tree { fill, menu_bar } => Display::Tree(TreeHead {
                label,
                menu_bar: *menu_bar,
                fill: fill.as_ref().map(|fill| TreeFill {
                    label: self.lookup.key(&fill.label),
                    class: fill.class,
                    attribute: fill.attribute,
                    chooser: fill.chooser,
                    source: self.app.chooser(fill.chooser).source.clone(),
                }),
            }),
            // Out of a table, a content in columns is shown in rows.
            CheckedContentWidget::Rows | CheckedContentWidget::Columns { .. } => {
                return vec![
                    (FormCell::Label(label), spec(&content.label_cell)),
                    (cell(Display::Rows), spec(&content.cell)),
                ];
            }
        };
        let whole_row = CellSpec {
            span: columns,
            new_row: true,
        };
        vec![(cell(display), whole_row)]
    }
}

/// The row form of `class` among `forms`.
pub(super) fn row_form(forms: &[(ClassId, RowForm)], class: ClassId) -> Option<&RowForm> {
    forms.iter().find(|(c, _)| *c == class).map(|(_, f)| f)
}

/// The walk of a content, in the document or in a draft, that makes its lines.
struct Walker<'a> {
    store: &'a Store,
    forms: &'a [(ClassId, RowForm)],
    /// The object at the top of the form: the object shown, or the holder of the draft.
    top: ObjectId,
    /// For a draft, the object of the document that each of its objects stands for.
    originals: Option<HashMap<ObjectId, ObjectId>>,
    /// `true` for a table with a row per object: its columns are the fields of the form.
    per_object: bool,
    evaluator: Evaluator<'a>,
}

impl Walker<'_> {
    fn id(&self, obj: ObjectId) -> ContentId {
        if self.originals.is_some() {
            ContentId::Draft(obj)
        } else {
            ContentId::Document(obj)
        }
    }

    /// The name of the row of `obj` for the interface (see [`RowLine::key`]).
    fn key(&self, obj: ObjectId) -> ContentId {
        let original = self.originals.as_ref().and_then(|all| all.get(&obj));
        original.map_or_else(|| self.id(obj), |&obj| ContentId::Document(obj))
    }

    fn parent(&self, obj: ObjectId) -> Option<ContentId> {
        (obj != self.top).then(|| self.id(obj))
    }

    /// The lines of the reference `reference` of `parent`, at `depth`, each row followed by those
    /// of the contents of its object. `label`: that of the button that adds. With `table`, the
    /// contents have no lines: those in columns and the boxes are cells of the row.
    fn walk(
        &mut self,
        parent: ObjectId,
        reference: RefId,
        label: Option<&str>,
        depth: usize,
        table: bool,
    ) -> Vec<ContentLine> {
        // Copied out of `self`, which `holds` borrows mutably.
        let (store, forms) = (self.store, self.forms);
        let model = store.model();
        let shape = model.reference(reference);
        let children = store.children(parent, reference);
        let mut lines = Vec::new();
        if !shape.is_many() && children.is_empty() {
            lines.push(ContentLine::Empty {
                parent: self.parent(parent),
                reference,
                depth,
            });
        }
        let last = children.len().saturating_sub(1);
        let edits = Edits::default();
        for (index, &child) in children.iter().enumerate() {
            let class = store.class_of(child);
            // The indices of the fields and of the contents that are cells of the row, then the
            // contents whose objects have lines.
            let (mut fields, mut cells, mut inner) = (Vec::new(), Vec::new(), Vec::new());
            if let Some(form) = row_form(forms, class) {
                let mut shown = |conditions: &[Arc<CheckedCondition>]| {
                    (conditions.iter()).all(|c| self.evaluator.holds(c, child, &edits))
                };
                let all = form.fields_in(table && !self.per_object);
                fields.extend(all.filter(|&i| shown(&form.fields[i].visible)));
                for (index, content) in form.contents.iter().enumerate() {
                    if !shown(&content.visible) {
                        continue;
                    }
                    if !table {
                        inner.push(content);
                    } else if content.columns.is_some() || content.check.is_some() {
                        cells.push(index);
                    }
                }
            }
            let several = inner.iter().filter(|c| c.is_list(model)).count() > 1;
            let mut under = Vec::new();
            for content in inner {
                let label = several.then_some(content.label.as_str());
                under.extend(self.walk(child, content.reference, label, depth + 1, false));
            }
            lines.push(ContentLine::Row(RowLine {
                object: self.id(child),
                key: self.key(child),
                depth,
                class,
                reference,
                fields,
                contents: cells,
                single: !shape.is_many(),
                moves: (shape.is_many() && shape.is_ordered()).then_some((index > 0, index < last)),
                removable: shape.is_many(),
                literals: None,
            }));
            lines.append(&mut under);
        }
        if shape.is_many() {
            lines.push(ContentLine::Add(AddLine {
                parent: self.parent(parent),
                reference,
                label: label.map(str::to_owned),
                depth,
                full: store.is_full(parent, reference),
            }));
        }
        lines
    }
}

impl FormView {
    /// The draft of the content field of `reference`, if its content changed.
    pub(super) fn draft(&self, reference: RefId) -> Option<&Draft> {
        self.drafts
            .iter()
            .find(|(r, _)| *r == reference)
            .map(|(_, d)| d)
    }

    /// `object` as it is named now: an identifier of the document becomes that of its copy
    /// once the content is copied (an object removed from the draft keeps its identifier of the
    /// document, which no longer names anything).
    pub(super) fn translate(&self, field: RefId, object: ContentId) -> ContentId {
        match (object, self.draft(field)) {
            (ContentId::Document(obj), Some(draft)) => {
                draft.copy_of(obj).map_or(object, ContentId::Draft)
            }
            _ => object,
        }
    }

    /// `owner` as it is named now (see [`FormView::translate`]).
    pub(super) fn translate_owner(&self, owner: Owner) -> Owner {
        match owner {
            Owner::Row { field, object } => Owner::Row {
                field,
                object: self.translate(field, object),
            },
            Owner::Cell {
                field,
                row,
                content,
                key,
            } => Owner::Cell {
                field,
                row: self.translate(field, row),
                content,
                key,
            },
            Owner::Shown => owner,
        }
    }

    /// The store and the identifier of the object of a row: in the document while the content
    /// has no draft, and only an object of the content of `field` of the object shown; in the
    /// draft after. `None` for an object that no longer exists.
    pub(super) fn row_object<'a>(
        &'a self,
        store: &'a Store,
        shown: Option<ObjectId>,
        field: RefId,
        object: ContentId,
    ) -> Option<(&'a Store, ObjectId)> {
        match object {
            ContentId::Document(obj) => {
                let shown = shown?;
                (self.draft(field).is_none()
                    && store.is_alive(obj)
                    && in_content(store, obj, shown, field))
                .then_some((store, obj))
            }
            ContentId::Draft(obj) => {
                let draft = self.draft(field)?;
                draft.contains(obj).then_some((draft.store(), obj))
            }
        }
    }

    /// Gives up the drafts whose content a transaction changed since they were checked: Apply
    /// would replace the branch with an old copy, and bring back an object deleted elsewhere or
    /// drop one added there. Gives up too a draft one of whose targets no longer fits its name,
    /// kept by full name: a container of the target renamed elsewhere (`Draft::lost_targets`). A
    /// comparison only while the revision is the same.
    pub(super) fn drop_stale_drafts(&mut self, document: &Document) {
        let revision = document.revision();
        if self.drafts_revision == revision {
            return;
        }
        let since = std::mem::replace(&mut self.drafts_revision, revision);
        // A draft prepared is kept too while its content is the same: a dialog open on one of its
        // rows declares an object, then answers this row.
        self.strip_lost_rows(document.store());
        let Some(holder) = self.object.filter(|_| !self.drafts.is_empty()) else {
            return;
        };
        let store = document.store();
        let changes: Vec<&Change> = document
            .changes_since(since)
            .iter()
            .flat_map(|transaction| &transaction.changes)
            .collect();
        let copied: Vec<RefId> = self.drafts.iter().map(|&(field, _)| field).collect();
        // Each draft is checked against the names, even one whose content changed: it remembers
        // the names that fit now.
        self.drafts.retain_mut(|(reference, draft)| {
            let lost = draft.lost_targets(store);
            !lost
                && !changes
                    .iter()
                    .any(|change| changes_content(store, change, holder, *reference))
        });
        let given_up: Vec<RefId> = (copied.into_iter())
            .filter(|&field| self.draft(field).is_none())
            .collect();
        if given_up.is_empty() {
            return;
        }
        self.forget_owners(&given_up);
        // The table of a draft kept keeps its rows, even changed.
        self.reset_tables(|field| given_up.contains(&field));
        self.reset_trees(|field| given_up.contains(&field));
        let changed = given_up.iter().any(|&field| !self.is_prepared(field));
        self.prepared.retain(|field| !given_up.contains(field));
        self.copy_changes += 1;
        // No change is lost with a draft prepared.
        self.content_reset |= changed;
    }

    /// Forgets the text being typed in a row of the contents `fields`, whose drafts are given up.
    pub(super) fn forget_owners(&mut self, fields: &[RefId]) {
        let gone = |owner: Owner| (owner.content_field()).is_some_and(|f| fields.contains(&f));
        if (self.typing.as_ref()).is_some_and(|&(owner, ..)| gone(owner)) {
            self.typing = None;
        }
        if self.emptied.is_some_and(gone) {
            self.emptied = None;
        }
    }

    /// `true` once, after a draft was given up: the application then opens its dialog.
    pub(crate) fn take_content_reset(&mut self) -> bool {
        std::mem::take(&mut self.content_reset)
    }

    /// Changes the draft of the content of `field`, copying it first if needed: `op` receives
    /// the draft and the object `object` in it (`None`: the holder, for the object shown), and
    /// tells whether it changed something. A copy made for nothing is given up.
    pub(super) fn edit_content(
        &mut self,
        field: RefId,
        object: Option<ContentId>,
        store: &Store,
        op: impl FnOnce(&mut Draft, ObjectId) -> bool,
    ) {
        let existed = self.drafts.iter().position(|(r, _)| *r == field);
        // An identifier of a draft names nothing before the draft exists.
        if existed.is_none() && matches!(object, Some(ContentId::Draft(_))) {
            return;
        }
        let index = match existed {
            Some(index) => index,
            None => {
                let Some(shown) = self.object.filter(|&obj| store.is_alive(obj)) else {
                    return;
                };
                let model = store.model();
                let holds = model.reference(field).is_containment()
                    && model.is_subclass_of(store.class_of(shown), field.owner());
                if !holds {
                    return;
                }
                self.drafts.push((field, Draft::copy(store, shown, field)));
                self.drafts.len() - 1
            }
        };
        let draft = &mut self.drafts[index].1;
        let obj = in_draft(draft, object);
        let done = obj.is_some_and(|obj| op(draft, obj));
        if done {
            // A draft prepared is a change from now on; its objects keep their identifiers.
            if self.is_prepared(field) {
                self.prepared.retain(|&prepared| prepared != field);
                // They are those of the document: the draft has its own at the next refresh.
                self.draft_problems.retain(|&(of, _), _| of != field);
            }
        }
        match (done, existed) {
            (false, None) => {
                self.drafts.remove(index);
            }
            // The text being typed and the calendar of a row now name the copy of its object.
            (true, None) => {
                if let Some((owner, attr, text)) = self.typing.take() {
                    self.typing = Some((self.retarget(owner, field), attr, text));
                }
                if let Some(calendar) = self.calendar {
                    self.calendar = Some(CalendarState {
                        owner: self.retarget(calendar.owner, field),
                        ..calendar
                    });
                }
            }
            _ => {}
        }
    }

    /// `owner` translated if it is a row of the content of `field`.
    fn retarget(&self, owner: Owner, field: RefId) -> Owner {
        if owner.content_field() == Some(field) {
            self.translate_owner(owner)
        } else {
            owner
        }
    }

    /// Gives `value` to `attr` of the object of a row. A value equal to that of the document,
    /// before any copy, makes no copy.
    pub(super) fn set_row(
        &mut self,
        field: RefId,
        object: ContentId,
        attr: AttrId,
        value: OwnedValue,
        store: &Store,
    ) {
        if self.changed_draft(field).is_none()
            && let Some((held, obj)) = self.row_object(store, self.object, field, object)
            && ortelia_model::document::same_value(&held.get(obj, attr), &value.as_value())
        {
            return;
        }
        let view = self.id.clone();
        self.edit_content(field, Some(object), store, |draft, obj| {
            match draft.set(obj, attr, value.as_value()) {
                Ok(()) => true,
                Err(error) => {
                    tracing::warn!(view = %view, %error, "a value of a content was not set");
                    false
                }
            }
        });
    }

    /// Makes the single non-containment reference `reference` of the object of a row designate
    /// `target`, an object of the document, by its identifier, or empties it. A target without
    /// identifier cannot be kept in a draft.
    pub(super) fn set_row_link(
        &mut self,
        field: RefId,
        object: ContentId,
        reference: RefId,
        target: Option<ObjectId>,
        store: &Store,
    ) {
        let same = |held: &Store, obj| match held.link(obj, reference) {
            None => target.is_none(),
            Some(_) => target.is_some() && designated(store, held, obj, reference) == target,
        };
        if self.changed_draft(field).is_none()
            && let Some((held, obj)) = self.row_object(store, self.object, field, object)
            && same(held, obj)
        {
            return;
        }
        // By full name: it designates the target exactly, homonyms or not.
        let identifier = match target {
            Some(target) => match store.full_name(target) {
                Some(name) => Some(name),
                None => return,
            },
            None => None,
        };
        self.edit_content(field, Some(object), store, |draft, obj| {
            draft.set_target(obj, reference, identifier.as_deref());
            true
        });
    }

    /// Applies an intent that changes the structure of a content: a class chosen, an object
    /// added, removed or moved. The class and the place are checked by the draft.
    pub(super) fn apply_structure(&mut self, intent: FormIntent, store: &Store) {
        let model = store.model();
        match intent {
            FormIntent::ContentClass {
                field,
                slot: Slot::Object(object),
                class,
            } => {
                let object = self.translate(field, object);
                // Read first: the class already chosen changes nothing, and copies nothing.
                let current = self
                    .row_object(store, self.object, field, object)
                    .map(|(store, obj)| store.class_of(obj));
                if current.is_none() || current == class {
                    return;
                }
                let view = self.id.clone();
                self.edit_content(field, Some(object), store, |draft, obj| match class {
                    Some(class) => match draft.change_class(obj, class) {
                        Ok(_) => true,
                        Err(error) => {
                            tracing::warn!(view = %view, %error, "a class of a content was refused");
                            false
                        }
                    },
                    // The empty entry: only that of a single reference.
                    None => {
                        let single = draft
                            .store()
                            .container(obj)
                            .is_some_and(|(_, r)| !model.reference(r).is_many());
                        single && draft.remove(obj)
                    }
                });
            }
            FormIntent::ContentClass {
                field,
                slot: Slot::Empty { parent, reference },
                class: Some(class),
            } => self.create_in(store, field, parent, reference, class, false),
            FormIntent::ContentAdd {
                field,
                parent,
                reference,
                class,
            } => self.create_in(store, field, parent, reference, class, true),
            FormIntent::ContentRemove { field, object } => {
                self.select_neighbour(store, field, object);
                let object = self.translate(field, object);
                self.edit_content(field, Some(object), store, |draft, obj| {
                    let many = draft
                        .store()
                        .container(obj)
                        .is_some_and(|(_, r)| model.reference(r).is_many());
                    many && draft.remove(obj)
                });
            }
            FormIntent::ContentMove { field, object, up } => {
                self.show_moved(store, field, object);
                let object = self.translate(field, object);
                self.edit_content(field, Some(object), store, |draft, obj| {
                    draft.move_by(obj, up)
                });
            }
            FormIntent::ContentLiteral {
                field,
                object,
                literal,
                on,
            } => {
                // The literals as the row shows them: the boxes clicked.
                let names: Option<Vec<String>> = self
                    .row_line(field, object)
                    .and_then(|row| row.literals.as_ref())
                    .map(|boxes| boxes.iter().map(|(name, _)| name.clone()).collect());
                let (Some(names), Some(conditions)) = (names, self.conditions) else {
                    return;
                };
                let object = self.translate(field, object);
                self.edit_content(field, Some(object), store, |draft, obj| {
                    conditions.toggle_literal(draft, obj, &names, &literal, on)
                });
            }
            _ => {}
        }
    }

    /// `true` if Ortelia fills the object that the box of the content `reference` creates.
    fn prefills(&self, reference: RefId) -> bool {
        let grids = self.object_grids.iter().map(|(_, grid)| grid);
        (grids.chain(self.forms.grids()))
            .flat_map(contents_of)
            .any(|cell| cell.is_prefilled() && cell.reference == reference)
    }

    /// The target of the reference of name `name` of the object shown, if it was changed in the
    /// working copy.
    fn link_chosen(&self, store: &Store, name: &str) -> Option<Option<ObjectId>> {
        (self.link_edits.iter())
            .find(|(reference, _)| store.model().reference(*reference).name() == name)
            .map(|&(_, target)| target)
    }

    /// Creates an object of class `class` in the containment reference `reference` of `parent`
    /// (`None`: the object shown), a list (`many`) or an empty single reference; the draft
    /// checks that the reference belongs to the class of `parent` and has room.
    fn create_in(
        &mut self,
        store: &Store,
        field: RefId,
        parent: Option<ContentId>,
        reference: RefId,
        class: ClassId,
        many: bool,
    ) {
        if store.model().reference(reference).is_many() != many
            || (parent.is_none() && reference != field)
        {
            return;
        }
        let parent = parent.map(|p| self.translate(field, p));
        let mut created = None;
        // Read before: the draft is borrowed by `edit_content`.
        let prefilled = self.prefills(reference);
        let edited = self.edited_classes.clone();
        let (shown, extends) = (self.object, self.link_chosen(store, "extends"));
        self.edit_content(field, parent, store, |draft, parent| {
            let start = shown.filter(|_| prefilled).map(|shown| {
                let copy = prefill::Copy {
                    document: store,
                    draft,
                    shown,
                    field,
                    extends,
                };
                prefill::section(&copy, edited.as_ref(), parent, reference)
            });
            if let Some(Prefilled::Inherited(cutting)) = &start {
                created = draft.graft(parent, reference, cutting);
            }
            if created.is_none() {
                created = draft.create(parent, reference, class);
                if let (Some(created), Some(Prefilled::Deduced(paths))) = (created, &start) {
                    paths.write(store.model(), draft, created);
                }
            }
            created.is_some()
        });
        if let Some(created) = created {
            // A section checked in a table with the form of its row: its tab is shown there.
            if !many && self.row_tables.iter().any(|table| table.root() == field) {
                self.section_created = self
                    .draft(field)
                    .and_then(|draft| ContentPath::of(draft.store(), draft.holder(), created));
            }
            self.show_added(store, field, created);
        }
    }

    /// Computes the columns and the lines of `contents` for the object shown (no line without
    /// object), and validates the objects of the drafts: with the placements, under the same key.
    /// A content of a tab that is not current is walked only if it has a problem.
    pub(super) fn compute_contents(
        &mut self,
        store: &Store,
        object: Option<ObjectId>,
        contents: Vec<ContentShown>,
        validation: &ValidationState,
    ) -> HashMap<(RefId, ObjectId), Severity> {
        self.texts_changed();
        self.columns = (contents.iter())
            .filter(|content| content.table && !content.hidden)
            .map(|content| {
                let columns = self.table_columns(store, object, &content.path, validation);
                (content.path.clone(), columns)
            })
            .collect();
        self.sort_new_tables(store);
        self.hidden_lines.clear();
        self.faulty_rows.clear();
        let Some(object) = object else {
            self.lines.clear();
            return HashMap::new();
        };
        // The objects of the drafts that have a problem, or that hold one that does.
        let faulty = self.draft_marks();
        let is_faulty = |field: RefId, object: ContentId| match object {
            ContentId::Document(obj) => validation.mark(obj).is_some(),
            ContentId::Draft(obj) => faulty.contains_key(&(field, obj)),
        };
        let (mut shown, mut hidden) = (Vec::with_capacity(contents.len()), Vec::new());
        let mut faulty_rows = Vec::new();
        for content in contents {
            let path = content.path;
            let Some((held, holder, id)) = self.content_holder(store, &path) else {
                continue;
            };
            let rows = held.children(holder, path.reference());
            if content.hidden && !(rows.iter()).any(|&obj| is_faulty(path.root(), id(obj))) {
                continue;
            }
            let draft = self.draft(path.root());
            let mut walker = Walker {
                store: held,
                forms: &self.rows,
                top: draft.map_or(object, Draft::holder),
                originals: draft.map(Draft::originals),
                per_object: self.per_object(&path).is_some(),
                evaluator: match draft {
                    Some(_) => Evaluator::in_draft(held, store),
                    None => Evaluator::new(held),
                },
            };
            let mut lines = walker.walk(holder, path.reference(), None, 0, content.table);
            if let Some(table) = self.per_object(&path) {
                self.arrange_per_object(store, table, &mut lines);
            }
            if content.table {
                let faulty = self.faulty_in_rows(store, &path, validation, is_faulty);
                if !faulty.is_empty() {
                    faulty_rows.push((path.clone(), faulty));
                }
            }
            if content.hidden {
                // Read for their problems only.
                lines.retain(|line| {
                    (line.row()).is_some_and(|row| is_faulty(path.root(), row.object))
                });
                hidden.push((path, lines));
            } else {
                shown.push((path, lines));
            }
        }
        (self.lines, self.hidden_lines) = (shown, hidden);
        self.faulty_rows = faulty_rows;
        faulty
    }

    /// Validates the objects of the drafts. Those of a draft prepared have the problems of the
    /// document: its rules know more, the check of the configuration edited for one.
    pub(super) fn validate_drafts(&mut self, document: &Store, validation: &ValidationState) {
        let prepared = (self.drafts.iter())
            .filter(|(field, _)| self.is_prepared(*field))
            .flat_map(|(field, draft)| {
                let copies = draft.originals().into_iter();
                copies.map(|(copy, obj)| ((*field, copy), validation.of(obj).to_vec()))
            });
        self.draft_problems = self
            .changed_drafts()
            .flat_map(|(field, draft)| {
                let store = draft.store();
                // A row without object is not written: it lacks nothing.
                let blank = self.blank_rows(*field, draft);
                store
                    .descendants(draft.holder())
                    .into_iter()
                    .skip(1)
                    .filter(move |obj| !blank.contains(obj))
                    .map(move |obj| {
                        let problems = validate_in_draft(document, store, obj);
                        ((*field, obj), problems)
                    })
            })
            .chain(prepared)
            .filter(|(_, problems)| !problems.is_empty())
            .collect();
    }

    /// `true` if the field of `attr` is shown in a row of the object `object` of the content of
    /// `field`: the calendar of a field no longer drawn is closed.
    pub(super) fn shows_row_field(&self, field: RefId, object: ContentId, attr: AttrId) -> bool {
        self.row_line(field, object).is_some_and(|row| {
            row_form(&self.rows, row.class).is_some_and(|form| {
                row.fields
                    .iter()
                    .any(|&i| matches!(&form.fields[i].cell, FormCell::Widget(f) if f.attr == attr))
            })
        })
    }

    /// The row of `object` among the lines of the contents in that of `field`.
    pub(super) fn row_line(&self, field: RefId, object: ContentId) -> Option<&RowLine> {
        (self.lines.iter())
            .filter(|(path, _)| path.root() == field)
            .flat_map(|(_, lines)| lines.iter().filter_map(ContentLine::row))
            .find(|row| row.object == object)
    }

    /// The object that holds the content of `path`; `None` if one of the objects on the way is
    /// missing.
    pub(super) fn content_holder<'a>(
        &'a self,
        store: &'a Store,
        path: &ContentPath,
    ) -> Option<Holder<'a>> {
        let document = store;
        let (store, top, id): (_, _, fn(ObjectId) -> ContentId) = match self.draft(path.root()) {
            Some(draft) => (draft.store(), draft.holder(), ContentId::Draft),
            None => {
                let shown = self.object.filter(|&obj| store.is_alive(obj))?;
                (store, shown, ContentId::Document)
            }
        };
        let step = |obj, &reference: &RefId| store.children(obj, reference).first().copied();
        // In the form of a node, from this node.
        let (top, passed) = self.node_above(document, path).unwrap_or((top, 0));
        let above = &path.references()[passed..path.references().len() - 1];
        let holder = above.iter().try_fold(top, step)?;
        Some((store, holder, id))
    }

    /// The path of the content that holds the object `object` in that of `field`: its
    /// references, up to the object shown.
    pub(super) fn path_to(
        &self,
        store: &Store,
        field: RefId,
        object: ContentId,
    ) -> Option<ContentPath> {
        let (store, obj) = self.row_object(store, self.object, field, object)?;
        let top = match object {
            ContentId::Document(_) => self.object?,
            ContentId::Draft(_) => self.draft(field)?.holder(),
        };
        ContentPath::of(store, top, obj)
    }
}

impl FormView {
    /// The object the view shows for `obj` received: `obj`, unless a row of a content field shows
    /// it in the form of one of its ancestors; then the nearest such ancestor, and the same rule
    /// again from it (specification `form-view`). The form of an ancestor is the one the view
    /// would show for it; its rows are those of the walk of the contents in the document, with
    /// the conditions of the cells and of the rows. An ancestor that shows another ancestor without
    /// `obj`, as a table without a form does, is passed over.
    pub(super) fn shown_for(&self, store: &Store, obj: ObjectId) -> ObjectId {
        let mut shown = obj;
        while let Some(ancestor) = crate::tree::ancestors(store, shown)
            .skip(1)
            .find(|&a| self.shows_in_line(store, a, obj))
        {
            shown = ancestor;
        }
        shown
    }

    /// `true` if the form the view shows for `holder` has a row of `obj` in one of its content
    /// fields shown.
    fn shows_in_line(&self, store: &Store, holder: ObjectId, obj: ObjectId) -> bool {
        (self.grid_for(store, holder))
            .is_some_and(|grid| self.grid_shows(store, grid, holder, holder, obj))
    }

    /// `true` if `grid`, the form of `held` in that of `holder`, has a row or a node of `obj`.
    fn grid_shows(
        &self,
        store: &Store,
        grid: &FormGrid,
        holder: ObjectId,
        held: ObjectId,
        obj: ObjectId,
    ) -> bool {
        // The cells shown for `held` as the view would place them, without the working copy,
        // then their contents, those of every tab.
        let form = FormRef {
            object: None,
            ..self.read(store)
        };
        let around = Around {
            place: Some(Place::Document(held)),
            ..Around::default()
        };
        let layout = Placer::new(form).place(grid, around.place, None);
        let mut cells = Vec::new();
        form.add_cells(grid, &layout, &around, &mut cells);
        cells.iter().any(|shown| {
            let (FormCell::Content(cell), Some(Place::Document(parent))) =
                (shown.cell, shown.around.place)
            else {
                return false;
            };
            // Only the contents that hold `obj`, at any depth, are walked.
            if !in_content(store, obj, parent, cell.reference) {
                return false;
            }
            if cell.is_form() {
                return store.children(parent, cell.reference).contains(&obj);
            }
            if cell.is_tree() {
                // A node, or an object in the form of the nearest one.
                let nodes = self.nodes_to(store, parent, cell.reference, obj);
                return nodes.last().is_some_and(|&node| {
                    let grid = (cell.grid_for())
                        .and_then(|place| self.object_grid(store.class_of(node), place));
                    node == obj
                        || grid.is_some_and(|grid| self.grid_shows(store, grid, holder, node, obj))
                });
            }
            if let Some(place @ GridFor::Row(_)) = cell.grid_for() {
                // A row, or an object in its form.
                let row = head_above(store, (parent, cell.reference), obj);
                return row.is_some_and(|row| {
                    let grid = self.object_grid(store.class_of(row), place);
                    row == obj
                        || grid.is_some_and(|grid| self.grid_shows(store, grid, holder, row, obj))
                });
            }
            let mut walker = Walker {
                store,
                forms: &self.rows,
                top: holder,
                originals: None,
                per_object: false,
                evaluator: Evaluator::new(store),
            };
            let lines = walker.walk(parent, cell.reference, None, 0, cell.is_table());
            (lines.iter().filter_map(ContentLine::row)).any(|row| {
                // The object of a cell is shown too, by its row.
                let in_cell = || {
                    let form = row_form(&self.rows, row.class);
                    (store.container(obj)).is_some_and(|(holder, reference)| {
                        row.object == ContentId::Document(holder)
                            && (row.contents.iter()).any(|&index| {
                                form.is_some_and(|f| f.contents[index].reference == reference)
                            })
                    })
                };
                row.object == ContentId::Document(obj) || in_cell()
            })
        })
    }
}

/// The object of the list `list` of `holder` that holds `obj`, or `obj` itself.
pub(super) fn head_above(
    store: &Store,
    (holder, list): (ObjectId, RefId),
    obj: ObjectId,
) -> Option<ObjectId> {
    crate::tree::ancestors(store, obj).find(|&a| store.container(a) == Some((holder, list)))
}

/// `true` if `obj` is in the content of the reference `field` of `shown`: one of its ancestors,
/// or itself, is held by `field` in `shown`.
fn in_content(store: &Store, obj: ObjectId, shown: ObjectId, field: RefId) -> bool {
    ContentPath::of(store, shown, obj).is_some_and(|path| path.root() == field)
}

/// The object of `draft` that `object` names, the holder without name; `None` if it is not there.
pub(super) fn in_draft(draft: &Draft, object: Option<ContentId>) -> Option<ObjectId> {
    match object {
        None => Some(draft.holder()),
        Some(ContentId::Document(obj)) => draft.copy_of(obj),
        Some(ContentId::Draft(obj)) => draft.contains(obj).then_some(obj),
    }
}

/// The object that holds a content, in the store that has it now, document or draft, and how the
/// objects of this store are named.
type Holder<'a> = (&'a Store, ObjectId, fn(ObjectId) -> ContentId);

/// A content that a form shows in rows or in a table.
pub(super) struct ContentShown {
    path: ContentPath,
    table: bool,
    /// `true` in a tab that is not the current one: it is not drawn.
    hidden: bool,
}

/// Adds the content of `cell`, of path `path`, to `contents`. It is there once, as it is drawn,
/// and as a table if it is drawn in rows too: the objects of its contents in columns are not
/// repeated in the rows.
pub(super) fn add_shown(
    contents: &mut Vec<ContentShown>,
    path: ContentPath,
    cell: &ContentCell,
    hidden: bool,
) {
    let added = ContentShown {
        path,
        table: cell.is_table(),
        hidden,
    };
    match contents.iter_mut().find(|other| other.path == added.path) {
        Some(known) if known.hidden && !hidden => *known = added,
        Some(known) if known.hidden == hidden => known.table |= added.table,
        Some(_) => {}
        None => contents.push(added),
    }
}

/// The intent `intent` for a field of `owner`: a field intent of a row or of a cell is wrapped
/// with it.
pub(super) fn owned_intent(owner: Owner, intent: FormIntent) -> FormIntent {
    if owner == Owner::Shown || !intent.is_field_intent() {
        return intent;
    }
    FormIntent::Owned {
        owner,
        intent: Box::new(intent),
    }
}

/// `true` if `change` changes the content of the reference `reference` of `holder`: a value or
/// a link of one of its objects, or an object created, deleted or replaced in it.
fn changes_content(store: &Store, change: &Change, holder: ObjectId, reference: RefId) -> bool {
    // A dead object is in no content: the change that deleted it tells.
    let inside = |obj: ObjectId| store.is_alive(obj) && in_content(store, obj, holder, reference);
    // The list `held_in` of `parent` is the content itself or one of its lists.
    let list_in = |parent: ObjectId, held_in: RefId| {
        (parent == holder && held_in == reference) || inside(parent)
    };
    match change {
        Change::Set { obj, .. }
        | Change::Linked { obj, .. }
        | Change::Unlinked { obj, .. }
        | Change::LinkAdded { obj, .. } => inside(*obj),
        Change::Created {
            parent,
            reference: held_in,
            ..
        }
        | Change::Deleted {
            parent,
            reference: held_in,
            ..
        }
        | Change::Appended {
            parent,
            reference: held_in,
            ..
        }
        | Change::Replaced {
            target:
                Target::Reference {
                    parent,
                    reference: held_in,
                },
            ..
        } => list_in(*parent, *held_in),
        Change::Moved { from, to, .. } => [from, to]
            .iter()
            .any(|place| list_in(place.parent, place.reference)),
        Change::Replaced {
            target: Target::Root,
            ..
        } => true,
    }
}
