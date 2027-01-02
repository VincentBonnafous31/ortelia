//! The choice dialog (specification `object-chooser`): a tree of the objects of the document from
//! the source of a chooser, in which the user picks the dotted path or the object that becomes
//! the value of a field.
//!
//! The children of a row follow the tree (`tree`) of the class of its object in the set of the
//! chooser: each declared child reaches objects through its path, references contained or not,
//! single then the last one in the order of its list; an `inline` child puts the children of the
//! objects it reaches in its place (inherited properties), and a child with a condition `when`
//! is followed only if it holds. A row is named by the objects from the root down to it
//! ([`RowPath`]): an object may show on several rows, each unfolded apart.
//!
//! The dialog is modal: the document does not change while it is open, and its rows depend only
//! on the nodes unfolded.

use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::Arc;

use ortelia_config::{
    CheckedApp, CheckedChooser, CheckedTreeChild, ChooserId, ChooserResult, ChooserSource,
    CitedChooser, FileChooserId, ImageChooserId, Origin,
};
use ortelia_model::condition::{holds, reach, resolve_attribute};
use ortelia_model::metamodel::{AttrId, AttrType, ClassId, Model, RefId};
use ortelia_model::store::{LinkRef, ObjectId, Store};
use ortelia_model::validation::{Edits, Feature};

use crate::Intent;
use crate::form::Owner;
use crate::images::Images;
use crate::labels::LabelLookup;
use crate::layout::{ViewContent, WindowLayout};
use crate::object_label::ObjectNames;
use crate::tree::NodeView;
use crate::validation::ValidationState;

/// What the user interface asks of the choice dialog open.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChooserIntent {
    /// A click on the triangle of the row `row`: unfolds or folds it, without selecting it.
    Toggle { row: usize },
    /// A click on the row `row`: selects it, alone.
    Click { row: usize },
    /// A double click on the row `row`: chooses it if it can be chosen, else unfolds or folds
    /// it.
    DoubleClick { row: usize },
    /// The button « Choisir »: gives the row selected to the field, and closes the dialog.
    Choose,
    /// The button « Annuler », Escape, or a click outside: closes the dialog, nothing changed.
    Cancel,
}

/// The button of a field whose property cites a chooser: whether it can be clicked. Its intent
/// is built on the click, by [`FormRef::chooser_intent`](crate::FormRef::chooser_intent).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ChooserButton {
    pub enabled: bool,
    pub(crate) feature: Feature,
}

/// The chooser that the description of a property cites, as its field needs it: the kind of the
/// dialog that its button opens.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum FieldChooser {
    /// With its source: the button is active only if the object at the top of the tree exists.
    Tree {
        id: ChooserId,
        source: ChooserSource,
    },
    Image(ImageChooserId),
    File(FileChooserId),
}

/// The object at the top of the tree of a chooser of source `source`, for a field of the object
/// `object` of the document, which a form shows: this object, its container, an object from the
/// root, or the one that an origin reaches; `None` if it does not exist.
pub(crate) fn source_object(
    store: &Store,
    object: ObjectId,
    source: &ChooserSource,
) -> Option<ObjectId> {
    match source {
        ChooserSource::Shown => Some(object),
        ChooserSource::Container => store.container(object).map(|(parent, _)| parent),
        ChooserSource::Absolute(refs) => crate::object_at_path(store, refs),
        ChooserSource::Origins(origins) => {
            // An origin whose path reaches nothing is passed.
            crate::tree::ancestors(store, object).find_map(|holder| {
                let origin = matching_origin(store.model(), origins, store.class_of(holder))?;
                reach(store, holder, &origin.path, &Edits::default())
            })
        }
    }
}

/// The origin whose path starts from an object of the class `class`: the first of its class, or
/// of one of its super classes.
pub(crate) fn matching_origin<'o>(
    model: &Model,
    origins: &'o [Origin],
    class: ClassId,
) -> Option<&'o Origin> {
    (origins.iter()).find(|origin| model.is_subclass_of(class, origin.class))
}

/// The choosers of the paths, by the index of the class: each attribute that a chooser fills
/// (its answer is then a path), with this chooser, in every set of presentations, the default
/// set first.
#[derive(Debug)]
pub(crate) struct PathChoosers(Vec<Vec<(AttrId, ChooserId)>>);

