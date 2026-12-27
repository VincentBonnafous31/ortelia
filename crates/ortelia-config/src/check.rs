//! The check of `app.json` against its model: the languages, the class of the root, the target
//! of each source and the conflicts between sources, the presentations, the splits and views of
//! the window, and the labels. Every error is reported, not only the first one.

use std::borrow::Cow;
use std::collections::{HashMap, HashSet};

use ortelia_model::builder::{DataPath, PathSegment};
use ortelia_model::condition::CheckedCondition;
use ortelia_model::fragment::Shape;
use ortelia_model::metamodel::builtin::problems_model;
use ortelia_model::metamodel::{AttrType, BuiltinModel, ClassId, Model, NameError, RefId};
use ortelia_model::validation::Feature;

use crate::app::{
    ActionDef, Align, AppFile, ChannelDef, ChooserDef, ColumnDef, ConfigError, ConfigWarning,
    Content, DEFAULT_EXPAND_LEVELS, DeclarationKind, Direction, LabelDef, MAX_COLUMN_WIDTH,
    MAX_EXPAND_LEVELS, MAX_WINDOW_SIZE, MIN_COLUMN_WIDTH, MIN_WINDOW_SIZE, MenuEntryDef,
    ModelImportsSourceDef, Need, PresentationDef, SortOrder, SourceActionDef, SourceDef,
    SourceFormat, SplitDef, TabStackDef, TableDef, TableWidget, TreeChildDef, ViewDef, Widget,
    WindowDef,
};
use crate::chooser::{CheckedChooser, ChooserId, Choosers, check_choosers};
use crate::creator::{CheckedCreator, CreatorId, check_creators};
use crate::declared::Declared;
use crate::features::{CheckedFeature, check_features};
use crate::form::{
    CheckedGrid, ContentRefusal, FieldWidget, FillFault, ShownColumnFault, TableField,
    ToolbarFault, check_form, content_in_rows, deduced_form, fields, form_label_keys, has_column,
    set_table_toolbars, shows, table_fields,
};
use crate::icon::{
    CheckedColumnIcon, CheckedIconSection, ColumnIconDef, IconDef, IconTable, check_condition_at,
};
use crate::image_chooser::{CheckedImageChooser, ImageChooserId};
use crate::labels::{Labels, check_labels};
use crate::location::{Errors, Located, Warnings};
use crate::pattern::DatePattern;
use crate::sets::{self, CheckedSet, SetId, SetNames};
use crate::shortcut::{DESIGN_SHORTCUT, SAVE_SHORTCUT, Shortcut};
use crate::shown::{Shown, resolve_shown};
use crate::template::{CheckedTemplate, check_template};

/// An application checked against its model, with names resolved to model identifiers.
#[derive(Debug, Clone, PartialEq)]
pub struct CheckedApp {
    pub id: String,
    pub name: String,
    /// The languages, the current one first.
    pub languages: Vec<String>,
    pub labels: Labels,
    /// The icons, in the order of `icons.items`; an [`IconId`](crate::IconId) is an index here.
    pub icons: Vec<IconDef>,
    /// The class of the root object; `None` without model, or for a model without root: the
    /// application has no data, no source, and no view that shows data.
    pub root: Option<ClassId>,
    /// The sources read from a file, in the order of `app.json`: an action or the session state
    /// designates one by its index here.
    pub sources: Vec<CheckedSource>,
    /// The sources of the imported models, in the order of `app.json`.
    pub model_imports: Vec<CheckedModelImports>,
    /// The sets of presentations, indexed by [`SetId`]: the default set first, then the named
    /// sets in the order of `presentationSets`.
    pub sets: Vec<CheckedSet>,
    /// The choosers that show a tree, in the order of `choosers`; a [`ChooserId`] is an index
    /// here.
    pub choosers: Vec<CheckedChooser>,
    /// The choosers that show images, in the order of `choosers`; an [`ImageChooserId`] is an
    /// index here.
    pub image_choosers: Vec<CheckedImageChooser>,
    /// The creators, in the order of `creators`; a [`CreatorId`] is an index here.
    pub creators: Vec<CheckedCreator>,
    pub window: CheckedWindow,
    /// The routes of the events: for each channel, the widgets that send on it and those that
    /// receive it. In the order of `channels`.
    pub channels: Vec<CheckedChannel>,
    /// The actions, in the order of `actions`; the views cite them by their index.
    pub actions: Vec<CheckedAction>,
    /// What is odd but does not prevent the opening, in the order found.
    pub warnings: Vec<Located<ConfigWarning>>,
}

/// A source checked against the model.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckedSource {
    pub id: String,
    pub format: SourceFormat,
    /// The file opened at the start, relative to the folder of `app.json`; `None` for a source
    /// that starts empty.
    pub file: Option<String>,
    /// The key of its label; `None` to name it by its identifier.
    pub label: Option<String>,
    pub target: TargetPath,
    /// `true` for a source that is never written, and whose objects cannot be modified.
    pub read_only: bool,
}

/// A source of the imported models checked against the model.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckedModelImports {
    pub id: String,
    /// The index, in [`CheckedApp::sources`], of the source whose model's imports it follows.
    pub of: usize,
    /// The key of its label; `None` to name it by its identifier.
    pub label: Option<String>,
    /// A containment list of models.
    pub target: TargetPath,
}

/// The branch a source fills, as a static path in the model: the containment references from
/// the root (all single but the last), and the shape of the branch. `/` has no reference, and the
/// shape of the root.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TargetPath {
    pub refs: Vec<RefId>,
    pub shape: Shape,
}

impl TargetPath {
    /// The path of the branch in the data, which starts the path of the errors of its file:
    /// the names of its references.
    pub fn data_path(&self, model: &Model) -> DataPath {
        DataPath(
            self.refs
                .iter()
                .map(|&r| PathSegment::Name(model.reference(r).name().to_owned()))
                .collect(),
        )
    }

    /// `true` if this branch is `other`, or contains it: the references of this path start
    /// the references of the other one. A `RefId` names its declaring class, so two references
    /// with the same name in two classes are told apart.
    fn contains(&self, other: &TargetPath) -> bool {
        other.refs.starts_with(&self.refs)
    }
}

/// An action, checked against the model.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckedAction {
    pub id: String,
    /// The key of its label; `None` for an action of the window without one, shown by a text
    /// of Ortelia.
    pub label: Option<String>,
    pub kind: CheckedActionKind,
    pub shortcut: Option<Shortcut>,
}

/// What an action does, with its names resolved.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckedActionKind {
    /// Creates an object of `class`, concrete, in the containment reference `reference` of an
    /// object of `owner` or of a subclass.
    Create {
        owner: ClassId,
        reference: RefId,
        class: ClassId,
    },
    /// Deletes the selected objects, all of `class` or of a subclass if given.
    Delete { class: Option<ClassId> },
    /// Acts on a source: the index of the source in `sources` if the action names it, else
    /// `None` for the source of the selection of the widget that proposes it.
    Source { op: SourceOp, source: Option<usize> },
    /// Saves the modified sources.
    SaveAll,
    /// Asks to close the window.
    Quit,
    /// Enters the design mode, or leaves it.
    ToggleDesign,
    /// Asks to bring the labels in line with the model edited.
    SyncLabels,
}

/// What an action on a source does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceOp {
    /// `NewSource`: empties its branch.
    New,
    /// `OpenSource`: reads a file chosen in a dialog.
    Open,
    /// `ReloadSource`: reads its location again.
    Reload,
    /// `SaveSource`: writes it to its location.
    Save,
    /// `SaveSourceAs`: writes it to a file chosen in a dialog.
    SaveAs,
}

impl CheckedActionKind {
    /// `true` for an action that acts on the selection of the widget that proposes it (a
    /// creation, a deletion, an action on the source of the selection): it cannot be in the
    /// menu bar. The actions of the window need no widget: saving all, quitting, and an action
    /// on a source that it names.
    pub fn needs_widget(&self) -> bool {
        match self {
            CheckedActionKind::Create { .. } | CheckedActionKind::Delete { .. } => true,
            CheckedActionKind::Source { source, .. } => source.is_none(),
            CheckedActionKind::SaveAll
            | CheckedActionKind::Quit
            | CheckedActionKind::ToggleDesign
            | CheckedActionKind::SyncLabels => false,
        }
    }
}

/// An entry of a menu, checked: the action of an entry is its index in `CheckedApp::actions`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CheckedMenuEntry {
    /// The entry of an action.
    Item(usize),
    /// A menu, with the key of its label and its entries (at least one).
    Menu {
        label: String,
        entries: Vec<CheckedMenuEntry>,
    },
    Separator,
    /// One entry per language; always in a menu.
    Languages,
}

impl CheckedMenuEntry {
    /// The actions of `entries`, submenus included, depth first, in their order: an action cited
    /// in two lists appears twice.
    pub fn actions(entries: &[CheckedMenuEntry]) -> Vec<usize> {
        let mut actions = Vec::new();
        collect_actions(entries, &mut actions);
        actions
    }
}

fn collect_actions(entries: &[CheckedMenuEntry], actions: &mut Vec<usize>) {
    for entry in entries {
        match entry {
            CheckedMenuEntry::Item(index) => actions.push(*index),
            CheckedMenuEntry::Menu { entries, .. } => collect_actions(entries, actions),
            CheckedMenuEntry::Separator | CheckedMenuEntry::Languages => {}
        }
    }
}

/// A channel, checked: the widgets that send on it and those that receive it. A widget is named
/// by the identifier of its view: only the widget of a view sends or receives, and a view has
/// one widget.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckedChannel {
    pub id: String,
    /// The views whose widget sends on the channel, in the order of the window (depth first).
    pub senders: Vec<String>,
    /// The views whose widget receives the channel, in the order of the window.
    pub receivers: Vec<String>,
}

/// The presentation of a class, checked. A section it does not declare (`None`) is inherited
/// from the nearest super class that declares it, or else deduced from the model: see
/// [`CheckedApp::table_of`] and the other lookups.
// `PartialEq` without `Eq`: the weights of the columns of a form are `f32`.
#[derive(Debug, Clone, PartialEq)]
pub struct CheckedPresentation {
    /// How an object is named; deduced: by the label of its class.
    pub label: Option<CheckedLabel>,
    /// The children in a tree, in their order; deduced: all the containment references of the
    /// class, in the order of the model.
    pub tree: Option<Vec<CheckedTreeChild>>,
    /// Deduced: the columns are the attributes of the class.
    pub table: Option<CheckedTable>,
    /// The grid of the form, every default resolved; deduced: one field per attribute.
    pub form: Option<CheckedGrid>,
    /// The descriptions of attributes, each attribute once; an attribute described by no
    /// class can be edited, and all its values are formatted. A few entries: a linear search.
    pub features: Vec<CheckedFeature>,
    /// The icon of an object; deduced: no icon.
    pub icon: Option<CheckedIconSection>,
}

/// A child of a tree, checked: the objects reached by a path of references.
#[derive(Debug, Clone, PartialEq)]
pub struct CheckedTreeChild {
    /// The references of the path, from the class of the presentation: all single but the last.
    /// A single containment reference in a tree of the window.
    pub links: Vec<RefId>,
    /// `true`: the objects reached are not shown, their own children take their place.
    pub inline: bool,
    /// The condition under which the child is followed, evaluated on the object of the node.
    pub when: Option<CheckedCondition>,
}

impl CheckedTreeChild {
    /// `true` for a single containment reference without option, the only child that a tree of
    /// nodes accepts: that of the window, or that of a content.
    fn is_contained(&self, model: &Model) -> bool {
        let contained = matches!(self.links[..], [link] if model.reference(link).is_containment());
        contained && !self.inline && self.when.is_none()
    }
}

/// The label of the objects of a class, checked: a sum type, like a sealed class with two
/// subclasses in Java or a `std::variant` in C++, which a `match` must handle entirely.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CheckedLabel {
    /// The value of an attribute of the class, not a boolean, or the identifiers of the targets
    /// of a non-containment reference.
    Value(Shown),
    /// A template, in each language.
    Template(CheckedTemplate),
}

/// The table of a presentation, checked.
#[derive(Debug, Clone, PartialEq)]
pub struct CheckedTable {
    /// At least one column, each attribute once.
    pub columns: Vec<CheckedColumn>,
    /// The initial sort: columns of the table, each once.
    pub sort: Vec<(Shown, SortOrder)>,
}

/// A column of a table, checked.
#[derive(Debug, Clone, PartialEq)]
pub struct CheckedColumn {
    pub shown: Shown,
    /// In points; `None`: the width of its type.
    pub width: Option<u32>,
    /// `None`: the alignment of its type.
    pub align: Option<Align>,
    /// Only for a date or a date-time.
    pub format: Option<DatePattern>,
    pub icon: Option<CheckedColumnIcon>,
    /// `true`: its cells show their icon only. It has one.
    pub hide_value: bool,
}

