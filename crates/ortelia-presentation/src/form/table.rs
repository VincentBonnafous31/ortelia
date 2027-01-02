//! A content shown in a table (widget `ContentTable`): its columns, the cells of its rows, its
//! filter, its sort, its row selected with the buttons that act on it, and the row to show
//! (specification `form-contents`).
//!
//! A column stands for a field of the row forms, those of the section `table` of the class if it has
//! one: the classes of the rows may differ, and two classes share a column when they show the same
//! property, a field of the same label key or, between two sections, a property of the same name.
//! A content in columns (widget `ContentColumns`) gives one column per object of the document
//! that its reference `by` can designate: its cell shows the object of the content that
//! designates it, and may have none yet.

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{self, AtomicU64};

use ortelia_config::SortOrder;
use ortelia_model::document::{Document, OwnedValue, same_value};
use ortelia_model::metamodel::{AttrId, AttrType, ClassId, Model, RefId};
use ortelia_model::store::{LinkRef, ObjectId, Store};
use ortelia_model::validation::Feature;
use ortelia_model::value::Value;

use super::content::{
    AddLine, GridFor, RowField, RowForm, RowPart, TableHead, contents_of, head_above, row_form,
};
use super::links::designable;
use super::problems::RowProblems;
use super::{
    ContentCell, ContentId, ContentLine, ContentPath, FormCell, FormIntent, FormRef, FormView,
    Owner, RowLine, TreeDetail,
};
use crate::Intent;
use crate::fold::{FilterWords, fold, push_cell};
use crate::format::{Cell, converted_number};
use crate::labels::with_unit;
use crate::menu::MenuNode;
use crate::selection::next_row;
use crate::sort_key::{self, SortKey};
use crate::table::{CellLayout, counter, first_sort, next_order, sort_indicator};
use crate::texts::Message;
use crate::units::UnitSource;
use crate::validation::ValidationState;

/// How a content is shown in columns: one per object that `by` can designate.
#[derive(Debug)]
pub(super) struct ColumnsContent {
    /// The containment reference that holds its objects in a row.
    pub(super) reference: RefId,
    /// The class of its objects.
    pub(super) class: ClassId,
    /// The reference of its objects that designates the object of the column.
    pub(super) by: RefId,
    /// The attribute of its objects that the cells show.
    pub(super) value: AttrId,
    /// The form of a cell: the field of this attribute, alone.
    pub(super) form: RowForm,
}

/// The objects of a content, in the document or in its draft, and how their identifiers are
/// named.
type ContentObjects<'a> = (&'a Store, &'a [ObjectId], fn(ObjectId) -> ContentId);

/// A column of a content in a table.
#[derive(Debug, Clone)]
pub struct TableColumn {
    /// Its header.
    pub label: String,
    /// For each class that has it, its index in the row form of the class: among its fields, or
    /// among its contents if `key` is set or for a `check`.
    members: Vec<(ClassId, usize)>,
    /// The width that the presentation gives it, in points; `None`: that of its texts.
    pub width: Option<f32>,
    /// `true` for a column of boxes, those of a content shown in the form of its object.
    check: bool,
    /// `true` if its cells are not to be changed: they name their row.
    fixed: bool,
    /// For a content in columns, the object of the document that the column stands for, which
    /// its cells designate, and its full name: the header may be that of another one too.
    key: Option<(ObjectId, String)>,
    /// How its texts are placed; `None` if its cells are edited in place.
    pub texts: Option<CellLayout>,
}

/// A table that shows the form of its row selected.
#[derive(Debug)]
pub(super) struct RowTable {
    pub(super) path: ContentPath,
    /// `true` if its cells are texts.
    pub(super) texts: bool,
}

/// A column to make, or one per object for a content in columns; with the property or the label
/// key that two classes must have in common to share it.
pub(super) struct ColumnPlan<'a> {
    /// Without the unit.
    label: &'a str,
    /// That of all its fields; `None` if they have none, or not the same.
    unit: Option<&'a str>,
    /// The units of all its fields, if they read them in the data at the same place.
    units: Option<&'a UnitSource>,
    key: Option<&'a str>,
    feature: Feature,
    /// For a column of a section, the name of its property.
    name: Option<&'a str>,
    width: Option<f32>,
    /// For a content in columns, the target class of its reference `by`, and this reference.
    pub(super) by: Option<(ClassId, RefId)>,
    pub(super) check: bool,
    pub(super) members: Vec<(ClassId, usize)>,
}

/// The cell of a row in a column.
pub struct TableCell<'a> {
    /// The form of its object: the values are read and the intents made by it.
    pub form: FormRef<'a>,
    /// Its widget.
    pub cell: &'a FormCell,
    /// Its object, as the lines name it; `None` for a cell that has none yet.
    pub(super) object: Option<ContentId>,
    /// `true` if it names its row: it is not to be changed.
    pub fixed: bool,
}

/// The state of a content in a table that the user sets without changing the working copy: its
/// filter, its sort and its row selected.
#[derive(Debug)]
pub(super) struct TableState {
    path: ContentPath,
    filter: String,
    /// The columns that sort it, the first one first: several only for the sort of the
    /// presentation. Compared by [`TableColumn::is_same`]: the columns are made again when the
    /// content changes.
    sort: Vec<(TableColumn, SortOrder)>,
    /// `true` once the sort of the presentation was applied: the user may have changed it since.
    sorted_first: bool,
    /// The rows shown, in their order, when there is a filter or a sort. Computed when one of
    /// them changes: a row changed later neither leaves nor moves. `None`: to compute. A row is
    /// named by [`RowLine::key`], which the copy of the content keeps.
    pub(super) rows: Option<Vec<ContentId>>,
    /// The revision of the document `rows` was computed for.
    revision: u64,
    /// The places of `rows` among the lines of the content, computed with them.
    places: Option<Vec<usize>>,
    /// The folded text of each row, for a filter typed letter by letter; forgotten when the
    /// texts change.
    texts: Option<Vec<String>>,
    /// The row selected; it may be hidden by the filter, or removed since.
    pub(super) selected: Option<ContentId>,
    /// In a table with a row per object, the one that the row selected designates: the row is found
    /// again by it. Kept by [`FormView::remember_row`].
    pub(super) target: Option<ObjectId>,
}

impl TableState {
    fn new(path: ContentPath) -> TableState {
        TableState {
            path,
            filter: String::new(),
            sort: Vec::new(),
            sorted_first: false,
            rows: None,
            revision: 0,
            places: None,
            texts: None,
            selected: None,
            target: None,
        }
    }

    pub(super) fn path(&self) -> &ContentPath {
        &self.path
    }

    fn is_filtered(&self) -> bool {
        !self.filter.trim().is_empty()
    }

    /// Gives `true` if another row, or none, was selected.
    pub(super) fn select(&mut self, row: ContentId) -> bool {
        let changed = self.selected.replace(row) != Some(row);
        if changed {
            self.target = None;
        }
        changed
    }
}

/// The state of a table by places among its rows, across Apply, which replaces their objects.
#[derive(Debug)]
pub(super) struct TablePlaces {
    path: ContentPath,
    rows: Option<Vec<usize>>,
    selected: Option<usize>,
}

impl TablePlaces {
    pub(super) fn path(&self) -> &ContentPath {
        &self.path
    }
}

/// The row to show: the interface scrolls to it once, when `count` changes.
#[derive(Debug, Clone)]
pub(super) struct Reveal {
    pub(super) count: u64,
    pub(super) path: ContentPath,
    /// Its key ([`RowLine::key`]).
    pub(super) row: ContentId,
    /// `true` for a row just added.
    pub(super) added: bool,
}