impl PathChoosers {
    pub(crate) fn new(app: &CheckedApp, model: &Model) -> PathChoosers {
        let of_class = |class: &ortelia_model::metamodel::Class| {
            let mut choosers = Vec::new();
            for set in app.set_ids() {
                for attribute in class.attributes() {
                    let feature = Feature::Attribute(attribute.id());
                    let described = app.feature_of(model, set, class.id(), feature);
                    // A set often takes the description of its parent: kept once.
                    if let Some(CitedChooser::Tree(chooser)) = described.and_then(|f| f.chooser)
                        && !choosers.contains(&(attribute.id(), chooser))
                    {
                        choosers.push((attribute.id(), chooser));
                    }
                }
            }
            choosers
        };
        PathChoosers(model.classes().iter().map(of_class).collect())
    }

    /// `true` without such a chooser: no path to look for in the document.
    pub(crate) fn is_empty(&self) -> bool {
        self.0.iter().all(Vec::is_empty)
    }

    /// `true` if one of them answers an identifier alone.
    pub(crate) fn has_identifiers(&self, app: &CheckedApp) -> bool {
        (self.0.iter().flatten())
            .any(|&(_, chooser)| app.chooser(chooser).result == ChooserResult::Identifier)
    }

    /// Those of the objects of the class `class`.
    pub(crate) fn of(&self, class: ClassId) -> &[(AttrId, ChooserId)] {
        &self.0[class.index()]
    }
}

/// What the tree of a chooser needs, prepared once at the opening of the application: the
/// children of each class in the set of the chooser, and the labels and icons of the classes
/// that can show there.
#[derive(Debug)]
pub(crate) struct ChooserTree {
    /// By the index of the class.
    children: Vec<ClassChildren>,
    names: ObjectNames,
}

/// The children of an object of a class in the tree of a chooser, resolved once by class: the
/// lookup through the sets and the ancestors is not done again for each row.
#[derive(Debug)]
enum ClassChildren {
    /// Those of the section `tree` of the nearest class that declares it, in the set.
    Declared(Vec<CheckedTreeChild>),
    /// No class declares its tree: its containment references, as in a tree view.
    Contained(Vec<RefId>),
}

impl ChooserTree {
    /// Those of each chooser of `app`, in the order of `choosers`, in the language of `lookup`;
    /// the forms of `layout` open them.
    pub(crate) fn all(
        app: &CheckedApp,
        model: &Model,
        layout: &WindowLayout,
        lookup: &mut LabelLookup<'_>,
    ) -> Vec<ChooserTree> {
        app.choosers
            .iter()
            .enumerate()
            .map(|(index, chooser)| {
                let children: Vec<ClassChildren> = model
                    .classes()
                    .iter()
                    .map(
                        |class| match app.tree_section(model, chooser.set, class.id()) {
                            Some(section) => ClassChildren::Declared(section.clone()),
                            None => ClassChildren::Contained(app.tree_children(
                                model,
                                chooser.set,
                                class.id(),
                            )),
                        },
                    )
                    .collect();
                let classes = shown_classes(app, model, layout, index, &children);
                ChooserTree {
                    names: ObjectNames::new(app, model, chooser.set, classes, lookup),
                    children,
                }
            })
            .collect()
    }

    /// The labels in the language of `lookup`.
    pub(crate) fn relabel(
        trees: &mut [ChooserTree],
        app: &CheckedApp,
        model: &Model,
        lookup: &mut LabelLookup<'_>,
    ) {
        for tree in trees {
            tree.names.relabel(app, model, lookup);
        }
    }
}