/// The main window, checked.
// `PartialEq` without `Eq`: the weights of the splits are `f64`.
#[derive(Debug, Clone, PartialEq)]
pub struct CheckedWindow {
    /// The key of the label of the title; `None`: the title is the name of the application.
    pub title: Option<String>,
    /// In points.
    pub width: Option<u32>,
    pub height: Option<u32>,
    /// The menus of the menu bar; `None`: the default menu bar.
    pub menu: Option<Vec<CheckedMenuEntry>>,
    /// `None`: an empty window.
    pub content: Option<CheckedContent>,
}

/// The content of the window, checked: a tree of splits and tab stacks whose leaves are views.
#[derive(Debug, Clone, PartialEq)]
pub enum CheckedContent {
    Split(CheckedSplit),
    TabStack(CheckedTabStack),
    View(CheckedView),
}

/// A split, checked.
#[derive(Debug, Clone, PartialEq)]
pub struct CheckedSplit {
    pub id: String,
    pub direction: Direction,
    /// One per child, finite and strictly positive; 1 each when `app.json` gives none.
    pub weights: Vec<f64>,
    /// At least two.
    pub children: Vec<CheckedContent>,
}

/// A tab stack, checked.
#[derive(Debug, Clone, PartialEq)]
pub struct CheckedTabStack {
    pub id: String,
    /// One per child.
    pub titles: Vec<CheckedTitle>,
    /// At least two.
    pub children: Vec<CheckedContent>,
}

/// The title of a tab.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CheckedTitle {
    /// The key of its label.
    Label(String),
    /// The identifier of a view, shown as it is.
    View(String),
}

impl CheckedTitle {
    /// The title that `content` declares; else the identifier of a view, or the title of the
    /// first child of a container.
    fn of(content: &Content) -> CheckedTitle {
        match (content.title(), content.children().first()) {
            (Some(key), _) => CheckedTitle::Label(key.to_owned()),
            (None, Some(first)) => CheckedTitle::of(first),
            (None, None) => CheckedTitle::View(content.id().to_owned()),
        }
    }
}

/// A view, checked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CheckedView {
    Table(CheckedTableView),
    Empty {
        id: String,
    },
    /// A view that shows one object of `class`, or of a subclass, in the form of the class;
    /// without `class`, one object of any class, in the form of its class.
    Form {
        id: String,
        class: Option<ClassId>,
        /// `true` if the form has a banner: the icon and the label of the object shown.
        banner: bool,
        /// The set of presentations of its forms, descriptions, banner and lists.
        set: SetId,
    },
    Tree(CheckedTreeView),
}

/// A view that shows the tree of the objects from a start object.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckedTreeView {
    pub id: String,
    /// The single containment references from the root to the start object; empty for the
    /// root.
    pub data: Vec<RefId>,
    /// The class of the start object: the type of the last reference, or the class of the root.
    pub class: ClassId,
    /// The number of levels unfolded when the application opens, 0 to 10.
    pub expand_levels: u32,
    /// The initial state of its button "Follow selection"; `None`: the tree has no such
    /// button (no `followSelection`).
    pub follow_selection: Option<bool>,
    /// The entries of its context menu.
    pub context_menu: Vec<CheckedMenuEntry>,
    /// The set of presentations of its children, labels and icons.
    pub set: SetId,
}

/// The document that a table shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TableDocument {
    /// The document of the application.
    App,
    /// The document of the problems, `ortelia:problems`, computed by Ortelia: its model is
    /// [`problems_model`](ortelia_model::metamodel::builtin::problems_model).
    Problems,
}

/// A view that shows the objects of a list in a table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckedTableView {
    pub id: String,
    /// The document shown, whose model `data` and `class` are read in.
    pub document: TableDocument,
    /// The containment references from the root of its document, all single but the last, a
    /// list.
    pub data: Vec<RefId>,
    /// The class shown: the type of the list, in the model of its document.
    pub class: ClassId,
    /// The entries of its toolbar.
    pub toolbar: Vec<CheckedMenuEntry>,
    /// The entries of its context menu.
    pub context_menu: Vec<CheckedMenuEntry>,
    /// The set of presentations of its columns and of the texts of its values.
    pub set: SetId,
}

impl CheckedWindow {
    /// The views of the window, depth first, in the order of `app.json`.
    pub fn views(&self) -> Vec<&CheckedView> {
        let mut views = Vec::new();
        if let Some(content) = &self.content {
            content.collect_views(&mut views);
        }
        views
    }

    /// The table views of the window, depth first, in the order of `app.json`.
    pub fn table_views(&self) -> Vec<&CheckedTableView> {
        self.views()
            .into_iter()
            .filter_map(|view| match view {
                CheckedView::Table(table) => Some(table),
                CheckedView::Empty { .. } | CheckedView::Form { .. } | CheckedView::Tree(_) => None,
            })
            .collect()
    }

    /// The tree views of the window, depth first, in the order of `app.json`.
    pub fn tree_views(&self) -> Vec<&CheckedTreeView> {
        self.views()
            .into_iter()
            .filter_map(|view| match view {
                CheckedView::Tree(tree) => Some(tree),
                CheckedView::Table(_) | CheckedView::Empty { .. } | CheckedView::Form { .. } => {
                    None
                }
            })
            .collect()
    }
}

impl CheckedContent {
    fn collect_views<'a>(&'a self, views: &mut Vec<&'a CheckedView>) {
        let children = match self {
            CheckedContent::View(view) => return views.push(view),
            CheckedContent::Split(split) => &split.children,
            CheckedContent::TabStack(stack) => &stack.children,
        };
        for child in children {
            child.collect_views(views);
        }
    }
}

impl CheckedView {
    pub fn id(&self) -> &str {
        match self {
            CheckedView::Table(table) => &table.id,
            CheckedView::Tree(tree) => &tree.id,
            CheckedView::Empty { id } | CheckedView::Form { id, .. } => id,
        }
    }
}

/// Each section of a presentation (the label, the table, the form, the tree, the icon) is
/// inherited on its own: for a class, it is the section declared by the nearest class that
/// declares it, the class itself then its ancestors, nearest first. A presentation that does not
/// declare a section does not hide that of a class higher up. Each lookup is made in a set of
/// presentations (design D132): in the set first, then in its parent, up to the default set.
impl CheckedApp {
    /// The presentations of the default set, by class.
    pub fn presentations(&self) -> &HashMap<ClassId, CheckedPresentation> {
        &self.sets[SetId::DEFAULT.index()].presentations
    }

    /// The set of presentations named `name`; `None` if no set has that name.
    pub fn set_id(&self, name: &str) -> Option<SetId> {
        self.sets
            .iter()
            .position(|set| set.name.as_deref() == Some(name))
            .map(SetId::of_index)
    }

    /// The sets of presentations, the default set first.
    pub fn set_ids(&self) -> impl Iterator<Item = SetId> + use<> {
        (0..self.sets.len()).map(SetId::of_index)
    }

    /// The set of presentations `set`.
    pub fn set(&self, set: SetId) -> &CheckedSet {
        &self.sets[set.index()]
    }

    /// The creator `creator`.
    pub fn creator(&self, creator: CreatorId) -> &CheckedCreator {
        &self.creators[creator.index()]
    }

    /// The tree chooser `chooser`.
    pub fn chooser(&self, chooser: ChooserId) -> &CheckedChooser {
        &self.choosers[chooser.index()]
    }

    /// The image chooser `chooser`.
    pub fn image_chooser(&self, chooser: ImageChooserId) -> &CheckedImageChooser {
        &self.image_choosers[chooser.index()]
    }

    /// The label of the objects of `class`; `None`: the label of their class.
    pub fn label_of(&self, model: &Model, set: SetId, class: ClassId) -> Option<&CheckedLabel> {
        nearest_section(&self.sets, model, set, class, |p| p.label.as_ref())
    }

    /// The table of `class`; `None`: its columns are deduced from the model.
    pub fn table_of(&self, model: &Model, set: SetId, class: ClassId) -> Option<&CheckedTable> {
        nearest_section(&self.sets, model, set, class, |p| p.table.as_ref())
    }

    /// The form of `class`; `None`: it is deduced from the model.
    pub fn form_of(&self, model: &Model, set: SetId, class: ClassId) -> Option<&CheckedGrid> {
        nearest_section(&self.sets, model, set, class, |p| p.form.as_ref())
    }

    /// The child references of an object of `class` in a tree of the window, in their order:
    /// those of the nearest class that declares its tree, else all the containment references
    /// of `class`. The check of the trees of the window gives each child a single link.
    pub fn tree_children(&self, model: &Model, set: SetId, class: ClassId) -> Vec<RefId> {
        tree_children(&self.sets, model, set, class)
    }

    /// The children of an object of `class` in a tree, as declared by the nearest class that
    /// declares its tree, with their paths and their options; `None`: no class declares it, the
    /// children are all the containment references of `class`.
    pub fn tree_section(
        &self,
        model: &Model,
        set: SetId,
        class: ClassId,
    ) -> Option<&Vec<CheckedTreeChild>> {
        nearest_section(&self.sets, model, set, class, |p| p.tree.as_ref())
    }

    /// The icon of the objects of `class`; `None`: they have no icon.
    pub fn icon_of(
        &self,
        model: &Model,
        set: SetId,
        class: ClassId,
    ) -> Option<&CheckedIconSection> {
        nearest_section(&self.sets, model, set, class, |p| p.icon.as_ref())
    }

    /// The description of the property `feature` for the objects of `class`: the entry of the
    /// nearest class that describes it, `class` itself then its ancestors, taken as a whole.
    /// `None`: an attribute can be edited, all its values are formatted, and no field has a
    /// chooser.
    pub fn feature_of(
        &self,
        model: &Model,
        set: SetId,
        class: ClassId,
        feature: Feature,
    ) -> Option<&CheckedFeature> {
        nearest_section(&self.sets, model, set, class, |p| {
            p.features.iter().find(|f| f.feature == feature)
        })
    }
}

/// The section of the nearest class that declares it, `class` itself then its ancestors,
/// nearest first, in the set `set`, then in its parent, up to the default set: the set comes
/// before the class. `section` picks the section in a presentation: a closure, the equivalent
/// of a `Function<CheckedPresentation, Optional<T>>` in Java. The lifetime `'a` says that the
/// section returned is borrowed from `sets`, like a C++ reference that must not outlive its
/// object.
fn nearest_section<'a, T>(
    sets: &'a [CheckedSet],
    model: &Model,
    set: SetId,
    class: ClassId,
    section: impl Fn(&'a CheckedPresentation) -> Option<&'a T>,
) -> Option<&'a T> {
    sets::chain(sets, set).find_map(|set| {
        std::iter::once(class)
            .chain(model.class(class).ancestors())
            .find_map(|c| set.presentations.get(&c).and_then(&section))
    })
}

/// The child references of an object of `class` in a tree: the last link of each child that
/// the nearest `tree` declares (see [`nearest_section`]), or else all its containment
/// references, inherited ones first. Shared by the check of the actions of a tree and by the
/// tree of the presentation layer.
fn tree_children(sets: &[CheckedSet], model: &Model, set: SetId, class: ClassId) -> Vec<RefId> {
    match nearest_section(sets, model, set, class, |p| p.tree.as_ref()) {
        Some(children) => children
            .iter()
            .filter_map(|c| c.links.last().copied())
            .collect(),
        None => model
            .class(class)
            .references()
            .iter()
            .filter(|r| r.is_containment())
            .map(|r| r.id())
            .collect(),
    }
}

impl AppFile {
    /// The presentations of each set, the default set first, then the named sets in the order
    /// of `presentationSets`: indexed like the [`SetId`]s.
    fn set_presentations(&self) -> Vec<&[PresentationDef]> {
        std::iter::once(&self.presentations.items[..])
            .chain(self.presentation_sets.iter().map(|s| &s.presentations[..]))
            .collect()
    }

    /// An error for each declaration that needs `absent`, the model or the root, which
    /// `app.json` does not declare.
    fn needing(&self, absent: Need, errors: &mut Errors<'_>) {
        // `at`: the place of the declaration; `set`: the named set of a presentation.
        let mut add = |at: &str, need: Need, set: Option<&str>, kind, name: &str| {
            if need < absent {
                return;
            }
            let name = name.to_owned();
            let error = match absent {
                Need::Root => ConfigError::NoRoot { kind, name },
                Need::Model | Need::Nothing => ConfigError::NoModel { kind, name },
            };
            errors.at(at).push_here(in_set(set, error));
        };
        for (i, source) in self.sources.iter().enumerate() {
            let at = format!("sources[{i}]");
            add(&at, Need::Root, None, DeclarationKind::Source, source.id());
        }
        for (i, chooser) in self.choosers.iter().enumerate() {
            let from_root = match chooser {
                // `.`, `..` and the origins start from the object of the field.
                ChooserDef::TreeChooser(tree) => {
                    (tree.source.as_deref()).is_some_and(|s| s.starts_with('/'))
                }
                ChooserDef::ImageChooser(_) => true,
            };
            let need = if from_root { Need::Root } else { Need::Model };
            let at = format!("choosers[{i}]");
            add(&at, need, None, DeclarationKind::Chooser, chooser.id());
        }
        for (i, creator) in self.creators.iter().enumerate() {
            let at = format!("creators[{i}]");
            add(&at, Need::Root, None, DeclarationKind::Creator, &creator.id);
        }
        let names = self.presentation_sets.iter().map(|s| Some(s.name.as_str()));
        let names = std::iter::once(None).chain(names);
        for (index, (set, defs)) in names.zip(self.set_presentations()).enumerate() {
            for (i, def) in defs.iter().enumerate() {
                let at = presentation_place(index, i);
                add(
                    &at,
                    Need::Model,
                    set,
                    DeclarationKind::Presentation,
                    &def.class,
                );
            }
        }
        for (i, action) in self.actions.items.iter().enumerate() {
            let at = format!("actions.items[{i}]");
            add(
                &at,
                action.need(),
                None,
                DeclarationKind::Action,
                action.id(),
            );
        }
        for (at, view) in self.views() {
            let need = view.widget.need();
            add(&at, need, None, DeclarationKind::View, &view.id);
        }
    }