impl Reveal {
    pub(super) fn new(path: ContentPath, row: ContentId, added: bool) -> Reveal {
        Reveal {
            count: next_number(),
            path,
            row,
            added,
        }
    }
}

/// The row to show of a table: see [`FormRef::revealed_row`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RevealedRow {
    /// Changes each time there is a row to show: the interface scrolls to it once.
    pub count: u64,
    /// Its place among the rows shown; `None` if it is no longer there.
    pub row: Option<usize>,
    /// `true` for a row just added whose first cell takes the focus: the user types in it next.
    pub added: bool,
}

/// The buttons of a table: see [`FormRef::table_buttons`]. An intent `None`: the button is
/// disabled.
#[derive(Debug)]
pub struct TableButtons<'a> {
    /// One button per class that the content accepts.
    pub add: Vec<AddButton<'a>>,
    /// Removes the row selected; `None` for a content whose objects are not deleted one by one.
    pub remove: Option<Option<Intent>>,
    /// Moves the row selected up, then down; `None` for a content without order.
    pub moves: Option<[Option<Intent>; 2]>,
}

/// A button that adds an object to a table.
#[derive(Debug)]
pub struct AddButton<'a> {
    /// The label of its class; `None` for the only one.
    pub class: Option<&'a str>,
    pub intent: Option<Intent>,
}

/// A number never given before: the interface, which keeps the last one it saw, notices a change
/// even when the view was built again (preview of the design mode).
pub(crate) fn next_number() -> u64 {
    static LAST: AtomicU64 = AtomicU64::new(0);
    LAST.fetch_add(1, atomic::Ordering::Relaxed) + 1
}

impl ColumnsContent {
    /// The object of this content of `row`, an object of `store`, that designates `key`: the
    /// first one.
    pub(super) fn designating(
        &self,
        document: &Store,
        store: &Store,
        row: ObjectId,
        key: ObjectId,
    ) -> Option<ObjectId> {
        (store.children(row, self.reference).iter().copied())
            .find(|&obj| designated(document, store, obj, self.by) == Some(key))
    }
}

/// The object of the document that the single reference `by` of `obj` designates. In a draft, a
/// target is kept by its name.
pub(crate) fn designated(
    document: &Store,
    store: &Store,
    obj: ObjectId,
    by: RefId,
) -> Option<ObjectId> {
    match store.link(obj, by)? {
        LinkRef::Object(target) => Some(target),
        LinkRef::Unresolved(name) => {
            let class = store.model().reference(by).target();
            document.designations().target(class, name)
        }
    }
}

/// The place among `rows` of the row whose key is `key` (see [`RowLine::key`]).
fn row_place(rows: &[&RowLine], key: ContentId) -> Option<usize> {
    rows.iter().position(|row| row.key == key)
}

/// The places among `lines` of the rows `keys`, in this order. A row unknown to them was added
/// since: it comes last, unless a filter chose them.
fn arranged_places(lines: &[ContentLine], keys: &[ContentId], filtered: bool) -> Vec<usize> {
    let mut rest: HashMap<ContentId, usize> = (lines.iter().enumerate())
        .filter_map(|(place, line)| Some((line.row()?.key, place)))
        .collect();
    let mut places: Vec<usize> = keys.iter().filter_map(|key| rest.remove(key)).collect();
    if !filtered {
        let mut added: Vec<usize> = rest.into_values().collect();
        added.sort_unstable();
        places.extend(added);
    }
    places
}

/// The index of `class` in `members`.
fn index_of(members: &[(ClassId, usize)], class: ClassId) -> Option<usize> {
    (members.iter())
        .find(|(c, _)| *c == class)
        .map(|&(_, index)| index)
}

impl FormView {
    /// The columns of the table of the content of `path`, for the classes that it accepts, in the
    /// order of the model: those of the section `table` of each, or else the fields of its row
    /// form, then its contents in columns. For a table with a row per object, the fields of the
    /// row form, with the boxes of its contents.
    pub(super) fn table_columns(
        &self,
        store: &Store,
        shown: Option<ObjectId>,
        path: &ContentPath,
        validation: &ValidationState,
    ) -> Vec<TableColumn> {
        let row_per = self.per_object(path).map(|table| table.by);
        let mut plans: Vec<ColumnPlan<'_>> = Vec::new();
        for &(class, _) in self.read(store).content_classes(path.reference()) {
            if let Some(form) = row_form(&self.rows, class) {
                plan_columns(store, class, form, row_per.is_some(), &mut plans);
            }
        }
        let mut columns = Vec::new();
        for plan in plans {
            let texts = (self.is_text_table(path)).then(|| self.text_layout(&plan));
            let Some((target, by)) = plan.by else {
                // Its rows have one container: the same unit, if it is read in the data.
                let unit = match plan.units {
                    Some(units) => self.read(store).content_unit(path, units),
                    None => plan.unit,
                };
                columns.push(TableColumn {
                    label: with_unit(plan.label.to_owned(), unit),
                    width: plan.width,
                    members: plan.members,
                    check: plan.check,
                    fixed: row_per.map(Feature::Reference) == Some(plan.feature),
                    key: None,
                    texts,
                });
                continue;
            };
            // Without object shown, the headers of the objects are not known.
            let Some(shown) = shown else { continue };
            let designations = store.designations();
            // An object without identifier, or whose name fits another one too, cannot be
            // designated: a text typed in its column would be lost.
            let named = |key: ObjectId| {
                (designations.full_name(key))
                    .filter(|name| designations.target(target, name) == Some(key))
            };
            for (key, visible) in designable(store, Some(validation), shown, by) {
                if visible && let Some(name) = named(key) {
                    columns.push(TableColumn {
                        label: self.target_name(store, by, key),
                        width: None,
                        members: plan.members.clone(),
                        check: false,
                        fixed: false,
                        key: Some((key, name)),
                        texts,
                    });
                }
            }
        }
        columns
    }

    /// `true` if the table of the content of `path` shows the form of its row selected.
    pub(super) fn has_form(&self, path: &ContentPath) -> bool {
        self.row_tables.iter().any(|table| table.path == *path)
    }

    /// `true` if the cells of the table of the content of `path` are texts.
    pub(super) fn is_text_table(&self, path: &ContentPath) -> bool {
        (self.row_tables.iter()).any(|table| table.texts && table.path == *path)
    }

    /// Sorts each table shown for the first time as a view of the same list: by the first sort of
    /// the presentation of which a criterion has a column. A list that has an order keeps it.
    pub(super) fn sort_new_tables(&mut self, store: &Store) {
        let model = store.model();
        let mut sorts = Vec::new();
        for (path, columns) in &self.columns {
            if model.reference(path.reference()).is_ordered()
                || self.per_object(path).is_some()
                || self
                    .table_state(path)
                    .is_some_and(|table| table.sorted_first)
            {
                continue;
            }
            let Some(head) = self.table_head(path.reference()) else {
                continue;
            };
            let sort = first_sort(head.first_sorts.iter(), |shown| {
                (self.column_showing(model, columns, shown.own()?.feature())).cloned()
            });
            if !sort.is_empty() {
                sorts.push((path.clone(), sort));
            }
        }
        for (path, sort) in sorts {
            let table = self.table_state_mut(&path);
            (table.sort, table.rows, table.sorted_first) = (sort, None, true);
        }
    }

