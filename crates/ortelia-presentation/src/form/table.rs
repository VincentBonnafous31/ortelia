//! A content shown in a table (widget `ContentTable`): its columns, the cells of its rows, its
//! filter, its sort, its row selected with the buttons that act on it, and the row to show
//! (specification `form-contents`).
//!
//! A column stands for a field of the row forms: the classes of the rows may differ, and two
//! classes share a column when they show the same property, or a field of the same label key.
//! A content in columns (widget `ContentColumns`) gives one column per object of the document
//! that its reference `by` can designate: its cell shows the object of the content that
//! designates it, and may have none yet.

use std::borrow::Cow;
use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{self, AtomicU64};

use ortelia_config::SortOrder;
use ortelia_model::condition::Evaluator;
use ortelia_model::document::{Document, OwnedValue, Target, same_value};
use ortelia_model::metamodel::{AttrId, ClassId, RefId};
use ortelia_model::store::{LinkRef, ObjectId, Store};
use ortelia_model::validation::Feature;
use ortelia_model::value::Value;

use super::choosing::Place;
use super::content::{GridFor, RowForm, RowPart, contents_of, head_above, row_form};
use super::links::designable;
use super::problems::RowProblems;
use super::{
    ContentCell, ContentId, ContentLine, ContentPath, FieldValue, FormCell, FormIntent, FormRef,
    FormView, Owner, RowLine, TreeDetail,
};
use crate::Intent;
use crate::fold::{FilterWords, fold, push_cell};
use crate::images::Images;
use crate::menu::MenuNode;
use crate::object_icon::{ObjectIcon, ObjectIcons};
use crate::shown::LINK_SEPARATOR;
use crate::table::{absent_last, next_order, sort_arrow, value_order};
use crate::texts::Message;
use crate::validation::ValidationState;

/// The icons of the rows of a table, each computed when it is asked: for the rows drawn only. One
/// value serves a whole drawing: a condition that compares an object to its neighbours counts
/// them once, not for each row.
pub struct RowIcons<'a> {
    form: FormRef<'a>,
    field: RefId,
    icons: &'a ObjectIcons,
    /// The conditions read in the document.
    document: Evaluator<'a>,
    /// Those read in the copy of the content, once it is changed, and the images of its objects.
    copy: Option<(Evaluator<'a>, Option<Images<'a>>)>,
}

impl RowIcons<'_> {
    /// The icon of the object of `row`, from the values of the copy; `None` if its class gives it
    /// none.
    ///
    /// A draft keeps the targets of its references by name: an icon that depends on one of them
    /// stays that of the document until the copy is applied. While a text is typed, no file is
    /// read: each beginning of a path would be looked for on the disk.
    pub fn icon(&mut self, row: &RowLine) -> Option<ObjectIcon> {
        self.icon_of(row.object, row.key)
    }

    /// The icon of `object`, of key `key` (see [`RowLine::key`]).
    pub(super) fn icon_of(&mut self, object: ContentId, key: ContentId) -> Option<ObjectIcon> {
        let owner = Owner::Row {
            field: self.field,
            object,
        };
        let place = self.form.owned(owner).place()?;
        let (store, obj) = self.form.at(place);
        let in_document = match (place, key) {
            (Place::Document(obj), _) => Some(obj),
            (Place::Draft(..), ContentId::Document(original)) => Some(original)
                .filter(|&original| self.form.store.class_of(original) == store.class_of(obj))
                .filter(|_| self.icons.follows_links(store, obj)),
            (Place::Draft(..), ContentId::Draft(_)) => None,
        };
        if let Some(obj) = in_document {
            let (store, images) = (self.form.store, self.form.images);
            return (self.icons).icon_among(store, &mut self.document, obj, images);
        }
        let (evaluator, images) = self.copy.as_mut()?;
        self.icons.icon_among(store, evaluator, obj, *images)
    }
}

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
    /// `true` for a column of boxes, those of a content shown in the form of its object.
    check: bool,
    /// `true` if its cells are not to be changed: they name their row.
    fixed: bool,
    /// For a content in columns, the object of the document that the column stands for, which
    /// its cells designate, and its full name: the header may be that of another one too.
    key: Option<(ObjectId, String)>,
}