    /// The views of the window with their places, depth first, in the order of `app.json`.
    fn views(&self) -> Vec<(String, &ViewDef)> {
        let mut views = Vec::new();
        if let Some(content) = &self.window.content {
            collect_views("window.content".to_owned(), content, &mut views);
        }
        views
    }

    /// Checks the application against its model, an empty one if it declares none: the root must
    /// be a concrete class, each target a branch of the model, and each source must fill its own
    /// branch; the view, the presentations and the labels must name what the model has. Gives
    /// all the errors found, in the order of the file.
    pub fn check(&self, model: &Model) -> Result<CheckedApp, Vec<ConfigError>> {
        self.check_located(model)
            .map_err(|errors| errors.into_iter().map(|error| error.what).collect())
    }

    /// [`AppFile::check`], with the place of each error in the file.
    pub fn check_located(&self, model: &Model) -> Result<CheckedApp, Vec<Located<ConfigError>>> {
        let mut found = Vec::new();
        let mut warned = Vec::new();
        let errors = &mut Errors::new(&mut found);
        let warnings = &mut Warnings::new(&mut warned);
        match &self.model {
            None => self.needing(Need::Model, errors),
            Some(section) if section.root.is_none() => self.needing(Need::Root, errors),
            Some(_) => {}
        }
        // Without model, these errors alone: every class they name would give another one, which
        // would not tell the cause.
        if self.model.is_none() && errors.len() > 0 {
            return Err(found);
        }
        let languages: Vec<String> = (self.labels.languages.iter())
            .map(|l| l.code.clone())
            .collect();
        check_languages(&languages, errors);
        let set_defs = self.set_presentations();
        // The keys of the texts cited: by the forms of every set, by the titles of the window and
        // of its tabs, by the actions, the sources, the creators and the menus, by the templates, by the values described, and
        // by the messages of the constraints of the model.
        let mut cited: HashSet<&str> = set_defs
            .iter()
            .flat_map(|defs| form_label_keys(defs))
            .collect();
        cited.extend(self.window.title.as_deref());
        if let Some(content) = &self.window.content {
            tab_titles(content, &mut cited);
        }
        cited.extend(self.actions.items.iter().filter_map(ActionDef::label));
        cited.extend(self.sources.iter().filter_map(SourceDef::label));
        cited.extend(self.creators.iter().map(|c| c.label.as_str()));
        // The labels of the menus: of the menu bar, and of the toolbars and context menus.
        cited.extend(MenuEntryDef::label_keys(&self.window.menu));
        for (_, view) in self.views() {
            cited.extend(MenuEntryDef::label_keys(view.widget.toolbar()));
            cited.extend(MenuEntryDef::label_keys(view.widget.context_menu()));
        }
        let all_presentations = || set_defs.iter().flat_map(|defs| defs.iter());
        cited.extend(all_presentations().filter_map(|p| p.label.as_ref()?.text.as_deref()));
        cited.extend(
            all_presentations()
                .flat_map(|p| &p.features)
                .flat_map(|f| &f.values)
                .map(|v| v.label.as_str()),
        );
        cited.extend(model.constraints().iter().filter_map(|c| c.message()));
        let labels = check_labels(
            &self.labels.items,
            &languages,
            model,
            &cited,
            errors,
            warnings,
        );

        let root_name = (self.model.as_ref()).and_then(|section| section.root.as_deref());
        let root = root_name.and_then(|name| {
            let class = || name.to_owned();
            let unknown = || ConfigError::UnknownRoot { class: class() };
            let errors = &mut errors.at("model");
            let root = find_class(model, name, "root", errors, unknown)?;
            if model.class(root).is_abstract() {
                errors.push("root", ConfigError::AbstractRoot { class: class() });
                return None;
            }
            Some(root)
        });

        let (sources, model_imports) = check_sources(&self.sources, model, root, errors);
        let mut icons = IconTable::new(&self.icons.items, errors);
        // The names and the parents first, then the presentations of each set (design D132).
        let set_names = SetNames::check(&self.presentation_sets, errors);
        // Before the presentations, whose descriptions cite them.
        let choosers = check_choosers(&self.choosers, model, root, &set_names, errors);
        let creators = check_creators(&self.creators, model, root, &set_names, errors);
        let scope = PresentationScope {
            model,
            languages: &languages,
            labels: &labels,
            choosers: &choosers,
            creators: &creators,
        };
        let before_sets = errors.len();
        let sets: Vec<CheckedSet> = set_names
            .parts()
            .zip(&set_defs)
            .enumerate()
            .map(|(set, ((name, parent), defs))| {
                let start = errors.len();
                let presentations = check_presentations(set, defs, &scope, &mut icons, errors);
                errors.wrap(start, |error| in_set(name.as_deref(), error));
                CheckedSet {
                    presentations,
                    name,
                    parent,
                }
            })
            .collect();
        // Once every form is known: a form may be declared after the table that shows its rows.
        // Not after an error: a form in error has no value, and another would be taken for it.
        if errors.len() == before_sets {
            check_table_rows(&set_defs, &sets, model, errors);
            check_creator_forms(&self.creators, &creators.checked, &sets, model, errors);
        }
        icons.warnings(warnings);
        let mut channels = check_channels(&self.channels, errors);
        let (actions, by_id) = check_actions(&self.actions.items, &self.sources, model, errors);
        let scope = ActionScope {
            defs: &self.actions.items,
            actions: &actions,
            by_id,
            sets: &sets,
            set_names: &set_names,
            root,
        };
        let toolbars = check_content_toolbars(&set_defs, model, &scope, errors);
        let window = check_window(&self.window, model, root, &mut channels, &scope, errors);
        if let Some(window) = &window {
            check_window_trees(window, &set_defs, &sets, model, errors);
            check_content_trees(window, &set_defs, &sets, model, errors);
        }
        let default_bar = self.window.menu.is_empty();
        check_window_shortcuts(&self.actions.items, &actions, default_bar, errors);
        channel_warnings(&channels, warnings);

        // What has no value because of an error was reported: the errors are not empty then.
        let Some(window) = window.filter(|_| found.is_empty()) else {
            return Err(found);
        };
        let mut sets = sets;
        for FormToolbars { set, class, tables } in toolbars {
            let presentation = sets[set].presentations.get_mut(&class);
            if let Some(form) = presentation.and_then(|p| p.form.as_mut()) {
                set_table_toolbars(form, &mut tables.into_iter());
            }
        }
        Ok(CheckedApp {
            id: self.id.clone(),
            name: self.name.clone(),
            languages,
            labels,
            icons: icons.icons,
            root,
            sources,
            model_imports,
            sets,
            choosers: choosers.trees,
            image_choosers: choosers.images,
            creators: creators.checked,
            window,
            channels,
            actions,
            warnings: warned,
        })
    }
}

/// Checks the declared channels: each identifier once. Gives them without sender nor receiver;
/// the check of the window fills them.
fn check_channels(defs: &[ChannelDef], errors: &mut Errors<'_>) -> Vec<CheckedChannel> {
    let mut channels: Vec<CheckedChannel> = Vec::new();
    for (index, def) in defs.iter().enumerate() {
        let earlier = defs[..index].iter().filter(|d| d.id == def.id).count();
        let errors = &mut errors.at(&format!("channels[{index}]"));
        // Reported once, at the second declaration.
        if earlier == 1 {
            errors.push(
                "id",
                ConfigError::DuplicateChannel {
                    channel: def.id.clone(),
                },
            );
        }
        if earlier > 0 {
            continue;
        }
        channels.push(CheckedChannel {
            id: def.id.clone(),
            senders: Vec::new(),
            receivers: Vec::new(),
        });
    }
    channels
}

/// The channels of the widget of a view: each one declared, and received once. The view is
/// added to the senders and the receivers of its channels.
fn check_widget_channels(
    view: &str,
    widget: &Widget,
    channels: &mut [CheckedChannel],
    errors: &mut Errors<'_>,
) {
    let unknown = |channel: &str| ConfigError::UnknownChannel {
        view: view.to_owned(),
        channel: channel.to_owned(),
    };
    if let Some(send) = widget.send() {
        match channels.iter_mut().find(|c| c.id == send) {
            Some(channel) => channel.senders.push(view.to_owned()),
            None => errors.push("send", unknown(send)),
        }
    }
    let receive = widget.receive();
    for (index, name) in receive.iter().enumerate() {
        let earlier = receive[..index].iter().filter(|n| *n == name).count();
        // Reported once, at the second occurrence.
        if earlier == 1 {
            errors.push(
                "receive",
                ConfigError::DuplicateReceive {
                    view: view.to_owned(),
                    channel: name.clone(),
                },
            );
        }
        if earlier > 0 {
            continue;
        }
        match channels.iter_mut().find(|c| c.id == *name) {
            Some(channel) => channel.receivers.push(view.to_owned()),
            None => errors.push("receive", unknown(name)),
        }
    }
}

/// The warnings of the channels: received but never sent, or not used at all. A channel sent
/// but not received is normal: a master whose details will come later.
fn channel_warnings(channels: &[CheckedChannel], warnings: &mut Warnings<'_>) {
    // Without error, the channels are those of the file, in the same order.
    for (index, channel) in channels.iter().enumerate() {
        let warnings = &mut warnings.at(&format!("channels[{index}]"));
        match (channel.senders.is_empty(), channel.receivers.is_empty()) {
            (true, false) => warnings.push(
                "id",
                ConfigWarning::ChannelWithoutSender {
                    channel: channel.id.clone(),
                },
            ),
            (true, true) => warnings.push(
                "id",
                ConfigWarning::UnusedChannel {
                    channel: channel.id.clone(),
                },
            ),
            (false, _) => {}
        }
    }
}

fn check_languages(languages: &[String], errors: &mut Errors<'_>) {
    if languages.is_empty() {
        errors
            .at("labels")
            .push("languages", ConfigError::NoLanguage);
    }
    for (index, lang) in languages.iter().enumerate() {
        // Reported once, at the second occurrence.
        if languages[..index].iter().filter(|l| *l == lang).count() == 1 {
            let errors = &mut errors.at(&format!("labels.languages[{index}]"));
            errors.push(
                "code",
                ConfigError::DuplicateLanguage { lang: lang.clone() },
            );
        }
    }
}

/// Checks the sources: each identifier once, each target against the model, no two branches
/// one inside the other, whatever their kind; then the source followed and the target of each
/// source of the imported models. Gives the sources read from a file and those of the imported
/// models, each in the order of `app.json`.
fn check_sources(
    defs: &[SourceDef],
    model: &Model,
    root: Option<ClassId>,
    errors: &mut Errors<'_>,
) -> (Vec<CheckedSource>, Vec<CheckedModelImports>) {
    let mut sources: Vec<CheckedSource> = Vec::new();
    // The branches resolved so far, of both kinds, with their source.
    let mut branches: Vec<(String, TargetPath)> = Vec::new();
    // The sources of the imported models resolved, checked once every file source is known.
    let mut imports: Vec<(usize, &ModelImportsSourceDef, TargetPath)> = Vec::new();
    for (index, def) in defs.iter().enumerate() {
        let errors = &mut errors.at(&format!("sources[{index}]"));
        let id = def.id();
        // An identifier used several times is reported once, at its second use.
        let earlier = defs[..index].iter().filter(|s| s.id() == id).count();
        if earlier == 1 {
            errors.push("id", ConfigError::DuplicateSource { id: id.to_owned() });
        }
        // Without a root, no target can be resolved.
        let Some(root) = root else { continue };
        let target = match resolve_target(model, root, id, def.target()) {
            Ok(target) => target,
            Err(error) => {
                errors.push("target", error);
                continue;
            }
        };
        for (other, branch) in &branches {
            if branch.contains(&target) || target.contains(branch) {
                errors.push(
                    "target",
                    ConfigError::SourceConflict {
                        first: other.clone(),
                        second: id.to_owned(),
                    },
                );
            }
        }
        branches.push((id.to_owned(), target.clone()));
        match def {
            SourceDef::File(source) => sources.push(CheckedSource {
                id: source.id.clone(),
                format: source.format,
                file: source.file.clone(),
                label: source.label.clone(),
                target,
                read_only: source.read_only,
            }),
            SourceDef::ModelImports(source) => imports.push((index, source, target)),
        }
    }
    let model_imports = (imports.into_iter())
        .filter_map(|(index, def, target)| {
            let errors = &mut errors.at(&format!("sources[{index}]"));
            check_model_imports(def, target, &sources, defs, model, errors)
        })
        .collect();
    (sources, model_imports)
}

