//! The check of `app.json` against its model: the languages, the class of the root, the target
//! of each source and the conflicts between sources, the presentations, the splits and views of
//! the window, and the labels. Every error is reported, not only the first one.

use std::collections::{HashMap, HashSet};

use ortelia_model::builder::{DataPath, PathSegment};
use ortelia_model::fragment::Shape;
use ortelia_model::metamodel::{AttrId, AttrType, ClassId, Model, RefId};

use crate::app::{
    Align, AppFile, ChannelDef, ColumnDef, ConfigError, ConfigWarning, Content,
    DEFAULT_EXPAND_LEVELS, Direction, MAX_COLUMN_WIDTH, MAX_EXPAND_LEVELS, MAX_WINDOW_SIZE,
    MIN_COLUMN_WIDTH, MIN_WINDOW_SIZE, PresentationDef, SortDef, SortOrder, SourceDef,
    SourceFormat, SplitDef, TreeChildDef, ViewDef, Widget, WindowDef,
};
use crate::form::{CheckedGrid, check_form, form_label_keys};
use crate::labels::{Labels, check_labels};
use crate::pattern::DatePattern;

/// An application checked against its model, with names resolved to model identifiers.
#[derive(Debug, Clone, PartialEq)]
pub struct CheckedApp {
    pub id: String,
    pub name: String,
    /// The languages, the current one first.
    pub languages: Vec<String>,
    pub labels: Labels,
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
    /// What is odd but does not prevent the opening, in the order found.
    pub warnings: Vec<ConfigWarning>,
}

/// A source checked against the model.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckedSource {
    pub id: String,
    pub format: SourceFormat,
    /// The data file, relative to the folder of `app.json`.
    pub file: String,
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

/// The presentation of a class, checked.
// `PartialEq` without `Eq`: the weights of the columns of a form are `f32`.
#[derive(Debug, Clone, PartialEq)]
pub struct CheckedPresentation {
    /// The attribute whose value names an object; `None`: the label of its class.
    pub label: Option<AttrId>,
    /// The child references in a tree, in their order; `None`: all the containment references
    /// of the class, in the order of the model.
    pub tree: Option<Vec<RefId>>,
    /// `None`: the columns are deduced from the model.
    pub table: Option<CheckedTable>,
    /// The grid of the form, every default resolved; `None`: the form is deduced from the
    /// model.
    pub form: Option<CheckedGrid>,
}

/// The table of a presentation, checked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckedTable {
    /// At least one column, each attribute once.
    pub columns: Vec<CheckedColumn>,
    /// The initial sort: attributes of columns of the table, each once.
    pub sort: Vec<(AttrId, SortOrder)>,
}

/// A column of a table, checked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckedColumn {
    pub attr: AttrId,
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
}

