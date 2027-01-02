//! What the check gives: the application resolved to the identifiers of its model.

use std::sync::Arc;

use ortelia_model::builder::{DataPath, PathSegment};
use ortelia_model::condition::CheckedCondition;
use ortelia_model::fragment::Shape;
use ortelia_model::metamodel::{AttrId, ClassId, Model, RefId};

use super::paths::crosses_list;
use crate::app::{
    Align, Content, CsvSeparator, DecimalSeparator, Direction, RowHeight, SortOrder, SourceFormat,
};
use crate::features::CheckedFeature;
use crate::form::CheckedGrid;
use crate::icon::{CheckedColumnIcon, CheckedIconSection, IconId};
use crate::number::NumberLook;
use crate::pattern::DatePattern;
use crate::sets::SetId;
use crate::shortcut::Shortcut;
use crate::shown::{ColumnShown, Shown};
use crate::style::{CheckedStyle, CheckedStyleSection};
use crate::template::CheckedTemplate;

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
    /// The index, in [`CheckedApp::sources`](super::CheckedApp::sources), of the source whose
    /// model's imports it follows.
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
    pub(super) fn contains(&self, other: &TargetPath) -> bool {
        other.refs.starts_with(&self.refs)
    }
}

/// An action, checked against the model.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckedAction {
    pub id: String,
    /// The key of its label; `None` for an action of the window without one, shown by a text
    /// of Ortelia, or by the title of the window that it opens.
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
    /// Asks to bring the default presentations in line with the classes of the model edited.
    SyncPresentations,
    /// Adds to the model selected a package that describes the file chosen.
    ImportModel,
    /// Writes what the table that proposes it shows to a file chosen in a dialog.
    Export(ExportFormat),
    /// Opens a secondary window, or brings it to the front: its index in `CheckedApp::windows`.
    OpenWindow { window: usize },
}

/// The format of the file of an export.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportFormat {
    /// The separators of the cells and of the decimals; `None`: that of the current language.
    Csv {
        separator: Option<CsvSeparator>,
        decimal: Option<DecimalSeparator>,
    },
    Json,
    Xml,
}

impl ExportFormat {
    /// The three formats, without option.
    pub const ALL: [ExportFormat; 3] = [
        ExportFormat::Csv {
            separator: None,
            decimal: None,
        },
        ExportFormat::Json,
        ExportFormat::Xml,
    ];