/// Checks the source followed and the target of a source of the imported models: the source
/// `of` reads a model of Ortelia (an object of the class `Model` of the metamodel built into
/// Ortelia, or of a subclass), and the target is a list that holds such objects.
fn check_model_imports(
    def: &ModelImportsSourceDef,
    target: TargetPath,
    sources: &[CheckedSource],
    defs: &[SourceDef],
    model: &Model,
    errors: &mut Errors<'_>,
) -> Option<CheckedModelImports> {
    let model_class = model.metamodel_class("Model");
    let of = sources.iter().position(|source| source.id == def.of);
    let reads_a_model = |index: usize| {
        let shape = sources[index].target.shape;
        model_class.is_some_and(|class| model.is_subclass_of(shape.class, class))
    };
    let of = match of {
        Some(index) if reads_a_model(index) => Some(index),
        // A file source with an error of its own is reported for it.
        None if defs
            .iter()
            .any(|d| d.as_file().is_some_and(|f| f.id == def.of)) =>
        {
            None
        }
        _ => {
            errors.push(
                "of",
                ConfigError::ModelImportsOf {
                    source: def.id.clone(),
                    of: def.of.clone(),
                },
            );
            None
        }
    };
    let holds_models = target.shape.many
        && model_class.is_some_and(|class| model.is_subclass_of(class, target.shape.class));
    if !holds_models {
        errors.push(
            "target",
            ConfigError::ModelImportsTarget {
                source: def.id.clone(),
                target: def.target.clone(),
            },
        );
        return None;
    }
    Some(CheckedModelImports {
        id: def.id.clone(),
        of: of?,
        label: def.label.clone(),
        target,
    })
}

/// Why a path `/r1/…/rn` of the model cannot be followed.
pub(crate) enum PathError {
    /// Not `/r1/…/rn`: no leading `/`, or an empty segment.
    Invalid,
    UnknownSegment {
        segment: String,
        class: String,
    },
    ListTraversed {
        segment: String,
        class: String,
    },
    AbstractTraversed {
        segment: String,
        class: String,
    },
    /// A segment is a reference that does not contain its objects.
    NotContainment {
        segment: String,
        class: String,
    },
}

/// The segments of a path `/r1/…/rn`: `/annuaire/personnes` gives `annuaire` and `personnes`; an
/// empty segment (`//`, or a trailing `/`) is refused.
pub(crate) fn path_segments(path: &str) -> Result<Vec<&str>, PathError> {
    let path = path.strip_prefix('/').ok_or(PathError::Invalid)?;
    let segments: Vec<&str> = path.split('/').collect();
    if segments.iter().any(|s| s.is_empty()) {
        return Err(PathError::Invalid);
    }
    Ok(segments)
}

/// Follows a path `/r1/…/rn` of containment references from the class of the root: all the
/// references but the last must be single. With `abstract_allowed` false, a reference whose
/// type is abstract cannot be traversed either. Gives the references.
pub(crate) fn follow(
    model: &Model,
    root: ClassId,
    path: &str,
    abstract_allowed: bool,
) -> Result<Vec<RefId>, PathError> {
    follow_segments(model, root, &path_segments(path)?, abstract_allowed)
}

/// [`follow`], for the segments of a path.
pub(crate) fn follow_segments(
    model: &Model,
    root: ClassId,
    segments: &[&str],
    abstract_allowed: bool,
) -> Result<Vec<RefId>, PathError> {
    let mut class = root;
    let mut refs = Vec::new();
    for (i, &segment) in segments.iter().enumerate() {
        let class_name = model.class(class).name().to_owned();
        let Some(id) = model.class(class).reference(segment) else {
            return Err(PathError::UnknownSegment {
                segment: segment.to_owned(),
                class: class_name,
            });
        };
        let reference = model.reference(id);
        if !reference.is_containment() {
            return Err(PathError::NotContainment {
                segment: segment.to_owned(),
                class: class_name,
            });
        }
        refs.push(id);
        if i + 1 == segments.len() {
            break;
        }
        if reference.is_many() {
            return Err(PathError::ListTraversed {
                segment: segment.to_owned(),
                class: class_name,
            });
        }
        class = reference.target();
        if !abstract_allowed && model.class(class).is_abstract() {
            return Err(PathError::AbstractTraversed {
                segment: segment.to_owned(),
                class: model.class(class).name().to_owned(),
            });
        }
    }
    Ok(refs)
}

/// Resolves the target of a source, from the class of the root.
pub(crate) fn resolve_target(
    model: &Model,
    root: ClassId,
    id: &str,
    target: &str,
) -> Result<TargetPath, ConfigError> {
    if target == "/" {
        return Ok(TargetPath {
            refs: Vec::new(),
            shape: Shape::root(root),
        });
    }
    // An intermediate object is created by the application when it opens, if no source
    // provides it: there must be one at most, of a known class.
    let refs = follow(model, root, target, false).map_err(|error| {
        let id = id.to_owned();
        match error {
            PathError::Invalid => ConfigError::InvalidTarget {
                source: id,
                target: target.to_owned(),
            },
            PathError::UnknownSegment { segment, class } => ConfigError::UnknownSegment {
                source: id,
                segment,
                class,
            },
            PathError::ListTraversed { segment, class } => ConfigError::ListTraversed {
                source: id,
                segment,
                class,
            },
            PathError::AbstractTraversed { segment, class } => ConfigError::AbstractTraversed {
                source: id,
                segment,
                class,
            },
            PathError::NotContainment { segment, class } => ConfigError::NotContainment {
                class,
                reference: segment,
            },
        }
    })?;
    let last = *refs.last().expect("at least one segment");
    Ok(TargetPath {
        refs,
        shape: Shape::of(model, last),
    })
}

fn check_window(
    window: &WindowDef,
    model: &Model,
    root: Option<ClassId>,
    channels: &mut [CheckedChannel],
    scope: &ActionScope,
    errors: &mut Errors<'_>,
) -> Option<CheckedWindow> {
    let errors = &mut errors.at("window");
    for (key, value) in [("width", window.width), ("height", window.height)] {
        if let Some(value) = value
            && !(MIN_WINDOW_SIZE..=MAX_WINDOW_SIZE).contains(&value)
        {
            errors.push(key, ConfigError::WindowSize { key, value });
        }
    }
    // An empty list is an absent one: the default menu bar.
    let menu = (!window.menu.is_empty()).then(|| {
        check_entries(
            MenuPlace::MenuBar,
            "menu",
            &window.menu,
            true,
            scope,
            errors,
        )
    });
    let mut seen = Seen {
        ids: Vec::new(),
        channels,
        scope,
    };
    let content = match &window.content {
        // `?`: an error was found in the content.
        Some(content) => {
            let errors = &mut errors.at("content");
            Some(check_content(content, model, root, &mut seen, errors)?)
        }
        None => None,
    };
    Some(CheckedWindow {
        title: window.title.clone(),
        width: window.width,
        height: window.height,
        menu,
        content,
    })
}

/// Adds to `views` the views of `content`, at the place `at`, depth first.
fn collect_views<'a>(at: String, content: &'a Content, views: &mut Vec<(String, &'a ViewDef)>) {
    for (i, child) in content.children().iter().enumerate() {
        collect_views(format!("{at}.children[{i}]"), child, views);
    }
    if let Content::View(view) = content {
        views.push((at, view));
    }
}

/// Adds to `cited` the keys of the titles of `content` and of its children, whether a tab shows
/// them or not.
fn tab_titles<'a>(content: &'a Content, cited: &mut HashSet<&'a str>) {
    cited.extend(content.title());
    for child in content.children() {
        tab_titles(child, cited);
    }
}

/// The place of the presentation `index` of the set `set` (0: the default set).
fn presentation_place(set: usize, index: usize) -> String {
    match set {
        0 => format!("presentations.items[{index}]"),
        set => format!("presentationSets[{}].presentations[{index}]", set - 1),
    }
}

/// What the check of the window gathers while it goes through the tree.
struct Seen<'a> {
    /// The identifiers of the contents met so far.
    ids: Vec<String>,
    /// The declared channels, whose senders and receivers are added view by view.
    channels: &'a mut [CheckedChannel],
    /// The actions, which the widgets cite.
    scope: &'a ActionScope<'a>,
}

/// Checks a content of the window and its children, at any depth: the identifiers are unique
/// among the views, the splits and the tab stacks. Every error is reported; `None` if
/// one was found in this content.
fn check_content(
    content: &Content,
    model: &Model,
    root: Option<ClassId>,
    seen: &mut Seen,
    errors: &mut Errors<'_>,
) -> Option<CheckedContent> {
    let id = content.id();
    // Reported once, at the second use.
    if seen.ids.iter().filter(|i| *i == id).count() == 1 {
        errors.push("id", ConfigError::DuplicateContentId { id: id.to_owned() });
    }
    seen.ids.push(id.to_owned());
    // The weight of the content of the window is checked too, though it has no effect.
    let weight_ok = content.weight().is_none_or(|w| w.is_finite() && w > 0.0);
    if !weight_ok {
        errors.push("weight", ConfigError::Weight { id: id.to_owned() });
    }
    match content {
        Content::View(view) => {
            let errors = &mut errors.at("widget");
            check_widget_channels(&view.id, &view.widget, seen.channels, errors);
            let mut checked = check_view(view, model, root, seen.scope.set_names, errors);
            check_widget_actions(view, checked.as_mut(), model, seen.scope, errors);
            checked.map(CheckedContent::View)
        }
        Content::Split(split) => {
            check_split(split, model, root, seen, errors).map(CheckedContent::Split)
        }
        Content::TabStack(stack) => {
            check_tab_stack(stack, model, root, seen, errors).map(CheckedContent::TabStack)
        }
    }
}

/// The weight of the children of a split that declare none: the mean of those that the others
/// declare, `declared`; 1 if none does.
pub fn default_weight(declared: &[f64]) -> f64 {
    let count = declared.len() as f64;
    // Each weight divided first: the sum of two huge weights would be infinite.
    match declared.is_empty() {
        true => 1.0,
        false => declared.iter().map(|weight| weight / count).sum(),
    }
}

/// The weight of each of `children`: the one it declares, or else [`default_weight`]. Meaningless if a weight declared is wrong, an error reported
/// with the child.
fn child_weights(children: &[Content]) -> Vec<f64> {
    let declared: Vec<f64> = children.iter().filter_map(Content::weight).collect();
    let mean = default_weight(&declared);
    children
        .iter()
        .map(|c| c.weight().unwrap_or(mean))
        .collect()
}

/// Checks a split: at least two children; then its children. `None` if an error was found in the
/// split or in one of its children.
fn check_split(
    split: &SplitDef,
    model: &Model,
    root: Option<ClassId>,
    seen: &mut Seen,
    errors: &mut Errors<'_>,
) -> Option<CheckedSplit> {
    let count = split.children.len();
    if count < 2 {
        errors.push(
            "children",
            ConfigError::SplitChildren {
                split: split.id.clone(),
                count,
            },
        );
    }
    // The children are checked even if the split itself is wrong, so that all the errors are
    // reported.
    let children = check_children(&split.children, model, root, seen, errors);
    if count < 2 {
        return None;
    }
    Some(CheckedSplit {
        id: split.id.clone(),
        direction: split.direction,
        weights: child_weights(&split.children),
        children: children?,
    })
}

/// Checks the children of a split or of a tab stack: all of them, then `None` if an error was
/// found in one.
fn check_children(
    children: &[Content],
    model: &Model,
    root: Option<ClassId>,
    seen: &mut Seen,
    errors: &mut Errors<'_>,
) -> Option<Vec<CheckedContent>> {
    let checked: Vec<Option<CheckedContent>> = (children.iter().enumerate())
        .map(|(i, child)| {
            let errors = &mut errors.at(&format!("children[{i}]"));
            check_content(child, model, root, seen, errors)
        })
        .collect();
    // `collect` into an `Option<Vec<_>>` gives `None` if one child is `None`.
    checked.into_iter().collect()
}

/// Checks a tab stack, as [`check_split`] does a split.
fn check_tab_stack(
    stack: &TabStackDef,
    model: &Model,
    root: Option<ClassId>,
    seen: &mut Seen,
    errors: &mut Errors<'_>,
) -> Option<CheckedTabStack> {
    let count = stack.children.len();
    if count < 2 {
        let stack = stack.id.clone();
        errors.push("children", ConfigError::TabStackChildren { stack, count });
    }
    let children = check_children(&stack.children, model, root, seen, errors);
    if count < 2 {
        return None;
    }
    Some(CheckedTabStack {
        id: stack.id.clone(),
        titles: stack.children.iter().map(CheckedTitle::of).collect(),
        children: children?,
    })
}

