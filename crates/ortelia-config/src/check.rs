//! The check of `app.json` against its model: the languages, the class of the root, the target
//! of each source and the conflicts between sources, the presentations, the splits and views of
//! the window, and the labels. Every error is reported, not only the first one.

use std::collections::{HashMap, HashSet};

use ortelia_model::builder::{DataPath, PathSegment};
use ortelia_model::fragment::Shape;
use ortelia_model::metamodel::{AttrId, AttrType, ClassId, Model, RefId};

use crate::app::{
    ActionDef, Align, AppFile, ChannelDef, ColumnDef, ConfigError, ConfigWarning, Content,
    DEFAULT_EXPAND_LEVELS, Direction, FileSourceDef, LabelDef, MAX_COLUMN_WIDTH, MAX_EXPAND_LEVELS,
    MAX_WINDOW_SIZE, MIN_COLUMN_WIDTH, MIN_WINDOW_SIZE, MenuEntryDef, PresentationDef, SortDef,
    SortOrder, SourceActionDef, SourceDef, SourceFormat, SplitDef, TreeChildDef, ViewDef, Widget,
    WindowDef,
};
use crate::features::{CheckedFeature, check_features};
use crate::form::{CheckedGrid, check_form, form_label_keys};
use crate::icon::{CheckedIconSection, IconDef, IconTable};
use crate::labels::{Labels, check_labels};
use crate::pattern::DatePattern;
use crate::shortcut::{SAVE_SHORTCUT, Shortcut};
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
    /// The icons, in the order of `icons`; an [`IconId`](crate::IconId) is an index here.
    pub icons: Vec<IconDef>,
    /// The class of the root object.
    pub root: ClassId,
    /// The sources, in the order of `app.json`.
    pub sources: Vec<CheckedSource>,
    /// The presentations, by class.
    pub presentations: HashMap<ClassId, CheckedPresentation>,
    pub window: CheckedWindow,
    /// The routes of the events: for each channel, the widgets that send on it and those that
    /// receive it. In the order of `channels`.
    pub channels: Vec<CheckedChannel>,
    /// The actions, in the order of `actions`; the views cite them by their index.
    pub actions: Vec<CheckedAction>,
    /// What is odd but does not prevent the opening, in the order found.
    pub warnings: Vec<ConfigWarning>,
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
            CheckedActionKind::SaveAll | CheckedActionKind::Quit => false,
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
    /// The child references in a tree, in their order; deduced: all the containment references
    /// of the class, in the order of the model.
    pub tree: Option<Vec<RefId>>,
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
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckedTable {
    /// At least one column, each attribute once.
    pub columns: Vec<CheckedColumn>,
    /// The initial sort: columns of the table, each once.
    pub sort: Vec<(Shown, SortOrder)>,
}

/// A column of a table, checked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckedColumn {
    pub shown: Shown,
    /// In points; `None`: the width of its type.
    pub width: Option<u32>,
    /// `None`: the alignment of its type.
    pub align: Option<Align>,
    /// Only for a date or a date-time.
    pub format: Option<DatePattern>,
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
    pub content: CheckedContent,
}

/// The content of the window, checked: a tree of splits whose leaves are views.
#[derive(Debug, Clone, PartialEq)]
pub enum CheckedContent {
    Split(CheckedSplit),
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
    /// The entries of its context menu.
    pub context_menu: Vec<CheckedMenuEntry>,
}

/// A view that shows the objects of a list in a table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckedTableView {
    pub id: String,
    /// The containment references from the root, all single but the last, a list.
    pub data: Vec<RefId>,
    /// The class shown: the type of the list.
    pub class: ClassId,
    /// The entries of its toolbar.
    pub toolbar: Vec<CheckedMenuEntry>,
    /// The entries of its context menu.
    pub context_menu: Vec<CheckedMenuEntry>,
}

impl CheckedContent {
    /// The views of the tree, depth first, in the order of `app.json`.
    pub fn views(&self) -> Vec<&CheckedView> {
        let mut views = Vec::new();
        self.collect_views(&mut views);
        views
    }

    /// The table views of the tree, depth first, in the order of `app.json`.
    pub fn table_views(&self) -> Vec<&CheckedTableView> {
        self.views()
            .into_iter()
            .filter_map(|view| match view {
                CheckedView::Table(table) => Some(table),
                CheckedView::Empty { .. } | CheckedView::Form { .. } | CheckedView::Tree(_) => None,
            })
            .collect()
    }

    /// The tree views of the tree, depth first, in the order of `app.json`.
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