/// The classes whose objects can have a row in the tree of the chooser of index `index`: as
/// for a tree view, only their labels are looked up, and a key missing for a class that never
/// shows is not reported.
///
/// The top of the tree is of the class of its source: for `.`, a class of the objects that a
/// form shows with a button that opens the chooser (or a subclass); for `..`, a class that can
/// contain one. Below, each child of the tree of the set reaches the target of the last
/// reference of its path, or a subclass; an object put in line has no row, but its children do.
fn shown_classes(
    app: &CheckedApp,
    model: &Model,
    layout: &WindowLayout,
    index: usize,
    children: &[ClassChildren],
) -> Vec<ClassId> {
    let citing: Vec<ClassId> = layout
        .views()
        .into_iter()
        .filter_map(|view| match &view.content {
            ViewContent::Form(form) => Some(form.chooser_classes(index)),
            _ => None,
        })
        .flatten()
        .collect();
    let starts: Vec<ClassId> = match &app.choosers[index].source {
        ChooserSource::Shown => citing,
        // A containment reference holds an object of a citing class if its type is one of its
        // ancestors or one of its subclasses.
        ChooserSource::Container => model
            .classes()
            .iter()
            .filter(|class| {
                class.references().iter().any(|reference| {
                    let target = reference.target();
                    reference.is_containment()
                        && citing.iter().any(|&cited| {
                            model.is_subclass_of(cited, target)
                                || model.is_subclass_of(target, cited)
                        })
                })
            })
            .map(|class| class.id())
            .collect(),
        ChooserSource::Absolute(refs) => {
            let target = (refs.last()).map(|&reference| model.reference(reference).target());
            // Checked: an application without root has no such source.
            target.or(app.root).into_iter().collect()
        }
        ChooserSource::Origins(origins) => (origins.iter())
            .map(|origin| match origin.path.last() {
                Some(&reference) => model.reference(reference).target(),
                None => origin.class,
            })
            .collect(),
    };
    let target = |reference: RefId| model.reference(reference).target();
    crate::tree::reachable_classes(model, starts, |class| match &children[class.index()] {
        ClassChildren::Declared(section) => section
            .iter()
            .filter_map(|child| {
                let target = child.class.unwrap_or(target(*child.links.last()?));
                Some((target, !child.inline))
            })
            .collect(),
        ClassChildren::Contained(refs) => refs.iter().map(|&r| (target(r), true)).collect(),
    })
}

/// A row of the choice tree: the objects from the source down to its own, one per row above it
/// (an object put in line has no row).
// A `Vec` of `ObjectId` can be hashed: a `HashSet<RowPath>` is a `Set<List<Long>>` of Java.
pub(crate) type RowPath = Vec<ObjectId>;

/// A visible row.
#[derive(Debug, Clone, PartialEq, Eq)]
struct ChoiceRow {
    path: RowPath,
    /// `true` if its object has at least one child in the tree.
    expandable: bool,
    /// `true` if it is unfolded: it has children, and its children follow it.
    expanded: bool,
    /// `true` if the row can be chosen.
    selectable: bool,
}

/// The children and the rows of the tree of a chooser, read in the document.
pub(crate) struct Walker<'a> {
    store: &'a Store,
    chooser: &'a CheckedChooser,
    tree: &'a ChooserTree,
    /// The analysis of the revision validated: which objects a field may designate.
    validation: &'a ValidationState,
}

