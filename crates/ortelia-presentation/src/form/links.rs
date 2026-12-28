//! The list of a non-containment reference: the target shown, the targets proposed and their intents.

use ortelia_model::metamodel::RefId;
use ortelia_model::store::{LinkRef, ObjectId, Store};

use super::cells::{FormCell, LinkCell, find_link_list};
use super::content::Owner;
use super::{FormIntent, FormRef, table};
use crate::Intent;
use crate::object_icon::ObjectIcon;
use crate::shown::link_text;
use crate::texts::Message;
use crate::validation::ValidationState;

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

/// The objects of the document that the reference `reference` can designate: those of its target
/// class and of its subclasses, in the order of the document (a depth-first walk of the
/// containments from the root), each with `true` if `from` may designate it by the imports of its
/// model (see [`Analysis::visible`](ortelia_model::analysis::Analysis::visible)).
pub(super) fn designable(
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

impl<'a> FormRef<'a> {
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
    pub(super) fn link_list(&self, reference: RefId) -> Option<&'a LinkCell> {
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
    pub(super) fn copy_link(&self, reference: RefId) -> Option<LinkRef<'a>> {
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
    pub(super) fn link_choice_text(&self, cell: &LinkCell) -> String {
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
}