/// A view that shows the objects of a list in a table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckedTableView {
    pub id: String,
    /// The containment references from the root, all single but the last, a list.
    pub data: Vec<RefId>,
    /// The class shown: the type of the list.
    pub class: ClassId,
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
        // The key of the title of the window may be free too.
        let mut cited: HashSet<&str> = form_label_keys(&self.presentations).into_iter().collect();
        cited.extend(self.window.title.as_deref());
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
        let presentations = check_presentations(&self.presentations, model, &mut errors);
        let mut channels = check_channels(&self.channels, &mut errors);
        let window = check_window(&self.window, model, root, &mut channels, &mut errors);
        channel_warnings(&channels, &mut warnings);

        match (root, window) {
            (Some(root), Some(window)) if errors.is_empty() => Ok(CheckedApp {
                id: self.id.clone(),
                name: self.name.clone(),
                languages: self.languages.clone(),
                labels,
                root,
                sources,
                presentations,
                window,
                channels,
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
    for (index, source) in defs.iter().enumerate() {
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
                    target,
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
        refs.push(id);
        let reference = model.reference(id);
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
    source: &SourceDef,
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
    errors: &mut Vec<ConfigError>,
) -> Option<CheckedWindow> {
    for (key, value) in [("width", window.width), ("height", window.height)] {
        if let Some(value) = value
            && !(MIN_WINDOW_SIZE..=MAX_WINDOW_SIZE).contains(&value)
        {
            errors.push(ConfigError::WindowSize { key, value });
        }
    }
    let mut seen = Seen {
        ids: Vec::new(),
        channels,
    };
    let content = check_content(&window.content, model, root, &mut seen, errors)?;
    Some(CheckedWindow {
        title: window.title.clone(),
        width: window.width,
        height: window.height,
        content,
    })
}

/// What the check of the window gathers while it goes through the tree.
struct Seen<'a> {
    /// The identifiers of the views and splits met so far.
    ids: Vec<String>,
    /// The declared channels, whose senders and receivers are added view by view.
    channels: &'a mut [CheckedChannel],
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
            check_view(view, model, root, errors).map(CheckedContent::View)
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
        Widget::Form(form) => match &form.class {
            None => Ok(CheckedView::Form { id, class: None }),
            // An abstract class is accepted: the objects shown will have a concrete subclass.
            Some(name) => match model.class_id(name) {
                Some(class) => Ok(CheckedView::Form {
                    id,
                    class: Some(class),
                }),
                None => Err(ConfigError::UnknownFormClass {
                    view: id,
                    class: name.clone(),
                }),
            },
        },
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
    })
}

fn check_presentations(
    defs: &[PresentationDef],
    model: &Model,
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
            .and_then(|label| check_label(model, class, &label.path, errors));
        let tree = def
            .tree
            .as_ref()
            .and_then(|tree| check_tree_children(model, class, &tree.children, errors));
        let presentation = CheckedPresentation {
            label,
            tree,
            table,
            form,
        };
        if presentations.insert(class, presentation).is_some() {
            errors.push(ConfigError::DuplicatePresentation {
                class: def.class.clone(),
            });
        }
    }
    presentations
}

/// Checks the label of `class`: an attribute of the class, not a boolean. `None` if it is not.
fn check_label(
    model: &Model,
    class: ClassId,
    path: &str,
    errors: &mut Vec<ConfigError>,
) -> Option<AttrId> {
    let class_name = || model.class(class).name().to_owned();
    let Some(attr) = model.class(class).attribute(path) else {
        errors.push(ConfigError::UnknownLabelAttribute {
            class: class_name(),
            path: path.to_owned(),
        });
        return None;
    };
    if model.attribute(attr).attr_type() == AttrType::Boolean {
        errors.push(ConfigError::BooleanLabel {
            class: class_name(),
            path: path.to_owned(),
        });
        return None;
    }
    Some(attr)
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
        let Some(attr) = model.class(class).attribute(&column.path) else {
            let (class, path) = named(&column.path);
            errors.push(ConfigError::UnknownColumn { class, path });
            continue;
        };
        if checked.iter().any(|c| c.attr == attr) {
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
            let with_time = match model.attribute(attr).attr_type() {
                AttrType::Date => false,
                AttrType::DateTime => true,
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
            attr,
            width: column.width,
            align: column.align,
            format,
        });
    }

    let mut criteria: Vec<(AttrId, SortOrder)> = Vec::new();
    for criterion in sort {
        let column = model
            .class(class)
            .attribute(&criterion.path)
            .filter(|&attr| checked.iter().any(|c| c.attr == attr));
        let Some(attr) = column else {
            errors.push(ConfigError::UnknownSortColumn {
                class: class_name.to_owned(),
                path: criterion.path.clone(),
            });
            continue;
        };
        if criteria.iter().any(|&(a, _)| a == attr) {
            errors.push(ConfigError::DuplicateSort {
                class: class_name.to_owned(),
                path: criterion.path.clone(),
            });
            continue;
        }
        criteria.push((attr, criterion.order));
    }
    (errors.len() == error_count).then_some(CheckedTable {
        columns: checked,
        sort: criteria,
    })
}