impl<'a> Walker<'a> {
    /// The walker of the chooser `chooser` of `app`, whose trees are `trees`.
    pub(crate) fn new(
        app: &'a CheckedApp,
        store: &'a Store,
        trees: &'a [ChooserTree],
        chooser: ChooserId,
        validation: &'a ValidationState,
    ) -> Walker<'a> {
        Walker {
            validation,
            store,
            chooser: app.chooser(chooser),
            tree: &trees[chooser.index()],
        }
    }

    /// The objects of the path of segments `names` below `source`: each one among the children
    /// of the row before it, by its identifier, the first in order. Shorter than `names` if a
    /// segment is not found.
    pub(crate) fn find_path(&self, source: ObjectId, names: &[&str]) -> Vec<ObjectId> {
        let mut found: Vec<ObjectId> = Vec::with_capacity(names.len());
        for &name in names {
            let children = self.children(found.last().copied().unwrap_or(source));
            let named = |child: &ObjectId| self.store.identifier_of(*child) == Some(name);
            let Some(child) = children.into_iter().find(named) else {
                break;
            };
            found.push(child);
        }
        found
    }

    /// `true` if a child row of `obj` other than `except` has the identifier `name`.
    pub(crate) fn has_other(&self, obj: ObjectId, except: ObjectId, name: &str) -> bool {
        (self.children(obj).into_iter())
            .any(|child| child != except && self.store.identifier_of(child) == Some(name))
    }

    /// The answers of a single name below `source`: the identifiers of its children rows that can
    /// be chosen, in order.
    pub(crate) fn names(&self, source: ObjectId) -> impl Iterator<Item = &'a str> {
        (self.children(source).into_iter())
            .filter(move |&child| self.selectable(&[source, child]))
            .filter_map(|child| self.store.identifier_of(child))
    }

    /// The objects of the children rows of an object `obj`, in order.
    fn children(&self, obj: ObjectId) -> Vec<ObjectId> {
        let mut children = Vec::new();
        self.push_children(obj, obj, &mut Vec::new(), &mut children, usize::MAX);
        children
    }

    /// `true` if an object `obj` has a child row: its children are looked for up to the first.
    fn has_children(&self, obj: ObjectId) -> bool {
        let mut children = Vec::new();
        self.push_children(obj, obj, &mut Vec::new(), &mut children, 1);
        !children.is_empty()
    }

    /// Pushes the children of `obj` to `children`, up to `limit` children in all, those put in
    /// line replaced by their own. `row` is the object of the row, `inlined` the objects put in
    /// line for it so far: each one once, and an inheritance cycle stops.
    // Recursive, unlike the walk of the rows: its depth is that of the objects put in line
    // (a chain of super classes), each one once.
    fn push_children(
        &self,
        obj: ObjectId,
        row: ObjectId,
        inlined: &mut Vec<ObjectId>,
        children: &mut Vec<ObjectId>,
        limit: usize,
    ) {
        let section = match &self.tree.children[self.store.class_of(obj).index()] {
            ClassChildren::Declared(section) => section,
            ClassChildren::Contained(refs) => {
                for &reference in refs {
                    let room = limit - children.len();
                    children.extend(self.store.children(obj, reference).iter().take(room));
                    if children.len() == limit {
                        return;
                    }
                }
                return;
            }
        };
        for child in section {
            if let Some(when) = &child.when
                && !holds(when, self.store, obj, &Edits::default())
            {
                continue;
            }
            let Some((&last, via)) = child.links.split_last() else {
                continue;
            };
            let Some(holder) = reach(self.store, obj, via, &Edits::default()) else {
                continue;
            };
            let model = self.store.model();
            let shown = |&obj: &ObjectId| {
                (child.class).is_none_or(|c| model.is_subclass_of(self.store.class_of(obj), c))
            };
            for reached in self.reached(holder, last).into_iter().filter(shown) {
                if !child.inline {
                    children.push(reached);
                } else if reached != row && !inlined.contains(&reached) {
                    inlined.push(reached);
                    self.push_children(reached, row, inlined, children, limit);
                }
                if children.len() == limit {
                    return;
                }
            }
        }
    }

    /// The objects of the reference `reference` of `obj`: contained, or designated and
    /// resolved.
    fn reached(&self, obj: ObjectId, reference: RefId) -> Vec<ObjectId> {
        if self.store.model().reference(reference).is_containment() {
            return self.store.children(obj, reference).to_vec();
        }
        self.store
            .links(obj, reference)
            .into_iter()
            .filter_map(|link| match link {
                LinkRef::Object(target) => Some(target),
                LinkRef::Unresolved(_) => None,
            })
            .collect()
    }

    /// `true` if the row of `path` can be chosen: its object of a selectable class, or of a
    /// subclass, that meets the condition of that entry; for a path, each object below the source
    /// with an identifier that the path can write; for an identifier, that of its object. The source is only chosen as a path of data, `/`.
    fn selectable(&self, path: &[ObjectId]) -> bool {
        let Some((&obj, above)) = path.split_last() else {
            return false;
        };
        if above.is_empty() && self.chooser.result != ChooserResult::DataPath {
            return false;
        }
        let model = self.store.model();
        let class = self.store.class_of(obj);
        let accepted = self.chooser.selectable.iter().any(|(selectable, when)| {
            model.is_subclass_of(class, *selectable)
                && when
                    .as_ref()
                    .is_none_or(|when| holds(when, self.store, obj, &Edits::default()))
        });
        let written = match self.chooser.result {
            ChooserResult::Objects => &[],
            ChooserResult::Identifier => &path[path.len() - 1..],
            ChooserResult::Path | ChooserResult::DataPath => &path[1..],
        };
        accepted
            && written.iter().all(|&o| {
                (self.store.identifier_of(o))
                    .is_some_and(|name| writable(self.chooser.result, name))
            })
    }

    /// The rows below `source` that can be chosen and whose object has the identifier `name`, at
    /// any depth, up to `limit` of them: depth first, each object once.
    pub(crate) fn rows_named(&self, source: ObjectId, name: &str, limit: usize) -> Vec<RowPath> {
        let mut found = Vec::new();
        let mut seen = HashSet::from([source]);
        let mut stack: Vec<RowPath> = vec![vec![source]];
        while let Some(path) = stack.pop() {
            let obj = *path.last().expect("a path has its source");
            if self.store.identifier_of(obj) == Some(name) && self.selectable(&path) {
                found.push(path.clone());
                if found.len() == limit {
                    break;
                }
            }
            // In reverse, so that the first child is the next one taken.
            for child in self.children(obj).into_iter().rev() {
                if seen.insert(child) {
                    stack.push([&path[..], &[child]].concat());
                }
            }
        }
        found
    }
}

