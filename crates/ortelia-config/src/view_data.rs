//! What a view can show, by the rules of the check of `app.json`: the data that a table, a tree or a
//! chart accepts, what a chart can draw of them, the source that fills them, the actions that it
//! can propose, and those that a table keeps with other data. For the configuration of a view in its
//! place, which must only propose what the check accepts.

use std::collections::HashSet;

use ortelia_model::metamodel::{AttrId, AttrType, Attribute, Class, ClassId, Model, RefId};

use crate::check::{
    CheckedActionKind, CheckedApp, CheckedGap, CheckedMenuEntry, CheckedSeries, CheckedTableView,
    ExportFormat, ShownData, crosses_list, repeated_shortcuts, resolve_target, tree_shows,
    widget_accepts,
};
use crate::sets::SetId;
use crate::shortcut::Shortcut;

/// More paths than anyone reads in a list, the shortest kept: a model whose classes contain each
/// other by many single references would have more of them than can be counted.
const MAX_PATHS: usize = 500;

/// Data that a view can show: a path of containment references from the root, or from an object
/// that the view receives.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ViewData {
    /// The class of the object received from which the path starts; `None` for the root.
    pub from: Option<ClassId>,
    /// As in `app.json`: `/`, or `/r1/…/rn`.
    pub path: String,
    /// All single but the last, unless the lists crossed are gathered (see [`ViewData::gathered`]).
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
            from: None,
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

    /// The lists that a table can gather from the root, across others: each one that none of
    /// `from_root` reaches, once, by its shortest path, in the order of these paths. A path for
    /// each way to reach a list would be too many, in a model whose classes contain each other.
    pub fn gathered(model: &Model, from_root: &[ViewData]) -> Vec<ViewData> {
        // Level after level: the first path that reaches a list is the shortest. What is inside a
        // single reference is read again only if a list was crossed: `from_root` has the rest.
        let mut found: Vec<ViewData> = (from_root.iter())
            .filter(|data| data.is_list)
            .cloned()
            .collect();
        let mut reached: HashSet<RefId> = (from_root.iter())
            .filter_map(|data| data.refs.last().copied())
            .collect();
        let direct = found.len();
        let mut next = 0;
        while next < found.len() {
            let data = found[next].clone();
            for inner in contents(model, &data) {
                if inner.refs.last().is_some_and(|&last| reached.insert(last)) {
                    found.push(inner);
                }
            }
            next += 1;
        }
        (found.into_iter().skip(direct))
            .filter(|data| data.is_list)
            .collect()
    }

    /// `true` if its path crosses a list: its objects are those of several lists.
    pub fn is_gathered(&self, model: &Model) -> bool {
        crosses_list(&self.refs, model)
    }

    /// The lists that a table can show of an object that it receives, in the order of the model:
    /// each containment list that none of `from_root` reaches, from the class that declares it.
    pub fn of_received(model: &Model, from_root: &[ViewData]) -> Vec<ViewData> {
        let is_reached = |list| from_root.iter().any(|data| data.refs.last() == Some(&list));
        let mut lists: Vec<ViewData> = Vec::new();
        for class in model.classes() {
            for list in class.references() {
                // An inherited one is that of the class that declares it.
                let is_declared_here = list.id().owner() == class.id();
                if list.is_containment()
                    && list.is_many()
                    && is_declared_here
                    && !is_reached(list.id())
                {
                    lists.push(ViewData {
                        from: Some(class.id()),
                        path: format!("/{}", list.name()),
                        refs: vec![list.id()],
                        class: list.target(),
                        is_list: true,
                    });
                }
            }
        }
        lists
    }

    /// Those of `data` that a chart can draw: the lists reached without crossing another one, for
    /// which there is a [`ChartProposal`]. Those that have an instant first, then those whose value
    /// is a decimal number, else in the order of `data`.
    pub fn of_charts(model: &Model, data: &[ViewData]) -> Vec<ViewData> {
        let mut lists: Vec<((bool, bool), &ViewData)> = (data.iter())
            .filter(|data| data.is_list && !data.is_gathered(model))
            .filter_map(|data| Some((ChartProposal::of(model, data.class)?.rank(model), data)))
            .collect();
        // Stable: the order of `data` for the same rank.
        lists.sort_by_key(|&(rank, _)| rank);
        lists.into_iter().map(|(_, data)| data.clone()).collect()
    }
}