/// A column to make, or one per object for a content in columns; with the property or the label
/// key that two classes must have in common to share it.
struct ColumnPlan<'a> {
    label: &'a str,
    key: Option<&'a str>,
    feature: Feature,
    /// For a content in columns, the target class of its reference `by`, and this reference.
    by: Option<(ClassId, RefId)>,
    check: bool,
    members: Vec<(ClassId, usize)>,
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
    /// The column that sorts it. Compared by [`TableColumn::is_same`]: the columns are made
    /// again when the content changes.
    sort: Option<(TableColumn, SortOrder)>,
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
    /// again by it. `None` until the refresh that follows a selection.
    pub(super) target: Option<ObjectId>,
}

impl TableState {
    fn new(path: ContentPath) -> TableState {
        TableState {
            path,
            filter: String::new(),
            sort: None,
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

/// A table of the object shown with the form of its row selected under it.
#[derive(Debug)]
pub(super) struct RowTable {
    /// The containment reference of its objects.
    pub(super) list: RefId,
    /// The reference that gives a row per object, if it has one.
    pub(super) by: Option<RefId>,
    /// The properties of each column chosen; empty for a table with a row per object.
    columns: Vec<Vec<Feature>>,
}

impl RowTable {
    /// The table of `cell`, if it shows the form of its row selected.
    pub(super) fn of(cell: &ContentCell) -> Option<RowTable> {
        let head = cell.head().filter(|_| cell.has_row_form())?;
        Some(RowTable {
            list: cell.reference(),
            by: cell.row_per(),
            columns: head.columns.clone(),
        })
    }
}

/// What a cell gives to compare its row with the others.
enum SortKey<'a> {
    /// An empty cell, or none.
    Absent,
    /// A folded text.
    Text(String),
    Value(Value<'a>),
}

impl SortKey<'_> {
    /// Compares two rows as the table of the window does: absent values last in both directions.
    fn compare(&self, other: &SortKey<'_>, order: SortOrder) -> Ordering {
        let ordering = match (self, other) {
            (SortKey::Absent, _) | (_, SortKey::Absent) => {
                let absent = |key: &SortKey<'_>| matches!(key, SortKey::Absent);
                return absent_last(absent(self), absent(other));
            }
            (SortKey::Text(a), SortKey::Text(b)) => a.cmp(b),
            // Two classes may show values of different types in one column: grouped by type.
            _ => (self.rank().cmp(&other.rank())).then_with(|| match (self, other) {
                (SortKey::Value(a), SortKey::Value(b)) => value_order(a, b),
                _ => Ordering::Equal,
            }),
        };
        match order {
            SortOrder::Asc => ordering,
            SortOrder::Desc => ordering.reverse(),
        }
    }

    fn rank(&self) -> u8 {
        match self {
            SortKey::Value(Value::Int(_)) => 1,
            SortKey::Value(Value::Float(_)) => 2,
            SortKey::Value(Value::Bool(_)) => 3,
            SortKey::Value(Value::Enum(_)) => 4,
            SortKey::Value(Value::Date(_)) => 5,
            SortKey::Value(Value::DateTime(_)) => 6,
            _ => 0,
        }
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
    /// `true` for a row just added: the user types in it next.
    pub added: bool,
}

/// What a table shows under its rows: see [`FormRef::table_detail`].
#[derive(Debug, Clone, PartialEq)]
pub enum TableDetail<'a> {
    /// No row is selected: a text that invites to select one.
    Invite(String),
    /// The contents of the row selected.
    Contents(Vec<DetailContent<'a>>),
}

/// A content of the row selected of a table, under it.
#[derive(Debug, Clone, PartialEq)]
pub struct DetailContent<'a> {
    pub label: &'a str,
    /// Its lines, as those of a content shown in rows.
    pub lines: Cow<'a, [ContentLine]>,
}

/// The buttons above a table: see [`FormRef::table_buttons`]. An intent `None`: the button is
/// disabled.
#[derive(Debug)]
pub struct TableButtons<'a> {
    /// One button per class that the content accepts.
    pub add: Vec<AddButton<'a>>,
    /// Removes the row selected.
    pub remove: Option<Intent>,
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
    /// The columns of the table of the content of `path`: the fields of the row forms of the
    /// classes it accepts, in the order of the model, then of the form of each; with the boxes of
    /// their contents for a table with a row per object.
    pub(super) fn table_columns(
        &self,
        store: &Store,
        shown: Option<ObjectId>,
        path: &ContentPath,
        validation: &ValidationState,
    ) -> Vec<TableColumn> {
        let row_per = self.per_object(path).map(|table| table.by);
        let forms: Vec<(ClassId, &RowForm)> = (self.read(store).content_classes(path.reference()))
            .iter()
            .filter_map(|&(class, _)| Some((class, row_form(&self.rows, class)?)))
            .collect();
        let mut plans: Vec<ColumnPlan<'_>> = Vec::new();
        match self.row_table(path).filter(|t| !t.columns.is_empty()) {
            Some(table) => {
                for features in &table.columns {
                    add_chosen(store, &forms, features, &mut plans);
                }
            }
            None => {
                for (class, form) in forms {
                    plan_columns(store, class, form, row_per.is_some(), &mut plans);
                }
            }
        }
        let mut columns = Vec::new();
        for plan in plans {
            let Some((target, by)) = plan.by else {
                columns.push(TableColumn {
                    label: plan.label.to_owned(),
                    members: plan.members,
                    check: plan.check,
                    fixed: row_per.map(Feature::Reference) == Some(plan.feature),
                    key: None,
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
                        members: plan.members.clone(),
                        check: false,
                        fixed: false,
                        key: Some((key, name)),
                    });
                }
            }
        }
        columns
    }