/// The field that opened the dialog: its view, the object it belongs to, its property; and the
/// object that the view showed, the only one that can receive the answer.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Opener {
    pub(crate) view: String,
    pub(crate) owner: Owner,
    pub(crate) feature: Feature,
    pub(crate) shown: ObjectId,
}

/// The value of the field when the dialog opens: the text of a path, or the target of a
/// reference.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum CurrentValue {
    Text(String),
    Target(Option<ObjectId>),
}

/// The field whose choice dialog opens, read in its form.
#[derive(Debug, Clone)]
pub(crate) enum OpenField {
    Tree(TreeField),
    Image {
        chooser: ImageChooserId,
        current: CurrentValue,
    },
    File(FileField),
}

/// What the request of a file needs of its field.
#[derive(Debug, Clone)]
pub(crate) struct FileField {
    pub(crate) chooser: FileChooserId,
    /// The folder from which the path of the file starts.
    pub(crate) folder: PathBuf,
    /// The text of the field.
    pub(crate) current: String,
}

/// What the choice dialog with a tree needs of its field.
#[derive(Debug, Clone)]
pub(crate) struct TreeField {
    pub(crate) chooser: ChooserId,
    /// The object at the top of the tree.
    pub(crate) source: ObjectId,
    pub(crate) current: CurrentValue,
    /// The rows that can be chosen are, in addition, those this filter accepts.
    pub(crate) filter: Option<PathFilter>,
    /// The object of the field: in an answer `Objects`, only the objects it may designate by
    /// the imports of its model can be chosen.
    pub(crate) from: ObjectId,
}

/// The paths of the same type as another one: the dialog of the second attribute of a comparison
/// of attributes offers only the attributes of the type of the first.
#[derive(Debug, Clone)]
pub(crate) struct PathFilter {
    /// The model of the analysis and the class the paths start from.
    pub(crate) analysis: Arc<Model>,
    pub(crate) class: ClassId,
    /// The type of the attribute designated by the first path, a data type reduced to its
    /// base type.
    pub(crate) attr_type: AttrType,
}

impl PathFilter {
    /// `true` if the dotted path `path` designates an attribute of the type of the filter, with a
    /// single value.
    fn accepts(&self, path: &str) -> bool {
        resolve_attribute(&self.analysis, self.class, path).is_ok_and(|resolved| {
            let attribute = self.analysis.attribute(resolved.attribute);
            attribute.single_type() == Some(self.attr_type)
        })
    }
}

/// The text of the path of the row of `path` for the answer `result`: the identifiers of its
/// objects below the source, or that of its object alone.
fn row_text(result: ChooserResult, store: &Store, path: &[ObjectId]) -> String {
    let names = path[1..].iter().filter_map(|&obj| store.identifier_of(obj));
    path_text(result, &names.collect::<Vec<_>>())
}

