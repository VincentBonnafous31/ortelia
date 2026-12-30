//! The tables that have a row per object that a reference can designate (key `rowPer` of the
//! widget `ContentTable`, specification `form-contents`).
//!
//! A row whose object does not exist yet is a real object all the same, in a draft *prepared* as
//! soon as the table is shown: the content copied, with a blank object per target without any. A
//! draft prepared is no change: the form is not modified by it, it is never written, and it is made
//! again when its content changes in the document. The first change makes it an ordinary draft, without giving
//! another identifier to any object: the field being typed in keeps the focus.

use std::collections::{HashMap, HashSet};

use ortelia_model::draft::Draft;
use ortelia_model::metamodel::RefId;
use ortelia_model::store::{ObjectId, Store};

use super::content::contents_of;
use super::links::designable;
use super::table::designated;
use super::{ContentId, ContentLine, ContentPath, FormView};
use crate::validation::ValidationState;

/// A table of the object shown that has a row per object that `by` can designate.
#[derive(Debug)]
pub(super) struct PerObject {
    /// The containment reference of its objects.
    list: RefId,
    pub(super) by: RefId,
    /// The objects of the document that `by` can designate, in its order.
    targets: Vec<ObjectId>,
    /// `true`: an object of the document stays, even with nothing but its target.
    keeps: bool,
}

impl PerObject {
    fn path(&self) -> ContentPath {
        ContentPath::under(None, self.list)
    }

    /// The rows that Apply does not write, among the heads of `draft`: they hold nothing but their
    /// target, and are not objects of the document to keep.
    fn dropped(&self, draft: &Draft) -> Vec<ObjectId> {
        // Read once: `original_of` walks every object copied.
        let originals = match self.keeps {
            true => draft.originals(),
            false => HashMap::new(),
        };
        (draft.heads().iter().copied())
            .filter(|obj| draft.is_blank(*obj, self.by) && !originals.contains_key(obj))
            .collect()
    }
}

impl FormView {
    /// `true` if the objects of the content of `path` are not deleted one by one.
    pub(super) fn keeps_objects(&self, store: &Store, path: &ContentPath) -> bool {
        (self.content_holder(store, path))
            .is_some_and(|(held, holder, _)| self.kept_lists.has(held, holder, path.reference()))
    }

    /// `true` if the draft of `field` was prepared for its rows, and holds no change.
    pub(super) fn is_prepared(&self, field: RefId) -> bool {
        self.prepared.contains(&field)
    }

    /// The draft of the content field of `reference`, if its content changed.
    pub(super) fn changed_draft(&self, reference: RefId) -> Option<&Draft> {
        self.draft(reference)
            .filter(|_| !self.is_prepared(reference))
    }

    /// The drafts of the contents changed.
    pub(super) fn changed_drafts(&self) -> impl Iterator<Item = &(RefId, Draft)> {
        (self.drafts.iter()).filter(|(field, _)| !self.is_prepared(*field))
    }

    /// The table of the content of `path`, if it has a row per object.
    pub(super) fn per_object(&self, path: &ContentPath) -> Option<&PerObject> {
        let [list] = path.references() else {
            return None;
        };
        self.per_object.iter().find(|table| table.list == *list)
    }

    /// Gives up the drafts prepared: the next refresh makes them again.
    pub(super) fn drop_prepared(&mut self) {
        let prepared = std::mem::take(&mut self.prepared);
        if prepared.is_empty() {
            return;
        }
        self.drafts.retain(|(field, _)| !prepared.contains(field));
        self.forget_owners(&prepared);
        self.reset_tables(|field| prepared.contains(&field));
    }

