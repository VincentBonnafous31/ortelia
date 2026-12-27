//! What a view can show, by the rules of the check of `app.json`: the data that a table or a tree
//! accepts, the source that fills them, and the actions that a table keeps with other data. For
//! the configuration of a view in its place, which must only propose what the check accepts.

use ortelia_model::metamodel::{ClassId, Model, RefId};

use crate::check::{CheckedApp, CheckedMenuEntry, CheckedTableView, resolve_target, table_accepts};

/// More paths than anyone reads in a list, the shortest kept: a model whose classes contain each other by many single
/// references would have more of them than can be counted.
const MAX_PATHS: usize = 500;

/// Data that a view can show: a path of containment references from the root.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ViewData {
    /// As in `app.json`: `/`, or `/r1/…/rn`.
    pub path: String,
    /// All single but the last.
    pub refs: Vec<RefId>,
    /// The class of the root, or the type of the last reference.
    pub class: ClassId,
    /// `true` for a list, which a table shows; else one object, from which a tree starts.
    pub is_list: bool,
}

impl ViewData {
    /// The data of every table and tree that the check accepts for a root of class `root`, in the
    /// order of the model, the root first. A path never takes the same reference twice; five
    /// hundred paths at most, the shortest.
    pub fn all(model: &Model, root: ClassId) -> Vec<ViewData> {
        let start = ViewData {
            path: "/".to_owned(),
            refs: Vec::new(),
            class: root,
            is_list: false,
        };
        // Level after level, so that the limit takes away the longest paths. Each has its rank,
        // the places of its references in their classes, which gives the order of the model.
        let mut found = vec![(Vec::new(), start)];
        let mut next = 0;
        while next < found.len() && found.len() < MAX_PATHS {
            let inner = inside(model, &found[next]);
            found.extend(inner);
            next += 1;
        }
        found.truncate(MAX_PATHS);
        found.sort_by(|(a, _), (b, _)| a.cmp(b));
        found.into_iter().map(|(_, data)| data).collect()
    }
}

/// What the object of `data` contains, with the ranks; nothing for a list.
fn inside(model: &Model, (rank, data): &(Vec<usize>, ViewData)) -> Vec<(Vec<usize>, ViewData)> {
    if data.is_list {
        return Vec::new();
    }
    let parent = if data.refs.is_empty() { "" } else { &data.path };
    (model.class(data.class).references().iter().enumerate())
        .filter(|(_, r)| r.is_containment() && !data.refs.contains(&r.id()))
        .map(|(place, reference)| {
            let inner = ViewData {
                path: format!("{parent}/{}", reference.name()),
                refs: [data.refs.as_slice(), &[reference.id()]].concat(),
                class: reference.target(),
                is_list: reference.is_many(),
            };
            ([rank.as_slice(), &[place]].concat(), inner)
        })
        .collect()
}

/// What fills the data of a view.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilledBy<'a> {
    /// The source of this identifier, whose branch holds them all.
    Source(&'a str),
    /// No source holds them all, and none can be added: sources fill a part of them, or they
    /// cannot be the target of a source.
    Nothing,
    /// No source, but one can be added.
    Addable,
}

impl CheckedApp {
    /// What fills `data`, data of this application.
    pub fn filled_by(&self, model: &Model, data: &ViewData) -> FilledBy<'_> {
        let files = self.sources.iter().map(|s| (&s.id, &s.target));
        let imports = self.model_imports.iter().map(|s| (&s.id, &s.target));
        let mut partly = false;
        for (id, filled) in files.chain(imports) {
            if data.refs.starts_with(&filled.refs) {
                return FilledBy::Source(id);
            }
            partly |= filled.refs.starts_with(&data.refs);
        }
        // Refused for a path through an abstract class, whose object no opening can create.
        let target = (self.root).map(|root| resolve_target(model, root, "", &data.path));
        if !partly && matches!(target, Some(Ok(_))) {
            FilledBy::Addable
        } else {
            FilledBy::Nothing
        }
    }

    /// The actions of `table`, by their indexes in `actions`, that it could not propose if it
    /// showed the list `data`: each once, in the order of its toolbar, then of its menu.
    pub fn actions_lost(
        &self,
        model: &Model,
        table: &CheckedTableView,
        data: &ViewData,
    ) -> Vec<usize> {
        let moved = CheckedTableView {
            data: data.refs.clone(),
            class: data.class,
            ..table.clone()
        };
        let mut lost = Vec::new();
        let menu = CheckedMenuEntry::actions(&table.context_menu);
        for index in CheckedMenuEntry::actions(&table.toolbar)
            .into_iter()
            .chain(menu)
        {
            let kind = self.actions[index].kind;
            if !lost.contains(&index) && !table_accepts(&moved, kind, model, self.root) {
                lost.push(index);
            }
        }
        lost
    }
}