    /// Its name, the same in every language.
    pub fn name(self) -> &'static str {
        match self {
            ExportFormat::Csv { .. } => "CSV",
            ExportFormat::Json => "JSON",
            ExportFormat::Xml => "XML",
        }
    }

    /// The extension of its files, without the dot.
    pub fn extension(self) -> &'static str {
        match self {
            ExportFormat::Csv { .. } => "csv",
            ExportFormat::Json => "json",
            ExportFormat::Xml => "xml",
        }
    }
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
    /// `true` for an action that acts on the selection of the widget that proposes it (a creation,
    /// a deletion, a package from a file, an action on the source of the selection), or on its
    /// rows (an export): it cannot be in the menu bar. The actions of the window need no widget:
    /// saving all, quitting, opening another window, and an action on a source that it names.
    pub fn needs_widget(&self) -> bool {
        match self {
            CheckedActionKind::Create { .. }
            | CheckedActionKind::Delete { .. }
            | CheckedActionKind::ImportModel
            | CheckedActionKind::Export(_) => true,
            CheckedActionKind::Source { source, .. } => source.is_none(),
            CheckedActionKind::SaveAll
            | CheckedActionKind::Quit
            | CheckedActionKind::ToggleDesign
            | CheckedActionKind::SyncLabels
            | CheckedActionKind::SyncPresentations
            | CheckedActionKind::OpenWindow { .. } => false,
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
    /// One menu per quantity of the model; always in a menu.
    UnitMenus,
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
            CheckedMenuEntry::Separator
            | CheckedMenuEntry::Languages
            | CheckedMenuEntry::UnitMenus => {}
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
/// [`CheckedApp::table_of`](super::CheckedApp::table_of) and the other lookups.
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
    /// The style of the row of an object; deduced: no style. Shared by the classes that inherit
    /// it: what its conditions count among the neighbours of an object is counted once.
    pub style: Option<Arc<CheckedStyleSection>>,
}

/// A child of a tree, checked: the objects reached by a path of references.
#[derive(Debug, Clone, PartialEq)]
pub struct CheckedTreeChild {
    /// The references of the path, from the class of the presentation: all single but the last.
    /// A single containment reference in a tree of the window.
    pub links: Vec<RefId>,
    /// `true`: in a tree view, the objects reached are under an intermediate node.
    pub group: bool,
    /// The icon of the intermediate node.
    pub icon: Option<IconId>,
    /// `true`: the objects reached are not shown, their own children take their place.
    pub inline: bool,
    /// The only objects reached that count: those of this class or of a subclass.
    pub class: Option<ClassId>,
    /// The condition under which the child is followed, evaluated on the object of the node.
    pub when: Option<CheckedCondition>,
}

impl CheckedTreeChild {
    /// `true` for a single containment reference without `class` nor `when`, the only child that a
    /// tree of the window accepts.
    pub(super) fn is_contained(&self, model: &Model) -> bool {
        let contained = matches!(self.links[..], [link] if model.reference(link).is_containment());
        contained && self.class.is_none() && self.when.is_none()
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
    pub options: TableOptions,
    /// Each name once, one active at most.
    pub prepared_filters: Vec<CheckedPreparedFilter>,
    /// Each property once. Empty: those of a class without this section.
    pub columns: Vec<CheckedColumn>,
    /// The initial sort: columns of the table, or attributes of the class if it has none, each once.
    pub sort: Vec<(ColumnShown, SortOrder)>,
}

impl CheckedTable {
    /// Its columns; `None` if it declares none: those of a class without this section.
    pub fn declared_columns(&self) -> Option<&[CheckedColumn]> {
        (!self.columns.is_empty()).then_some(&self.columns)
    }

    /// Its columns in a form, each with its property: those shown of the object of the row, for
    /// the form shows the one that contains it. `None` without any, as for a class without this
    /// section.
    pub fn columns_in_form(&self) -> Option<Vec<(Shown, &CheckedColumn)>> {
        let shown = self.columns.iter().filter(|column| !column.hidden);
        let own: Vec<_> = shown
            .filter_map(|column| Some((column.shown.own()?, column)))
            .collect();
        (!own.is_empty()).then_some(own)
    }
}

/// A filter ready to be chosen in a view, checked.
#[derive(Debug, Clone, PartialEq)]
pub struct CheckedPreparedFilter {
    /// Not empty.
    pub name: String,
    /// The key of its text.
    pub label: String,
    /// Chosen at the opening.
    pub active: bool,
    /// The class whose objects the condition reads; an object of another class does not meet it.
    pub class: ClassId,
    pub condition: CheckedCondition,
}

/// What a table has around its rows, and what the user can change in it.
// Independent switches, as declared: not a state machine.
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TableOptions {
    /// A text filters its rows.
    pub filter: bool,
    /// The user filters each of its columns; in a view only.
    pub column_filter: bool,
    /// The number of its rows.
    pub counter: bool,
    /// Each row begins with the icon of its object.
    pub object_icon: bool,
    /// The headers of the columns. Without them, the table is not `sortable`, not `movable` and has
    /// neither `column_filter` nor `column_choice`: these gestures are made on a header.
    pub header: bool,
    /// The user sorts it.
    pub sortable: bool,
    /// The user changes the width of its columns.
    pub resizable: bool,
    /// The user changes the order of its columns; in a view only.
    pub movable: bool,
    /// The user chooses the columns shown; in a view only.
    pub column_choice: bool,
    /// The session state keeps what the user changed; in a view only.
    pub keep_settings: bool,
    /// One row out of two is tinted.
    pub striped: bool,
    pub row_height: RowHeight,
}

/// Those of a table that declares none.
impl Default for TableOptions {
    fn default() -> TableOptions {
        TableOptions {
            filter: false,
            column_filter: false,
            counter: false,
            object_icon: false,
            header: true,
            sortable: true,
            resizable: true,
            movable: true,
            column_choice: false,
            keep_settings: true,
            striped: true,
            row_height: RowHeight::Normal,
        }
    }
}

/// A column of a table, checked.
#[derive(Debug, Clone, PartialEq)]
pub struct CheckedColumn {
    pub shown: ColumnShown,
    /// In points; `None`: the width of its type.
    pub width: Option<u32>,
    /// `None`: the alignment of its type.
    pub align: Option<Align>,
    /// Only for a date or a date-time.
    pub format: Option<DatePattern>,
    /// Only for a number.
    pub look: NumberLook,
    pub icon: Option<CheckedColumnIcon>,
    /// Shared, as that of a presentation.
    pub style: Option<Arc<CheckedStyleSection>>,
    /// `true`: its cells show their icon only. It has one.
    pub hide_value: bool,
    /// `true`: not shown at first. One column of the table at least is.
    pub hidden: bool,
}

impl CheckedColumn {
    /// The column of `shown` with the default options.
    pub fn with_defaults(shown: Shown) -> CheckedColumn {
        CheckedColumn {
            shown: shown.into(),
            width: None,
            align: None,
            format: None,
            look: NumberLook::default(),
            icon: None,
            style: None,
            hide_value: false,
            hidden: false,
        }
    }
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

/// Another window of the application, checked.
#[derive(Debug, Clone, PartialEq)]
pub struct CheckedSecondaryWindow {
    pub id: String,
    /// The key of the label of the title; `None`: the title is the identifier.
    pub title: Option<String>,
    /// In points.
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub open_at_start: bool,
    /// `None`: an empty window.
    pub content: Option<CheckedContent>,
}

/// The content of a window, checked: a tree of splits and tab stacks whose leaves are views.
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
    /// `true` if a selection received shows the tab of its object.
    pub follow_selection: bool,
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
    pub(super) fn of(content: &Content) -> CheckedTitle {
        match (content.title(), content.children().first()) {
            (Some(key), _) => CheckedTitle::Label(key.to_owned()),
            (None, Some(first)) => CheckedTitle::of(first),
            (None, None) => CheckedTitle::View(content.id().to_owned()),
        }
    }
}

/// A view, checked.
#[derive(Debug, Clone, PartialEq)]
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
    Chart(CheckedChartView),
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
    /// The tree has a button that unfolds everything.
    pub expand_all: bool,
    /// The tree has a button that puts its nodes back as at the opening.
    pub collapse_all: bool,
    /// The tree has a filter of text.
    pub filter: bool,
    /// The entries of its context menu.
    pub context_menu: Vec<CheckedMenuEntry>,
    /// The set of presentations of its children, labels and icons.
    pub set: SetId,
}

/// A view that draws the objects of a list over time.
#[derive(Debug, Clone, PartialEq)]
pub struct CheckedChartView {
    pub id: String,
    /// The class of the object received from which `data` starts; `None` for the root.
    pub from: Option<ClassId>,
    /// The containment references from there: all single but the last one, a list.
    pub data: Vec<RefId>,
    /// The lines: one for now.
    pub series: Vec<CheckedSeries>,
    pub gaps: Vec<CheckedGap>,
    pub thresholds: Vec<CheckedThreshold>,
    /// The button "Follow selection", if it has one: `true` if it is active at first.
    pub follow_selection: Option<bool>,
}

/// A line of a chart.
#[derive(Debug, Clone, PartialEq)]
pub struct CheckedSeries {
    /// The class of its objects, or a super class of theirs.
    pub class: ClassId,
    /// The date, with a time or not, that places a point.
    pub x: AttrId,
    /// The number shown.
    pub y: AttrId,
    /// What gives their colour to the points.
    pub style: Option<CheckedStyleSection>,
}

/// A level drawn across a chart.
#[derive(Debug, Clone, PartialEq)]
pub struct CheckedThreshold {
    pub level: ThresholdLevel,
    pub style: Option<CheckedStyle>,
}

/// Where the value of a threshold comes from.
#[derive(Debug, Clone, PartialEq)]
pub enum ThresholdLevel {
    /// Written in the configuration.
    Fixed {
        /// The key of its text.
        label: String,
        value: f64,
        /// The name of its unit; `None`: that of the values in the model.
        unit: Option<String>,
    },
    /// Read in the attribute `attr` of the nearest object of the class `of` that contains the
    /// objects of the list.
    Attribute { of: ClassId, attr: AttrId },
}

/// The objects that interrupt a chart.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CheckedGap {
    pub class: ClassId,
    pub start: AttrId,
    pub end: Option<AttrId>,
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
    /// The class of the object received from which `data` starts; `None` for the root of its
    /// document.
    pub from: Option<ClassId>,
    /// The containment references from there, the last one a list. The objects of the lists crossed
    /// before give each theirs, gathered.
    pub data: Vec<RefId>,
    /// The class shown: the type of the list, in the model of its document.
    pub class: ClassId,
    /// The button "Follow selection", if it has one: `true` if it is active at first.
    pub follow_selection: Option<bool>,
    /// The entries of its toolbar.
    pub toolbar: Vec<CheckedMenuEntry>,
    /// The entries of its context menu.
    pub context_menu: Vec<CheckedMenuEntry>,
    /// The set of presentations of its columns and of the texts of its values.
    pub set: SetId,
}