    /// What the tables of the lists of `reference` have around their rows.
    fn table_head(&self, reference: RefId) -> Option<&TableHead> {
        (self.grids().into_iter().flat_map(contents_of))
            .filter(|cell| cell.reference() == reference)
            .find_map(ContentCell::head)
    }

    /// The first column of `columns` that shows `feature`, or else a property of the same name of
    /// another class: two classes without a common property can have a column each.
    fn column_showing<'c>(
        &self,
        model: &Model,
        columns: &'c [TableColumn],
        feature: Feature,
    ) -> Option<&'c TableColumn> {
        let shown: Vec<(&TableColumn, Feature)> = (columns.iter())
            .filter(|column| column.key.is_none() && !column.check)
            .flat_map(|column| column.members.iter().map(move |member| (column, member)))
            .filter_map(|(column, &(class, index))| {
                let field = row_form(&self.rows, class)?.fields.get(index)?;
                Some((column, field.feature()?))
            })
            .collect();
        let name = feature.name(model);
        (shown.iter().find(|(_, other)| *other == feature))
            .or_else(|| shown.iter().find(|(_, other)| other.name(model) == name))
            .map(|&(column, _)| column)
    }

    /// The content in columns of the reference `content` in the rows of the class `class`.
    pub(super) fn columns_of(&self, class: ClassId, content: RefId) -> Option<&ColumnsContent> {
        (row_form(&self.rows, class)?.contents.iter())
            .find(|c| c.reference == content)?
            .columns
            .as_ref()
    }

    /// Gives `value` to `attr` of the object of a cell that designates `key`, in the draft of the
    /// content: creates the object if there is none. A value equal to the current one changes
    /// nothing, and an absent value creates nothing.
    pub(super) fn set_cell(
        &mut self,
        owner: Owner,
        attr: AttrId,
        value: OwnedValue,
        store: &Store,
    ) {
        let Owner::Cell {
            field,
            row,
            content,
            key,
        } = owner
        else {
            return;
        };
        let Some((held, obj)) = self.row_object(store, self.object, field, row) else {
            return;
        };
        let Some(columns) = self.columns_of(held.class_of(obj), content) else {
            return;
        };
        let (by, class) = (columns.by, columns.class);
        let current = columns.designating(store, held, obj, key);
        let before = current.map_or(Value::Unset, |obj| held.get(obj, attr));
        if same_value(&before, &value.as_value()) {
            return;
        }
        let emptied = value == OwnedValue::Unset;
        if let Some(obj) = current {
            self.set_row(field, row.beside(obj), attr, value, store);
        } else {
            // By full name, as every target of a draft.
            let Some(name) = store.full_name(key) else {
                return;
            };
            let view = self.id.clone();
            self.edit_content(field, Some(row), store, |draft, row| {
                let Some(obj) = draft.create(row, content, class) else {
                    return false;
                };
                draft.set_target(obj, by, Some(&name));
                if let Err(error) = draft.set(obj, attr, value.as_value()) {
                    tracing::warn!(view = %view, %error, "a value of a content was not set");
                }
                true
            });
        }
        self.emptied = emptied.then(|| self.translate_owner(owner));
    }

    /// Removes the object of the cell emptied, once it is left: a cell without value has no
    /// object.
    pub(super) fn leave_cell(&mut self, store: &Store) {
        let Some(owner) = self.emptied.take() else {
            return;
        };
        let Some(field) = owner.content_field() else {
            return;
        };
        // None if its row, or its object, was removed since. A cell emptied has a draft: it was
        // changed.
        let object = (self.read(store).owned(owner).target()).map(|(_, obj)| ContentId::Draft(obj));
        if object.is_some() {
            self.edit_content(field, object, store, |draft, obj| draft.remove(obj));
        }
    }

    /// Before Apply: removes, from the contents in columns of the form shown, those of a table
    /// that a condition hides included, the objects that designate an object removed from
    /// another content of the form. Their column goes with it, unless an object created since
    /// has its identifier: they will designate that one.
    pub(super) fn drop_columns(&mut self, store: &Store) {
        let mut removed: HashSet<ObjectId> = HashSet::new();
        for (_, draft) in self.changed_drafts() {
            if draft.removed().next().is_none() {
                continue;
            }
            let originals = draft.originals();
            let created: HashSet<&str> = (draft.store().descendants(draft.holder()).iter())
                .filter(|&&obj| draft.contains(obj) && !originals.contains_key(&obj))
                .filter_map(|&obj| draft.store().identifier_of(obj))
                .collect();
            removed.extend(draft.removed().filter(|&obj| {
                (store.identifier_of(obj)).is_none_or(|name| !created.contains(name))
            }));
        }
        if removed.is_empty() {
            return;
        }
        let mut tables = Vec::new();
        if let (_, Some(form)) = self.current(store) {
            for cell in contents_of(form) {
                let path = ContentPath::under(None, cell.reference());
                if let Some((held, holder, id)) = self.content_holder(store, &path) {
                    let mut found = Vec::new();
                    self.add_tables(held, holder, cell, &mut found);
                    tables.extend(found.into_iter().map(|rows| (path.root(), held, rows, id)));
                }
            }
        }
        let mut objects: Vec<(RefId, ContentId)> = Vec::new();
        let mut seen: HashSet<(RefId, ContentId)> = HashSet::new();
        for (field, held, rows, id) in tables {
            for &row in rows {
                let form = row_form(&self.rows, held.class_of(row));
                let contents = form.map_or(&[][..], |form| &form.contents);
                for columns in contents.iter().filter_map(|c| c.columns.as_ref()) {
                    let orphans = (held.children(row, columns.reference).iter()).filter(|&&obj| {
                        designated(store, held, obj, columns.by)
                            .is_some_and(|key| removed.contains(&key))
                    });
                    for &obj in orphans {
                        // Two tables may show the same objects.
                        if seen.insert((field, id(obj))) {
                            objects.push((field, id(obj)));
                        }
                    }
                }
            }
        }
        for (field, object) in objects {
            // The first removal copies a content not changed yet.
            let object = self.translate(field, object);
            self.edit_content(field, Some(object), store, |draft, obj| draft.remove(obj));
        }
    }

    /// Adds to `tables` the objects of each table that `cell`, a content of `holder`, shows: its
    /// own, or those in the forms of its object or of its nodes, selected or not; even hidden by a
    /// condition or by a tab.
    fn add_tables<'s>(
        &self,
        store: &'s Store,
        holder: ObjectId,
        cell: &ContentCell,
        tables: &mut Vec<&'s [ObjectId]>,
    ) {
        let objects = store.children(holder, cell.reference());
        if cell.is_table() {
            tables.push(objects);
        }
        let Some(kind) = cell.grid_for() else {
            return;
        };
        let nodes = match kind {
            GridFor::Node => self.every_node(store, holder, cell.reference()),
            GridFor::Content | GridFor::Row(_) => objects.to_vec(),
        };
        for obj in nodes {
            let grid = self.object_grid(store.class_of(obj), kind);
            for inner in grid.into_iter().flat_map(contents_of) {
                self.add_tables(store, obj, inner, tables);
            }
        }
    }

    /// The objects of the content of `path`: those of the draft if the content was copied.
    pub(super) fn content_rows<'a>(
        &'a self,
        store: &'a Store,
        path: &ContentPath,
    ) -> Option<ContentObjects<'a>> {
        let (store, holder, id) = self.content_holder(store, path)?;
        Some((store, store.children(holder, path.reference()), id))
    }

    /// The state of the table of `path`, a new one if it has none.
    pub(super) fn table_state_mut(&mut self, path: &ContentPath) -> &mut TableState {
        let index = (self.tables.iter().position(|t| t.path == *path)).unwrap_or_else(|| {
            self.tables.push(TableState::new(path.clone()));
            self.tables.len() - 1
        });
        &mut self.tables[index]
    }

    fn table_state(&self, path: &ContentPath) -> Option<&TableState> {
        self.tables.iter().find(|table| table.path == *path)
    }

    /// The key of the row selected of the table of `path`.
    pub(super) fn selected_key(&self, path: &ContentPath) -> Option<ContentId> {
        self.table_state(path)?.selected
    }

    /// Selects the row of key `row` of the table of `path`.
    pub(super) fn select_row(&mut self, store: &Store, path: &ContentPath, row: ContentId) {
        if !self.table_state_mut(path).select(row) {
            return;
        }
        // No refresh follows if the table shows no form beside its rows.
        self.remember_row(store, path);
        // The form of the row left goes away, maybe with the field being typed in.
        self.leave_field(store);
        self.forget_row_form(path);
    }

    /// Another row of the table of `path` is selected: the form beside it, if it shows one, is
    /// that of another object.
    fn forget_row_form(&mut self, path: &ContentPath) {
        if self.has_form(path) {
            self.forget_under(path);
            self.layout_key = None;
        }
    }

    /// Selects, in the table of `path`, which shows the form of its row, the row of the object that
    /// holds `obj`, an object of the document received, or of `obj` itself: `false` if it was, or
    /// without such a row.
    pub(super) fn select_row_received(
        &mut self,
        store: &Store,
        path: &ContentPath,
        obj: ObjectId,
    ) -> bool {
        let object = self.translate(path.root(), ContentId::Document(obj));
        let row = self
            .row_object(store, self.object, path.root(), object)
            .zip(self.content_holder(store, path))
            .and_then(|((held, obj), (_, holder, id))| {
                Some(id(head_above(held, (holder, path.reference()), obj)?))
            })
            .map(|row| self.node_key(path.root(), row));
        let Some(row) = row.filter(|&row| self.selected_key(path) != Some(row)) else {
            return false;
        };
        self.select_row(store, path, row);
        self.reveal(path, row, false);
        true
    }

    /// Changes the text of the filter of the content of `path`.
    pub(super) fn set_filter(&mut self, path: &ContentPath, text: String) {
        let table = self.table_state_mut(path);
        table.filter = text;
        table.rows = None;
        self.tables_changed = true;
    }

    /// A click on the header of the column `column` of the content of `path`. The order of a
    /// list that has one matters: it is not sorted.
    pub(super) fn sort_by(&mut self, store: &Store, path: &ContentPath, column: usize) {
        if store.model().reference(path.reference()).is_ordered() {
            return;
        }
        let columns = self.columns_shown(path).unwrap_or(&[]);
        let Some(column) = columns.get(column).cloned() else {
            return;
        };
        let table = self.table_state_mut(path);
        let current = table
            .sort
            .iter()
            .find(|(sorted, _)| sorted.is_same(&column));
        let next = next_order(current.map(|&(_, order)| order));
        table.sort = next.map(|order| (column, order)).into_iter().collect();
        table.rows = None;
        self.tables_changed = true;
    }

    /// The table that has a row for the object `object` in the content of `field`; `None` for an
    /// object shown in a line.
    fn table_of(&self, store: &Store, field: RefId, object: ContentId) -> Option<ContentPath> {
        self.path_to(store, field, object)
            .filter(|path| self.is_table(path))
    }

    /// `true` if the object `object` of the content of `field` is a row of a table whose columns are
    /// those of the section of its class, and whose cells are edited in place.
    pub(super) fn edits_section(&self, store: &Store, field: RefId, object: ContentId) -> bool {
        (self.table_of(store, field, object))
            .is_some_and(|path| self.per_object(&path).is_none() && !self.is_text_table(&path))
    }

    /// Shows and selects the row of the object `object` just added in the draft of `field`, if a
    /// table holds it: its filter would hide it.
    pub(super) fn show_added(&mut self, store: &Store, field: RefId, object: ObjectId) {
        let object = ContentId::Draft(object);
        if let Some(path) = self.table_of(store, field, object) {
            self.reveal(&path, object, true);
        }
    }

    /// Shows the row of the object `object` of the content `field`, about to move, if a table
    /// holds it.
    pub(super) fn show_moved(&mut self, store: &Store, field: RefId, object: ContentId) {
        if let Some((path, row)) = self.row_key(store, field, object) {
            self.reveal(&path, row, false);
        }
    }

    /// Shows the row of key `row`, one of those that the table of `path` shows.
    pub(super) fn show_row(&mut self, path: ContentPath, row: ContentId) {
        self.revealed = Some(Reveal::new(path, row, false));
    }

    /// Selects and shows the row of key `row`, which the filter may hide: it is cleared.
    fn reveal(&mut self, path: &ContentPath, row: ContentId, added: bool) {
        let table = self.table_state_mut(path);
        let other = table.select(row);
        if !table.filter.is_empty() {
            table.filter.clear();
            table.rows = None;
        }
        if other {
            self.forget_row_form(path);
        }
        self.revealed = Some(Reveal::new(path.clone(), row, added));
    }

    /// Before the removal of the object `object` of the content `field`: if its row is the one
    /// selected, selects the next one shown, or the previous one for the last.
    pub(super) fn select_neighbour(&mut self, store: &Store, field: RefId, object: ContentId) {
        let Some((path, row)) = self.row_key(store, field, object) else {
            return;
        };
        // Its row stays, without object.
        if self.per_object(&path).is_some() {
            return;
        }
        if self.table_state(&path).and_then(|table| table.selected) != Some(row) {
            return;
        }
        let rows: Vec<&RowLine> = self.shown_rows(&path).collect();
        let place = row_place(&rows, row);
        let neighbour = place.and_then(|place| {
            (rows.get(place + 1)).or_else(|| place.checked_sub(1).and_then(|p| rows.get(p)))
        });
        let neighbour = neighbour.map(|row| row.key);
        self.table_state_mut(&path).selected = neighbour;
        self.forget_row_form(&path);
    }

    /// The table that shows the object `object` of the content `field`, and the key of its row;
    /// `None` for an object shown in a line.
    fn row_key(
        &self,
        store: &Store,
        field: RefId,
        object: ContentId,
    ) -> Option<(ContentPath, ContentId)> {
        let object = self.translate(field, object);
        let path = self.table_of(store, field, object)?;
        let row = (self.all_rows(&path))
            .find(|row| self.translate(field, row.object) == object)?
            .key;
        Some((path, row))
    }

    /// The states of the tables by places, before Apply replaces their objects; given to
    /// [`FormView::restore_table`] after it.
    pub(super) fn table_places(&self, store: &Store) -> Vec<TablePlaces> {
        (self.tables.iter())
            .map(|table| {
                // The places of the objects in the content, and not those of its lines: a table
                // in a tab that is not current has none.
                let places: HashMap<ContentId, usize> = (self.content_rows(store, &table.path))
                    .into_iter()
                    .flat_map(|(_, objects, id)| objects.iter().map(move |&obj| id(obj)))
                    .enumerate()
                    .map(|(place, object)| (object, place))
                    .collect();
                let root = table.path.root();
                let place = |&key: &ContentId| places.get(&self.translate(root, key)).copied();
                TablePlaces {
                    path: table.path.clone(),
                    rows: (table.rows.as_ref()).map(|rows| rows.iter().filter_map(place).collect()),
                    selected: table.selected.as_ref().and_then(place),
                }
            })
            .collect()
    }

    /// The state of a table, at the same places after Apply.
    pub(super) fn restore_table(&mut self, document: &Document, places: TablePlaces) {
        // Its row selected is found by its target, and its blank rows are new ones.
        if self.per_object(&places.path).is_some() {
            self.table_state_mut(&places.path).rows = None;
            return;
        }
        let Some((_, rows, id)) = self.content_rows(document.store(), &places.path) else {
            return;
        };
        let key = |place: usize| rows.get(place).map(|&obj| id(obj));
        let shown = (places.rows).map(|rows| rows.into_iter().filter_map(key).collect());
        let selected = places.selected.and_then(key);
        let table = self.table_state_mut(&places.path);
        table.rows = shown;
        table.revision = document.revision();
        table.selected = selected;
    }

    /// The contents that `of` accepts, by their reference of the object shown, went back to the
    /// document: the rows that their tables show are computed again by the next refresh, and a row
    /// added is no longer selected.
    pub(super) fn reset_tables(&mut self, of: impl Fn(RefId) -> bool) {
        for table in (self.tables.iter_mut()).filter(|table| of(table.path.root())) {
            table.rows = None;
            (table.selected).take_if(|row| matches!(row, ContentId::Draft(_)));
        }
    }

    /// The texts of the contents may have changed: what was computed from them is forgotten.
    pub(super) fn texts_changed(&mut self) {
        self.content_version = next_number();
        for table in &mut self.tables {
            table.texts = None;
        }
    }

    /// Finds the row of the object received that the form shows in line, then applies the
    /// filters and the sorts to the lines of the tables.
    pub(super) fn arrange_lines(&mut self, document: &Document) {
        let store = document.store();
        if let Some(obj) = self.received.take()
            && let Some((path, row)) = self.row_of(store, obj)
        {
            self.reveal(&path, row, false);
        }
        // Other rows may be shown: their height may be another one.
        self.content_version = next_number();
        for index in 0..self.tables.len() {
            let mut texts = self.tables[index].texts.take();
            let table = &self.tables[index];
            let path = &table.path;
            // Hidden by its condition: its rows are computed when it is shown again.
            let Some(lines) = self.lines_of(path) else {
                let table = &mut self.tables[index];
                (table.rows, table.places) = (None, None);
                continue;
            };
            // A draft does not change with the document; its rows changed stay.
            let stale = table.rows.is_none()
                || (self.changed_draft(path.root()).is_none()
                    && table.revision != document.revision());
            let columns = self.columns_shown(path).unwrap_or(&[]);
            let criteria = table.sort.iter().filter_map(|(column, order)| {
                Some((columns.iter().find(|c| c.is_same(column))?, *order))
            });
            let sort: Vec<(&TableColumn, SortOrder)> = criteria.collect();
            // A column that sorted it may be gone: a language removed.
            let sort_lost = sort.len() < table.sort.len();
            let rows = if !table.is_filtered() && sort.is_empty() {
                None
            } else if stale || sort_lost {
                if table.is_filtered() && texts.is_none() {
                    texts = Some(self.row_texts(store, path));
                }
                let texts = texts.as_deref().unwrap_or(&[]);
                Some(self.rows_shown(store, table, texts, &sort))
            } else {
                table.rows.clone()
            };
            let places =
                (rows.as_ref()).map(|rows| arranged_places(lines, rows, table.is_filtered()));
            let kept = sort_lost.then(|| {
                (sort.iter())
                    .map(|&(column, order)| (column.clone(), order))
                    .collect()
            });
            let table = &mut self.tables[index];
            (table.rows, table.places, table.texts) = (rows, places, texts);
            table.revision = document.revision();
            if let Some(kept) = kept {
                table.sort = kept;
            }
        }
    }

    /// The table and the row that show `obj`, an object of the document received: the row of the
    /// object, or of its ancestor that has one, for the object of a cell.
    fn row_of(&self, store: &Store, obj: ObjectId) -> Option<(ContentPath, ContentId)> {
        crate::tree::ancestors(store, obj).find_map(|obj| {
            let key = ContentId::Document(obj);
            (self.columns.iter())
                .map(|(path, _)| path)
                .find(|path| self.all_rows(path).any(|row| row.key == key))
                .map(|path| (path.clone(), key))
        })
    }

    /// The rows of the content of `path`, without the filter nor the sort of its table.
    fn all_rows(&self, path: &ContentPath) -> impl Iterator<Item = &RowLine> + use<'_> {
        let lines = self.lines_of(path).unwrap_or(&[]);
        lines.iter().filter_map(ContentLine::row)
    }

    /// The text of the cells of each row of the content of `path`, folded, for its filter.
    fn row_texts(&self, store: &Store, path: &ContentPath) -> Vec<String> {
        let form = self.read(store);
        let columns = self.columns_shown(path).unwrap_or(&[]);
        (self.all_rows(path))
            .map(|row| {
                let mut cells = String::new();
                for column in columns {
                    // The pattern of the column counts where it is shown.
                    let look = (column.texts).and_then(|_| form.column_look(row.class, column));
                    let shown = form.column_cell(path.root(), row, column);
                    let text = shown.as_ref().map(|cell| cell.shown(look));
                    let text = text.as_ref().and_then(Cell::text);
                    push_cell(text.unwrap_or_default(), &mut cells);
                    if let Some(cell) = shown {
                        cell.push_left_out(&mut cells);
                    }
                }
                cells
            })
            .collect()
    }

    /// The rows of `table` whose text among `texts` holds every word of its filter, in the
    /// order of `sort`, or else of the content. `texts` is empty without filter.
    fn rows_shown(
        &self,
        store: &Store,
        table: &TableState,
        texts: &[String],
        sort: &[(&TableColumn, SortOrder)],
    ) -> Vec<ContentId> {
        let field = table.path.root();
        let words = FilterWords::new(&table.filter);
        let form = self.read(store);
        let rows = (self.all_rows(&table.path).enumerate())
            .filter(|(index, _)| texts.get(*index).is_none_or(|text| words.all_in(text)))
            .map(|(_, row)| row);
        if sort.is_empty() {
            return rows.map(|row| row.key).collect();
        }
        let rows: Vec<&RowLine> = rows.collect();
        let criteria: Vec<(Vec<SortKey<'_>>, SortOrder)> = (sort.iter())
            .map(|&(column, order)| {
                let in_shown_unit = form.compares_in_shown_unit(column);
                let key = |&row: &&RowLine| {
                    let cell = form.column_cell(field, row, column);
                    cell.map_or(SortKey::Absent, |cell| cell.sort_key(in_shown_unit))
                };
                (rows.iter().map(key).collect(), order)
            })
            .collect();
        let mut sorted = sort_key::positions(rows.len());
        sort_key::sort_rows(&mut sorted, &criteria);
        (sorted.into_iter())
            .map(|place| rows[place as usize].key)
            .collect()
    }

    /// The rows of the content of `path` that its table shows, filtered and sorted.
    fn shown_rows(&self, path: &ContentPath) -> impl Iterator<Item = &RowLine> + use<'_> {
        let places = (self.table_state(path)).and_then(|table| table.places.as_ref());
        let lines = self.lines_of(path).unwrap_or(&[]);
        // Those of `places`, or else all of them.
        let all = if places.is_none() { lines } else { &[] };
        (places.into_iter().flatten())
            .filter_map(|&place| lines.get(place)?.row())
            .chain(all.iter().filter_map(ContentLine::row))
    }

    /// The lines of the content of `path`, without the filter nor the sort of its table.
    pub(super) fn lines_of(&self, path: &ContentPath) -> Option<&[ContentLine]> {
        (self.lines.iter())
            .find(|(other, _)| other == path)
            .map(|(_, lines)| lines.as_slice())
    }

    /// `true` if the content of `path` is shown in a table.
    fn is_table(&self, path: &ContentPath) -> bool {
        self.columns_shown(path).is_some()
    }

    /// The columns of the content of `path`, if it is shown in a table.
    fn columns_shown(&self, path: &ContentPath) -> Option<&[TableColumn]> {
        (self.columns.iter())
            .find(|(other, _)| other == path)
            .map(|(_, columns)| columns.as_slice())
    }
}