/// `true` if `name` can be a segment of a path of the answer `result`: not empty, and without
/// its separator, which would cut it in two. An identifier alone has no separator.
pub(crate) fn writable(result: ChooserResult, name: &str) -> bool {
    let separator = match result {
        ChooserResult::DataPath => Some('/'),
        ChooserResult::Path | ChooserResult::Objects => Some('.'),
        ChooserResult::Identifier => None,
    };
    !name.is_empty() && !separator.is_some_and(|separator| name.contains(separator))
}

/// The text of the path of segments `names` for the answer `result`: `type.nom`, or
/// `/annuaire/personnes`, and `/` without segment; the last segment alone for an identifier.
pub(crate) fn path_text(result: ChooserResult, names: &[&str]) -> String {
    match result {
        ChooserResult::DataPath => format!("/{}", names.join("/")),
        ChooserResult::Path | ChooserResult::Objects => names.join("."),
        ChooserResult::Identifier => names.last().copied().unwrap_or_default().to_owned(),
    }
}

/// The segments of the text `text` of a path of the answer `result` (see [`path_text`]);
/// `None` for an empty text, or a path of data without its first `/`. That of an identifier is the
/// text itself, whose row may be at any depth.
pub(crate) fn path_segments(result: ChooserResult, text: &str) -> Option<Vec<&str>> {
    match result {
        ChooserResult::DataPath if text == "/" => Some(Vec::new()),
        ChooserResult::DataPath => Some(text.strip_prefix('/')?.split('/').collect()),
        ChooserResult::Path | ChooserResult::Objects => {
            (!text.is_empty()).then(|| text.split('.').collect())
        }
        ChooserResult::Identifier => (!text.is_empty()).then(|| vec![text]),
    }
}

/// The answer of the dialog, or of that of images: the text of a path, or an object.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Answer {
    Path(String),
    Object(ObjectId),
}

/// What an intent of the dialog leads to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Outcome {
    /// The dialog stays open.
    Open,
    /// Closed, nothing given.
    Cancelled,
    /// Closed, with its answer to write in the field.
    Chosen(Answer),
}

/// The choice dialog open.
#[derive(Debug)]
pub(crate) struct ChooserState {
    pub(crate) opener: Opener,
    pub(crate) chooser: ChooserId,
    source: ObjectId,
    expanded: HashSet<RowPath>,
    /// The row selected, and whether it can be chosen.
    selected: Option<(RowPath, bool)>,
    /// The visible rows, depth first.
    rows: Vec<ChoiceRow>,
    /// The number of this opening, different for each: the interface scrolls to the row
    /// selected the first time it draws an opening.
    opening: u64,
    /// The filter of the rows that can be chosen, if the field gives one.
    filter: Option<PathFilter>,
    /// The object of the field (see [`TreeField::from`]).
    from: ObjectId,
}

impl ChooserState {
    /// The dialog of `opener` for its field `field`: the source
    /// unfolded, then the current value unfolded and selected, if it is found.
    pub(crate) fn open(walker: &Walker<'_>, opener: Opener, field: TreeField) -> ChooserState {
        let mut state = ChooserState {
            opener,
            chooser: field.chooser,
            source: field.source,
            expanded: HashSet::from([vec![field.source]]),
            selected: None,
            rows: Vec::new(),
            opening: crate::form::next_number(),
            filter: field.filter,
            from: field.from,
        };
        state.find_current(walker, &field.current);
        state.compute_rows(walker);
        state
    }