/// Checks a view, the place of `errors` being its widget: the data of a table, and the class of
/// a form, if declared. Which keys each
/// widget has was checked by serde. `None` if an error was found, or if the data of a table
/// cannot be followed for lack of a root (an error already reported).
fn check_view(
    view: &ViewDef,
    model: &Model,
    root: Option<ClassId>,
    sets: &SetNames,
    errors: &mut Errors<'_>,
) -> Option<CheckedView> {
    let id = view.id.clone();
    // An unknown set is reported, and the view checked further in the default set.
    let set = sets.resolve(view.widget.presentations(), "presentations", errors, || {
        ConfigError::UnknownWidgetSet {
            view: id.clone(),
            set: view.widget.presentations().unwrap_or_default().to_owned(),
        }
    });
    // An error comes with the key of the widget at fault.
    let checked = match &view.widget {
        Widget::Empty(_) => Ok(CheckedView::Empty { id }),
        Widget::Form(form) => {
            // An abstract class is accepted: the objects shown will have a concrete subclass.
            let class = match &form.class {
                None => None,
                Some(name) => {
                    let unknown = || ConfigError::UnknownFormClass {
                        view: id.clone(),
                        class: name.clone(),
                    };
                    Some(find_class(model, name, "class", errors, unknown)?)
                }
            };
            Ok(CheckedView::Form {
                id,
                class,
                banner: form.banner.unwrap_or(true),
                set,
            })
        }
        Widget::Table(table) => match table.document.as_deref() {
            None => check_table_data(&id, &table.data, model, root?)
                .map(|table| CheckedView::Table(CheckedTableView { set, ..table }))
                .map_err(|e| ("data", e)),
            Some(name) if name == BuiltinModel::Problems.name() => {
                return check_problems_table(id, table, errors);
            }
            Some(name) => Err((
                "document",
                ConfigError::UnknownDocument {
                    view: id,
                    document: name.to_owned(),
                },
            )),
        },
        Widget::Tree(tree) => {
            let expand_levels = tree.expand_levels.unwrap_or(DEFAULT_EXPAND_LEVELS);
            // Reported before the data, which needs the root.
            let levels_ok = expand_levels <= MAX_EXPAND_LEVELS;
            if !levels_ok {
                errors.push(
                    "expandLevels",
                    ConfigError::ExpandLevels {
                        view: id.clone(),
                        value: expand_levels,
                    },
                );
            }
            // A button that would never do anything would mislead.
            let follow_ok = tree.follow_selection.is_none() || !tree.receive.is_empty();
            if !follow_ok {
                errors.push(
                    "followSelection",
                    ConfigError::FollowWithoutReceive { view: id.clone() },
                );
            }
            let (data, class) = check_tree_data(&id, &tree.data, model, root?)
                .map_err(|e| errors.push("data", e))
                .ok()?;
            if !(levels_ok && follow_ok) {
                return None;
            }
            Ok(CheckedView::Tree(CheckedTreeView {
                id,
                data,
                class,
                expand_levels,
                follow_selection: tree.follow_selection,
                context_menu: Vec::new(),
                set,
            }))
        }
    };
    checked.map_err(|(key, e)| errors.push(key, e)).ok()
}

/// Checks a table view of the document of the problems: no key that would make it receive a
/// selection, propose actions or take columns from a set of presentations, and its data
/// followed in the model of that document. `None` if an error was found.
fn check_problems_table(
    view: String,
    table: &TableWidget,
    errors: &mut Errors<'_>,
) -> Option<CheckedView> {
    let error_count = errors.len();
    let refused = [
        ("receive", !table.receive.is_empty()),
        ("toolbar", !table.toolbar.is_empty()),
        ("contextMenu", !table.context_menu.is_empty()),
        ("presentations", table.presentations.is_some()),
    ];
    for (key, _) in refused.into_iter().filter(|(_, present)| *present) {
        errors.push(
            key,
            ConfigError::ProblemsTableKey {
                view: view.clone(),
                key: key.to_owned(),
            },
        );
    }
    let model = problems_model();
    let root = model
        .class_id("Problems")
        .expect("the model of the problems has the class `Problems`");
    let checked = check_table_data(&view, &table.data, model, root)
        .map_err(|e| errors.push("data", e))
        .ok()?;
    (errors.len() == error_count).then_some(CheckedView::Table(CheckedTableView {
        document: TableDocument::Problems,
        ..checked
    }))
}

/// Checks the data of a tree view: `/`, or a path of single references, like a target. Gives
/// the references and the class of the start object.
fn check_tree_data(
    view: &str,
    data_path: &str,
    model: &Model,
    root: ClassId,
) -> Result<(Vec<RefId>, ClassId), ConfigError> {
    if data_path == "/" {
        return Ok((Vec::new(), root));
    }
    let data = follow_data(view, data_path, model, root)?;
    let last = model.reference(*data.last().expect("at least one segment"));
    if last.is_many() {
        return Err(ConfigError::TreeDataList {
            view: view.to_owned(),
            segment: last.name().to_owned(),
        });
    }
    Ok((data, last.target()))
}

/// Follows the data of a view from the class of the root, with the errors of a view.
fn follow_data(
    view: &str,
    data_path: &str,
    model: &Model,
    root: ClassId,
) -> Result<Vec<RefId>, ConfigError> {
    let view = view.to_owned();
    // The objects shown are not created by the view: an abstract type can be traversed, its
    // object having a concrete class.
    follow(model, root, data_path, true).map_err(|error| match error {
        PathError::Invalid => ConfigError::InvalidData {
            view,
            data: data_path.to_owned(),
        },
        PathError::UnknownSegment { segment, class } => ConfigError::UnknownDataSegment {
            view,
            segment,
            class,
        },
        PathError::ListTraversed { segment, class } => ConfigError::DataListTraversed {
            view,
            segment,
            class,
        },
        PathError::AbstractTraversed { .. } => unreachable!("abstract types are allowed"),
        PathError::NotContainment { segment, class } => ConfigError::NotContainment {
            class,
            reference: segment,
        },
    })
}

/// Checks the data of a table view: a path like a target, whose last reference is a list.
fn check_table_data(
    view: &str,
    data_path: &str,
    model: &Model,
    root: ClassId,
) -> Result<CheckedTableView, ConfigError> {
    let id = view.to_owned();
    let data = follow_data(view, data_path, model, root)?;
    let last = model.reference(*data.last().expect("at least one segment"));
    if !last.is_many() {
        return Err(ConfigError::DataNotList {
            view: id,
            segment: last.name().to_owned(),
        });
    }
    Ok(CheckedTableView {
        id,
        document: TableDocument::App,
        class: last.target(),
        data,
        toolbar: Vec::new(),
        context_menu: Vec::new(),
        set: SetId::DEFAULT,
    })
}

/// What the checking of the presentations of every set reads: the model, the languages and the
/// labels of the application, and its choosers and creators, which the descriptions cite.
pub(crate) struct PresentationScope<'a> {
    pub(crate) model: &'a Model,
    pub(crate) languages: &'a [String],
    pub(crate) labels: &'a Labels,
    pub(crate) choosers: &'a Choosers,
    pub(crate) creators: &'a Declared<CheckedCreator>,
}

/// `error`, found in a presentation of the set `set`, wrapped with the name of the set if it is
/// a named set (`None`: the default set, whose errors stay as they are).
fn in_set(set: Option<&str>, error: ConfigError) -> ConfigError {
    match set {
        None => error,
        Some(set) => ConfigError::InSet {
            set: set.to_owned(),
            error: Box::new(error),
        },
    }
}

/// Checks the forms of the rows of each table of a content (`ContentTable`): one of them shows each
/// column that the table chooses, and they give a column, at least if one of them has something to
/// show under the table for the row selected. A form is the same in the set that declares it and
/// in those that take it from this one, but the forms of its rows may change: it is checked in
/// each of them, and reported once.
fn check_table_rows(
    set_defs: &[&[PresentationDef]],
    sets: &[CheckedSet],
    model: &Model,
    errors: &mut Errors<'_>,
) {
    for (index, defs) in set_defs.iter().enumerate() {
        let start = errors.len();
        for (i, def) in defs.iter().enumerate() {
            let (Some(form), Some(class)) = (&def.form, model.class_id(&def.class)) else {
                continue;
            };
            let users = form_users(sets, model, index, class);
            for table in table_fields(form) {
                let TableField { location, path, .. } = table;
                let Some(reference) = model.class(class).reference(path) else {
                    continue;
                };
                let target = model.reference(reference).target();
                let place = format!("{}.{location}", presentation_place(index, i));
                let wrong_column = |fault: ShownColumnFault| ConfigError::ContentShownColumn {
                    class: model.class(class).name().to_owned(),
                    location: location.clone(),
                    path: path.to_owned(),
                    fault,
                };
                if !table.columns.is_empty()
                    && fields(form).iter().filter(|(_, f)| f.path == path).count() > 1
                {
                    errors
                        .at(&format!("{place}.widget"))
                        .push("columns", wrong_column(ShownColumnFault::ListShownTwice));
                }
                // The forms of the rows, by set. Without form checked, no set: an unknown column
                // is reported once.
                let forms: Vec<Vec<_>> = (users.iter())
                    .map(|&set| {
                        (model.concrete_classes_of(target))
                            .map(|row| (row, row_form(sets, model, set, row.id())))
                            .collect()
                    })
                    .collect();
                for (column, shown) in table.columns.iter().enumerate() {
                    let shows = |rows: &Vec<(_, Cow<'_, CheckedGrid>)>| {
                        (rows.iter()).any(|(_, form)| shows(model, form, &shown.path))
                    };
                    if !forms.iter().all(shows) {
                        let column = format!("{place}.widget.columns[{column}]");
                        let fault = ShownColumnFault::NotShown {
                            column: shown.path.clone(),
                        };
                        errors.at(&column).push("path", wrong_column(fault));
                    }
                }
                let refused = forms.iter().find_map(|rows| {
                    if rows.iter().any(|(_, form)| has_column(form)) {
                        return None;
                    }
                    (rows.iter()).find_map(|(row, form)| Some((*row, content_in_rows(form)?)))
                });
                if let Some((row, content)) = refused {
                    let content = format!("{}.{}", row.name(), model.reference(content).name());
                    errors.at(&place).push(
                        "widget",
                        ConfigError::ContentTarget {
                            class: model.class(class).name().to_owned(),
                            location: location.clone(),
                            path: path.to_owned(),
                            widget: "ContentTable",
                            reason: ContentRefusal::NoColumn { content },
                        },
                    );
                }
            }
        }
        errors.wrap(start, |error| in_set(sets[index].name.as_deref(), error));
    }
}

/// The sets where the form of `class` is the one that the set of index `declaring` declares.
fn form_users(sets: &[CheckedSet], model: &Model, declaring: usize, class: ClassId) -> Vec<SetId> {
    let declared = (sets[declaring].presentations.get(&class)).and_then(|p| p.form.as_ref());
    let form_in = |set: SetId| nearest_section(sets, model, set, class, |p| p.form.as_ref());
    (0..sets.len())
        .map(SetId::of_index)
        // The same object, compared by address, as `==` in Java.
        .filter(|&set| match (form_in(set), declared) {
            (Some(found), Some(declared)) => std::ptr::eq(found, declared),
            _ => false,
        })
        .collect()
}

/// Checks the trees of a content (`ContentTree`) in the sets of presentations that the form
/// views of the window read: under each object that such a tree can show, only single
/// containment references, as in a tree of the window (design D350); and the class of the objects that
/// it can lack is one that it can show. Each error is reported once per field.
fn check_content_trees(
    window: &CheckedWindow,
    set_defs: &[&[PresentationDef]],
    sets: &[CheckedSet],
    model: &Model,
    errors: &mut Errors<'_>,
) {
    let mut read: Vec<SetId> = (window.views().into_iter())
        .filter_map(|view| match view {
            CheckedView::Form { set, .. } => Some(*set),
            _ => None,
        })
        .collect();
    read.sort_by_key(|set| set.index());
    read.dedup();
    for (index, defs) in set_defs.iter().enumerate() {
        let start = errors.len();
        for (i, def) in defs.iter().enumerate() {
            let (Some(form), Some(class)) = (&def.form, model.class_id(&def.class)) else {
                continue;
            };
            let mut users = form_users(sets, model, index, class);
            users.retain(|set| read.contains(set));
            for (location, field) in fields(form) {
                let Some(FieldWidget::ContentTree(tree)) = &field.widget else {
                    continue;
                };
                let Some(reference) = model.class(class).reference(&field.path) else {
                    continue;
                };
                let target = model.reference(reference).target();
                let place = format!("{}.{}.widget", presentation_place(index, i), location);
                let class_name = || model.class(class).name().to_owned();
                let trees = users
                    .iter()
                    .map(|&set| tree_classes(sets, model, set, target));
                let trees: Result<Vec<_>, _> = trees.collect();
                let trees = match trees {
                    Ok(trees) => trees,
                    Err((child_class, child)) => {
                        let error = ConfigError::ContentTreeChild {
                            class: class_name(),
                            location: location.clone(),
                            path: field.path.to_owned(),
                            child: format!("{}.{child}", model.class(child_class).name()),
                        };
                        errors.at(&place).push_here(error);
                        continue;
                    }
                };
                let Some(fill) = &tree.fill else {
                    continue;
                };
                // An unknown name was reported with the form.
                let Ok(added) = model.find_class(&fill.class) else {
                    continue;
                };
                if model.class(added).is_abstract() || trees.iter().any(|t| !t.contains(&added)) {
                    let error = ConfigError::ContentFill {
                        class: class_name(),
                        location: location.clone(),
                        path: field.path.to_owned(),
                        fault: FillFault::ClassNotShown {
                            class: fill.class.clone(),
                        },
                    };
                    errors.at(&format!("{place}.fill")).push("class", error);
                }
            }
        }
        errors.wrap(start, |error| in_set(sets[index].name.as_deref(), error));
    }
}