    /// The table of the content of `path`, if it shows the form of its row selected.
    pub(super) fn row_table(&self, path: &ContentPath) -> Option<&RowTable> {
        let [list] = path.references() else {
            return None;
        };
        self.row_tables.iter().find(|table| table.list == *list)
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
            let grid = self.object_grid(store.class_of(obj), &kind);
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
        // The detail of the row left goes away, maybe with the field being typed in.
        self.leave_field(store);
        self.forget_row_form(path);
    }

    /// Another row of the table of `path` is selected: the form under it, if it shows one, is
    /// that of another object.
    fn forget_row_form(&mut self, path: &ContentPath) {
        if self.row_table(path).is_some() {
            self.forget_under(path);
            self.layout_key = None;
        }
    }

    /// Selects, in a table that shows the form of its row, the row of the object that holds `obj`,
    /// an object of the document received, or of `obj` itself: `false` if it was, or without such a row.
    pub(super) fn select_row_received(&mut self, store: &Store, obj: ObjectId) -> bool {
        let Some(path) = (self.object)
            .and_then(|shown| ContentPath::of(store, shown, obj))
            .map(|path| ContentPath::under(None, path.root()))
            .filter(|path| self.row_table(path).is_some())
        else {
            return false;
        };
        let row = (self.object)
            .and_then(|shown| head_above(store, (shown, path.root()), obj))
            .map(ContentId::Document);
        let Some(row) = row.filter(|&row| self.selected_key(&path) != Some(row)) else {
            return false;
        };
        self.select_row(store, &path, row);
        self.reveal(&path, row, false);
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
        let current = (table.sort.as_ref()).filter(|(sorted, _)| sorted.is_same(&column));
        let next = next_order(current.map(|&(_, order)| order));
        table.sort = next.map(|order| (column, order));
        table.rows = None;
        self.tables_changed = true;
    }

    /// The table that has a row for the object `object` in the content of `field`; `None` for an
    /// object shown in a line.
    fn table_of(&self, store: &Store, field: RefId, object: ContentId) -> Option<ContentPath> {
        self.path_to(store, field, object)
            .filter(|path| self.is_table(path))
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
        let rows = self.shown_rows(&path);
        let place = row_place(&rows, row);
        let neighbour = place.and_then(|place| {
            (rows.get(place + 1)).or_else(|| place.checked_sub(1).and_then(|p| rows.get(p)))
        });
        let neighbour = neighbour.map(|row| row.key);
        self.table_state_mut(&path).selected = neighbour;
        self.forget_row_form(&path);
    }

