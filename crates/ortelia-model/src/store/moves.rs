//! What a draft needs from the store (module [`draft`](crate::draft)): moving an object, with its
//! descendants, out of its container and into another place, and deleting an object that has
//! no container.
//!
//! A child module of `store`, so it sees the private fields of [`Store`].

use super::{ObjectId, Slot, Store, StoreError, check_class};
use crate::metamodel::RefId;

impl Store {
    /// Moves `obj`, with its content, to the rank `rank` of the reference `reference` of
    /// `parent`, counted without `obj` itself. `false`, and nothing changes, if that place does
    /// not suit it ([`Store::can_move_to`]) or is past the end of the list.
    pub(crate) fn move_to(
        &mut self,
        obj: ObjectId,
        parent: ObjectId,
        reference: RefId,
        rank: usize,
    ) -> bool {
        if !self.can_move_to(obj, parent, reference) {
            return false;
        }
        let same_list = self.container(obj) == Some((parent, reference));
        let others = self.children(parent, reference).len() - usize::from(same_list);
        if rank > others {
            return false;
        }
        self.detach(obj);
        self.attach_at(parent, reference, rank, obj)
            .expect("a place that suits it");
        true
    }

    /// Takes `obj` out of its container without deleting it: it keeps its values and its
    /// descendants, and has no container any more. Returns the container, the reference and
    /// the position the object had (0 in a single reference).
    ///
    /// # Panics
    /// If the object does not exist or has no container: a programming error.
    pub(crate) fn detach(&mut self, obj: ObjectId) -> (ObjectId, RefId, usize) {
        self.names_changed();
        let (parent, reference) = self.entry(obj).container.expect("object without container");
        let slot_index = self.ref_slot(self.entry(parent).class, reference);
        let index = match self.entry(parent).slots[slot_index] {
            Slot::One(_) => {
                self.entry_mut(parent).slots[slot_index] = Slot::One(None);
                0
            }
            Slot::Many(Some(list)) => {
                let list = &mut self.lists[list as usize];
                let index = list.iter().position(|&c| c == obj).expect("child in list");
                list.remove(index);
                index
            }
            _ => unreachable!("object missing from its container"),
        };
        self.entry_mut(obj).container = None;
        (parent, reference, index)
    }

    /// Puts `obj`, an object without a container, at position `index` of the containment
    /// reference `reference` of `parent`. Refuses, leaving the store unchanged, a class that
    /// does not suit the reference, a single reference that already holds an object, and a
    /// position past the end.
    ///
    /// # Panics
    /// If `obj` has a container, or is `parent` or one of its ancestors: a programming error.
    pub(crate) fn attach_at(
        &mut self,
        parent: ObjectId,
        reference: RefId,
        index: usize,
        obj: ObjectId,
    ) -> Result<(), StoreError> {
        self.names_changed();
        assert!(
            self.entry(obj).container.is_none(),
            "object already attached"
        );
        let mut ancestor = Some(parent);
        while let Some(current) = ancestor {
            assert_ne!(current, obj, "an object cannot contain itself");
            ancestor = self.entry(current).container.map(|(up, _)| up);
        }
        let slot_index = self.ref_slot(self.entry(parent).class, reference);
        check_class(
            &self.model,
            self.entry(obj).class,
            Some(self.model.reference(reference).target()),
        )?;
        let len = match self.entry(parent).slots[slot_index] {
            Slot::One(Some(_)) => {
                return Err(StoreError::ReferenceAlreadySet {
                    reference: self.model.reference(reference).name().to_owned(),
                });
            }
            Slot::One(None) | Slot::Many(None) => 0,
            Slot::Many(Some(list)) => self.lists[list as usize].len(),
            _ => unreachable!("reference slot holds an attribute value"),
        };
        if index > len {
            return Err(StoreError::PositionOutOfRange {
                position: index,
                len,
            });
        }
        match self.entry(parent).slots[slot_index] {
            Slot::One(None) => self.entry_mut(parent).slots[slot_index] = Slot::One(Some(obj)),
            Slot::Many(Some(list)) => self.lists[list as usize].insert(index, obj),
            Slot::Many(None) => self.new_list(parent, slot_index, vec![obj]),
            _ => unreachable!("checked above"),
        }
        self.entry_mut(obj).container = Some((parent, reference));
        Ok(())
    }

    /// Deletes `obj`, an object without a container, and all its descendants. The links to
    /// them become unresolved references, as for a deletion.
    ///
    /// # Panics
    /// If the object does not exist or has a container: a programming error.
    pub(crate) fn delete_detached(&mut self, obj: ObjectId) {
        self.names_changed();
        assert!(self.entry(obj).container.is_none(), "object still attached");
        self.unlink_deleted(&[obj]);
        self.free_subtree(obj);
    }

    /// Frees the root, which must have no descendant left, and leaves the store without root:
    /// the store of a draft becomes that of a fragment.
    ///
    /// # Panics
    /// If the store has no root: a programming error.
    pub(crate) fn forget_root(&mut self) {
        self.names_changed();
        let root = self.root.take().expect("a root");
        self.free_subtree(root);
    }
}
