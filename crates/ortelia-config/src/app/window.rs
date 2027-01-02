//! The window of `app.json`, as it is written: its splits, its stacks of tabs, and its views with
//! their widget.

use serde::Deserialize;

use super::actions::{MenuEntryDef, Need};
use super::chart::{ChartWidget, ThresholdDef};

/// The largest number of levels a tree unfolds when it opens (`expandLevels`).
pub const MAX_EXPAND_LEVELS: u32 = 10;
/// The number of levels a tree unfolds when it opens, by default: its start node only.
pub const DEFAULT_EXPAND_LEVELS: u32 = 1;

/// The range of the width and the height of the window, in points.
pub const MIN_WINDOW_SIZE: u32 = 200;
pub const MAX_WINDOW_SIZE: u32 = 10_000;

/// The main window.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct WindowDef {
    /// The key of the label of the title of the window (in `labels`), looked up in the current
    /// language. By default, the title is the name of the application, as it is.
    #[serde(default)]
    pub title: Option<String>,
    /// The initial width, in points (200 to 10000). By default, 1000.
    #[serde(default)]
    pub width: Option<u32>,
    /// The initial height, in points (200 to 10000). By default, 700.
    #[serde(default)]
    pub height: Option<u32>,
    /// The menu bar: menus only, at the first level. By default, or empty, the menu « Fichier »
    /// (Enregistrer, Ctrl+S; Quitter) and the menu « Affichage » (Langue), with the texts of
    /// Ortelia.
    #[serde(default)]
    pub menu: Vec<MenuEntryDef>,
    /// What the window shows; without it, the window is empty.
    #[serde(default)]
    pub content: Option<Content>,
}

/// Another window of the application: a content of its own, without menu bar.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct SecondaryWindowDef {
    /// The identifier of the window, unique among the windows, cited by the actions.
    pub id: String,
    /// The key of the label of the title of the window (in `labels`), looked up in the current
    /// language. By default, the title is the identifier of the window, as it is.
    #[serde(default)]
    pub title: Option<String>,
    /// The initial width, in points (200 to 10000). By default, 1000.
    #[serde(default)]
    pub width: Option<u32>,
    /// The initial height, in points (200 to 10000). By default, 700.
    #[serde(default)]
    pub height: Option<u32>,
    /// `true`: the window is open when the application starts for the first time; then it is open
    /// or closed as the user left it.
    #[serde(default)]
    pub open_at_start: bool,
    /// What the window shows; without it, the window is empty.
    #[serde(default)]
    pub content: Option<Content>,
}

/// The content of a window, or a child of a split or of a tab stack, chosen by `_type_`.
//
// An internally tagged enum: serde reads `_type_` and gives the other keys to the variant, like
// `@JsonTypeInfo(use = NAME, property = "_type_")` in Jackson. `PartialEq` without `Eq`, like every type that holds weights: `f64` is not `Eq`
// (NaN is not equal to itself).
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(tag = "_type_", deny_unknown_fields)]
pub enum Content {
    /// A view: a place in the window that holds a widget.
    View(ViewDef),
    /// A split: children side by side, or one above the other, each with a share of the space.
    Split(SplitDef),
    /// A tab stack: children at the same place, one shown at a time, chosen by its title.
    TabStack(TabStackDef),
}

impl Content {
    /// The weight of the content, if it declares one.
    pub fn weight(&self) -> Option<f64> {
        match self {
            Content::View(view) => view.weight,
            Content::Split(split) => split.weight,
            Content::TabStack(stack) => stack.weight,
        }
    }

    /// The identifier of the content.
    pub fn id(&self) -> &str {
        match self {
            Content::View(view) => &view.id,
            Content::Split(split) => &split.id,
            Content::TabStack(stack) => &stack.id,
        }
    }

    /// The key of the label of its title in a tab stack, if it declares one.
    pub fn title(&self) -> Option<&str> {
        match self {
            Content::View(view) => view.title.as_deref(),
            Content::Split(split) => split.title.as_deref(),
            Content::TabStack(stack) => stack.title.as_deref(),
        }
    }

    /// The contents that it holds, in order: none for a view.
    pub fn children(&self) -> &[Content] {
        match self {
            Content::View(_) => &[],
            Content::Split(split) => &split.children,
            Content::TabStack(stack) => &stack.children,
        }
    }
}

/// A view: a place in the window that holds a widget. The widget carries its data and its
/// channels.
// `PartialEq` without `Eq`: the weight is an `f64`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ViewDef {
    /// The identifier of the view, unique among the views, splits and tab stacks of the window.
    pub id: String,
    /// Its weight in the split that holds it, strictly positive: a child gets its weight divided
    /// by the sum of the weights (65 and 35: 65 % and 35 %). By default, the mean of the weights
    /// of the other children; equal shares if none has one. Without effect out of a split.
    #[serde(default)]
    pub weight: Option<f64>,
    /// The key of the label of its title (in `labels`) in the tab stack that holds it. By
    /// default, its identifier. Without effect out of a tab stack.
    #[serde(default)]
    pub title: Option<String>,
    pub widget: Widget,
}