impl CheckedTableView {
    /// `true` if it gathers the lists of several objects.
    pub fn is_gathered(&self, model: &Model) -> bool {
        crosses_list(&self.data, model)
    }
}

impl CheckedWindow {
    /// The views of the window, depth first, in the order of `app.json`.
    pub fn views(&self) -> Vec<&CheckedView> {
        (self.content.as_ref()).map_or_else(Vec::new, CheckedContent::views)
    }

    /// The table views of the window, depth first, in the order of `app.json`.
    pub fn table_views(&self) -> Vec<&CheckedTableView> {
        self.views()
            .into_iter()
            .filter_map(|view| match view {
                CheckedView::Table(table) => Some(table),
                _ => None,
            })
            .collect()
    }

    /// The tree views of the window, depth first, in the order of `app.json`.
    pub fn tree_views(&self) -> Vec<&CheckedTreeView> {
        self.views()
            .into_iter()
            .filter_map(|view| match view {
                CheckedView::Tree(tree) => Some(tree),
                _ => None,
            })
            .collect()
    }
}

impl CheckedSecondaryWindow {
    /// The views of the window, depth first, in the order of `app.json`.
    pub fn views(&self) -> Vec<&CheckedView> {
        (self.content.as_ref()).map_or_else(Vec::new, CheckedContent::views)
    }
}