    /// Finds the tables of the object shown with a row per object, copies their contents not copied
    /// yet and gives a blank object to each target without any.
    pub(super) fn prepare_rows(&mut self, store: &Store, validation: &ValidationState) {
        self.per_object.clear();
        let (shown, Some(grid)) = self.current(store) else {
            return;
        };
        let mut tables: Vec<(RefId, RefId)> = Vec::new();
        for cell in contents_of(grid) {
            if let Some(by) = cell.row_per()
                && tables.iter().all(|&(list, _)| list != cell.reference())
            {
                tables.push((cell.reference(), by));
            }
        }
        let Some(shown) = shown else {
            return;
        };
        for (list, by) in tables {
            let model = store.model();
            let target_class = model.reference(by).target();
            let designations = store.designations();
            // An object without identifier, or whose name fits another one too, cannot be
            // designated.
            let targets: Vec<(ObjectId, String)> = (designable(store, Some(validation), shown, by)
                .into_iter())
            .filter(|&(_, visible)| visible)
            .filter_map(|(obj, _)| {
                let name = designations.full_name(obj)?;
                (designations.target(target_class, &name) == Some(obj))
                    .then(|| (obj, name.to_string()))
            })
            .collect();
            if self.draft(list).is_none() {
                self.drafts.push((list, Draft::copy(store, shown, list)));
                self.prepared.push(list);
            }
            let class = (model.concrete_classes_of(model.reference(list).target())).next();
            let class = class.expect("one class, checked at the opening").id();
            let draft = (self.drafts.iter_mut())
                .find(|(field, _)| *field == list)
                .map(|(_, draft)| draft)
                .expect("the draft of the table");
            let used: HashSet<ObjectId> = (draft.heads().iter())
                .filter_map(|&obj| designated(store, draft.store(), obj, by))
                .collect();
            // The rows without object of targets that can no longer be designated.
            let visible: HashSet<ObjectId> = targets.iter().map(|&(obj, _)| obj).collect();
            let mut changed = false;
            let originals = draft.originals();
            for obj in draft.heads().to_vec() {
                let target = designated(store, draft.store(), obj, by);
                if draft.is_blank(obj, by)
                    && !originals.contains_key(&obj)
                    && target.is_none_or(|target| !visible.contains(&target))
                {
                    changed |= draft.remove(obj);
                }
            }
            for (target, name) in &targets {
                if !used.contains(target)
                    && let Some(obj) = draft.create(draft.holder(), list, class)
                {
                    draft.set_target(obj, by, Some(name));
                    changed = true;
                }
            }
            let table = PerObject {
                list,
                by,
                keeps: self.kept_lists.has(store, shown, list),
                targets: targets.into_iter().map(|(obj, _)| obj).collect(),
            };
            let path = table.path();
            self.per_object.push(table);
            if changed {
                self.table_state_mut(&path).rows = None;
            }
            let before = self.table_state_mut(&path).selected;
            self.reselect_rows(store);
            let state = self.table_state_mut(&path);
            if state.selected.is_none() {
                state.target = None;
            }
            if state.selected != before {
                self.forget_under(&path);
            }
        }
    }

    /// Selects again the rows by their targets: their objects may be others, after Apply or once
    /// the draft was made again.
    pub(super) fn reselect_rows(&mut self, store: &Store) {
        for index in 0..self.per_object.len() {
            let (path, by) = (self.per_object[index].path(), self.per_object[index].by);
            let Some(target) = self.table_state_mut(&path).target else {
                continue;
            };
            let row = self
                .content_rows(store, &path)
                .and_then(|(held, rows, id)| {
                    let row = (rows.iter())
                        .find(|&&row| designated(store, held, row, by) == Some(target))?;
                    Some(self.node_key(path.root(), id(*row)))
                });
            self.table_state_mut(&path).selected = row;
        }
    }

    /// Keeps the targets of the rows selected, for [`FormView::reselect_rows`].
    pub(super) fn remember_rows(&mut self, store: &Store) {
        for index in 0..self.per_object.len() {
            self.remember_row(store, &self.per_object[index].path());
        }
    }

    /// Keeps the target of the row selected of the table of `path`, if it has a row per object.
    pub(super) fn remember_row(&mut self, store: &Store, path: &ContentPath) {
        let Some(by) = self.per_object(path).map(|table| table.by) else {
            return;
        };
        let target = (self.selected_row_object(store, path))
            .and_then(|(held, row, _)| designated(store, held, row, by));
        self.table_state_mut(path).target = target;
    }