/// A split: its children side by side, or one above the other. The user moves the separators;
/// the shares are kept in the session state.
//
// `children` holds `Content`, which may be a `SplitDef` again: the type is recursive through
// the `Vec`, which stores its items on the heap, like a `List<Content>` field in Java. No `Box`
// is needed.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct SplitDef {
    /// The identifier of the split, unique among the views, splits and tab stacks of the window.
    pub id: String,
    /// Its own weight in the split that holds it, as for a view.
    #[serde(default)]
    pub weight: Option<f64>,
    /// The key of the label of its title in the tab stack that holds it, as for a view. By
    /// default, the title of its first child.
    #[serde(default)]
    pub title: Option<String>,
    pub direction: Direction,
    /// At least two children: views, splits or tab stacks.
    pub children: Vec<Content>,
}

/// A tab stack: its children at the same place, one shown at a time, chosen by the title of its
/// tab. The tab shown is kept in the session state.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct TabStackDef {
    /// The identifier of the tab stack, unique among the views, splits and tab stacks of the
    /// window.
    pub id: String,
    /// Its own weight in the split that holds it, as for a view.
    #[serde(default)]
    pub weight: Option<f64>,
    /// The key of the label of its title in the tab stack that holds it, as for a view. By
    /// default, the title of its first child.
    #[serde(default)]
    pub title: Option<String>,
    /// `true`: a selection received by the views of the tabs shows the tab of its object, unless the
    /// current one shows it already. `false` by default.
    #[serde(default)]
    pub follow_selection: bool,
    /// At least two children, one per tab: views, splits or tab stacks.
    pub children: Vec<Content>,
}

/// How the children of a split are laid out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "lowercase")]
pub enum Direction {
    /// Side by side, from left to right.
    Horizontal,
    /// One above the other, from top to bottom.
    Vertical,
}

/// The widget of a view, chosen by `_type_`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(tag = "_type_", deny_unknown_fields)]
pub enum Widget {
    /// A table of the objects of a list, presented as their class says.
    Table(TableWidget),
    /// Nothing: the view only holds its place in the window.
    Empty(EmptyWidget),
    /// The form of a class: the properties of one object.
    Form(FormWidget),
    /// The tree of the objects, from a start object, along the containment.
    Tree(TreeWidget),
    /// A chart of the objects of a list over time.
    Chart(ChartWidget),
}

impl Widget {
    /// The channel on which the widget sends its events, if any: none for an empty view.
    pub fn send(&self) -> Option<&str> {
        match self {
            Widget::Table(table) => table.send.as_deref(),
            Widget::Tree(tree) => tree.send.as_deref(),
            Widget::Form(form) => form.send.as_deref(),
            Widget::Chart(chart) => chart.send.as_deref(),
            Widget::Empty(_) => None,
        }
    }

    /// The channels whose events the widget receives: none for an empty view.
    pub fn receive(&self) -> &[String] {
        match self {
            Widget::Table(table) => &table.receive,
            Widget::Tree(tree) => &tree.receive,
            Widget::Form(form) => &form.receive,
            Widget::Chart(chart) => &chart.receive,
            Widget::Empty(_) => &[],
        }
    }

    /// The entries of the toolbar of the widget: only a table has one.
    pub fn toolbar(&self) -> &[MenuEntryDef] {
        match self {
            Widget::Table(table) => &table.toolbar,
            Widget::Tree(_) | Widget::Empty(_) | Widget::Form(_) | Widget::Chart(_) => &[],
        }
    }

    /// The entries of the context menu of the widget: a table or a tree.
    pub fn context_menu(&self) -> &[MenuEntryDef] {
        match self {
            Widget::Table(table) => &table.context_menu,
            Widget::Tree(tree) => &tree.context_menu,
            Widget::Empty(_) | Widget::Form(_) | Widget::Chart(_) => &[],
        }
    }

    /// The keys of the texts that the widget cites, but for those of its menus.
    pub(crate) fn texts(&self) -> impl Iterator<Item = &str> {
        let thresholds = match self {
            Widget::Chart(chart) => chart.thresholds.as_slice(),
            Widget::Table(_) | Widget::Tree(_) | Widget::Empty(_) | Widget::Form(_) => &[],
        };
        thresholds.iter().filter_map(|threshold| match threshold {
            ThresholdDef::FixedThreshold(fixed) => Some(fixed.label.as_str()),
            ThresholdDef::AttributeThreshold(_) => None,
        })
    }

    /// The root, if the widget shows the data of the application from it (a tree, a chart, a table
    /// but that of a document of Ortelia); the model, if it names a class.
    pub(crate) fn need(&self) -> Need {
        match self {
            Widget::Table(table) if table.document.is_some() => Need::Nothing,
            Widget::Table(_) | Widget::Tree(_) | Widget::Chart(_) => Need::Root,
            Widget::Form(form) if form.class.is_some() => Need::Model,
            Widget::Form(_) | Widget::Empty(_) => Need::Nothing,
        }
    }