    fn collect_views<'a>(&'a self, views: &mut Vec<&'a CheckedView>) {
        match self {
            CheckedContent::View(view) => views.push(view),
            CheckedContent::Split(split) => {
                for child in &split.children {
                    child.collect_views(views);
                }
            }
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
/// declare a section does not hide that of a class higher up.
impl CheckedApp {
    /// The label of the objects of `class`; `None`: the label of their class.
    pub fn label_of(&self, model: &Model, class: ClassId) -> Option<&CheckedLabel> {
        nearest_section(&self.presentations, model, class, |p| p.label.as_ref())
    }

    /// The table of `class`; `None`: its columns are deduced from the model.
    pub fn table_of(&self, model: &Model, class: ClassId) -> Option<&CheckedTable> {
        nearest_section(&self.presentations, model, class, |p| p.table.as_ref())
    }

    /// The form of `class`; `None`: it is deduced from the model.
    pub fn form_of(&self, model: &Model, class: ClassId) -> Option<&CheckedGrid> {
        nearest_section(&self.presentations, model, class, |p| p.form.as_ref())
    }

    /// The child references of an object of `class` in a tree, in their order: those of the
    /// nearest class that declares its tree, else all the containment references of `class`.
    pub fn tree_children(&self, model: &Model, class: ClassId) -> Vec<RefId> {
        tree_children(&self.presentations, model, class)
    }

    /// The icon of the objects of `class`; `None`: they have no icon.
    pub fn icon_of(&self, model: &Model, class: ClassId) -> Option<&CheckedIconSection> {
        nearest_section(&self.presentations, model, class, |p| p.icon.as_ref())
    }

    /// The description of the attribute `attr` for the objects of `class`: the entry of the
    /// nearest class that describes it, `class` itself then its ancestors, taken as a whole.
    /// `None`: the attribute can be edited, and all its values are formatted.
    pub fn feature_of(
        &self,
        model: &Model,
        class: ClassId,
        attr: AttrId,
    ) -> Option<&CheckedFeature> {
        nearest_section(&self.presentations, model, class, |p| {
            p.features.iter().find(|f| f.attr == attr)
        })
    }
}

/// The section of the nearest class that declares it, `class` itself then its ancestors,
/// nearest first. `section` picks the section in a presentation: a closure, the equivalent of a
/// `Function<CheckedPresentation, Optional<T>>` in Java. The lifetime `'a` says that the section
/// returned is borrowed from `presentations`, like a C++ reference that must not outlive its
/// object.
fn nearest_section<'a, T>(
    presentations: &'a HashMap<ClassId, CheckedPresentation>,
    model: &Model,
    class: ClassId,
    section: impl Fn(&'a CheckedPresentation) -> Option<&'a T>,
) -> Option<&'a T> {
    std::iter::once(class)
        .chain(model.class(class).ancestors())
        .find_map(|c| presentations.get(&c).and_then(&section))
}

/// The child references of an object of `class` in a tree: those that the nearest `tree`
/// declares (see [`nearest_section`]), or else all its containment references, inherited ones
/// first. Shared by the check of the actions of a tree and by the tree of the presentation
/// layer.
fn tree_children(
    presentations: &HashMap<ClassId, CheckedPresentation>,
    model: &Model,
    class: ClassId,
) -> Vec<RefId> {
    match nearest_section(presentations, model, class, |p| p.tree.as_ref()) {
        Some(children) => children.clone(),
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
    /// Checks the application against its model: the root must be a concrete class, each
    /// target a branch of the model, and each source must fill its own branch; the view, the
    /// presentations and the labels must name what the model has. Gives all the errors found,
    /// in the order of the file.
    pub fn check(&self, model: &Model) -> Result<CheckedApp, Vec<ConfigError>> {
        let mut errors = Vec::new();
        let mut warnings = Vec::new();
        check_languages(&self.languages, &mut errors);
        // A set: each key of each language is looked up in it.
        // The key of the title of the window, those of the labels of the actions and of the
        // sources, those of the templates, those of the texts of the values described and those
        // of the messages of the constraints of the model may be free too.
        let mut cited: HashSet<&str> = form_label_keys(&self.presentations).into_iter().collect();
        cited.extend(self.window.title.as_deref());
        cited.extend(self.actions.iter().filter_map(ActionDef::label));
        cited.extend(
            self.sources
                .iter()
                .filter_map(|s| s.file_def().label.as_deref()),
        );
        // The labels of the menus: of the menu bar, and of the toolbars and context menus.
        if let Some(menu) = &self.window.menu {
            cited.extend(MenuEntryDef::label_keys(menu));
        }
        for view in content_views(&self.window.content) {
            cited.extend(MenuEntryDef::label_keys(view.widget.toolbar()));
            cited.extend(MenuEntryDef::label_keys(view.widget.context_menu()));
        }
        cited.extend(
            self.presentations
                .iter()
                .filter_map(|p| p.label.as_ref()?.text.as_deref()),
        );
        cited.extend(
            self.presentations
                .iter()
                .flat_map(|p| &p.features)
                .flat_map(|f| &f.values)
                .map(|v| v.label.as_str()),
        );
        cited.extend(model.constraints().iter().filter_map(|c| c.message()));
        let labels = check_labels(
            &self.labels,
            &self.languages,
            model,
            &cited,
            &mut errors,
            &mut warnings,
        );

        let root = match model.class_id(&self.model.root) {
            None => {
                errors.push(ConfigError::UnknownRoot {
                    class: self.model.root.clone(),
                });
                None
            }
            Some(class) if model.class(class).is_abstract() => {
                errors.push(ConfigError::AbstractRoot {
                    class: self.model.root.clone(),
                });
                None
            }
            Some(class) => Some(class),
        };

        let sources = check_sources(&self.sources, model, root, &mut errors);
        let mut icons = IconTable::new(&self.icons, &mut errors);
        let presentations = check_presentations(
            &self.presentations,
            model,
            &self.languages,
            &labels,
            &mut icons,
            &mut errors,
        );
        icons.warnings(&mut warnings);
        let mut channels = check_channels(&self.channels, &mut errors);
        let (actions, by_id) = check_actions(&self.actions, &self.sources, model, &mut errors);
        let scope = ActionScope {
            actions: &actions,
            by_id,
            presentations: &presentations,
            root,
        };
        let window = check_window(
            &self.window,
            model,
            root,
            &mut channels,
            &scope,
            &mut errors,
        );
        check_window_shortcuts(&actions, self.window.menu.is_none(), &mut errors);
        channel_warnings(&channels, &mut warnings);

        match (root, window) {
            (Some(root), Some(window)) if errors.is_empty() => Ok(CheckedApp {
                id: self.id.clone(),
                name: self.name.clone(),
                languages: self.languages.clone(),
                labels,
                icons: icons.icons,
                root,
                sources,
                presentations,
                window,
                channels,
                actions,
                warnings,
            }),
            _ => Err(errors),
        }
    }
}

/// Checks the declared channels: each identifier once. Gives them without sender nor receiver;
/// the check of the window fills them.
fn check_channels(defs: &[ChannelDef], errors: &mut Vec<ConfigError>) -> Vec<CheckedChannel> {
    let mut channels: Vec<CheckedChannel> = Vec::new();
    for (index, def) in defs.iter().enumerate() {
        let earlier = defs[..index].iter().filter(|d| d.id == def.id).count();
        // Reported once, at the second declaration.
        if earlier == 1 {
            errors.push(ConfigError::DuplicateChannel {
                channel: def.id.clone(),
            });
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
    errors: &mut Vec<ConfigError>,
) {
    let unknown = |channel: &str| ConfigError::UnknownChannel {
        view: view.to_owned(),
        channel: channel.to_owned(),
    };
    if let Some(send) = widget.send() {
        match channels.iter_mut().find(|c| c.id == send) {
            Some(channel) => channel.senders.push(view.to_owned()),
            None => errors.push(unknown(send)),
        }
    }
    let receive = widget.receive();
    for (index, name) in receive.iter().enumerate() {
        let earlier = receive[..index].iter().filter(|n| *n == name).count();
        // Reported once, at the second occurrence.
        if earlier == 1 {
            errors.push(ConfigError::DuplicateReceive {
                view: view.to_owned(),
                channel: name.clone(),
            });
        }
        if earlier > 0 {
            continue;
        }
        match channels.iter_mut().find(|c| c.id == *name) {
            Some(channel) => channel.receivers.push(view.to_owned()),
            None => errors.push(unknown(name)),
        }
    }
}

/// The warnings of the channels: received but never sent, or not used at all. A channel sent
/// but not received is normal: a master whose details will come later.
fn channel_warnings(channels: &[CheckedChannel], warnings: &mut Vec<ConfigWarning>) {
    for channel in channels {
        match (channel.senders.is_empty(), channel.receivers.is_empty()) {
            (true, false) => warnings.push(ConfigWarning::ChannelWithoutSender {
                channel: channel.id.clone(),
            }),
            (true, true) => warnings.push(ConfigWarning::UnusedChannel {
                channel: channel.id.clone(),
            }),
            (false, _) => {}
        }
    }
}

fn check_languages(languages: &[String], errors: &mut Vec<ConfigError>) {
    if languages.is_empty() {
        errors.push(ConfigError::NoLanguage);
    }
    for (index, lang) in languages.iter().enumerate() {
        // Reported once, at the second occurrence.
        if languages[..index].iter().filter(|l| *l == lang).count() == 1 {
            errors.push(ConfigError::DuplicateLanguage { lang: lang.clone() });
        }
    }
}

fn check_sources(
    defs: &[SourceDef],
    model: &Model,
    root: Option<ClassId>,
    errors: &mut Vec<ConfigError>,
) -> Vec<CheckedSource> {
    let mut sources: Vec<CheckedSource> = Vec::new();
    let defs: Vec<&FileSourceDef> = defs.iter().map(SourceDef::file_def).collect();
    for (index, &source) in defs.iter().enumerate() {
        // An identifier used several times is reported once, at its second use.
        let earlier = defs[..index].iter().filter(|s| s.id == source.id).count();
        if earlier == 1 {
            errors.push(ConfigError::DuplicateSource {
                id: source.id.clone(),
            });
        }
        // Without a root, no target can be resolved.
        let Some(root) = root else { continue };
        match resolve_target(model, root, source) {
            Ok(target) => {
                for other in &sources {
                    if other.target.contains(&target) || target.contains(&other.target) {
                        errors.push(ConfigError::SourceConflict {
                            first: other.id.clone(),
                            second: source.id.clone(),
                        });
                    }
                }
                sources.push(CheckedSource {
                    id: source.id.clone(),
                    format: source.format,
                    file: source.file.clone(),
                    label: source.label.clone(),
                    target,
                    read_only: source.read_only,
                });
            }
            Err(error) => errors.push(error),
        }
    }
    sources
}

/// Why a path `/r1/…/rn` of the model cannot be followed.
enum PathError {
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

/// Follows a path `/r1/…/rn` of containment references from the class of the root: all the
/// references but the last must be single. With `abstract_allowed` false, a reference whose
/// type is abstract cannot be traversed either. Gives the references.
fn follow(
    model: &Model,
    root: ClassId,
    path: &str,
    abstract_allowed: bool,
) -> Result<Vec<RefId>, PathError> {
    // `/annuaire/personnes` gives `annuaire` and `personnes`; an empty segment (`//`, or a
    // trailing `/`) is refused.
    let segments: Vec<&str> = path
        .strip_prefix('/')
        .ok_or(PathError::Invalid)?
        .split('/')
        .collect();
    if segments.iter().any(|s| s.is_empty()) {
        return Err(PathError::Invalid);
    }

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
fn resolve_target(
    model: &Model,
    root: ClassId,
    source: &FileSourceDef,
) -> Result<TargetPath, ConfigError> {
    if source.target == "/" {
        return Ok(TargetPath {
            refs: Vec::new(),
            shape: Shape::root(root),
        });
    }
    // An intermediate object is created by the application when it opens, if no source
    // provides it: there must be one at most, of a known class.
    let refs = follow(model, root, &source.target, false).map_err(|error| {
        let id = source.id.clone();
        match error {
            PathError::Invalid => ConfigError::InvalidTarget {
                source: id,
                target: source.target.clone(),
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
    errors: &mut Vec<ConfigError>,
) -> Option<CheckedWindow> {
    for (key, value) in [("width", window.width), ("height", window.height)] {
        if let Some(value) = value
            && !(MIN_WINDOW_SIZE..=MAX_WINDOW_SIZE).contains(&value)
        {
            errors.push(ConfigError::WindowSize { key, value });
        }
    }
    let menu = window
        .menu
        .as_ref()
        .map(|entries| check_entries(MenuPlace::MenuBar, entries, true, scope, errors));
    let mut seen = Seen {
        ids: Vec::new(),
        channels,
        scope,
    };
    let content = check_content(&window.content, model, root, &mut seen, errors)?;
    Some(CheckedWindow {
        title: window.title.clone(),
        width: window.width,
        height: window.height,
        menu,
        content,
    })
}

/// The views of `content`, depth first, in the order of `app.json`.
fn content_views(content: &Content) -> Vec<&ViewDef> {
    match content {
        Content::View(view) => vec![view],
        Content::Split(split) => split.children.iter().flat_map(content_views).collect(),
    }
}

/// What the check of the window gathers while it goes through the tree.
struct Seen<'a> {
    /// The identifiers of the views and splits met so far.
    ids: Vec<String>,
    /// The declared channels, whose senders and receivers are added view by view.
    channels: &'a mut [CheckedChannel],
    /// The actions, which the widgets cite.
    scope: &'a ActionScope<'a>,
}

/// Checks a content of the window and, for a split, its children, at any depth: the
/// identifiers are unique among the views and the splits. Every error is reported; `None` if
/// one was found in this content.
fn check_content(
    content: &Content,
    model: &Model,
    root: Option<ClassId>,
    seen: &mut Seen,
    errors: &mut Vec<ConfigError>,
) -> Option<CheckedContent> {
    let id = content.id();
    // Reported once, at the second use.
    if seen.ids.iter().filter(|i| *i == id).count() == 1 {
        errors.push(ConfigError::DuplicateContentId { id: id.to_owned() });
    }
    seen.ids.push(id.to_owned());
    match content {
        Content::View(view) => {
            check_widget_channels(&view.id, &view.widget, seen.channels, errors);
            let mut checked = check_view(view, model, root, errors);
            check_widget_actions(view, checked.as_mut(), model, seen.scope, errors);
            checked.map(CheckedContent::View)
        }
        Content::Split(split) => {
            check_split(split, model, root, seen, errors).map(CheckedContent::Split)
        }
    }
}

/// Checks a split: at least two children, and weights, if given, one per child, each finite
/// and strictly positive; then its children. `None` if an error was found in the split or in
/// one of its children.
fn check_split(
    split: &SplitDef,
    model: &Model,
    root: Option<ClassId>,
    seen: &mut Seen,
    errors: &mut Vec<ConfigError>,
) -> Option<CheckedSplit> {
    let error_count = errors.len();
    let count = split.children.len();
    if count < 2 {
        errors.push(ConfigError::SplitChildren {
            split: split.id.clone(),
            count,
        });
    }
    let weights = match &split.weights {
        None => vec![1.0; count],
        Some(weights) => {
            if weights.len() != count {
                errors.push(ConfigError::SplitWeightCount {
                    split: split.id.clone(),
                    children: count,
                    weights: weights.len(),
                });
            }
            for (index, weight) in weights.iter().enumerate() {
                if !(weight.is_finite() && *weight > 0.0) {
                    errors.push(ConfigError::SplitWeightValue {
                        split: split.id.clone(),
                        index,
                    });
                }
            }
            weights.clone()
        }
    };
    let split_ok = errors.len() == error_count;
    // The children are checked even if the split itself is wrong, so that all the errors are
    // reported. `collect` into an `Option<Vec<_>>` gives `None` if one child is `None`.
    let children: Vec<Option<CheckedContent>> = split
        .children
        .iter()
        .map(|child| check_content(child, model, root, seen, errors))
        .collect();
    let children: Option<Vec<CheckedContent>> = children.into_iter().collect();
    if !split_ok {
        return None;
    }
    Some(CheckedSplit {
        id: split.id.clone(),
        direction: split.direction,
        weights,
        children: children?,
    })
}

/// Checks a view: the data of a table, and the class of a form, if declared. Which keys each
/// widget has was checked by serde. `None` if an error was found, or if the data of a table
/// cannot be followed for lack of a root (an error already reported).
fn check_view(
    view: &ViewDef,
    model: &Model,
    root: Option<ClassId>,
    errors: &mut Vec<ConfigError>,
) -> Option<CheckedView> {
    let id = view.id.clone();
    let checked = match &view.widget {
        Widget::Empty(_) => Ok(CheckedView::Empty { id }),
        Widget::Form(form) => {
            let banner = form.banner.unwrap_or(true);
            match &form.class {
                None => Ok(CheckedView::Form {
                    id,
                    class: None,
                    banner,
                }),
                // An abstract class is accepted: the objects shown will have a concrete subclass.
                Some(name) => match model.class_id(name) {
                    Some(class) => Ok(CheckedView::Form {
                        id,
                        class: Some(class),
                        banner,
                    }),
                    None => Err(ConfigError::UnknownFormClass {
                        view: id,
                        class: name.clone(),
                    }),
                },
            }
        }
        Widget::Table(table) => {
            check_table_data(&id, &table.data, model, root?).map(CheckedView::Table)
        }
        Widget::Tree(tree) => {
            let expand_levels = tree.expand_levels.unwrap_or(DEFAULT_EXPAND_LEVELS);
            // Reported before the data, which needs the root.
            let levels_ok = expand_levels <= MAX_EXPAND_LEVELS;
            if !levels_ok {
                errors.push(ConfigError::ExpandLevels {
                    view: id.clone(),
                    value: expand_levels,
                });
            }
            let (data, class) = check_tree_data(&id, &tree.data, model, root?)
                .map_err(|e| errors.push(e))
                .ok()?;
            if !levels_ok {
                return None;
            }
            Ok(CheckedView::Tree(CheckedTreeView {
                id,
                data,
                class,
                expand_levels,
                context_menu: Vec::new(),
            }))
        }
    };
    checked.map_err(|e| errors.push(e)).ok()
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
        class: last.target(),
        data,
        toolbar: Vec::new(),
        context_menu: Vec::new(),
    })
}

fn check_presentations(
    defs: &[PresentationDef],
    model: &Model,
    languages: &[String],
    labels: &Labels,
    icons: &mut IconTable,
    errors: &mut Vec<ConfigError>,
) -> HashMap<ClassId, CheckedPresentation> {
    let mut presentations = HashMap::new();
    for def in defs {
        let Some(class) = model.class_id(&def.class) else {
            errors.push(ConfigError::UnknownPresentationClass {
                class: def.class.clone(),
            });
            continue;
        };
        let table = def
            .table
            .as_ref()
            .and_then(|table| check_table(model, class, &table.columns, &table.sort, errors));
        let form = def
            .form
            .as_ref()
            .and_then(|form| check_form(model, class, form, errors));
        let label = def
            .label
            .as_ref()
            .and_then(|label| check_label(model, class, label, languages, labels, errors));
        let tree = def
            .tree
            .as_ref()
            .and_then(|tree| check_tree_children(model, class, &tree.children, errors));
        let features = check_features(model, class, &def.features, languages, labels, errors);
        let icon = def
            .icon
            .as_ref()
            .and_then(|icon| icons.check_section(model, class, icon, errors));
        let presentation = CheckedPresentation {
            label,
            tree,
            table,
            form,
            features,
            icon,
        };
        if presentations.insert(class, presentation).is_some() {
            errors.push(ConfigError::DuplicatePresentation {
                class: def.class.clone(),
            });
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
    errors: &mut Vec<ConfigError>,
) -> Option<CheckedLabel> {
    let class_name = || model.class(class).name().to_owned();
    let path = match (&label.path, &label.text) {
        (Some(path), None) => path,
        (None, Some(key)) => {
            return check_template(model, class, key, languages, labels, errors)
                .map(CheckedLabel::Template);
        }
        _ => {
            errors.push(ConfigError::LabelPathOrText {
                class: class_name(),
            });
            return None;
        }
    };
    let Some(shown) = resolve_shown(model, class, path) else {
        errors.push(ConfigError::UnknownLabelAttribute {
            class: class_name(),
            path: path.clone(),
        });
        return None;
    };
    if let Shown::Attribute(attr) = shown
        && model.attribute(attr).attr_type() == AttrType::Boolean
    {
        errors.push(ConfigError::BooleanLabel {
            class: class_name(),
            path: path.clone(),
        });
        return None;
    }
    Some(CheckedLabel::Value(shown))
}

/// Checks the children of the tree of `class`: containment references of the class, each once.
/// `None` if an error was found.
fn check_tree_children(
    model: &Model,
    class: ClassId,
    children: &[TreeChildDef],
    errors: &mut Vec<ConfigError>,
) -> Option<Vec<RefId>> {
    let error_count = errors.len();
    let mut refs: Vec<RefId> = Vec::new();
    let class_name = || model.class(class).name().to_owned();
    for child in children {
        match model.class(class).reference(&child.reference) {
            None => errors.push(ConfigError::UnknownTreeChild {
                class: class_name(),
                reference: child.reference.clone(),
            }),
            Some(id) if !model.reference(id).is_containment() => {
                errors.push(ConfigError::NotContainment {
                    class: class_name(),
                    reference: child.reference.clone(),
                });
            }
            Some(id) if refs.contains(&id) => errors.push(ConfigError::DuplicateTreeChild {
                class: class_name(),
                reference: child.reference.clone(),
            }),
            Some(id) => refs.push(id),
        }
    }
    (errors.len() == error_count).then_some(refs)
}

/// Checks the columns and the sort of the table of `class`. `None` if an error was found.
fn check_table(
    model: &Model,
    class: ClassId,
    columns: &[ColumnDef],
    sort: &[SortDef],
    errors: &mut Vec<ConfigError>,
) -> Option<CheckedTable> {
    let class_name = model.class(class).name();
    let error_count = errors.len();
    if columns.is_empty() {
        errors.push(ConfigError::NoColumn {
            class: class_name.to_owned(),
        });
    }
    let mut checked: Vec<CheckedColumn> = Vec::new();
    for column in columns {
        let named = |path: &str| (class_name.to_owned(), path.to_owned());
        let Some(shown) = resolve_shown(model, class, &column.path) else {
            let (class, path) = named(&column.path);
            errors.push(ConfigError::UnknownColumn { class, path });
            continue;
        };
        if checked.iter().any(|c| c.shown == shown) {
            let (class, path) = named(&column.path);
            errors.push(ConfigError::DuplicateColumn { class, path });
            continue;
        }
        if let Some(width) = column.width
            && !(MIN_COLUMN_WIDTH..=MAX_COLUMN_WIDTH).contains(&width)
        {
            let (class, path) = named(&column.path);
            errors.push(ConfigError::ColumnWidth { class, path, width });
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
                    errors.push(ConfigError::FormatNotDate { class, path });
                    return None;
                }
            };
            DatePattern::parse(pattern, with_time)
                .map_err(|error| {
                    let (class, path) = named(&column.path);
                    errors.push(ConfigError::InvalidPattern {
                        class,
                        path,
                        pattern: pattern.clone(),
                        error,
                    });
                })
                .ok()
        });
        checked.push(CheckedColumn {
            shown,
            width: column.width,
            align: column.align,
            format,
        });
    }

    let mut criteria: Vec<(Shown, SortOrder)> = Vec::new();
    for criterion in sort {
        let column = resolve_shown(model, class, &criterion.path)
            .filter(|&shown| checked.iter().any(|c| c.shown == shown));
        let Some(shown) = column else {
            errors.push(ConfigError::UnknownSortColumn {
                class: class_name.to_owned(),
                path: criterion.path.clone(),
            });
            continue;
        };
        if criteria.iter().any(|&(s, _)| s == shown) {
            errors.push(ConfigError::DuplicateSort {
                class: class_name.to_owned(),
                path: criterion.path.clone(),
            });
            continue;
        }
        criteria.push((shown, criterion.order));
    }
    (errors.len() == error_count).then_some(CheckedTable {
        columns: checked,
        sort: criteria,
    })
}

/// The actions, as the check of the widgets sees them.
struct ActionScope<'a> {
    /// The actions checked without error, in the order of `actions`.
    actions: &'a [CheckedAction],
    /// For each identifier of `actions`, the index of its action in `actions`, or `None` if it
    /// has an error (already reported).
    by_id: HashMap<&'a str, Option<usize>>,
    presentations: &'a HashMap<ClassId, CheckedPresentation>,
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
    errors: &mut Vec<ConfigError>,
) -> (Vec<CheckedAction>, HashMap<&'a str, Option<usize>>) {
    let mut actions = Vec::new();
    let mut by_id: HashMap<&str, Option<usize>> = HashMap::new();
    for (index, def) in defs.iter().enumerate() {
        let earlier = defs[..index].iter().filter(|d| d.id() == def.id()).count();
        // Reported once, at the second declaration.
        if earlier == 1 {
            errors.push(ConfigError::DuplicateAction {
                id: def.id().to_owned(),
            });
        }
        if earlier > 0 {
            continue;
        }
        let error_count = errors.len();
        let kind = check_action_kind(def, sources, model, errors);
        let shortcut = def.shortcut().and_then(|text| {
            let shortcut = Shortcut::parse(text);
            if shortcut.is_none() {
                errors.push(ConfigError::InvalidShortcut {
                    action: def.id().to_owned(),
                    shortcut: text.to_owned(),
                });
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
    errors: &mut Vec<ConfigError>,
) -> Option<CheckedActionKind> {
    let action = def.id();
    let class_id = |name: &str, errors: &mut Vec<ConfigError>| {
        let class = model.class_id(name);
        if class.is_none() {
            errors.push(ConfigError::UnknownActionClass {
                action: action.to_owned(),
                class: name.to_owned(),
            });
        }
        class
    };
    // The index of the source named by an action on a source; `Some(None)` without a name. When
    // the application is checked, its sources are those of `sources`, in the same order.
    let source_of = |def: &SourceActionDef, errors: &mut Vec<ConfigError>| match &def.source {
        None => Some(None),
        Some(name) => {
            let index = sources.iter().position(|s| s.file_def().id == *name);
            if index.is_none() {
                errors.push(ConfigError::UnknownActionSource {
                    action: action.to_owned(),
                    source: name.clone(),
                });
            }
            index.map(Some)
        }
    };
    let on_source = |op, def, errors: &mut Vec<ConfigError>| {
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
        ActionDef::Delete(delete) => match &delete.class {
            None => Some(CheckedActionKind::Delete { class: None }),
            Some(name) => {
                class_id(name, errors).map(|class| CheckedActionKind::Delete { class: Some(class) })
            }
        },
        ActionDef::Create(create) => {
            let owner = class_id(&create.owner, errors);
            // The declared class is looked up even without owner, so that all the errors are
            // reported.
            let declared = create.class.as_ref().map(|name| class_id(name, errors));
            let owner = owner?;
            let declared = declared.map(|class| class.ok_or(())).transpose().ok()?;
            let Some(reference) = model.class(owner).reference(&create.reference) else {
                errors.push(ConfigError::UnknownActionReference {
                    action: action.to_owned(),
                    class: create.owner.clone(),
                    reference: create.reference.clone(),
                });
                return None;
            };
            if !model.reference(reference).is_containment() {
                errors.push(ConfigError::NotContainment {
                    class: create.owner.clone(),
                    reference: create.reference.clone(),
                });
                return None;
            }
            let target = model.reference(reference).target();
            let class = declared.unwrap_or(target);
            if !model.is_subclass_of(class, target) {
                errors.push(ConfigError::ActionClassMismatch {
                    action: action.to_owned(),
                    class: model.class(class).name().to_owned(),
                    reference: create.reference.clone(),
                });
                return None;
            }
            if model.class(class).is_abstract() {
                errors.push(ConfigError::AbstractActionClass {
                    action: action.to_owned(),
                    class: model.class(class).name().to_owned(),
                });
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
/// Fills the toolbar and the context menu of the checked view, if any.
fn check_widget_actions(
    view: &ViewDef,
    checked: Option<&mut CheckedView>,
    model: &Model,
    scope: &ActionScope,
    errors: &mut Vec<ConfigError>,
) {
    let id = view.id.as_str();
    let place = MenuPlace::View(id);
    let toolbar = check_entries(place, view.widget.toolbar(), true, scope, errors);
    let context_menu = check_entries(place, view.widget.context_menu(), true, scope, errors);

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
            match (checked, action.kind) {
                (CheckedView::Table(table), kind) if !table_accepts(table, kind, model, scope) => {
                    let (view, action) = error();
                    errors.push(ConfigError::TableActionMismatch { view, action });
                }
                (
                    CheckedView::Tree(_),
                    CheckedActionKind::Create {
                        owner, reference, ..
                    },
                ) if !tree_children(scope.presentations, model, owner).contains(&reference) => {
                    let (view, action) = error();
                    errors.push(ConfigError::TreeActionHidden { view, action });
                }
                _ => {}
            }
        }
    }

    // A shortcut once among the actions of the widget, reported once. Those of the actions of
    // the window are unique among all the actions: see `check_window_shortcuts`.
    let mut shortcuts: Vec<Shortcut> = Vec::new();
    let mut reported: Vec<Shortcut> = Vec::new();
    let widget_shortcuts = proposed
        .iter()
        .map(|&i| &scope.actions[i])
        .filter(|action| action.kind.needs_widget())
        .filter_map(|action| action.shortcut);
    for shortcut in widget_shortcuts {
        if !shortcuts.contains(&shortcut) {
            shortcuts.push(shortcut);
        } else if !reported.contains(&shortcut) {
            reported.push(shortcut);
            errors.push(ConfigError::DuplicateShortcut {
                view: id.to_owned(),
                shortcut: shortcut.to_string(),
            });
        }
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

/// Where a list of entries is: the widget of a view, or the menu bar. Its errors name it.
#[derive(Debug, Clone, Copy)]
enum MenuPlace<'a> {
    View(&'a str),
    MenuBar,
}

impl MenuPlace<'_> {
    fn unknown_action(self, action: &str) -> ConfigError {
        let action = action.to_owned();
        match self {
            MenuPlace::View(view) => ConfigError::UnknownAction {
                view: view.to_owned(),
                action,
            },
            MenuPlace::MenuBar => ConfigError::MenuBarUnknownAction { action },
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
        }
    }
}

/// Checks a list of entries at `place`, and the menus it holds, at any depth: each action
/// declared, once in a list (but maybe in two lists), each menu with an entry, `Languages` in a
/// menu. In the menu bar, `first_level` holds menus only, and no action needs a widget. Gives
/// the entries checked; an entry with an error is left out.
fn check_entries(
    place: MenuPlace<'_>,
    entries: &[MenuEntryDef],
    first_level: bool,
    scope: &ActionScope,
    errors: &mut Vec<ConfigError>,
) -> Vec<CheckedMenuEntry> {
    let in_bar = matches!(place, MenuPlace::MenuBar);
    let mut checked = Vec::new();
    // The actions cited by this list, to report one cited twice.
    let mut cited: Vec<&str> = Vec::new();
    for entry in entries {
        // At the first level of the menu bar, only menus.
        if in_bar && first_level {
            let kind = match entry {
                MenuEntryDef::Menu(_) => None,
                MenuEntryDef::Item(_) => Some("Item"),
                MenuEntryDef::Separator(_) => Some("Separator"),
                MenuEntryDef::Languages(_) => Some("Languages"),
            };
            if let Some(entry) = kind {
                errors.push(ConfigError::MenuBarNotMenu { entry });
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
                    errors.push(place.duplicate_action(name));
                }
                if earlier > 0 {
                    continue;
                }
                match scope.by_id.get(name) {
                    None => errors.push(place.unknown_action(name)),
                    // An action with an error, already reported.
                    Some(None) => {}
                    Some(&Some(index)) if in_bar && scope.actions[index].kind.needs_widget() => {
                        errors.push(ConfigError::MenuBarWidgetAction {
                            action: name.to_owned(),
                        });
                    }
                    Some(&Some(index)) => checked.push(CheckedMenuEntry::Item(index)),
                }
            }
            MenuEntryDef::Menu(menu) => {
                if menu.entries.is_empty() {
                    errors.push(place.empty_menu(&menu.label));
                }
                let entries = check_entries(place, &menu.entries, false, scope, errors);
                checked.push(CheckedMenuEntry::Menu {
                    label: menu.label.clone(),
                    entries,
                });
            }
            MenuEntryDef::Separator(_) => checked.push(CheckedMenuEntry::Separator),
            MenuEntryDef::Languages(_) => match place {
                MenuPlace::View(view) if first_level => {
                    errors.push(ConfigError::LanguagesOutsideMenu {
                        view: view.to_owned(),
                    });
                }
                _ => checked.push(CheckedMenuEntry::Languages),
            },
        }
    }
    checked
}

/// Checks the shortcuts of the actions of the window: each one is the shortcut of no other
/// action, whatever it is. Without a declared menu bar (`default_bar`), the default one counts
/// as an action `SaveAll` of shortcut Ctrl+S, which a declared `SaveAll` may share: both do the
/// same.
fn check_window_shortcuts(
    actions: &[CheckedAction],
    default_bar: bool,
    errors: &mut Vec<ConfigError>,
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
            errors.push(ConfigError::WindowShortcutTaken {
                shortcut: shortcut.to_string(),
                actions: names,
            });
        }
    }
}

/// `true` if an action of kind `kind` can apply to the list of a table: a creation in its list,
/// held by an object of the owner of the action; a deletion of a class related to the class of
/// the list. An action of the window applies anywhere.
fn table_accepts(
    table: &CheckedTableView,
    kind: CheckedActionKind,
    model: &Model,
    scope: &ActionScope,
) -> bool {
    match kind {
        CheckedActionKind::Create {
            owner, reference, ..
        } => {
            let list = *table.data.last().expect("at least one segment");
            // The declared class of the object that holds the list: the type of the reference
            // before the last one, or the class of the root.
            let holder = match table.data.len() {
                1 => scope.root,
                n => Some(model.reference(table.data[n - 2]).target()),
            };
            list == reference && holder.is_some_and(|holder| model.is_subclass_of(holder, owner))
        }
        CheckedActionKind::Delete { class: None }
        | CheckedActionKind::Source { .. }
        | CheckedActionKind::SaveAll
        | CheckedActionKind::Quit => true,
        CheckedActionKind::Delete { class: Some(class) } => {
            model.is_subclass_of(class, table.class) || model.is_subclass_of(table.class, class)
        }
    }
}