/// The views of the main window `main`, then those of `others`, each depth first.
pub(super) fn views_of<'a>(
    main: &'a CheckedWindow,
    others: impl Iterator<Item = &'a CheckedSecondaryWindow>,
) -> Vec<&'a CheckedView> {
    let others = others.flat_map(CheckedSecondaryWindow::views);
    main.views().into_iter().chain(others).collect()
}

impl CheckedContent {
    fn views(&self) -> Vec<&CheckedView> {
        let mut views = Vec::new();
        self.collect_views(&mut views);
        views
    }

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
    /// The lists of entries of its widget: its toolbar and its context menu, if it has some.
    pub fn menus(&self) -> Vec<&[CheckedMenuEntry]> {
        match self {
            CheckedView::Table(table) => vec![&table.toolbar, &table.context_menu],
            CheckedView::Tree(tree) => vec![&tree.context_menu],
            CheckedView::Empty { .. } | CheckedView::Form { .. } | CheckedView::Chart(_) => vec![],
        }
    }

    pub fn id(&self) -> &str {
        match self {
            CheckedView::Table(table) => &table.id,
            CheckedView::Tree(tree) => &tree.id,
            CheckedView::Chart(chart) => &chart.id,
            CheckedView::Empty { id } | CheckedView::Form { id, .. } => id,
        }
    }
}