    /// Unfolds the rows of the current value, and selects its last one if all are found: each
    /// segment of a path (see [`Walker::find_path`]); for an identifier, the first row that has it
    /// (see [`Walker::rows_named`]); for a target, its containers from the source down, each a
    /// child of the row before it.
    fn find_current(&mut self, walker: &Walker<'_>, current: &CurrentValue) {
        // The objects found below the source, one per row, as long as each is found.
        let mut found: Vec<ObjectId> = Vec::new();
        let complete = match current {
            CurrentValue::Text(name) if walker.chooser.result == ChooserResult::Identifier => {
                let Some(path) = walker.rows_named(self.source, name, 1).pop() else {
                    return;
                };
                found.extend(&path[1..]);
                true
            }
            CurrentValue::Text(text) => {
                let Some(names) = path_segments(walker.chooser.result, text) else {
                    return;
                };
                found = walker.find_path(self.source, &names);
                found.len() == names.len()
            }
            CurrentValue::Target(Some(target)) => {
                // The containers of the target up to the source, then down again.
                let chain: Vec<ObjectId> = crate::tree::ancestors(walker.store, *target).collect();
                let Some(at) = chain.iter().position(|&obj| obj == self.source) else {
                    return;
                };
                chain[..at].iter().rev().all(|&obj| {
                    let parent = found.last().copied().unwrap_or(self.source);
                    let child = walker.children(parent).contains(&obj);
                    if child {
                        found.push(obj);
                    }
                    child
                })
            }
            CurrentValue::Target(None) => return,
        };
        if !complete {
            self.unfold_found(&found);
            return;
        }
        // The source itself, already unfolded, for the path of data `/`.
        self.unfold_found(found.split_last().map_or(&[], |(_, above)| above));
        let path: RowPath = std::iter::once(self.source).chain(found).collect();
        let selectable = self.selectable(walker, &path);
        self.selected = Some((path, selectable));
    }

    /// Unfolds the rows of `objects`, found below the source one after the other.
    fn unfold_found(&mut self, objects: &[ObjectId]) {
        let mut path = vec![self.source];
        for &obj in objects {
            path.push(obj);
            self.expanded.insert(path.clone());
        }
    }

    /// The visible rows: a walk, depth first, of the rows unfolded only, with an explicit stack
    /// as for a tree view. The children of a folded row are only looked for up to the first.
    fn compute_rows(&mut self, walker: &Walker<'_>) {
        let mut rows = Vec::new();
        let mut stack: Vec<RowPath> = vec![vec![self.source]];
        while let Some(path) = stack.pop() {
            let obj = *path.last().expect("a path has its source");
            let (expandable, expanded) = if self.expanded.contains(&path) {
                let children = walker.children(obj);
                // Pushed in reverse, so that the first child is the next one taken.
                stack.extend(children.iter().rev().map(|&child| {
                    let mut child_path = path.clone();
                    child_path.push(child);
                    child_path
                }));
                (!children.is_empty(), !children.is_empty())
            } else {
                (walker.has_children(obj), false)
            };
            rows.push(ChoiceRow {
                selectable: self.selectable(walker, &path),
                expandable,
                expanded,
                path,
            });
        }
        self.rows = rows;
    }

    /// `true` if the row of `path` can be chosen: by the chooser, by the filter of the field,
    /// if it has one, and, in an answer `Objects`, if the object of the field may designate its
    /// object (a path goes through the references, and is not filtered so).
    fn selectable(&self, walker: &Walker<'_>, path: &[ObjectId]) -> bool {
        let obj = *path.last().expect("a path has its source");
        walker.selectable(path)
            && self.filter.as_ref().is_none_or(|filter| {
                filter.accepts(&row_text(ChooserResult::Path, walker.store, path))
            })
            && (walker.chooser.result != ChooserResult::Objects
                || walker.validation.visible(walker.store, self.from, obj))
    }

    /// Applies an intent of the dialog.
    pub(crate) fn apply(&mut self, intent: ChooserIntent, walker: &Walker<'_>) -> Outcome {
        match intent {
            ChooserIntent::Toggle { row } => self.toggle(row, walker),
            ChooserIntent::Click { row } => self.select(row),
            ChooserIntent::DoubleClick { row } => {
                self.select(row);
                if self.can_choose() {
                    return self.answer(walker.store, walker.chooser);
                }
                self.toggle(row, walker);
            }
            ChooserIntent::Choose => {
                if self.can_choose() {
                    return self.answer(walker.store, walker.chooser);
                }
            }
            ChooserIntent::Cancel => return Outcome::Cancelled,
        }
        Outcome::Open
    }

    fn toggle(&mut self, row: usize, walker: &Walker<'_>) {
        let Some(row) = self.rows.get(row).filter(|r| r.expandable) else {
            return;
        };
        let (path, selectable) = (row.path.clone(), row.selectable);
        if self.expanded.remove(&path) {
            // A row selected below the folded one is hidden: the selection moves to it, as in a
            // tree view, and « Choisir » follows.
            if self.selected.as_ref().is_some_and(|(selected, _)| {
                selected.len() > path.len() && selected.starts_with(&path)
            }) {
                self.selected = Some((path, selectable));
            }
        } else {
            self.expanded.insert(path);
        }
        self.compute_rows(walker);
    }