    /// The name of the set of presentations of the widget, if it names one: none for a chart, nor
    /// for an empty view.
    pub fn presentations(&self) -> Option<&str> {
        match self {
            Widget::Table(table) => table.presentations.as_deref(),
            Widget::Tree(tree) => tree.presentations.as_deref(),
            Widget::Form(form) => form.presentations.as_deref(),
            Widget::Chart(_) | Widget::Empty(_) => None,
        }
    }
}

/// A table of the objects of a list, presented as their class says.
// Each widget refuses the keys it does not accept (`deny_unknown_fields`): a `send` in a form,
// a `data` in an empty view, like any misspelt key.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct TableWidget {
    /// The document shown: `ortelia:problems`, the problems of validation of the application,
    /// computed by Ortelia, whose list is `/problems`; without it, the document of the
    /// application.
    #[serde(default)]
    pub document: Option<String>,
    /// The name of a class, abstract or not: `data` then starts from the object of this class that
    /// the table receives, and the table is empty without one. The table must receive a channel.
    /// Without it, `data` starts from the root.
    #[serde(default)]
    pub from: Option<String>,
    /// The data shown: `/r1/…/rn`, containment references from the root, or from the object
    /// received (`from`), the last one a list.
    pub data: String,
    /// The channel on which the table sends its selection, at each change.
    #[serde(default)]
    pub send: Option<String>,
    /// The channels whose selections the table receives, sent by other widgets.
    #[serde(default)]
    pub receive: Vec<String>,
    /// Gives the table a button "Follow selection", active if `true`: while it is active, a
    /// selection received scrolls to its first object. The table must receive a channel.
    #[serde(default)]
    pub follow_selection: Option<bool>,
    /// The entries shown above the table, on the line of its filter: a button per action, a
    /// drop-down button per menu, a line per separator.
    #[serde(default)]
    pub toolbar: Vec<MenuEntryDef>,
    /// The entries of the menu opened by a right click. The menu shows the actions that apply
    /// to the selection.
    #[serde(default)]
    pub context_menu: Vec<MenuEntryDef>,
    /// The name of the set of presentations whose sections it uses (labels, icons, columns,
    /// forms, children, descriptions); without it, the default set.
    #[serde(default)]
    pub presentations: Option<String>,
}

/// A tree of the objects, from a start object, along the containment: the children of an
/// object are declared by the presentation of its class.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct TreeWidget {
    /// The start object: `/` for the root, or `/r1/…/rn`, single containment references from
    /// the root.
    pub data: String,
    /// The number of levels unfolded when the application opens (0 to 10): 1, the default,
    /// unfolds the start object only.
    #[serde(default)]
    pub expand_levels: Option<u32>,
    /// The channel on which the tree sends its selection, at each change.
    #[serde(default)]
    pub send: Option<String>,
    /// The channels whose selections the tree receives, sent by other widgets.
    #[serde(default)]
    pub receive: Vec<String>,
    /// Gives the tree a button "Follow selection", active if `true`: while it is active, a
    /// selection received unfolds the parents of each object, selects it and scrolls to it. The
    /// tree must receive a channel.
    #[serde(default)]
    pub follow_selection: Option<bool>,
    /// `true`: gives the tree a button that unfolds all its nodes. `false` by default.
    #[serde(default)]
    pub expand_all: bool,
    /// `true`: gives the tree a button that puts its nodes back as when the application opens
    /// (`expandLevels`). `false` by default.
    #[serde(default)]
    pub collapse_all: bool,
    /// `true`: gives the tree a filter of text. `false` by default.
    #[serde(default)]
    pub filter: bool,
    /// The entries of the menu opened by a right click. The menu shows the actions that apply
    /// to the selection.
    #[serde(default)]
    pub context_menu: Vec<MenuEntryDef>,
    /// The name of the set of presentations whose sections it uses (labels, icons, columns,
    /// forms, children, descriptions); without it, the default set.
    #[serde(default)]
    pub presentations: Option<String>,
}

/// The options of an empty view: none.
// A struct rather than a unit variant, like `TableWidget`: `deny_unknown_fields` then refuses
// any other key.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct EmptyWidget {}

/// The options of a form view.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct FormWidget {
    /// The name of the class whose objects the form shows, abstract or not. The form is the one
    /// declared by the class, or by its nearest super class that declares one, or else one field
    /// per attribute. Without it, the form of the class of the object shown.
    #[serde(default)]
    pub class: Option<String>,
    /// The channel on which the form sends the object of a row opened by a double-click, in a
    /// table of one of its contents. If it receives this channel too, it shows the object.
    #[serde(default)]
    pub send: Option<String>,
    /// The channels whose events the form receives: it shows the selected object, if only one.
    #[serde(default)]
    pub receive: Vec<String>,
    /// `false` removes the banner above the form, which shows the icon and the label of the
    /// object shown; `true` by default.
    #[serde(default)]
    pub banner: Option<bool>,
    /// The name of the set of presentations whose sections it uses (labels, icons, columns,
    /// forms, children, descriptions); without it, the default set.
    #[serde(default)]
    pub presentations: Option<String>,
}