    /// The table that shows the object `object` of the content `field`, and the key of its row;
    /// `None` for an object shown in a line, or in the detail of a row.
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
    /// [`FormView::restore_tables`] after it.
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

    /// The states of the tables, at the same places after Apply.
    pub(super) fn restore_tables(&mut self, document: &Document, places: Vec<TablePlaces>) {
        for places in places {
            // Its row selected is found by its target, and its blank rows are new ones.
            if self.per_object(&places.path).is_some() {
                self.table_state_mut(&places.path).rows = None;
                continue;
            }
            let Some((_, rows, id)) = self.content_rows(document.store(), &places.path) else {
                continue;
            };
            let key = |place: usize| rows.get(place).map(|&obj| id(obj));
            let shown = (places.rows).map(|rows| rows.into_iter().filter_map(key).collect());
            let selected = places.selected.and_then(key);
            let table = self.table_state_mut(&places.path);
            table.rows = shown;
            table.revision = document.revision();
            table.selected = selected;
        }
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
            let sort = (table.sort.as_ref()).and_then(|(column, order)| {
                let columns = self.columns_shown(path)?;
                Some((columns.iter().find(|c| c.is_same(column))?, *order))
            });
            // The column that sorted it may be gone: a language removed.
            let sort_lost = sort.is_none() && table.sort.is_some();
            let rows = if !table.is_filtered() && sort.is_none() {
                None
            } else if stale || sort_lost {
                if table.is_filtered() && texts.is_none() {
                    texts = Some(self.row_texts(store, path));
                }
                let texts = texts.as_deref().unwrap_or(&[]);
                Some(self.rows_shown(store, table, texts, sort))
            } else {
                table.rows.clone()
            };
            let places =
                (rows.as_ref()).map(|rows| arranged_places(lines, rows, table.is_filtered()));
            let table = &mut self.tables[index];
            (table.rows, table.places, table.texts) = (rows, places, texts);
            table.revision = document.revision();
            if sort_lost {
                table.sort = None;
            }
        }
    }

    /// The table and the row that show `obj`, an object of the document received: the row of the
    /// object, or of its ancestor that has one, for the object of a cell or of the detail.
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
                    let cell = form.column_cell(path.root(), row, column);
                    let text = cell.map(|cell| cell.text());
                    push_cell(&text.unwrap_or_default(), &mut cells);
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
        sort: Option<(&TableColumn, SortOrder)>,
    ) -> Vec<ContentId> {
        let field = table.path.root();
        let words = FilterWords::new(&table.filter);
        let form = self.read(store);
        let rows = (self.all_rows(&table.path).enumerate())
            .filter(|(index, _)| texts.get(*index).is_none_or(|text| words.all_in(text)))
            .map(|(_, row)| row);
        let Some((column, order)) = sort else {
            return rows.map(|row| row.key).collect();
        };
        let mut rows: Vec<(SortKey<'_>, ContentId)> = rows
            .map(|row| {
                let cell = form.column_cell(field, row, column);
                (
                    cell.map_or(SortKey::Absent, |cell| cell.sort_key()),
                    row.key,
                )
            })
            .collect();
        // Stable: at equality, the order of the content is kept.
        rows.sort_by(|(a, _), (b, _)| a.compare(b, order));
        rows.into_iter().map(|(_, key)| key).collect()
    }

    /// The rows of the content of `path` that its table shows, filtered and sorted.
    fn shown_rows(&self, path: &ContentPath) -> Vec<&RowLine> {
        let places = (self.table_state(path)).and_then(|table| table.places.as_ref());
        match (places, self.lines_of(path)) {
            (Some(places), Some(lines)) => (places.iter())
                .filter_map(|&place| lines.get(place)?.row())
                .collect(),
            _ => self.all_rows(path).collect(),
        }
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

/// Puts `plan` in the first column of `plans` of the same kind that `shares` accepts and that has no
/// cell for its classes, else in a new one.
fn add_plan<'a>(
    plans: &mut Vec<ColumnPlan<'a>>,
    plan: ColumnPlan<'a>,
    shares: impl Fn(&ColumnPlan<'a>, &ColumnPlan<'a>) -> bool,
) {
    let shared = plans.iter_mut().find(|other| {
        other.by.map(|(target, _)| target) == plan.by.map(|(target, _)| target)
            && other.check == plan.check
            && shares(other, &plan)
            // One field per class in a column.
            && (plan.members.iter()).all(|&(class, _)| index_of(&other.members, class).is_none())
    });
    match shared {
        Some(other) => other.members.extend(plan.members),
        None => plans.push(plan),
    }
}

/// `true` if two columns have the same label key.
fn same_key(one: &ColumnPlan<'_>, other: &ColumnPlan<'_>) -> bool {
    one.key.is_some() && one.key == other.key
}

/// Adds the fields and the contents in columns of `form`, the row form of `class`, to `plans`: in
/// the column of the same property or label key, else in a new one; with the boxes of its contents
/// if `checks`.
fn plan_columns<'a>(
    store: &Store,
    class: ClassId,
    form: &'a RowForm,
    checks: bool,
    plans: &mut Vec<ColumnPlan<'a>>,
) {
    let mut add = |plan: ColumnPlan<'a>| {
        add_plan(plans, plan, |one, other| {
            one.feature == other.feature || same_key(one, other)
        });
    };
    for &part in &form.order {
        match part {
            RowPart::Field(index) => {
                let field = &form.fields[index];
                let Some(feature) = field.feature() else {
                    continue;
                };
                let plan = ColumnPlan {
                    label: &field.label,
                    key: field.key.as_deref(),
                    feature,
                    by: None,
                    check: false,
                    members: vec![(class, index)],
                };
                add(plan);
            }
            RowPart::Content(index) => {
                // A content shown in rows has no cell in a table: it is in its detail.
                let content = &form.contents[index];
                let Some(columns) = &content.columns else {
                    if checks && content.check.is_some() {
                        let plan = ColumnPlan {
                            label: &content.label,
                            key: content.key.as_deref(),
                            feature: Feature::Reference(content.reference),
                            by: None,
                            check: true,
                            members: vec![(class, index)],
                        };
                        add(plan);
                    }
                    continue;
                };
                let target = store.model().reference(columns.by).target();
                let plan = ColumnPlan {
                    label: &content.label,
                    key: content.key.as_deref(),
                    feature: Feature::Reference(columns.reference),
                    by: Some((target, columns.by)),
                    check: false,
                    members: vec![(class, index)],
                };
                add(plan);
            }
        }
    }
}