/// What a chart can draw of a list, for want of a choice of the user.
#[derive(Debug, Clone, PartialEq)]
pub struct ChartProposal {
    pub series: CheckedSeries,
    pub gap: Option<CheckedGap>,
}

impl ChartProposal {
    /// That of a list of type `list`: the series of the first class, `list` or one of its subclasses,
    /// that has a date and a number; the gap of the first other class without number that has two
    /// dates. `None` if no class can make a series.
    pub fn of(model: &Model, list: ClassId) -> Option<ChartProposal> {
        let subclasses = (model.classes().iter())
            .filter(|class| class.id() != list && model.is_subclass_of(class.id(), list));
        let classes = || std::iter::once(model.class(list)).chain(subclasses.clone());
        // Of the first type of `types` that an attribute has.
        let first = |class: &Class, types: [AttrType; 2]| -> Option<AttrId> {
            let attributes = class.attributes();
            let of_type = |wanted| attributes.iter().find(|a| a.single_type() == Some(wanted));
            types.into_iter().find_map(of_type).map(|attr| attr.id())
        };
        let number = |class| first(class, [AttrType::Float, AttrType::Int]);
        let series = classes().find_map(|class| {
            Some(CheckedSeries {
                class: class.id(),
                x: first(class, [AttrType::DateTime, AttrType::Date])?,
                y: number(class)?,
                style: None,
            })
        })?;
        let gap = classes().find_map(|class| {
            // Of a super class too, the readings would be gaps.
            let is_drawn = model.are_related(class.id(), series.class);
            let is_time = |a: &&Attribute| a.single_type().is_some_and(AttrType::is_time);
            let mut times = class.attributes().iter().filter(is_time);
            let (start, end) = (times.next()?.id(), times.next()?.id());
            (!is_drawn && number(class).is_none()).then_some(CheckedGap {
                class: class.id(),
                start,
                end: Some(end),
            })
        });
        Some(ChartProposal { series, gap })
    }

    /// The lower, the more likely it is what the user wants to draw.
    fn rank(&self, model: &Model) -> (bool, bool) {
        let type_of = |attr| model.attribute(attr).attr_type();
        (
            type_of(self.series.x) != AttrType::DateTime,
            type_of(self.series.y) != AttrType::Float,
        )
    }
}

/// What the object of `data` contains, with the ranks; nothing for a list.
fn inside(model: &Model, (rank, data): &(Vec<usize>, ViewData)) -> Vec<(Vec<usize>, ViewData)> {
    if data.is_list {
        return Vec::new();
    }
    (contents(model, data).enumerate())
        .map(|(place, inner)| ([rank.as_slice(), &[place]].concat(), inner))
        .collect()
}

/// What the objects of `data`, or each object of its list, contain; not by a reference that its
/// path already takes.
fn contents<'a>(model: &'a Model, data: &'a ViewData) -> impl Iterator<Item = ViewData> + 'a {
    let parent = if data.refs.is_empty() { "" } else { &data.path };
    (model.class(data.class).references().iter())
        .filter(|r| r.is_containment() && !data.refs.contains(&r.id()))
        .map(move |reference| ViewData {
            from: data.from,
            path: format!("{parent}/{}", reference.name()),
            refs: [data.refs.as_slice(), &[reference.id()]].concat(),
            class: reference.target(),
            is_list: reference.is_many(),
        })
}

/// What fills the data of a view.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilledBy<'a> {
    /// The source of this identifier, whose branch holds them all.
    Source(&'a str),
    /// No source holds them all, and none can be added: sources fill a part of them, they cannot be
    /// the target of a source, or they are those of an object received.
    Nothing,
    /// No source, but one can be added.
    Addable,
}

/// An action useful to a view.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProposedAction {
    /// What it does: `Create` or `Delete`.
    pub kind: CheckedActionKind,
    /// The action of the application that does it, by its index.
    pub action: Option<usize>,
}

/// A list that a view shows.
struct ShownList {
    /// The class that holds it.
    owner: ClassId,
    reference: RefId,
    /// `true` if a creation in it can apply: its holder, or the intermediate node of the list, has a
    /// row to select.
    can_create: bool,
}