    /// The object of the row selected of the table of `path`: its store, its identifier there, and
    /// its name.
    pub(super) fn selected_row_object<'a>(
        &'a self,
        store: &'a Store,
        path: &ContentPath,
    ) -> Option<(&'a Store, ObjectId, ContentId)> {
        let object = self.translate(path.root(), self.selected_key(path)?);
        let (held, obj) = self.row_object(store, self.object, path.root(), object)?;
        Some((held, obj, object))
    }

    /// Removes from the drafts the rows that Apply does not write (see [`PerObject::dropped`]).
    pub(super) fn strip_blank_rows(&mut self) {
        for table in &self.per_object {
            let draft = self
                .drafts
                .iter_mut()
                .find(|(field, _)| *field == table.list);
            let Some((_, draft)) = draft else { continue };
            for obj in table.dropped(draft) {
                draft.remove(obj);
            }
        }
    }

    /// Removes the rows without object whose target no longer fits its name: they designate it for
    /// nothing, and must not make their draft be given up. The others stay, with the text being typed
    /// in one of them or the dialog open on it. A draft prepared keeps the objects of the document.
    pub(super) fn strip_lost_rows(&mut self, store: &Store) {
        for table in &self.per_object {
            let prepared = self.prepared.contains(&table.list);
            let draft = (self.drafts.iter_mut()).find(|(field, _)| *field == table.list);
            let Some((_, draft)) = draft else { continue };
            for obj in table.dropped(draft) {
                if designated(store, draft.store(), obj, table.by).is_none()
                    && !(prepared && draft.original_of(obj).is_some())
                {
                    draft.remove(obj);
                }
            }
        }
    }

    /// The rows of the draft of `field` that Apply will not write (see
    /// [`FormView::strip_blank_rows`]).
    pub(super) fn blank_rows(&self, field: RefId, draft: &Draft) -> HashSet<ObjectId> {
        let table = self.per_object.iter().find(|table| table.list == field);
        let Some(table) = table else {
            return HashSet::new();
        };
        table.dropped(draft).into_iter().collect()
    }

    /// Puts the rows of `lines`, those of the table `table`, in the order of their targets, those
    /// without target last, and lets only the rows with an object be emptied: one of the document,
    /// even without any value, or one that holds something.
    pub(super) fn arrange_per_object(
        &self,
        store: &Store,
        table: &PerObject,
        lines: &mut [ContentLine],
    ) {
        let Some(draft) = self.draft(table.list) else {
            return;
        };
        let ranks: HashMap<ObjectId, usize> = (table.targets.iter().enumerate())
            .map(|(rank, &target)| (target, rank))
            .collect();
        let originals = draft.originals();
        for line in lines.iter_mut() {
            if let ContentLine::Row(row) = line
                && let ContentId::Draft(obj) = row.object
            {
                row.removable &= !draft.is_blank(obj, table.by) || originals.contains_key(&obj);
            }
        }
        lines.sort_by_cached_key(|line| {
            let ContentLine::Row(row) = line else {
                // The end of the list.
                return (2, 0);
            };
            let ContentId::Draft(obj) = row.object else {
                return (1, 0);
            };
            let target = designated(store, draft.store(), obj, table.by);
            (target.and_then(|target| ranks.get(&target))).map_or((1, 0), |&rank| (0, rank))
        });
    }

    /// The objects held by the rows of the table of `path`, at any depth, that have a problem, each
    /// with the object of its row: the rows show only their own cells.
    /// `in_branch` tells whether an object of a content, or what it holds, has one.
    pub(super) fn faulty_in_rows(
        &self,
        store: &Store,
        path: &ContentPath,
        validation: &ValidationState,
        in_branch: impl Fn(RefId, ContentId) -> bool,
    ) -> Vec<(ContentId, ContentId)> {
        let Some((store, rows, id)) = self.content_rows(store, path) else {
            return Vec::new();
        };
        let is_faulty = |obj: ObjectId| match id(obj) {
            ContentId::Document(obj) => !validation.of(obj).is_empty(),
            ContentId::Draft(obj) => self.draft_problems.contains_key(&(path.root(), obj)),
        };
        let mut faulty = Vec::new();
        for &row in rows {
            if !in_branch(path.root(), id(row)) {
                continue;
            }
            let held = (store.descendants(row).into_iter()).filter(|&obj| obj != row);
            faulty.extend((held.filter(|&obj| is_faulty(obj))).map(|obj| (id(obj), id(row))));
        }
        faulty
    }
}