/// Adds the column that a table chooses by a name, `features` in the classes of `forms`, to `plans`:
/// in a column of the same label key that has no cell for these classes, else in a new one.
fn add_chosen<'a>(
    store: &Store,
    forms: &[(ClassId, &'a RowForm)],
    features: &[Feature],
    plans: &mut Vec<ColumnPlan<'a>>,
) {
    let mut named = Vec::new();
    for &(class, form) in forms {
        let mut own = Vec::new();
        plan_columns(store, class, form, false, &mut own);
        for plan in own
            .into_iter()
            .filter(|plan| features.contains(&plan.feature))
        {
            add_plan(&mut named, plan, |_, _| true);
        }
    }
    for plan in named {
        add_plan(plans, plan, same_key);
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
            Some(_) => self.view.shown_rows(&self.content_path(cell)),
            None => Vec::new(),
        }
    }

    /// The icons of the rows of `cell`, for the time of its drawing; `None` unless they begin with
    /// them ([`ContentCell::has_row_icons`]).
    pub fn row_icons(&self, cell: &ContentCell) -> Option<RowIcons<'a>> {
        (cell
            .has_row_icons()
            .then(|| self.icons_of(self.content_field(cell))))
        .flatten()
    }

    /// The icons of the objects of the content `reference` of the object shown.
    pub(super) fn icons_of(&self, reference: RefId) -> Option<RowIcons<'a>> {
        let icons = &self.view.names.as_ref()?.icons;
        let parent = self.object?;
        let copy = self.view.draft(reference).map(|draft| {
            // No source holds an object of a draft: its paths start where those of the list do.
            let target = Target::Reference { parent, reference };
            let images = self.images.and_then(|images| images.from(target));
            let images = match self.view.text_typed {
                true => images.map(Images::already_read),
                false => images,
            };
            (Evaluator::new(draft.store()), images)
        });
        Some(RowIcons {
            form: *self,
            field: reference,
            icons,
            document: Evaluator::new(self.store),
            copy,
        })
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
        if !cell.head()?.filter {
            return None;
        }
        let table = self.view.table_state(&self.content_path(cell));
        Some(table.map_or("", |table| &table.filter))
    }

    /// The number of rows that the table of `cell` shows, and that of all its rows: `3 / 21`.
    pub fn content_counter(&self, cell: &ContentCell) -> String {
        let all = match self.object {
            Some(_) => self.view.all_rows(&self.content_path(cell)).count(),
            None => 0,
        };
        format!("{} / {all}", self.table_rows(cell).len())
    }

    /// The intent of a text typed in the filter of `cell`.
    pub fn filter_intent(&self, cell: &ContentCell, text: String) -> Intent {
        self.intent(FormIntent::ContentFilter {
            path: self.content_path(cell),
            text,
        })
    }

    /// The arrow of the header of the column `column` of the table of `cell`, if it sorts it.
    pub fn sort_indicator(&self, cell: &ContentCell, column: &TableColumn) -> Option<&'static str> {
        let table = self.view.table_state(&self.content_path(cell))?;
        let (sorted, order) = table.sort.as_ref()?;
        sorted.is_same(column).then(|| sort_arrow(*order))
    }

    /// The intent of a click on the header of the column at `column` of the table of `cell`;
    /// `None` for a list whose order matters: it is not sorted.
    pub fn sort_intent(&self, cell: &ContentCell, column: usize) -> Option<Intent> {
        let sortable = !(self.store.model().reference(cell.reference())).is_ordered();
        let path = self.content_path(cell);
        sortable.then(|| self.intent(FormIntent::ContentSort { path, column }))
    }

    /// The place of the row selected of the table of `cell` among those it shows; `None` if the
    /// filter hides it.
    pub fn selected_row(&self, cell: &ContentCell) -> Option<usize> {
        let selected = self.view.table_state(&self.content_path(cell))?.selected?;
        row_place(&self.table_rows(cell), selected)
    }

    fn selected_line(&self, cell: &ContentCell) -> Option<&'a RowLine> {
        let selected = self.view.table_state(&self.content_path(cell))?.selected?;
        (self.table_rows(cell).into_iter()).find(|row| row.key == selected)
    }

    /// What the table of `cell` shows under its rows: the contents of the row selected that are
    /// not cells. `None` for a table none of whose rows can have such a content, or without object.
    pub fn table_detail(&self, cell: &ContentCell) -> Option<TableDetail<'a>> {
        if !cell.is_table() || self.has_row_form(cell) || self.object.is_none() {
            return None;
        }
        let field = cell.reference();
        let mut labels: Vec<&str> = Vec::new();
        for &(class, _) in self.content_classes(field) {
            for content in self.row_form(class).into_iter().flat_map(RowForm::detail) {
                if !labels.contains(&content.label.as_str()) {
                    labels.push(&content.label);
                }
            }
        }
        if labels.is_empty() {
            return None;
        }
        let Some(row) = self.selected_line(cell) else {
            let (catalog, language) = self.texts?;
            let fields = labels.join(LINK_SEPARATOR);
            let invite = catalog.text(language, &Message::SelectRow { fields: &fields });
            return Some(TableDetail::Invite(invite));
        };
        Some(TableDetail::Contents(self.detail_of(row)))
    }

    /// `true` if the table of `cell` shows the form of its row selected under it (see
    /// [`FormRef::row_detail`]), because it has a row per object or chooses its columns: in the
    /// form of the object shown only. Elsewhere, such a table is an ordinary one.
    pub fn has_row_form(&self, cell: &ContentCell) -> bool {
        cell.has_row_form() && self.owner == Owner::Shown
    }

    /// What a table that [`FormRef::has_row_form`] shows under its rows: the form of the one
    /// selected, or a text that invites to select one; `None` for another table, or without object.
    pub fn row_detail(&self, cell: &ContentCell) -> Option<TreeDetail<'a>> {
        let place = cell.grid_for().filter(|_| self.has_row_form(cell))?;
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
        Some(self.object_under(path.root(), object, class, &place, title))
    }

    /// The label of `class`, that of a row of the table of `cell`; `None` if every row has the
    /// same one.
    pub fn row_class(&self, cell: &ContentCell, class: ClassId) -> Option<&'a str> {
        let classes = self.content_classes(cell.reference());
        (classes.iter())
            .find(|(c, _)| *c == class && classes.len() > 1)
            .map(|(_, label)| label.as_str())
    }

    /// The text of a form without anything to set, under a table that shows every property of the
    /// row selected.
    pub fn no_setting_text(&self) -> Option<String> {
        let (catalog, language) = self.texts?;
        Some(catalog.text(language, &Message::NoOtherSetting))
    }

    /// The contents of `row`, a row of a table, that are not cells and that no condition hides.
    fn detail_of(&self, row: &'a RowLine) -> Vec<DetailContent<'a>> {
        let Some(form) = self.row_form(row.class) else {
            return Vec::new();
        };
        (row.detail.iter())
            .map(|(index, lines)| DetailContent {
                label: &form.contents[*index].label,
                lines: self.readable(lines),
            })
            .collect()
    }

    /// The intent that selects `row` in the table of `cell`.
    pub fn select_intent(&self, cell: &ContentCell, row: &RowLine) -> Intent {
        self.intent(FormIntent::ContentSelect {
            path: self.content_path(cell),
            row: row.key,
        })
    }

    /// The buttons above the table of `cell`: those that add, then those that act on the row
    /// selected. `None` without object, or in a source in read-only mode.
    pub fn table_buttons(&self, cell: &ContentCell) -> Option<TableButtons<'a>> {
        let path = self.content_path(cell);
        let Some(ContentLine::Add(add)) = self.view.lines_of(&path)?.last() else {
            return None;
        };
        if !self.content_editable() {
            return None;
        }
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
            remove: (selected.filter(|row| row.removable)).map(|row| self.remove_intent(cell, row)),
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

    /// The row to show of the table of `cell`: the one just added or moved, or that of an object
    /// received.
    pub fn revealed_row(&self, cell: &ContentCell) -> Option<RevealedRow> {
        let path = self.content_path(cell);
        let reveal = (self.view.revealed.as_ref()).filter(|reveal| reveal.path == path)?;
        Some(RevealedRow {
            count: reveal.count,
            row: row_place(&self.table_rows(cell), reveal.row),
            added: reveal.added,
        })
    }

    /// The widgets that the cells of `column` may have, one per class that shows it.
    pub fn column_widgets(&self, column: &TableColumn) -> Vec<&'a FormCell> {
        (column.members.iter())
            .filter_map(|&(class, index)| {
                let form = self.row_form(class)?;
                if column.check {
                    return form.contents.get(index)?.check.as_ref();
                }
                let field = match column.key {
                    None => form.fields.get(index),
                    Some(_) => (form.contents.get(index)?.columns.as_ref()?.form.fields).first(),
                };
                field.map(|field| &field.cell)
            })
            .collect()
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
    /// What the cell gives to the sort of its column: its value, or its text folded.
    fn sort_key(&self) -> SortKey<'a> {
        if let FormCell::Widget(field) = self.cell {
            match self.form.field_value(self.form.shown_field(field)) {
                Value::Str(_) => {}
                Value::Unset => return SortKey::Absent,
                value => return SortKey::Value(value),
            }
        }
        if let FormCell::Content(content) = self.cell {
            let checked = self.form.content_form(content).class.is_some();
            return SortKey::Value(Value::Bool(checked));
        }
        let text = fold(&self.text());
        if text.trim().is_empty() {
            SortKey::Absent
        } else {
            SortKey::Text(text)
        }
    }

    /// The text of the cell, for the filter; empty for a check box.
    fn text(&self) -> String {
        match self.cell {
            FormCell::Widget(field) => match self.form.value(field) {
                FieldValue::Text(text) | FieldValue::Choice { text, .. } => text,
                FieldValue::Check(_) => String::new(),
            },
            FormCell::Link(link) if link.list() => self.form.link_choice_text(link),
            FormCell::Link(link) => self.form.link_text(link),
            _ => String::new(),
        }
    }
}
