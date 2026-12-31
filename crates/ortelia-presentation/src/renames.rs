//! The paths that follow a renaming: when the identifier of an object changes, the paths of the
//! document that go through it, chosen by a chooser of answer `Path` or `DataPath`, get its new
//! identifier, in the same transaction.
//!
//! A path is followed when the choice dialog would show it: its objects are found by the same
//! walk. Only a chooser whose source is found from the object of the field counts (`origins`,
//! or a path from the root): `.` and `..` start from the object that a form shows.
//!
//! An object renamed in a content of a form is followed too, but only by the values that are its
//! identifier alone (answer `Identifier`).

use ortelia_config::{CheckedApp, ChooserId, ChooserResult, ChooserSource};
use ortelia_model::metamodel::{AttrId, ClassId};
use ortelia_model::naming::join;
use ortelia_model::store::{ObjectId, Store};
use ortelia_model::value::Value;

use crate::chooser::{self, ChooserTree, PathChoosers, Walker};
use crate::validation::ValidationState;
use ortelia_service::app::AppContext;

/// The change of the identifier of an object: `name` is the new one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Renaming {
    pub(crate) object: ObjectId,
    pub(crate) name: String,
}

impl Renaming {
    /// The full name that the object will have.
    pub(crate) fn full_name(&self, store: &Store) -> String {
        match store
            .container(self.object)
            .and_then(|c| store.full_name(c.0))
        {
            Some(parent) => join(&[parent.as_str(), self.name.as_str()]),
            None => self.name.clone(),
        }
    }
}

/// The new text of a path that goes through an object renamed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct FollowedPath {
    pub(crate) object: ObjectId,
    pub(crate) attr: AttrId,
    pub(crate) text: String,
}

/// Follows `renaming` in the paths, read in the document before it is applied.
pub(crate) struct Follower<'a> {
    pub(crate) app: &'a CheckedApp,
    pub(crate) store: &'a Store,
    pub(crate) trees: &'a [ChooserTree],
    pub(crate) choosers: &'a PathChoosers,
    pub(crate) validation: &'a ValidationState,
    pub(crate) renaming: &'a Renaming,
    /// The object is in a content of the form: only the values of answer `Identifier` follow.
    pub(crate) in_content: bool,
}

impl Follower<'_> {
    /// The text `text` of the attribute `attr` of an object of the class `class`, once the
    /// renaming is applied, by the first chooser of the attribute that follows it (see
    /// [`Follower::follow`]).
    pub(crate) fn follow_attribute(
        &self,
        class: ClassId,
        attr: AttrId,
        text: &str,
        source: impl Fn(&ChooserSource) -> Option<ObjectId>,
    ) -> Option<String> {
        (self.choosers.of(class).iter())
            .filter(|(a, _)| *a == attr)
            .find_map(|&(_, id)| self.follow(id, &source, text))
    }

    /// The text of the path `text` of a field filled by the chooser `id`, once the renaming is
    /// applied; `source` gives the object the path starts from. `None` if it does not go through
    /// the object renamed, or if one of its segments is not found.
    ///
    /// Nor if another object of the same row has the old name or the new one: the text would
    /// designate either of them, and correcting the duplicate later would follow the wrong one.
    fn follow(
        &self,
        id: ChooserId,
        source: impl Fn(&ChooserSource) -> Option<ObjectId>,
        text: &str,
    ) -> Option<String> {
        let chooser = self.app.chooser(id);
        if matches!(
            chooser.source,
            ChooserSource::Shown | ChooserSource::Container
        ) || !chooser::writable(chooser.result, &self.renaming.name)
            || (self.in_content && chooser.result != ChooserResult::Identifier)
        {
            return None;
        }
        let mut names = chooser::path_segments(chooser.result, text)?;
        // Most paths stop here: the walk below reads the children of each row.
        let renamed = self.renaming.object;
        if !names.contains(&self.store.identifier_of(renamed)?) {
            return None;
        }
        let mut row = source(&chooser.source)?;
        let walker = Walker::new(self.app, self.store, self.trees, id, self.validation);
        if chooser.result == ChooserResult::Identifier {
            // Alone in the whole tree, before and after.
            let alone = match &walker.rows_named(row, text, 2)[..] {
                [path] => path.last() == Some(&renamed),
                _ => false,
            };
            let new = &self.renaming.name;
            return (alone && walker.rows_named(row, new, 1).is_empty()).then(|| new.clone());
        }
        let found = walker.find_path(row, &names);
        if found.len() != names.len() || !found.contains(&renamed) {
            return None;
        }
        for (name, obj) in names.iter_mut().zip(found) {
            if obj == renamed {
                let ambiguous = |name: &str| walker.has_other(row, obj, name);
                if ambiguous(name) || ambiguous(&self.renaming.name) {
                    return None;
                }
                *name = &self.renaming.name;
            }
            row = obj;
        }
        Some(chooser::path_text(chooser.result, &names))
    }
}

/// The paths of the document of `context` that the renaming of `follower` changes: none in a
/// source in read-only mode.
pub(crate) fn followed_paths(context: &AppContext, follower: &Follower<'_>) -> Vec<FollowedPath> {
    let mut followed: Vec<FollowedPath> = Vec::new();
    let store = follower.store;
    let Some(root) = store.root() else {
        return followed;
    };
    if follower.choosers.is_empty() {
        return followed;
    }
    for object in store.descendants(root) {
        let class = store.class_of(object);
        if follower.choosers.of(class).is_empty() || context.is_read_only(object) {
            continue;
        }
        let source = |source: &ChooserSource| chooser::source_object(store, object, source);
        for attribute in store.model().class(class).attributes() {
            let attr = attribute.id();
            if let Value::Str(text) = store.get(object, attr)
                && let Some(text) = follower.follow_attribute(class, attr, text, source)
            {
                followed.push(FollowedPath { object, attr, text });
            }
        }
    }
    followed
}
