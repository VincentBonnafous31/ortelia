//! The list that a view shows, a table or a chart: its path in the document, and the object from
//! which it starts, the root or an object that the view receives.

use ortelia_model::condition::reach;
use ortelia_model::metamodel::{ClassId, RefId};
use ortelia_model::store::{ObjectId, Store};
use ortelia_model::validation::Edits;

use crate::broker::Event;
use crate::tree::ancestors;

/// The path of a list. Each list crossed before the last one gathers those of its objects.
#[derive(Debug)]
pub(crate) struct ListPath {
    /// The class of the object received from which the path starts; `None` for the root.
    from: Option<ClassId>,
    /// The object from which it starts, given by the last event received; always `None` without
    /// `from`.
    start: Option<ObjectId>,
    /// The containment references from there to the list.
    data: Vec<RefId>,
    /// The object from which it starts, at the last [`ListPath::locate`]: the root, or `start` while
    /// it is of the right class.
    origin: Option<ObjectId>,
}

impl ListPath {
    pub(crate) fn new(from: Option<ClassId>, data: &[RefId]) -> ListPath {
        ListPath {
            from,
            start: None,
            data: data.to_vec(),
            origin: None,
        }
    }

    /// Finds the object from which it starts, at a new revision.
    pub(crate) fn locate(&mut self, store: &Store) {
        self.origin = match self.from {
            None => store.root(),
            // The configuration may have changed since the event: the class is checked again.
            Some(_) => self.start.filter(|&obj| self.is_start(store, obj)),
        };
    }

    /// `true` if it starts from an object: always, but for that of an object received.
    pub(crate) fn has_origin(&self) -> bool {
        self.origin.is_some()
    }

    /// The objects at its end: those of the first object of a list crossed, then those of the next
    /// one.
    pub(crate) fn gather(&self, store: &Store) -> Vec<ObjectId> {
        (self.data.iter()).fold(Vec::from_iter(self.origin), |level, &reference| {
            let contents = level.iter().flat_map(|&obj| store.children(obj, reference));
            contents.copied().collect()
        })
    }

    /// The object that holds the list, and its reference, if the path crosses no other list.
    pub(crate) fn holder(&self, store: &Store) -> Option<(ObjectId, RefId)> {
        let (&list, intermediates) = self.data.split_last()?;
        let holder = reach(store, self.origin?, intermediates, &Edits::default())?;
        Some((holder, list))
    }

    /// The reference of the list.
    pub(crate) fn list(&self) -> Option<RefId> {
        self.data.last().copied()
    }

    /// `true` if `obj` is in the list, without going through it. An identifier is never reused: a
    /// removed object cannot be mistaken for another one.
    pub(crate) fn holds(&self, store: &Store, obj: ObjectId) -> bool {
        self.origin.is_some() && self.origin_of(store, obj) == self.origin
    }

    /// Starts from the object received that `event` gives, if the path is that of one: `true` if it
    /// is another object than before.
    pub(crate) fn receive(&mut self, event: &Event, store: &Store) -> bool {
        if self.from.is_none() {
            return false;
        }
        let start = match event.objects.is_empty() {
            true => self.start.filter(|&start| is_around(store, start, event)),
            false => self.common_start(event, store),
        };
        if start == self.start {
            return false;
        }
        self.start = start;
        self.locate(store);
        true
    }

    /// The object from which the lists of all the objects of `event` start; `None` if one has no
    /// such object, or if they differ.
    fn common_start(&self, event: &Event, store: &Store) -> Option<ObjectId> {
        let mut starts = event.objects.iter().map(|&obj| self.start_of(store, obj));
        let first = starts.next()??;
        starts.all(|start| start == Some(first)).then_some(first)
    }

    /// The object from which starts the list to show for `obj`: itself if it is of the class
    /// `from`, else the one whose list holds it, up the path.
    fn start_of(&self, store: &Store, obj: ObjectId) -> Option<ObjectId> {
        if self.is_start(store, obj) {
            return Some(obj);
        }
        self.origin_of(store, obj)
            .filter(|&start| self.is_start(store, start))
    }

    /// `true` if the path can start from `obj`: alive, and of the class `from`.
    fn is_start(&self, store: &Store, obj: ObjectId) -> bool {
        self.from.is_some_and(|from| {
            store.is_alive(obj) && store.model().is_subclass_of(store.class_of(obj), from)
        })
    }

    /// The object from which the path reaches `obj`, alive; `None` if none does. A step per
    /// reference, even for a list of 100 000 objects.
    fn origin_of(&self, store: &Store, obj: ObjectId) -> Option<ObjectId> {
        let mut origin = Some(obj).filter(|&obj| store.is_alive(obj))?;
        for &reference in self.data.iter().rev() {
            let (container, held_by) = store.container(origin)?;
            origin = (held_by == reference).then_some(container)?;
        }
        Some(origin)
    }

    /// The object received from which it starts, if it is the path of one.
    pub(crate) fn start(&self) -> Option<ObjectId> {
        self.start
    }

    /// `true` if the list is that of an object received, that `event` gives.
    pub(crate) fn is_given_by(&self, event: &Event) -> bool {
        self.from.is_some() && !event.objects.is_empty()
    }

    /// `true` if the list is that of an object received, and none gave one.
    pub(crate) fn waits_for_start(&self) -> bool {
        self.from.is_some() && self.start.is_none()
    }

    /// Starts from the image by `image`, in `store`, of the object from which `old`, the path of
    /// the view before the model or the configuration changed, started: `true` if it does. An image
    /// of another class than `from`, which changed, is left: the path waits for an object.
    pub(crate) fn carry(
        &mut self,
        old: &ListPath,
        store: &Store,
        image: &dyn Fn(ObjectId) -> Option<ObjectId>,
    ) -> bool {
        self.start = (old.start.and_then(image)).filter(|&obj| self.is_start(store, obj));
        self.locate(store);
        self.start.is_some() == old.start.is_some()
    }
}

/// `true` if the list that the sender of `event` shows is that of `start`, or of an object in it.
fn is_around(store: &Store, start: ObjectId, event: &Event) -> bool {
    let list_of = event.list_of.filter(|&obj| store.is_alive(obj));
    list_of.is_some_and(|obj| ancestors(store, obj).any(|around| around == start))
}