/// Puts `plan` in the first column of `plans` of the same kind, for the same property, of the same
/// label key or, between two sections, for a property of the same name, that has no cell for its
/// classes; else in a new one.
fn add_plan<'a>(plans: &mut Vec<ColumnPlan<'a>>, plan: ColumnPlan<'a>) {
    let shared = plans.iter_mut().find(|other| {
        other.by.map(|(target, _)| target) == plan.by.map(|(target, _)| target)
            && other.check == plan.check
            && (other.feature == plan.feature
                || same(other.key, plan.key)
                || same(other.name, plan.name))
            // One field per class in a column.
            && (plan.members.iter()).all(|&(class, _)| index_of(&other.members, class).is_none())
    });
    match shared {
        Some(other) => {
            other.members.extend(plan.members);
            if (other.unit, other.units) != (plan.unit, plan.units) {
                (other.unit, other.units) = (None, None);
            }
        }
        None => plans.push(plan),
    }
}

/// `true` if two columns have the same text, a label key or a name.
fn same(one: Option<&str>, other: Option<&str>) -> bool {
    one.is_some() && one == other
}

/// Adds the columns of `form`, the row form of `class`, to `plans`: those of its section, or else
/// its fields, and its contents in columns; each in the column of the same property or label key,
/// else in a new one. For a table with a row per object (`per_object`), its fields and the boxes of
/// its contents.
fn plan_columns<'a>(
    store: &'a Store,
    class: ClassId,
    form: &'a RowForm,
    per_object: bool,
    plans: &mut Vec<ColumnPlan<'a>>,
) {
    let model = store.model();
    let field_plan = |index: usize, field: &'a RowField| {
        let feature = field.feature()?;
        Some(ColumnPlan {
            label: &field.bare_label,
            unit: field.unit.as_deref(),
            units: match &field.cell {
                FormCell::Widget(widget) => widget.units(),
                _ => None,
            },
            key: field.key.as_deref(),
            feature,
            name: None,
            width: None,
            by: None,
            check: false,
            members: vec![(class, index)],
        })
    };
    let section = form.section.as_ref().filter(|_| !per_object);
    if let Some(section) = section {
        for (place, &width) in section.widths.iter().enumerate() {
            let index = section.first + place;
            if let Some(mut plan) = field_plan(index, &form.fields[index]) {
                plan.name = Some(plan.feature.name(model));
                plan.width = width;
                add_plan(plans, plan);
            }
        }
    }
    for &part in &form.order {
        match part {
            RowPart::Field(index) => {
                if section.is_none()
                    && let Some(plan) = field_plan(index, &form.fields[index])
                {
                    add_plan(plans, plan);
                }
            }
            RowPart::Content(index) => {
                // A content shown in rows has no cell in a table.
                let content = &form.contents[index];
                let Some(columns) = &content.columns else {
                    if per_object && content.check.is_some() {
                        let plan = ColumnPlan {
                            label: &content.label,
                            unit: None,
                            units: None,
                            key: content.key.as_deref(),
                            feature: Feature::Reference(content.reference),
                            name: None,
                            width: None,
                            by: None,
                            check: true,
                            members: vec![(class, index)],
                        };
                        add_plan(plans, plan);
                    }
                    continue;
                };
                let target = model.reference(columns.by).target();
                let plan = ColumnPlan {
                    label: &content.label,
                    unit: None,
                    units: None,
                    key: content.key.as_deref(),
                    feature: Feature::Reference(columns.reference),
                    name: None,
                    width: None,
                    by: Some((target, columns.by)),
                    check: false,
                    members: vec![(class, index)],
                };
                add_plan(plans, plan);
            }
        }
    }
}