    fn select(&mut self, row: usize) {
        if let Some(row) = self.rows.get(row) {
            self.selected = Some((row.path.clone(), row.selectable));
        }
    }

    /// `true` if the row selected can be chosen: « Choisir » is active.
    fn can_choose(&self) -> bool {
        self.selected
            .as_ref()
            .is_some_and(|(_, selectable)| *selectable)
    }

    /// The answer of the row selected: the text of its path, or its object.
    fn answer(&self, store: &Store, chooser: &CheckedChooser) -> Outcome {
        let Some((path, _)) = &self.selected else {
            return Outcome::Open;
        };
        let answer = match chooser.result {
            ChooserResult::Objects => Answer::Object(*path.last().expect("a path")),
            result => Answer::Path(row_text(result, store, path)),
        };
        Outcome::Chosen(answer)
    }

    /// The dialog as the user interface reads it, with the title `title`.
    pub(crate) fn read<'a>(
        &'a self,
        title: &'a str,
        tree: &'a ChooserTree,
        images: Images<'a>,
        texts: &'a crate::UiTexts,
    ) -> ChooserRef<'a> {
        ChooserRef {
            state: self,
            title,
            names: &tree.names,
            texts,
            images,
        }
    }
}

/// The choice dialog, as the user interface reads it: its title, its rows, its buttons, and
/// the intents of its interactions.
#[derive(Clone, Copy)]
pub struct ChooserRef<'a> {
    state: &'a ChooserState,
    title: &'a str,
    names: &'a ObjectNames,
    texts: &'a crate::UiTexts,
    /// The images of the objects, and the application: its document, and the names of the files
    /// of the models imported.
    images: Images<'a>,
}

impl<'a> ChooserRef<'a> {
    /// The title: the label of the field.
    pub fn title(&self) -> &'a str {
        self.title
    }

    /// The number of rows shown.
    pub fn row_count(&self) -> usize {
        self.state.rows.len()
    }

    /// The row `row` as the interface draws it, its label and icon computed now; `None` past
    /// the last row.
    pub fn node(&self, row: usize) -> Option<NodeView> {
        let r = self.state.rows.get(row)?;
        let obj = *r.path.last()?;
        let context = self.images.context;
        let store = context.document().store();
        Some(NodeView {
            depth: u32::try_from(r.path.len() - 1).unwrap_or(u32::MAX),
            expandable: r.expandable,
            expanded: r.expanded,
            icon: self.names.icons.icon(store, obj, Some(self.images)),
            marked: None,
            label: crate::tree::with_entry_name(
                self.names.labels.label(store, obj),
                context.imported_entry_name(obj),
            ),
            selected: self
                .state
                .selected
                .as_ref()
                .is_some_and(|(path, _)| *path == r.path),
        })
    }

    /// The number of this opening of the dialog, different for each: the first time the
    /// interface draws it, it scrolls to [`ChooserRef::selected_row`].
    pub fn opening(&self) -> u64 {
        self.state.opening
    }

    /// The row selected; `None` without selection.
    pub fn selected_row(&self) -> Option<usize> {
        let (path, _) = self.state.selected.as_ref()?;
        self.state.rows.iter().position(|r| r.path == *path)
    }

    /// `true` if the row `row` can be chosen.
    pub fn selectable(&self, row: usize) -> bool {
        self.state.rows.get(row).is_some_and(|r| r.selectable)
    }

    /// `true` if « Choisir » is active: the row selected can be chosen.
    pub fn can_choose(&self) -> bool {
        self.state.can_choose()
    }

    /// The texts of the buttons « Choisir » and « Annuler », and the names of the triangle of
    /// a row.
    pub fn choose_text(&self) -> &'a str {
        &self.texts.chooser_choose
    }

    pub fn cancel_text(&self) -> &'a str {
        &self.texts.chooser_cancel
    }

    /// The intent of `intent` of the dialog.
    pub fn intent(&self, intent: ChooserIntent) -> Intent {
        Intent::Chooser(intent)
    }
}

#[cfg(test)]
pub(crate) mod tests;
