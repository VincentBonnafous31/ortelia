//! The edits of a form: the working copy that each field changes, and Apply, which writes it in the
//! document in one transaction.

use ortelia_model::document::{Document, OwnedValue, same_value};
use ortelia_model::metamodel::{AttrId, RefId};
use ortelia_model::store::{LinkRef, ObjectId, Store};
use ortelia_model::value::Value;

use super::choosing::Place;
use super::content::Owner;
use super::table::TablePlaces;
use super::tree::{TreeAction, TreePlaces};
use super::{FormIntent, FormView, Pending, Resolution, Typing, typing};
use crate::format::Read;
use crate::menu_entries::LostEntries;
use crate::renames::{Follower, Renaming};
use crate::sync::Followed;

/// The state of a table or of a tree, by places, while Apply replaces its objects.
enum Places {
    Table(TablePlaces),
    Tree(TreePlaces),
}

impl FormView {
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
    ) -> Option<ObjectId> {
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
                    return None;
                }
                (self.translate_owner(owner), *intent)
            }
            // Not changes of the copy: possible in a source in read-only mode.
            FormIntent::ContentFilter { path, text } => {
                self.set_filter(&path, text);
                return None;
            }
            FormIntent::ContentSort { path, column } => {
                // The value being typed counts: its field gives it only after this click.
                self.leave_field(store);
                self.sort_by(store, &path, column);
                return None;
            }
            FormIntent::ResizeList {
                reference,
                side,
                size,
            } => {
                self.sizes.set(reference, side, size);
                return None;
            }
            FormIntent::ChooseUnit { attr, former, unit } => {
                // The number being typed is in the former unit.
                self.leave_field(store);
                if store.model().attribute(attr).coordinate().is_some() {
                    self.units.choose_coordinates(unit);
                    self.stale_texts = true;
                } else {
                    self.units.choose(attr, former.as_deref(), unit);
                }
                return None;
            }
            FormIntent::ShowTab { key, tab } => {
                self.leave_field(store);
                self.show_tab(key, tab);
                return None;
            }
            FormIntent::Tree {
                path,
                action: action @ (TreeAction::Select { .. } | TreeAction::Toggle(_)),
            } => {
                self.browse_tree(&path, &action, store);
                return None;
            }
            FormIntent::Tree { path, action } => {
                if read_only || self.read(store).object().is_none() {
                    return None;
                }
                self.copy_changes += 1;
                self.leave_field(store);
                self.change_tree(&path, &action, store);
                return None;
            }
            FormIntent::ContentSelect { path, row, reveal } => {
                self.select_row(store, &path, row);
                if reveal {
                    self.show_row(path, row);
                }
                return None;
            }
            FormIntent::ContentOpen { path, row } => {
                return self.open_row(store, path, row);
            }
            intent @ (FormIntent::ContentClass { .. }
            | FormIntent::ContentAdd { .. }
            | FormIntent::ContentRemove { .. }
            | FormIntent::ContentMove { .. }
            | FormIntent::ContentLiteral { .. }) => {
                if read_only || self.read(store).object().is_none() {
                    return None;
                }
                self.copy_changes += 1;
                self.leave_field(store);
                self.apply_structure(intent, store);
                return None;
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
            return None;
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
            return None;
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
            FormIntent::Type { attr, text, format } => {
                let typed = Typing {
                    owner,
                    attr,
                    text,
                    format,
                };
                self.type_text(typed, store);
            }
            FormIntent::Commit { attr } => {
                if self
                    .typing
                    .as_ref()
                    .is_some_and(|typing| (typing.owner, typing.attr) == (owner, attr))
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
                let pending = self.pending.take()?;
                match resolution {
                    Resolution::Apply => self.write(document, followed),
                    Resolution::Discard => self.discard(),
                }
                match pending {
                    Pending::Show(received) => self.show(&received),
                    Pending::Open(path) => return self.selected_object(document.store(), &path),
                }
            }
            // Handled above.
            FormIntent::Owned { .. }
            | FormIntent::ContentFilter { .. }
            | FormIntent::ContentSort { .. }
            | FormIntent::ContentSelect { .. }
            | FormIntent::ContentOpen { .. }
            | FormIntent::Tree { .. }
            | FormIntent::ShowTab { .. }
            | FormIntent::ResizeList { .. }
            | FormIntent::ChooseUnit { .. }
            | FormIntent::ContentClass { .. }
            | FormIntent::ContentAdd { .. }
            | FormIntent::ContentRemove { .. }
            | FormIntent::ContentMove { .. }
            | FormIntent::ContentLiteral { .. } => {}
        }
        None
    }

    /// A text typed in a field: kept as typed for a number or a date,
    /// set at once for a text. A text typed in another field than the one being typed first
    /// commits it.
    fn type_text(&mut self, typed: Typing, store: &Store) {
        let (owner, attr) = (typed.owner, typed.attr);
        if self
            .typing
            .as_ref()
            .is_some_and(|typing| (typing.owner, typing.attr) != (owner, attr))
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
                false => {
                    let format = form.typing_format(&typed, field);
                    Some(match format.read(field.attr_type, &typed.text) {
                        Read::Value(value) => value,
                        Read::Empty | Read::Unreadable => OwnedValue::Unset,
                    })
                }
            }
        };
        match value {
            None => self.typing = Some(Typing { owner, ..typed }),
            Some(value) => self.set_value(owner, attr, value, store),
        }
    }

    /// Reads the text being typed, if any: a readable text gives its value to the copy, a
    /// blank text removes it, and an unreadable text is given up. A cell emptied before is left.
    pub(super) fn commit(&mut self, store: &Store) {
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
        let Some(typing) = self.typing.take() else {
            return;
        };
        let (owner, attr) = (typing.owner, typing.attr);
        let read = {
            let form = self.read(store).owned(owner);
            let Some(field) = form.field(attr) else {
                return;
            };
            // The text of the copy put back unchanged is not read again: a pattern without the
            // seconds would otherwise change the value.
            let format = form.typing_format(&typing, field);
            if typing.text == format.typed_text(form.field_value(field)) {
                return;
            }
            format.read(field.attr_type, &typing.text)
        };
        match read {
            Read::Value(value) => self.set_value(owner, attr, value, store),
            Read::Empty => self.set_value(owner, attr, OwnedValue::Unset, store),
            Read::Unreadable => {}
        }
    }

    /// After the path `path` of a comparison was chosen in the field `attr` of `owner`, in the
    /// same change: puts `EQ` in its operator if the type of the new path does not allow it, and
    /// empties its value if it does not read as a value of that type; for a value among, removes
    /// the values that do not read.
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

    /// `true` if `intent` writes the copy into the document.
    fn applies(&self, intent: &FormIntent) -> bool {
        match intent {
            FormIntent::Apply => true,
            FormIntent::Resolve(Resolution::Apply) => self.pending.is_some(),
            _ => false,
        }
    }

    /// The change of the identifier of the object shown that `intent` applies, the text being
    /// typed read first; `None` if it applies nothing, or not that.
    pub(crate) fn renaming(&mut self, intent: &FormIntent, store: &Store) -> Option<Renaming> {
        if !self.applies(intent) {
            return None;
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

    /// The changes of the identifiers of the objects of the contents that Apply writes, once
    /// [`FormView::renaming`] has read the text being typed.
    pub(crate) fn content_renamings(&self, intent: &FormIntent, store: &Store) -> Vec<Renaming> {
        if !self.applies(intent) {
            return Vec::new();
        }
        let renamed = self.changed_drafts().flat_map(|(_, draft)| {
            let copies = draft.originals().into_iter();
            copies.filter_map(|(copy, object)| {
                let name = draft.store().identifier_of(copy)?;
                let changed = draft.contains(copy) && store.identifier_of(object) != Some(name);
                changed.then(|| Renaming {
                    object,
                    name: name.to_owned(),
                })
            })
        });
        renamed.collect()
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
        // Each content changed replaces its branch, and the references follow its objects. Before
        // the values: the drafts name their targets by full name, which a new identifier of the
        // object shown would change.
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
        followed.create(&mut edit);
        drop(edit);
        // The contents of the form of a row or of a node are found by it: the outermost ones come
        // first.
        self.reselect_rows(document.store());
        self.trees.clear();
        let depth = |path: &super::ContentPath| path.references().len();
        let tables = (places.into_iter()).map(|t| (depth(t.path()), Places::Table(t)));
        let trees = (trees.into_iter()).map(|t| (depth(t.path()), Places::Tree(t)));
        let mut contents: Vec<(usize, Places)> = tables.chain(trees).collect();
        contents.sort_by_key(|&(depth, _)| depth);
        for (_, places) in contents {
            match places {
                Places::Table(places) => self.restore_table(document, places),
                Places::Tree(places) => self.restore_tree(document.store(), &places),
            }
        }
    }
}