impl<'a> FormRef<'a> {
    /// The reference of the object shown whose content holds that of `cell`, a cell of this form:
    /// its own for the form of the object shown.
    pub(super) fn content_field(&self, cell: &ContentCell) -> RefId {
        (self.owner.content_field()).unwrap_or_else(|| cell.reference())
    }

    /// The path of the content of `cell`, a cell of this form: a key for the state that the
    /// interface keeps of it.
    pub fn content_path(&self, cell: &ContentCell) -> ContentPath {
        ContentPath::under(self.holder().as_ref(), cell.reference())
    }

    /// The path of the content whose object this form reads; `None` for the object shown.
    pub(super) fn holder(&self) -> Option<ContentPath> {
        match self.owner {
            Owner::Row { field, object } => self.view.path_to(self.store, field, object),
            Owner::Shown | Owner::Cell { .. } => None,
        }
    }

    /// The columns of a content shown in a table (widget `ContentTable`), without or with
    /// objects. `None`: a content shown in rows.
    pub fn content_columns(&self, cell: &ContentCell) -> Option<&'a [TableColumn]> {
        if !cell.is_table() {
            return None;
        }
        Some((self.view.columns_shown(&self.content_path(cell))).unwrap_or(&[]))
    }

    /// The rows that the table of `cell` shows, from top to bottom: those that its filter keeps,
    /// in the order of its sort. None without object.
    pub fn table_rows(&self, cell: &ContentCell) -> Vec<&'a RowLine> {
        match self.object {
            Some(_) => self.view.shown_rows(&self.content_path(cell)).collect(),
            None => Vec::new(),
        }
    }

    /// The cell of `row` in `column`, one of the columns of `cell`; `None` if the class of the
    /// row has not this field, or if a condition hides it: the cell stays empty.
    pub fn table_cell(
        &self,
        cell: &ContentCell,
        row: &RowLine,
        column: &TableColumn,
    ) -> Option<TableCell<'a>> {
        self.column_cell(self.content_field(cell), row, column)
    }

    fn column_cell(
        &self,
        field: RefId,
        row: &RowLine,
        column: &TableColumn,
    ) -> Option<TableCell<'a>> {
        let row_form = self.row_form(row.class)?;
        let index = index_of(&column.members, row.class)?;
        if column.check {
            let shown = row.contents.contains(&index);
            return shown.then_some(TableCell {
                form: self.owned(Owner::Row {
                    field,
                    object: row.object,
                }),
                cell: row_form.contents[index].check.as_ref()?,
                object: Some(row.object),
                fixed: false,
            });
        }
        let Some(key) = column.key() else {
            return row.fields.contains(&index).then(|| TableCell {
                form: self.owned(Owner::Row {
                    field,
                    object: row.object,
                }),
                cell: &row_form.fields[index].cell,
                object: Some(row.object),
                fixed: column.fixed,
            });
        };
        if !row.contents.contains(&index) {
            return None;
        }
        let columns = row_form.contents[index].columns.as_ref()?;
        let form = self.owned(Owner::Cell {
            field,
            row: row.object,
            content: columns.reference,
            key,
        });
        Some(TableCell {
            form,
            cell: &columns.form.fields.first()?.cell,
            object: form.target().map(|(_, obj)| row.object.beside(obj)),
            fixed: false,
        })
    }

    /// Adds to `found` the problems of the objects of the contents in columns of `row`. An object
    /// has a cell if it is the first of its content that designates the object of a column.
    pub(super) fn cell_problems(
        &self,
        path: &'a ContentPath,
        row: &RowLine,
        found: &mut Vec<RowProblems<'a>>,
    ) {
        if row.contents.is_empty() {
            return;
        }
        let Some(form) = self.row_form(row.class) else {
            return;
        };
        let field = path.root();
        let held = (self.view).row_object(self.store, self.object, field, row.object);
        let Some((store, holder)) = held else {
            return;
        };
        for &index in &row.contents {
            let Some(columns) = &form.contents[index].columns else {
                continue;
            };
            for &obj in store.children(holder, columns.reference) {
                let object = row.object.beside(obj);
                let Some((_, problems)) = self.problems_of(field, object) else {
                    continue;
                };
                let in_cell = designated(self.store, store, obj, columns.by).is_some_and(|key| {
                    self.has_column(path, key)
                        && columns.designating(self.store, store, holder, key) == Some(obj)
                });
                found.push(RowProblems {
                    path,
                    object,
                    row: Some((row.object, in_cell.then_some(columns.value))),
                    store,
                    problems,
                });
            }
        }
    }

    /// `true` if the table of the content of `path` has a column for the object `object`.
    fn has_column(&self, path: &ContentPath, object: ObjectId) -> bool {
        let columns = self.view.columns_shown(path).unwrap_or(&[]);
        columns.iter().any(|column| column.key() == Some(object))
    }

    /// The text of the filter of `cell`; `None` for a content without filter.
    pub fn content_filter(&self, cell: &ContentCell) -> Option<&'a str> {
        if !cell.head()?.options.filter {
            return None;
        }
        let table = self.view.table_state(&self.content_path(cell));
        Some(table.map_or("", |table| &table.filter))
    }

    /// The number of rows that the table of `cell` shows, and that of all its rows, `3 / 21`, or
    /// `21` without filter; `None` without counter.
    pub fn content_counter(&self, cell: &ContentCell) -> Option<String> {
        let options = cell.head()?.options;
        // Drawn at each frame: the rows are only counted for a table that shows their number.
        if !options.counter {
            return None;
        }
        let (mut shown, mut all) = (0, 0);
        if self.object.is_some() {
            let path = self.content_path(cell);
            shown = self.view.shown_rows(&path).count();
            all = self.view.all_rows(&path).count();
        }
        Some(counter(options.filter, shown, all))
    }

    /// The intent of a text typed in the filter of `cell`.
    pub fn filter_intent(&self, cell: &ContentCell, text: String) -> Intent {
        self.intent(FormIntent::ContentFilter {
            path: self.content_path(cell),
            text,
        })
    }

    /// The arrow of the header of the column `column` of the table of `cell`, if it sorts it, with
    /// its rank if several columns do.
    pub fn sort_indicator(&self, cell: &ContentCell, column: &TableColumn) -> Option<String> {
        let table = self.view.table_state(&self.content_path(cell))?;
        sort_indicator(&table.sort, |sorted| sorted.is_same(column))
    }

    /// The intent of a click on the header of the column at `column` of the table of `cell`;
    /// `None` for a list whose order matters, or a table whose options refuse it: it is not sorted.
    pub fn sort_intent(&self, cell: &ContentCell, column: usize) -> Option<Intent> {
        let sortable = cell.head().is_some_and(|table| table.options.sortable)
            && !(self.store.model().reference(cell.reference())).is_ordered();
        let path = self.content_path(cell);
        sortable.then(|| self.intent(FormIntent::ContentSort { path, column }))
    }

    /// The place of the row selected of the table of `cell` among those it shows; `None` if the
    /// filter hides it.
    pub fn selected_row(&self, cell: &ContentCell) -> Option<usize> {
        let path = self.content_path(cell);
        self.place_shown(&path, self.view.selected_key(&path)?)
    }

    /// The place of the row of key `key` among those that the table of `path` shows.
    fn place_shown(&self, path: &ContentPath, key: ContentId) -> Option<usize> {
        self.object?;
        (self.view.shown_rows(path)).position(|row| row.key == key)
    }

    fn selected_line(&self, cell: &ContentCell) -> Option<&'a RowLine> {
        self.object?;
        let path = self.content_path(cell);
        let selected = self.view.table_state(&path)?.selected?;
        (self.view.shown_rows(&path)).find(|row| row.key == selected)
    }

    /// The form of the object selected in the table or in the tree of `cell`, or a text that invites to
    /// select one; `None` for a content without form.
    pub fn selected_form(&self, cell: &ContentCell) -> Option<TreeDetail<'a>> {
        match cell.is_tree() {
            true => self.tree_detail(cell),
            false => self.row_detail(cell),
        }
    }

    /// The form of the row selected of the table of `cell`, or a text that invites to select one;
    /// `None` for a table without form ([`ContentCell::has_row_form`]), or without object.
    pub fn row_detail(&self, cell: &ContentCell) -> Option<TreeDetail<'a>> {
        let place = cell.grid_for().filter(|_| cell.is_table())?;
        self.object?;
        let path = self.content_path(cell);
        let selected = (self.selected_line(cell))
            .and_then(|_| self.view.selected_row_object(self.store, &path));
        let Some((store, obj, object)) = selected else {
            let (catalog, language) = self.texts?;
            let invite = catalog.text(language, &Message::SelectRowForm);
            return Some(TreeDetail::Invite(invite));
        };
        let class = store.class_of(obj);
        let title = self.row_class(cell, class);
        Some(self.object_under(path.root(), object, class, place, title))
    }

    /// The label of `class`, that of a row of the table of `cell`; `None` if every row has the
    /// same one.
    pub fn row_class(&self, cell: &ContentCell, class: ClassId) -> Option<&'a str> {
        let classes = self.content_classes(cell.reference());
        (classes.iter())
            .find(|(c, _)| *c == class && classes.len() > 1)
            .map(|(_, label)| label.as_str())
    }

    /// The text of a form without anything to set, beside a table that shows every property of the
    /// row selected.
    pub fn no_setting_text(&self) -> Option<String> {
        let (catalog, language) = self.texts?;
        Some(catalog.text(language, &Message::NoOtherSetting))
    }

    /// The intent that selects `row` in the table of `cell`.
    pub fn select_intent(&self, cell: &ContentCell, row: &RowLine) -> Intent {
        self.intent(FormIntent::ContentSelect {
            path: self.content_path(cell),
            row: row.key,
            reveal: false,
        })
    }

    /// The intent of an arrow in a table of texts, down if `forward`, else up: selects the row
    /// beside the one selected, or the first one without selection, and shows it. `None` at an end.
    pub fn arrow_intent(&self, cell: &ContentCell, forward: bool) -> Option<Intent> {
        let rows = self.table_rows(cell);
        let selected = self.view.selected_key(&self.content_path(cell));
        let selected = selected.and_then(|key| row_place(&rows, key));
        let row = rows.get(next_row(selected, forward)?)?;
        Some(self.intent(FormIntent::ContentSelect {
            path: self.content_path(cell),
            row: row.key,
            reveal: true,
        }))
    }

    /// `true` if the buttons of the table or of the tree `cell` are icons in a column at its left;
    /// `false` if they are above it, with their texts, or if it has none.
    pub fn has_button_column(&self, cell: &ContentCell) -> bool {
        cell.buttons_at_left()
            && match cell.is_tree() {
                true => self.object.is_some(),
                false => self.add_line(cell).is_some(),
            }
    }

    /// The line that adds a row to the table of `cell`; `None` if the table has no buttons: without
    /// object, or in a source in read-only mode.
    fn add_line(&self, cell: &ContentCell) -> Option<&'a AddLine> {
        match self.view.lines_of(&self.content_path(cell))?.last() {
            Some(ContentLine::Add(add)) if self.content_editable() => Some(add),
            _ => None,
        }
    }

    /// The buttons of the table of `cell`: those that add, then those that act on the row
    /// selected. `None` without object, or in a source in read-only mode.
    pub fn table_buttons(&self, cell: &ContentCell) -> Option<TableButtons<'a>> {
        let path = self.content_path(cell);
        let add = self.add_line(cell)?;
        let classes = self.content_classes(cell.reference());
        let selected = self.selected_line(cell);
        let ordered = (self.store.model().reference(cell.reference())).is_ordered();
        // The neighbours of a row may be hidden: it does not move under a filter.
        let filtered = (self.view.table_state(&path)).is_some_and(TableState::is_filtered);
        let moves = |up: bool| {
            let row = selected.filter(|row| {
                if filtered {
                    return false;
                }
                (row.moves).is_some_and(|(can_up, can_down)| if up { can_up } else { can_down })
            })?;
            Some(self.move_intent(cell, row, up))
        };
        Some(TableButtons {
            // A row per object: none is missing.
            add: (classes.iter())
                .filter(|_| self.view.per_object(&path).is_none())
                .map(|(class, label)| AddButton {
                    class: (classes.len() > 1).then_some(label.as_str()),
                    intent: (!add.full).then(|| self.add_intent(cell, add, *class)),
                })
                .collect(),
            remove: (!self.view.keeps_objects(self.store, &path)).then(|| {
                let row = selected.filter(|row| row.removable)?;
                Some(self.remove_intent(cell, row))
            }),
            moves: ordered.then(|| [moves(true), moves(false)]),
        })
    }

    /// The entries of the toolbar of the table of `cell`, after its buttons: actions of the
    /// window, greyed out when they do not apply.
    pub fn table_toolbar<'c>(&self, cell: &'c ContentCell) -> Vec<MenuNode<'c>>
    where
        'a: 'c,
    {
        match (cell.head(), self.menus) {
            (Some(head), Some(builder)) => builder.build_window(&head.toolbar),
            _ => Vec::new(),
        }
    }

    /// The row to show of the table of `cell`: the one just added or moved, that of an object
    /// received, or the one reached by an arrow.
    pub fn revealed_row(&self, cell: &ContentCell) -> Option<RevealedRow> {
        let path = self.content_path(cell);
        let reveal = (self.view.revealed.as_ref()).filter(|reveal| reveal.path == path)?;
        Some(RevealedRow {
            count: reveal.count,
            row: self.place_shown(&path, reveal.row),
            // In a table of texts, the form of the row takes the focus (`focus_request`).
            added: reveal.added && !cell.is_text_table(),
        })
    }

    /// `true` if the classes of `column` have different units in the model, and are shown in one:
    /// their numbers compare in this one.
    fn compares_in_shown_unit(&self, column: &TableColumn) -> bool {
        if column.check {
            return false;
        }
        let mut units = (column.members.iter()).filter_map(|&(class, index)| {
            let field = (self.row_form(class)?).column_field(index, column.key.is_some())?;
            let conversion = match &field.cell {
                FormCell::Widget(widget) => widget.format.conversion,
                _ => None,
            };
            Some((field.unit.as_deref(), conversion))
        });
        let Some((symbol, conversion)) = units.next() else {
            return false;
        };
        let mut differ = false;
        units.all(|(other, converted)| {
            differ |= converted != conversion;
            other == symbol
        }) && differ
    }

    /// The widgets that the cells of `column` may have, one per class that shows it.
    pub fn column_widgets(&self, column: &TableColumn) -> Vec<&'a FormCell> {
        (column.members.iter())
            .filter_map(|&(class, index)| {
                let form = self.row_form(class)?;
                if column.check {
                    return form.contents.get(index)?.check.as_ref();
                }
                (form.column_field(index, column.key.is_some())).map(|field| &field.cell)
            })
            .collect()
    }

    /// A number that changes when the form is built again, by the design mode: the interface
    /// measures the columns again.
    pub fn build(&self) -> u64 {
        self.view.build
    }

    /// A number that changes when the texts of the contents may have changed: the interface
    /// computes the height of the rows again.
    pub fn content_version(&self) -> u64 {
        self.view.content_version
    }
}