impl CheckedApp {
    /// What fills `data`, data of this application.
    pub fn filled_by(&self, model: &Model, data: &ViewData) -> FilledBy<'_> {
        if data.from.is_some() {
            return FilledBy::Nothing;
        }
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
        let shown = self.shown_list(model, data);
        let mut lost = Vec::new();
        let menu = CheckedMenuEntry::actions(&table.context_menu);
        for index in CheckedMenuEntry::actions(&table.toolbar)
            .into_iter()
            .chain(menu)
        {
            let kind = self.actions[index].kind;
            if !lost.contains(&index) && !widget_accepts(&self.sets, model, shown, kind) {
                lost.push(index);
            }
        }
        lost
    }

    /// The list `data`, as a table shows it.
    fn shown_list(&self, model: &Model, data: &ViewData) -> ShownData {
        ShownData::list(&data.refs, data.from.or(self.root), model)
    }

    /// The shortcut that two actions of the indexes `cited` would share in a widget.
    pub fn repeated_shortcut(&self, cited: &[usize]) -> Option<Shortcut> {
        let repeated = repeated_shortcuts(&self.actions, cited);
        repeated.first().map(|&(_, shortcut)| shortcut)
    }

    /// The actions useful to a view of `data`, a table for a list, else a tree of the set `set`,
    /// which it accepts: a creation for each concrete class of each list shown, then one deletion,
    /// of the class of these lists if they have the same; for a table, an export in each format
    /// last. None for a tree without list; only the exports for data from the root that a read-only
    /// source fills. `cited`: the actions of the view, taken first.
    pub fn proposed_actions(
        &self,
        model: &Model,
        data: &ViewData,
        set: SetId,
        cited: &[usize],
    ) -> Vec<ProposedAction> {
        let is_read_only = data.from.is_none()
            && (self.read_only_targets()).any(|target| data.refs.starts_with(target));
        let shown = if data.is_list {
            self.shown_list(model, data)
        } else {
            ShownData::Tree(set)
        };
        let lists = match shown {
            _ if is_read_only => Vec::new(),
            ShownData::List { list, holder } => (holder.into_iter())
                .map(|owner| ShownList {
                    owner,
                    reference: list,
                    can_create: true,
                })
                .collect(),
            ShownData::Tree(set) => self.lists_of_tree(model, data, set),
        };
        let mut kinds = Vec::new();
        for &ShownList {
            owner, reference, ..
        } in lists.iter().filter(|list| list.can_create)
        {
            let classes = model.concrete_classes_of(model.reference(reference).target());
            kinds.extend(classes.map(|class| CheckedActionKind::Create {
                owner,
                reference,
                class: class.id(),
            }));
        }
        let mut targets = (lists.iter()).map(|list| model.reference(list.reference).target());
        if let Some(first) = targets.next() {
            let class = targets.all(|target| target == first).then_some(first);
            kinds.push(CheckedActionKind::Delete { class });
        }
        if data.is_list {
            kinds.extend(ExportFormat::ALL.map(CheckedActionKind::Export));
        }

        let mut proposed: Vec<ProposedAction> = Vec::new();
        // An action does what one line says.
        let mut taken: HashSet<usize> = HashSet::new();
        for kind in kinds {
            let action = self.action_for(model, kind, cited, |index| {
                let found = self.actions[index].kind;
                !taken.contains(&index) && widget_accepts(&self.sets, model, shown, found)
            });
            taken.extend(action);
            proposed.push(ProposedAction { kind, action });
        }
        proposed
    }

    /// The first action that does `wanted` and that `is_usable` accepts: those of `cited`, then
    /// the others.
    fn action_for(
        &self,
        model: &Model,
        wanted: CheckedActionKind,
        cited: &[usize],
        is_usable: impl Fn(usize) -> bool,
    ) -> Option<usize> {
        let first = |suits: &dyn Fn(CheckedActionKind) -> bool| {
            (cited.iter().copied().chain(0..self.actions.len()))
                .find(|&index| suits(self.actions[index].kind) && is_usable(index))
        };
        match wanted {
            CheckedActionKind::Create {
                owner,
                reference,
                class,
            } => first(&|kind| match kind {
                CheckedActionKind::Create {
                    owner: declared,
                    reference: list,
                    class: created,
                } => list == reference && created == class && model.is_subclass_of(owner, declared),
                _ => false,
            }),
            CheckedActionKind::Delete { class } => {
                let is_deletion = |index: usize| {
                    matches!(self.actions[index].kind, CheckedActionKind::Delete { .. })
                };
                // One that accepts all the objects of `class`.
                let suits = |kind| match (kind, class) {
                    (CheckedActionKind::Delete { class: None }, _) => true,
                    (CheckedActionKind::Delete { class: Some(any) }, Some(class)) => {
                        model.is_subclass_of(class, any)
                    }
                    _ => false,
                };
                // One cited is taken whatever its class, rather than two of them proposed.
                (cited
                    .iter()
                    .copied()
                    .find(|&index| is_deletion(index) && is_usable(index)))
                .or_else(|| first(&|kind| kind == wanted))
                .or_else(|| first(&suits))
            }
            // Whatever its options.
            CheckedActionKind::Export(format) => first(&|kind| match kind {
                CheckedActionKind::Export(declared) => declared.extension() == format.extension(),
                _ => false,
            }),
            _ => None,
        }
    }

    /// The lists that a tree of the set `set` shows from `data`, each with the class that holds it:
    /// the highest whose own tree shows it, so that its subclasses share it. Those that a
    /// read-only source fills are left out, with all they hold. The nearest first.
    fn lists_of_tree(&self, model: &Model, data: &ViewData, set: SetId) -> Vec<ShownList> {
        let read_only: Vec<&[RefId]> = self.read_only_targets().collect();
        // The path is kept as long as it leads to a read-only branch: out of these ways, each
        // class is visited once, even in a model that contains itself.
        let leads_there = |path: &Vec<RefId>| read_only.iter().any(|t| t.starts_with(path));
        let start = Some(data.refs.clone()).filter(leads_there);
        // With `true` if the objects of the class have a row there.
        let mut places: Vec<(ClassId, bool, Option<Vec<RefId>>)> = Vec::new();
        for class in model.concrete_classes_of(data.class) {
            places.push((class.id(), true, start.clone()));
        }
        let mut seen: HashSet<(ClassId, bool, Option<Vec<RefId>>)> =
            places.iter().cloned().collect();
        // The references followed out of these ways: their classes are all in `places`.
        let mut followed: HashSet<(RefId, bool)> = HashSet::new();
        let mut lists: Vec<ShownList> = Vec::new();
        let mut next = 0;
        while let Some((class, has_row, path)) = places.get(next).cloned() {
            next += 1;
            for (child, options) in self.tree_links(model, set, class) {
                let is_inline = options.is_some_and(|options| options.inline);
                let is_grouped = options.is_some_and(|options| options.group);
                let path = (path.as_ref())
                    .map(|path| [path.as_slice(), &[child]].concat())
                    .filter(leads_there);
                if let Some(path) = &path
                    && read_only.contains(&path.as_slice())
                {
                    continue;
                }
                if model.reference(child).is_many() && !is_inline {
                    let owner = self.highest_holder(model, set, class, child);
                    let can_create = has_row || is_grouped;
                    let known = (lists.iter_mut())
                        .find(|list| (list.owner, list.reference) == (owner, child));
                    match known {
                        Some(list) => list.can_create |= can_create,
                        None => lists.push(ShownList {
                            owner,
                            reference: child,
                            can_create,
                        }),
                    }
                }
                if path.is_none() && !followed.insert((child, is_inline)) {
                    continue;
                }
                for inner in model.concrete_classes_of(model.reference(child).target()) {
                    let place = (inner.id(), !is_inline, path.clone());
                    if seen.insert(place.clone()) {
                        places.push(place);
                    }
                }
            }
        }
        lists
    }

    /// The highest class, `class` or one of its ancestors, whose tree shows `list`.
    fn highest_holder(&self, model: &Model, set: SetId, class: ClassId, list: RefId) -> ClassId {
        let ancestors = model.class(class).ancestors();
        ancestors
            .filter(|&ancestor| tree_shows(&self.sets, model, set, ancestor, list))
            .last()
            .unwrap_or(class)
    }

    /// The branches of the sources that are never written.
    fn read_only_targets(&self) -> impl Iterator<Item = &[RefId]> {
        let files = self.sources.iter().filter(|source| source.read_only);
        (files.map(|source| source.target.refs.as_slice()))
            .chain((self.model_imports.iter()).map(|source| source.target.refs.as_slice()))
    }
}