/// The concrete classes of the objects that a tree of a content can show, for a list of objects
/// of `target` and the set `set`. `Err`: a class reached and the path of one of its children
/// that is not a single containment reference without option.
fn tree_classes(
    sets: &[CheckedSet],
    model: &Model,
    set: SetId,
    target: ClassId,
) -> Result<Vec<ClassId>, (ClassId, String)> {
    let concrete = |class| model.concrete_classes_of(class).map(|c| c.id());
    let mut found: Vec<ClassId> = concrete(target).collect();
    let mut next = 0;
    // A class that contains itself is met again, and not added twice: the walk ends.
    while let Some(&class) = found.get(next) {
        next += 1;
        let declared = nearest_section(sets, model, set, class, |p| p.tree.as_ref());
        for child in declared.into_iter().flatten() {
            if !child.is_contained(model) {
                let names = child.links.iter().map(|&l| model.reference(l).name());
                return Err((class, names.collect::<Vec<_>>().join(".")));
            }
        }
        for reference in tree_children(sets, model, set, class) {
            for class in concrete(model.reference(reference).target()) {
                if !found.contains(&class) {
                    found.push(class);
                }
            }
        }
    }
    Ok(found)
}

/// The toolbars of the tables of the contents that a form shows, in the order of the form.
struct FormToolbars {
    /// The index of the set that declares the form.
    set: usize,
    class: ClassId,
    tables: Vec<Vec<CheckedMenuEntry>>,
}

/// Checks the toolbars of the contents in a table of every form: only actions of the window.
/// After the presentations, which are checked before the actions.
fn check_content_toolbars(
    set_defs: &[&[PresentationDef]],
    model: &Model,
    scope: &ActionScope<'_>,
    errors: &mut Errors<'_>,
) -> Vec<FormToolbars> {
    let mut found = Vec::new();
    for (set, defs) in set_defs.iter().enumerate() {
        let start = errors.len();
        for (i, def) in defs.iter().enumerate() {
            let (Some(form), Some(class)) = (&def.form, model.class_id(&def.class)) else {
                continue;
            };
            let tables = (table_fields(form).into_iter())
                .map(|field| {
                    let place = MenuPlace::Content {
                        class: model.class(class).name(),
                        location: &field.location,
                    };
                    let at = format!("{}.{}.widget", presentation_place(set, i), field.location);
                    let errors = &mut errors.at(&at);
                    check_entries(place, "toolbar", field.toolbar, true, scope, errors)
                })
                .collect();
            found.push(FormToolbars { set, class, tables });
        }
        errors.wrap(start, |error| {
            in_set(scope.sets[set].name.as_deref(), error)
        });
    }
    found
}

/// The form of a row of the class `class`: declared for the set `set`, or else deduced.
fn row_form<'a>(
    sets: &'a [CheckedSet],
    model: &Model,
    set: SetId,
    class: ClassId,
) -> Cow<'a, CheckedGrid> {
    match nearest_section(sets, model, set, class, |p| p.form.as_ref()) {
        Some(grid) => Cow::Borrowed(grid),
        None => Cow::Owned(deduced_form(model, class, true)),
    }
}

/// Checks the forms of the dialogs of the creators, which are those of a row of a table: a
/// content shown in rows would have no field there.
fn check_creator_forms(
    defs: &[crate::CreatorDef],
    creators: &[CheckedCreator],
    sets: &[CheckedSet],
    model: &Model,
    errors: &mut Errors<'_>,
) {
    for (index, def) in defs.iter().enumerate() {
        let Some(creator) = creators.iter().find(|creator| creator.id == def.id) else {
            continue;
        };
        let form = row_form(sets, model, creator.set, creator.class);
        if let Some(content) = content_in_rows(&form) {
            let (class, reference) = (model.class(creator.class), model.reference(content));
            errors.at(&format!("creators[{index}]")).push(
                "class",
                ConfigError::CreatorRowContent {
                    creator: def.id.clone(),
                    content: format!("{}.{}", class.name(), reference.name()),
                },
            );
        }
    }
}

/// Checks the presentations of the set of index `set`: one per class at most.
fn check_presentations(
    set: usize,
    defs: &[PresentationDef],
    scope: &PresentationScope<'_>,
    icons: &mut IconTable,
    errors: &mut Errors<'_>,
) -> HashMap<ClassId, CheckedPresentation> {
    // References copied out of the scope: shorter names below.
    let &PresentationScope {
        model,
        languages,
        labels,
        choosers,
        ..
    } = scope;
    let mut presentations = HashMap::new();
    for (index, def) in defs.iter().enumerate() {
        let errors = &mut errors.at(&presentation_place(set, index));
        let unknown = || ConfigError::UnknownPresentationClass {
            class: def.class.clone(),
        };
        let Some(class) = find_class(model, &def.class, "class", errors, unknown) else {
            continue;
        };
        let table = def
            .table
            .as_ref()
            .and_then(|table| check_table(model, class, table, icons, errors));
        let form = def
            .form
            .as_ref()
            .and_then(|form| check_form(model, class, form, choosers, errors));
        let label = def.label.as_ref().and_then(|label| {
            let errors = &mut errors.at("label");
            check_label(model, class, label, languages, labels, errors)
        });
        let tree = def
            .tree
            .as_ref()
            .and_then(|tree| check_tree_children(model, class, &tree.children, errors));
        let features = check_features(scope, class, &def.features, errors);
        let icon = def.icon.as_ref().and_then(|icon| {
            let empty = ConfigError::EmptyIconSection {
                class: model.class(class).name().to_owned(),
            };
            icons.check_section(model, class, icon, "icon", empty, errors)
        });
        let presentation = CheckedPresentation {
            label,
            tree,
            table,
            form,
            features,
            icon,
        };
        if presentations.insert(class, presentation).is_some() {
            errors.push(
                "class",
                ConfigError::DuplicatePresentation {
                    class: def.class.clone(),
                },
            );
        }
    }
    presentations
}

/// Checks the label of `class`: an attribute of the class, not a boolean, or a non-containment
/// reference, or a template checked in each language. `None` if it is not.
fn check_label(
    model: &Model,
    class: ClassId,
    label: &LabelDef,
    languages: &[String],
    labels: &Labels,
    errors: &mut Errors<'_>,
) -> Option<CheckedLabel> {
    let class_name = || model.class(class).name().to_owned();
    let path = match (&label.path, &label.text) {
        (Some(path), None) => path,
        (None, Some(key)) => {
            return check_template(model, class, key, languages, labels, errors)
                .map(CheckedLabel::Template);
        }
        _ => {
            errors.push_here(ConfigError::LabelPathOrText {
                class: class_name(),
            });
            return None;
        }
    };
    let Some(shown) = resolve_shown(model, class, path) else {
        errors.push(
            "path",
            ConfigError::UnknownLabelAttribute {
                class: class_name(),
                path: path.clone(),
            },
        );
        return None;
    };
    if let Shown::Attribute(attr) = shown
        && model.attribute(attr).attr_type() == AttrType::Boolean
    {
        errors.push(
            "path",
            ConfigError::BooleanLabel {
                class: class_name(),
                path: path.clone(),
            },
        );
        return None;
    }
    Some(CheckedLabel::Value(shown))
}

/// Checks the children of the tree of `class`: each one a path of references, each path once,
/// and the condition `when` against `class`. `None` if an error was found.
fn check_tree_children(
    model: &Model,
    class: ClassId,
    children: &[TreeChildDef],
    errors: &mut Errors<'_>,
) -> Option<Vec<CheckedTreeChild>> {
    let error_count = errors.len();
    let mut checked: Vec<CheckedTreeChild> = Vec::new();
    for (index, child) in children.iter().enumerate() {
        let place = format!("tree.children[{index}]");
        let links = tree_child_links(model, class, &child.path, &mut errors.at(&place));
        let when = child.when.as_ref().and_then(|def| {
            check_condition_at(model, class, def, &format!("{place}.when"), errors)
        });
        let Some(links) = links else {
            continue;
        };
        if checked.iter().any(|c| c.links == links) {
            let errors = &mut errors.at(&place);
            errors.push(
                "path",
                ConfigError::DuplicateTreeChild {
                    class: model.class(class).name().to_owned(),
                    path: child.path.clone(),
                },
            );
            continue;
        }
        checked.push(CheckedTreeChild {
            links,
            inline: child.inline,
            when,
        });
    }
    (errors.len() == error_count).then_some(checked)
}

/// Checks the children of the trees of the window (design D135): in the presentations a tree
/// view of the window reads, each child is a single containment reference, without `inline`
/// nor `when`. The other children are for the tree of a choice dialog, whose objects are not
/// those of the window: a tree of the window shares its selection, creates and deletes.
fn check_window_trees(
    window: &CheckedWindow,
    set_defs: &[&[PresentationDef]],
    sets: &[CheckedSet],
    model: &Model,
    errors: &mut Errors<'_>,
) {
    for view in window.views() {
        let CheckedView::Tree(tree) = view else {
            continue;
        };
        // The set of the view and its parents, each presentation in the order of `app.json`:
        // the errors come in a stable order. A child shadowed by a nearer set is checked too.
        let chain = std::iter::successors(Some(tree.set), |set| sets[set.index()].parent);
        let defs = chain.flat_map(|set| {
            let defs = set_defs[set.index()].iter().enumerate();
            defs.map(move |(index, def)| (set, index, def))
        });
        for (set, index, def) in defs {
            let (Some(tree_def), Some(class)) = (&def.tree, model.class_id(&def.class)) else {
                continue;
            };
            // A tree with errors was not kept; once kept, its children follow those of the file.
            let presentation = sets[set.index()].presentations.get(&class);
            let Some(children) = presentation.and_then(|p| p.tree.as_ref()) else {
                continue;
            };
            for (i, (child, child_def)) in children.iter().zip(&tree_def.children).enumerate() {
                if !child.is_contained(model) {
                    let error = ConfigError::WindowTreeChild {
                        view: tree.id.clone(),
                        class: def.class.clone(),
                        path: child_def.path.clone(),
                    };
                    let place = presentation_place(set.index(), index);
                    let errors = &mut errors.at_root(&format!("{place}.tree.children[{i}]"));
                    errors.push("path", in_set(sets[set.index()].name.as_deref(), error));
                }
            }
        }
    }
}

/// The references of the path `path` of a child of the tree of `class`: each one a reference
/// of the class reached by the previous ones, inherited ones included, all single but the last.
/// `None` after an error.
fn tree_child_links(
    model: &Model,
    class: ClassId,
    path: &str,
    errors: &mut Errors<'_>,
) -> Option<Vec<RefId>> {
    let segments: Vec<&str> = path.split('.').collect();
    let mut owner = class;
    let mut links = Vec::with_capacity(segments.len());
    for (index, &segment) in segments.iter().enumerate() {
        let Some(reference) = model.class(owner).reference(segment) else {
            errors.push(
                "path",
                ConfigError::UnknownTreeChild {
                    class: model.class(class).name().to_owned(),
                    path: path.to_owned(),
                    segment: segment.to_owned(),
                    owner: model.class(owner).name().to_owned(),
                },
            );
            return None;
        };
        let reference = model.reference(reference);
        if index + 1 < segments.len() && reference.is_many() {
            errors.push(
                "path",
                ConfigError::TreeChildList {
                    class: model.class(class).name().to_owned(),
                    path: path.to_owned(),
                    segment: segment.to_owned(),
                },
            );
            return None;
        }
        links.push(reference.id());
        owner = reference.target();
    }
    Some(links)
}