impl TableColumn {
    /// `true` if `other` is this column, made again since: Apply gives another identifier to the
    /// object it stands for, which keeps its name.
    fn is_same(&self, other: &TableColumn) -> bool {
        self.members == other.members
            && self.check == other.check
            && self.key_name() == other.key_name()
    }

    /// `true` for a column of boxes, each of which creates and removes the content of its row.
    pub fn is_check(&self) -> bool {
        self.check
    }

    /// The index of its field in the row form of `class`; `None` for a column of a content.
    pub(super) fn field_of(&self, class: ClassId) -> Option<usize> {
        let is_field = !self.check && self.key.is_none();
        index_of(&self.members, class).filter(|_| is_field)
    }

    fn key_name(&self) -> Option<&str> {
        self.key.as_ref().map(|(_, name)| name.as_str())
    }

    /// The object of the document that the column stands for, for a content in columns: with its
    /// place, what names the widgets of its cells.
    pub fn key(&self) -> Option<ObjectId> {
        self.key.as_ref().map(|&(key, _)| key)
    }
}

impl<'a> TableCell<'a> {
    /// Adds to `cells`, the text that the filter searches, the values that the cell of a long list
    /// leaves out.
    fn push_left_out(&self, cells: &mut String) {
        if let FormCell::Widget(field) = self.cell {
            let value = self.form.field_value(field);
            self.form.format(field).push_left_out(value, None, cells);
        }
    }

    /// What the cell gives to the sort of its column: its value, or its text folded. With
    /// `in_shown_unit`, a number is given in the unit shown, whatever its type.
    fn sort_key(&self, in_shown_unit: bool) -> SortKey<'a> {
        if let FormCell::Widget(field) = self.cell {
            let shown = self.form.shown_field(field);
            let conversion = shown.format.conversion;
            let key = |value| match converted_number(value, conversion) {
                Some(number) if in_shown_unit => {
                    SortKey::Value(Value::Float(number), AttrType::Float)
                }
                _ => SortKey::of(value, shown.attr_type),
            };
            match self.form.field_value(shown) {
                Value::Str(_) => {}
                value => return SortKey::of_each(value, key),
            }
        }
        if let FormCell::Content(content) = self.cell {
            let checked = self.form.content_form(content).class.is_some();
            return SortKey::Value(Value::Bool(checked), AttrType::Boolean);
        }
        let shown = self.shown(None);
        let text = fold(shown.text().unwrap_or_default());
        if text.trim().is_empty() {
            SortKey::Absent
        } else {
            SortKey::Text(text.into())
        }
    }
}