/// Checks the columns and the sort of the table of `class`. `None` if an error was found.
fn check_table(
    model: &Model,
    class: ClassId,
    def: &TableDef,
    icons: &mut IconTable,
    errors: &mut Errors<'_>,
) -> Option<CheckedTable> {
    let class_name = model.class(class).name();
    let error_count = errors.len();
    if def.columns.is_empty() {
        errors.at("table").push(
            "columns",
            ConfigError::NoColumn {
                class: class_name.to_owned(),
            },
        );
    }
    let mut checked: Vec<CheckedColumn> = Vec::new();
    for (index, column) in def.columns.iter().enumerate() {
        let place = format!("table.columns[{index}]");
        let icon = (column.icon.as_ref())
            .and_then(|icon| check_column_icon(model, class, column, icon, &place, icons, errors));
        let errors = &mut errors.at(&place);
        let named = |path: &str| (class_name.to_owned(), path.to_owned());
        let Some(shown) = resolve_shown(model, class, &column.path) else {
            let (class, path) = named(&column.path);
            errors.push("path", ConfigError::UnknownColumn { class, path });
            continue;
        };
        if checked.iter().any(|c| c.shown == shown) {
            let (class, path) = named(&column.path);
            errors.push("path", ConfigError::DuplicateColumn { class, path });
            continue;
        }
        if let Some(width) = column.width
            && !(MIN_COLUMN_WIDTH..=MAX_COLUMN_WIDTH).contains(&width)
        {
            let (class, path) = named(&column.path);
            errors.push("width", ConfigError::ColumnWidth { class, path, width });
        }
        let format = column.format.as_ref().and_then(|pattern| {
            let attr_type = shown
                .attribute()
                .map(|attr| model.attribute(attr).attr_type());
            let with_time = match attr_type {
                Some(AttrType::Date) => false,
                Some(AttrType::DateTime) => true,
                _ => {
                    let (class, path) = named(&column.path);
                    errors.push("format", ConfigError::FormatNotDate { class, path });
                    return None;
                }
            };
            DatePattern::parse(pattern, with_time)
                .map_err(|error| {
                    let (class, path) = named(&column.path);
                    errors.push(
                        "format",
                        ConfigError::InvalidPattern {
                            class,
                            path,
                            pattern: pattern.clone(),
                            error,
                        },
                    );
                })
                .ok()
        });
        if column.hide_value && column.icon.is_none() {
            let (class, path) = named(&column.path);
            errors.push("hideValue", ConfigError::HiddenColumn { class, path });
        }
        checked.push(CheckedColumn {
            shown,
            width: column.width,
            align: column.align,
            format,
            icon,
            hide_value: column.hide_value,
        });
    }

    let mut criteria: Vec<(Shown, SortOrder)> = Vec::new();
    for (index, criterion) in def.sort.iter().enumerate() {
        let errors = &mut errors.at(&format!("table.sort[{index}]"));
        let column = resolve_shown(model, class, &criterion.path)
            .filter(|&shown| checked.iter().any(|c| c.shown == shown));
        let Some(shown) = column else {
            errors.push(
                "path",
                ConfigError::UnknownSortColumn {
                    class: class_name.to_owned(),
                    path: criterion.path.clone(),
                },
            );
            continue;
        };
        if criteria.iter().any(|&(s, _)| s == shown) {
            errors.push(
                "path",
                ConfigError::DuplicateSort {
                    class: class_name.to_owned(),
                    path: criterion.path.clone(),
                },
            );
            continue;
        }
        criteria.push((shown, criterion.order));
    }
    (errors.len() == error_count).then_some(CheckedTable {
        columns: checked,
        sort: criteria,
    })
}

/// Checks the icon `icon` of `column`, a column of a table of `class` at `place` in its
/// presentation, where `errors` is. `None` after an error.
fn check_column_icon(
    model: &Model,
    class: ClassId,
    column: &ColumnDef,
    icon: &ColumnIconDef,
    place: &str,
    icons: &mut IconTable,
    errors: &mut Errors<'_>,
) -> Option<CheckedColumnIcon> {
    let section = match icon {
        ColumnIconDef::ObjectIcon(_) => return Some(CheckedColumnIcon::Object),
        ColumnIconDef::ConditionalIcon(section) => section,
    };
    let location = format!("{place}.icon");
    let empty = ConfigError::EmptyColumnIcon {
        class: model.class(class).name().to_owned(),
        path: column.path.clone(),
    };
    (icons.check_section(model, class, section, &location, empty, errors))
        .map(CheckedColumnIcon::Conditional)
}

/// The actions and the sets of presentations, as the check of the widgets sees them.
struct ActionScope<'a> {
    /// The actions as declared, for the place of an error about one of them.
    defs: &'a [ActionDef],
    /// The actions checked without error, in the order of `actions`.
    actions: &'a [CheckedAction],
    /// For each identifier of `actions`, the index of its action in `actions`, or `None` if it
    /// has an error (already reported).
    by_id: HashMap<&'a str, Option<usize>>,
    /// The sets of presentations, checked: the children of a tree.
    sets: &'a [CheckedSet],
    /// The names of the sets, which a widget cites.
    set_names: &'a SetNames,
    /// The class of the root, if it is correct.
    root: Option<ClassId>,
}

/// Checks the actions against the model: each identifier once, the classes and the reference of
/// a creation, the class of a deletion, the shortcut. Gives the actions checked without error,
/// and, for each identifier, the index of its action among them (`None`: it has an error).
fn check_actions<'a>(
    defs: &'a [ActionDef],
    sources: &[SourceDef],
    model: &Model,
    errors: &mut Errors<'_>,
) -> (Vec<CheckedAction>, HashMap<&'a str, Option<usize>>) {
    let mut actions = Vec::new();
    let mut by_id: HashMap<&str, Option<usize>> = HashMap::new();
    for (index, def) in defs.iter().enumerate() {
        let earlier = defs[..index].iter().filter(|d| d.id() == def.id()).count();
        let errors = &mut errors.at(&format!("actions.items[{index}]"));
        // Reported once, at the second declaration.
        if earlier == 1 {
            errors.push(
                "id",
                ConfigError::DuplicateAction {
                    id: def.id().to_owned(),
                },
            );
        }
        if earlier > 0 {
            continue;
        }
        let error_count = errors.len();
        let kind = check_action_kind(def, sources, model, errors);
        let shortcut = def.shortcut().and_then(|text| {
            let shortcut = Shortcut::parse(text);
            if shortcut.is_none() {
                errors.push(
                    "shortcut",
                    ConfigError::InvalidShortcut {
                        action: def.id().to_owned(),
                        shortcut: text.to_owned(),
                    },
                );
            }
            shortcut
        });
        let checked = match kind {
            Some(kind) if errors.len() == error_count => {
                actions.push(CheckedAction {
                    id: def.id().to_owned(),
                    label: def.label().map(str::to_owned),
                    kind,
                    shortcut,
                });
                Some(actions.len() - 1)
            }
            _ => None,
        };
        by_id.insert(def.id(), checked);
    }
    (actions, by_id)
}

/// Checks what an action does against the model. `None` if an error was found.
fn check_action_kind(
    def: &ActionDef,
    sources: &[SourceDef],
    model: &Model,
    errors: &mut Errors<'_>,
) -> Option<CheckedActionKind> {
    let action = def.id();
    let class_id = |name: &str, key: &str, errors: &mut Errors<'_>| {
        let unknown = || ConfigError::UnknownActionClass {
            action: action.to_owned(),
            class: name.to_owned(),
        };
        find_class(model, name, key, errors, unknown)
    };
    // The index of the source named by an action on a source; `Some(None)` without a name. When
    // the application is checked, its sources are those of `sources`, in the same order.
    let source_of = |def: &SourceActionDef, errors: &mut Errors<'_>| match &def.source {
        None => Some(None),
        Some(name) => {
            // Its index among the sources read from a file, as in `CheckedApp::sources`.
            let index = (sources.iter())
                .filter_map(SourceDef::as_file)
                .position(|s| s.id == *name);
            if index.is_none() {
                let error = if sources.iter().any(|s| s.id() == name) {
                    ConfigError::ActionSourceNotFile {
                        action: action.to_owned(),
                        source: name.clone(),
                    }
                } else {
                    ConfigError::UnknownActionSource {
                        action: action.to_owned(),
                        source: name.clone(),
                    }
                };
                errors.push("source", error);
            }
            index.map(Some)
        }
    };
    let on_source = |op, def, errors: &mut Errors<'_>| {
        source_of(def, errors).map(|source| CheckedActionKind::Source { op, source })
    };
    match def {
        ActionDef::NewSource(d) => on_source(SourceOp::New, d, errors),
        ActionDef::OpenSource(d) => on_source(SourceOp::Open, d, errors),
        ActionDef::ReloadSource(d) => on_source(SourceOp::Reload, d, errors),
        ActionDef::SaveSource(d) => on_source(SourceOp::Save, d, errors),
        ActionDef::SaveSourceAs(d) => on_source(SourceOp::SaveAs, d, errors),
        ActionDef::SaveAll(_) => Some(CheckedActionKind::SaveAll),
        ActionDef::Quit(_) => Some(CheckedActionKind::Quit),
        ActionDef::ToggleDesign(_) => Some(CheckedActionKind::ToggleDesign),
        ActionDef::SyncLabels(_) => Some(CheckedActionKind::SyncLabels),
        ActionDef::Delete(delete) => match &delete.class {
            None => Some(CheckedActionKind::Delete { class: None }),
            Some(name) => class_id(name, "class", errors)
                .map(|class| CheckedActionKind::Delete { class: Some(class) }),
        },
        ActionDef::Create(create) => {
            let owner = class_id(&create.owner, "owner", errors);
            // The declared class is looked up even without owner, so that all the errors are
            // reported.
            let declared = create
                .class
                .as_ref()
                .map(|name| class_id(name, "class", errors));
            let owner = owner?;
            let declared = declared.map(|class| class.ok_or(())).transpose().ok()?;
            let Some(reference) = model.class(owner).reference(&create.reference) else {
                errors.push(
                    "reference",
                    ConfigError::UnknownActionReference {
                        action: action.to_owned(),
                        class: create.owner.clone(),
                        reference: create.reference.clone(),
                    },
                );
                return None;
            };
            if !model.reference(reference).is_containment() {
                errors.push(
                    "reference",
                    ConfigError::NotContainment {
                        class: create.owner.clone(),
                        reference: create.reference.clone(),
                    },
                );
                return None;
            }
            let target = model.reference(reference).target();
            let class = declared.unwrap_or(target);
            if !model.is_subclass_of(class, target) {
                errors.push(
                    "class",
                    ConfigError::ActionClassMismatch {
                        action: action.to_owned(),
                        class: model.class(class).name().to_owned(),
                        reference: create.reference.clone(),
                    },
                );
                return None;
            }
            if model.class(class).is_abstract() {
                errors.push(
                    "class",
                    ConfigError::AbstractActionClass {
                        action: action.to_owned(),
                        class: model.class(class).name().to_owned(),
                    },
                );
                return None;
            }
            Some(CheckedActionKind::Create {
                owner,
                reference,
                class,
            })
        }
    }
}

/// Checks the entries that the widget of a view cites (see [`check_entries`]), and its actions:
/// able to apply to the widget, and with a shortcut of its own among the actions of the widget.
/// Fills the toolbar and the context menu of the checked view, if any. The place of `errors` is
/// the widget.
fn check_widget_actions(
    view: &ViewDef,
    checked: Option<&mut CheckedView>,
    model: &Model,
    scope: &ActionScope,
    errors: &mut Errors<'_>,
) {
    let id = view.id.as_str();
    let place = MenuPlace::View(id);
    let toolbar = check_entries(place, "toolbar", view.widget.toolbar(), true, scope, errors);
    let context_menu = check_entries(
        place,
        "contextMenu",
        view.widget.context_menu(),
        true,
        scope,
        errors,
    );

    // The actions of the widget, submenus included, each once, in the order of the toolbar then
    // the menu.
    let mut proposed: Vec<usize> = Vec::new();
    for index in CheckedMenuEntry::actions(&toolbar)
        .into_iter()
        .chain(CheckedMenuEntry::actions(&context_menu))
    {
        if !proposed.contains(&index) {
            proposed.push(index);
        }
    }

    // Can each action apply to the widget? Only when the view itself is correct.
    if let Some(checked) = &checked {
        for &index in &proposed {
            let action = &scope.actions[index];
            let error = || (id.to_owned(), action.id.clone());
            // Where the widget first cites the action.
            let place = entry_place("toolbar", view.widget.toolbar(), &action.id)
                .or_else(|| entry_place("contextMenu", view.widget.context_menu(), &action.id))
                .unwrap_or_default();
            let errors = &mut errors.at(&place);
            let accepts = |shown| widget_accepts(scope.sets, scope.root, model, shown, action.kind);
            match checked {
                CheckedView::Table(table) => {
                    let (data, class) = (&table.data, table.class);
                    if !accepts(ShownData::List { data, class }) {
                        let (view, action) = error();
                        errors.push("action", ConfigError::TableActionMismatch { view, action });
                    }
                }
                CheckedView::Tree(tree) => {
                    if !accepts(ShownData::Tree(tree.set)) {
                        let (view, action) = error();
                        errors.push("action", ConfigError::TreeActionHidden { view, action });
                    }
                }
                CheckedView::Empty { .. } | CheckedView::Form { .. } => {}
            }
        }
    }

    // A shortcut once among the actions of the widget, reported once. Those of the actions of
    // the window are unique among all the actions: see `check_window_shortcuts`.
    for (index, shortcut) in repeated_shortcuts(scope.actions, &proposed) {
        let place = action_place(scope.defs, &scope.actions[index].id);
        errors.at_root(&place).push(
            "shortcut",
            ConfigError::DuplicateShortcut {
                view: id.to_owned(),
                shortcut: shortcut.to_string(),
            },
        );
    }

    match checked {
        Some(CheckedView::Table(table)) => {
            table.toolbar = toolbar;
            table.context_menu = context_menu;
        }
        Some(CheckedView::Tree(tree)) => tree.context_menu = context_menu,
        Some(CheckedView::Empty { .. } | CheckedView::Form { .. }) | None => {}
    }
}

/// The place of the entry of `entries`, the list of key `key`, that cites the action `action`,
/// submenus included: `toolbar[1].entries[0]`.
fn entry_place(key: &str, entries: &[MenuEntryDef], action: &str) -> Option<String> {
    entries.iter().enumerate().find_map(|(i, entry)| {
        let place = format!("{key}[{i}]");
        match entry {
            MenuEntryDef::Item(item) => (item.action == action).then_some(place),
            MenuEntryDef::Menu(menu) => {
                entry_place(&format!("{place}.entries"), &menu.entries, action)
            }
            MenuEntryDef::MenuSeparator(_) | MenuEntryDef::Languages(_) => None,
        }
    })
}

/// The place of the action `id`: that of its first declaration, which is the one checked.
fn action_place(defs: &[ActionDef], id: &str) -> String {
    let index = defs.iter().position(|def| def.id() == id);
    format!("actions.items[{}]", index.expect("an action declared"))
}

/// Where a list of entries is: the widget of a view, the menu bar, or a content shown in a table
/// by the form of a class. Its errors name it.
#[derive(Debug, Clone, Copy)]
enum MenuPlace<'a> {
    View(&'a str),
    MenuBar,
    Content { class: &'a str, location: &'a str },
}

impl MenuPlace<'_> {
    /// `true` if its actions have no selection to act on.
    fn has_no_selection(self) -> bool {
        !matches!(self, MenuPlace::View(_))
    }

    fn unknown_action(self, action: &str) -> ConfigError {
        let action = action.to_owned();
        match self {
            MenuPlace::View(view) => ConfigError::UnknownAction {
                view: view.to_owned(),
                action,
            },
            MenuPlace::MenuBar => ConfigError::MenuBarUnknownAction { action },
            MenuPlace::Content { class, location } => {
                content_toolbar(class, location, ToolbarFault::UnknownAction { action })
            }
        }
    }

    fn duplicate_action(self, action: &str) -> ConfigError {
        let action = action.to_owned();
        match self {
            MenuPlace::View(view) => ConfigError::DuplicateWidgetAction {
                view: view.to_owned(),
                action,
            },
            MenuPlace::MenuBar => ConfigError::MenuBarDuplicateAction { action },
            MenuPlace::Content { class, location } => {
                content_toolbar(class, location, ToolbarFault::DuplicateAction { action })
            }
        }
    }

    fn empty_menu(self, label: &str) -> ConfigError {
        let label = label.to_owned();
        match self {
            MenuPlace::View(view) => ConfigError::EmptyMenu {
                view: view.to_owned(),
                label,
            },
            MenuPlace::MenuBar => ConfigError::MenuBarEmptyMenu { label },
            MenuPlace::Content { class, location } => {
                content_toolbar(class, location, ToolbarFault::EmptyMenu { label })
            }
        }
    }

    /// The error of an action that needs the selection of a widget.
    fn widget_action(self, action: &str) -> ConfigError {
        let action = action.to_owned();
        match self {
            MenuPlace::Content { class, location } => {
                content_toolbar(class, location, ToolbarFault::WidgetAction { action })
            }
            MenuPlace::MenuBar | MenuPlace::View(_) => ConfigError::MenuBarWidgetAction { action },
        }
    }
}

fn content_toolbar(class: &str, location: &str, fault: ToolbarFault) -> ConfigError {
    ConfigError::ContentToolbar {
        class: class.to_owned(),
        location: location.to_owned(),
        fault,
    }
}

/// Checks a list of entries at `place`, under the key `key` of the current object, and the menus
/// it holds, at any depth: each action declared, once in a list (but maybe in two lists), each
/// menu with an entry, `Languages` in a menu. In the menu bar, `first_level` holds menus only;
/// there and in a content, no action needs a widget. Gives the entries checked; an entry with an
/// error is left out.
fn check_entries(
    place: MenuPlace<'_>,
    key: &str,
    entries: &[MenuEntryDef],
    first_level: bool,
    scope: &ActionScope,
    errors: &mut Errors<'_>,
) -> Vec<CheckedMenuEntry> {
    let in_bar = matches!(place, MenuPlace::MenuBar);
    let mut checked = Vec::new();
    // The actions cited by this list, to report one cited twice.
    let mut cited: Vec<&str> = Vec::new();
    for (index, entry) in entries.iter().enumerate() {
        let errors = &mut errors.at(&format!("{key}[{index}]"));
        // At the first level of the menu bar, only menus.
        if in_bar && first_level {
            let kind = match entry {
                MenuEntryDef::Menu(_) => None,
                MenuEntryDef::Item(_) => Some("Item"),
                MenuEntryDef::MenuSeparator(_) => Some("MenuSeparator"),
                MenuEntryDef::Languages(_) => Some("Languages"),
            };
            if let Some(entry) = kind {
                errors.push_here(ConfigError::MenuBarNotMenu { entry });
                continue;
            }
        }
        match entry {
            MenuEntryDef::Item(item) => {
                let name = item.action.as_str();
                let earlier = cited.iter().filter(|n| **n == name).count();
                cited.push(name);
                // Reported once, at the second occurrence.
                if earlier == 1 {
                    errors.push("action", place.duplicate_action(name));
                }
                if earlier > 0 {
                    continue;
                }
                match scope.by_id.get(name) {
                    None => errors.push("action", place.unknown_action(name)),
                    // An action with an error, already reported.
                    Some(None) => {}
                    Some(&Some(index))
                        if place.has_no_selection() && scope.actions[index].kind.needs_widget() =>
                    {
                        errors.push("action", place.widget_action(name));
                    }
                    Some(&Some(index)) => checked.push(CheckedMenuEntry::Item(index)),
                }
            }
            MenuEntryDef::Menu(menu) => {
                if menu.entries.is_empty() {
                    errors.push("entries", place.empty_menu(&menu.label));
                }
                let entries = check_entries(place, "entries", &menu.entries, false, scope, errors);
                checked.push(CheckedMenuEntry::Menu {
                    label: menu.label.clone(),
                    entries,
                });
            }
            MenuEntryDef::MenuSeparator(_) => checked.push(CheckedMenuEntry::Separator),
            MenuEntryDef::Languages(_) => match place {
                MenuPlace::View(view) if first_level => {
                    errors.push_here(ConfigError::LanguagesOutsideMenu {
                        view: view.to_owned(),
                    });
                }
                MenuPlace::Content { class, location } if first_level => {
                    let fault = ToolbarFault::LanguagesOutsideMenu;
                    errors.push_here(content_toolbar(class, location, fault));
                }
                _ => checked.push(CheckedMenuEntry::Languages),
            },
        }
    }
    checked
}

/// Checks the shortcuts of the actions of the window: each one is the shortcut of no other
/// action, whatever it is. Without a declared menu bar (`default_bar`), the default one counts
/// as an action `SaveAll` of shortcut Ctrl+S and an action `ToggleDesign` of shortcut
/// Ctrl+Shift+D, which a declared action of the same kind may share: both do the same.
fn check_window_shortcuts(
    defs: &[ActionDef],
    actions: &[CheckedAction],
    default_bar: bool,
    errors: &mut Errors<'_>,
) {
    // The actions that have a shortcut: their name, their shortcut, and whether they are actions
    // of the window.
    let mut shortcuts: Vec<(&str, Shortcut, bool)> = actions
        .iter()
        .filter_map(|a| Some((a.id.as_str(), a.shortcut?, !a.kind.needs_widget())))
        .collect();
    // The default menu bar counts as an action `SaveAll` of shortcut Ctrl+S, named first; a
    // `SaveAll` declared with Ctrl+S stands for it.
    let declared_save = actions
        .iter()
        .any(|a| a.kind == CheckedActionKind::SaveAll && a.shortcut == Some(SAVE_SHORTCUT));
    if default_bar && !declared_save {
        shortcuts.insert(0, ("SaveAll", SAVE_SHORTCUT, true));
    }
    // And as an action `ToggleDesign` of shortcut Ctrl+Shift+D, which a declared one may share.
    let declared_design = actions
        .iter()
        .any(|a| a.kind == CheckedActionKind::ToggleDesign && a.shortcut == Some(DESIGN_SHORTCUT));
    if default_bar && !declared_design {
        shortcuts.insert(0, ("ToggleDesign", DESIGN_SHORTCUT, true));
    }
    let mut reported: Vec<Shortcut> = Vec::new();
    for &(_, shortcut, window) in &shortcuts {
        if !window || reported.contains(&shortcut) {
            continue;
        }
        let names: Vec<String> = shortcuts
            .iter()
            .filter(|(_, s, _)| *s == shortcut)
            .map(|(name, _, _)| (*name).to_owned())
            .collect();
        if names.len() > 1 {
            reported.push(shortcut);
            // The second one is declared: the default menu bar comes first, with one action per
            // shortcut.
            let errors = &mut errors.at_root(&action_place(defs, &names[1]));
            errors.push(
                "shortcut",
                ConfigError::WindowShortcutTaken {
                    shortcut: shortcut.to_string(),
                    actions: names,
                },
            );
        }
    }
}

/// The shortcuts that several actions of a widget have, among those of the indexes `cited`: each
/// once, with the second action that has it.
pub(crate) fn repeated_shortcuts(
    actions: &[CheckedAction],
    cited: &[usize],
) -> Vec<(usize, Shortcut)> {
    let mut known: Vec<Shortcut> = Vec::new();
    let mut repeated: Vec<(usize, Shortcut)> = Vec::new();
    for &index in cited.iter().filter(|&&i| actions[i].kind.needs_widget()) {
        let Some(shortcut) = actions[index].shortcut else {
            continue;
        };
        if !known.contains(&shortcut) {
            known.push(shortcut);
        } else if !repeated.iter().any(|&(_, s)| s == shortcut) {
            repeated.push((index, shortcut));
        }
    }
    repeated
}

/// What a widget that proposes actions shows.
#[derive(Clone, Copy)]
pub(crate) enum ShownData<'a> {
    /// A table: its list, and the class of its objects.
    List { data: &'a [RefId], class: ClassId },
    /// A tree, by its set of presentations.
    Tree(SetId),
}

/// `true` if a widget can propose an action of kind `kind`: a table one that applies to its list,
/// a tree any one, unless it hides the object created.
pub(crate) fn widget_accepts(
    sets: &[CheckedSet],
    root: Option<ClassId>,
    model: &Model,
    shown: ShownData<'_>,
    kind: CheckedActionKind,
) -> bool {
    match (shown, kind) {
        (ShownData::List { data, class }, kind) => table_accepts(data, class, kind, model, root),
        (
            ShownData::Tree(set),
            CheckedActionKind::Create {
                owner, reference, ..
            },
        ) => tree_children(sets, model, set, owner).contains(&reference),
        (ShownData::Tree(_), _) => true,
    }
}

/// `true` if an action of kind `kind` can apply to the list `data` of a table, of objects of the
/// class `shown`: a creation in its list, held by an object of the owner of the action; a
/// deletion of a class related to the class of the list. An action of the window applies anywhere.
fn table_accepts(
    data: &[RefId],
    shown: ClassId,
    kind: CheckedActionKind,
    model: &Model,
    root: Option<ClassId>,
) -> bool {
    match kind {
        CheckedActionKind::Create {
            owner, reference, ..
        } => {
            let list = *data.last().expect("at least one segment");
            let holder = holder_of(data, model, root);
            list == reference && holder.is_some_and(|holder| model.is_subclass_of(holder, owner))
        }
        CheckedActionKind::Delete { class: None }
        | CheckedActionKind::Source { .. }
        | CheckedActionKind::SaveAll
        | CheckedActionKind::Quit
        | CheckedActionKind::ToggleDesign
        | CheckedActionKind::SyncLabels => true,
        CheckedActionKind::Delete { class: Some(class) } => {
            model.is_subclass_of(class, shown) || model.is_subclass_of(shown, class)
        }
    }
}

/// The declared class of the object that holds the list `data`: the type of the reference before
/// the last one, or the class of the root.
pub(crate) fn holder_of(data: &[RefId], model: &Model, root: Option<ClassId>) -> Option<ClassId> {
    match data {
        [.., holder, _] => Some(model.reference(*holder).target()),
        _ => root,
    }
}

/// Finds the class named `name` in the key `key` of an object of `app.json`, by the rule of qualified names (see
/// [`ortelia_model::naming`]). An unknown name records the error `unknown()` (that of the key);
/// an ambiguous one, [`ConfigError::AmbiguousClass`] with the full names of the classes it fits.
pub(crate) fn find_class(
    model: &Model,
    name: &str,
    key: &str,
    errors: &mut Errors<'_>,
    unknown: impl FnOnce() -> ConfigError,
) -> Option<ClassId> {
    match model.find_class(name) {
        Ok(class) => Some(class),
        Err(NameError::Unknown) => {
            errors.push(key, unknown());
            None
        }
        Err(NameError::Ambiguous(candidates)) => {
            errors.push(
                key,
                ConfigError::AmbiguousClass {
                    class: name.to_owned(),
                    candidates,
                },
            );
            None
        }
    }
}
