//! The form of a class in `app.json` (`presentations[].form`), as read by serde, and its check
//! against the model.
//!
//! A form is a tree of elements placed in a grid: fields (an attribute and its widget), groups
//! (a framed title and a grid of their own), tabs (a grid each), separators and fixed texts. The check resolves
//! every default (grid, spans, widgets), so that the presentation layer has no rule of the file
//! format left to know.

use ortelia_model::condition::{CheckedCondition, ConditionDef};
use ortelia_model::metamodel::{
    AttrId, AttrType, Attribute, BuiltinModel, ClassId, Model, RefId, Reference,
};
use serde::Deserialize;

use crate::app::{MenuEntryDef, PresentationDef};
use crate::check::{CheckedMenuEntry, find_class};
use crate::chooser::{ChooserId, Choosers};
use crate::error::ConfigError;
use crate::icon::check_condition_at;
use crate::location::Errors;
use crate::number::{NumberFieldDef, NumberLook, UnitPlace, check_look};
use crate::object_list::{is_single_text, not_single};
use crate::pattern::DatePattern;
use crate::shown::{Shown, resolve_shown};
use crate::units::UnitCatalog;

/// The range of the number of lines of a text area.
pub const TEXT_AREA_ROWS: std::ops::RangeInclusive<u32> = 1..=50;
/// The number of lines of a text area that declares none.
pub const DEFAULT_TEXT_AREA_ROWS: u32 = 4;

// --- The file ---
//
// Plain comments, not doc comments, for what concerns the code: the doc comments become the
// descriptions of the JSON Schema, shown by text editors. `PartialEq` without `Eq`: the weights
// of the columns are `f64`.

/// The form of a class: its elements, placed in a grid from left to right, then row by row.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct FormDef {
    /// The columns of the grid. By default, or empty, two: the labels, then the values, which
    /// take the width left.
    #[serde(default)]
    pub columns: Vec<GridColumnDef>,
    /// The fields, groups, tabs, separators and texts, in the order of the grid.
    #[serde(default)]
    pub elements: Vec<Element>,
}

/// A column of a grid.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct GridColumnDef {
    /// The share of the width left that the column takes, a number positive or zero (0 by
    /// default: the column keeps the width of its content).
    #[serde(default)]
    pub grow: Option<f64>,
}

/// The place of a cell in its grid.
#[derive(Debug, Clone, PartialEq, Eq, Default, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct CellDef {
    /// The number of columns the cell takes, from 1 to the number of columns of the grid. By
    /// default 1, and the whole row for a group, tabs or a separator.
    #[serde(default)]
    pub span: Option<u32>,
    /// `true`: the cell starts a new row, unless the current row is still empty.
    #[serde(default)]
    pub new_row: bool,
}

/// An element of a form, of a group or of a tab, chosen by `_type_`.
//
// An internally tagged enum, like `Content`. `GroupDef::elements` and `TabDef::elements` hold
// `Element` again: the type is recursive through the `Vec`, which needs no `Box`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(tag = "_type_", deny_unknown_fields)]
pub enum Element {
    /// An attribute of the object: its label, then its widget, in two cells.
    Field(FieldDef),
    /// A frame with a title, and a grid of its own for its elements.
    Group(GroupDef),
    /// A horizontal line.
    Separator(SeparatorDef),
    /// A fixed text.
    Text(TextDef),
    /// Tabs: only the elements of the current one are shown.
    Tabs(TabsDef),
}

/// A field: an attribute of the object, shown by a widget next to its label.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct FieldDef {
    /// The name of an attribute of the class, inherited ones included.
    pub path: String,
    /// By default, the widget of the type of the attribute: a text field, a number field, a
    /// check box, a combo box, a date or date-time field.
    #[serde(default)]
    pub widget: Option<FieldWidget>,
    /// The key of the label (in `labels`); by default, the label of the attribute.
    #[serde(default)]
    pub label: Option<String>,
    /// The cell of the label.
    #[serde(default)]
    pub label_cell: Option<CellDef>,
    /// The cell of the widget.
    #[serde(default)]
    pub cell: Option<CellDef>,
    /// The condition under which the element is shown, checked against the class of the
    /// presentation and evaluated on the object shown, with its changes not yet applied. Without
    /// it, the element is always shown; while no object is shown, an element with a condition is
    /// hidden. A hidden element takes no room in the grid, and its values stay unchanged.
    #[serde(default)]
    pub visible: Option<ConditionDef>,
}

/// A group: a frame with a title, and a grid of its own.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct GroupDef {
    /// The key of the title (in `labels`); without it, the group has no title.
    #[serde(default)]
    pub label: Option<String>,
    /// The columns of the grid of the group; by default, or empty, two, as for a form.
    #[serde(default)]
    pub columns: Vec<GridColumnDef>,
    #[serde(default)]
    pub elements: Vec<Element>,
    /// The cell of the group; by default, the whole row.
    #[serde(default)]
    pub cell: Option<CellDef>,
    /// The condition under which the element is shown, checked against the class of the
    /// presentation and evaluated on the object shown, with its changes not yet applied. Without
    /// it, the element is always shown; while no object is shown, an element with a condition is
    /// hidden. A hidden element takes no room in the grid, and its values stay unchanged.
    #[serde(default)]
    pub visible: Option<ConditionDef>,
}

/// Tabs: a title per tab, and the elements of the current one.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct TabsDef {
    /// The tabs, at least one, in the order of their titles. The first one is current when the
    /// application opens.
    pub tabs: Vec<TabDef>,
    /// The cell of the tabs; by default, the whole row.
    #[serde(default)]
    pub cell: Option<CellDef>,
    /// The condition under which the element is shown, checked against the class of the
    /// presentation and evaluated on the object shown, with its changes not yet applied. Without
    /// it, the element is always shown; while no object is shown, an element with a condition is
    /// hidden. A hidden element takes no room in the grid, and its values stay unchanged.
    #[serde(default)]
    pub visible: Option<ConditionDef>,
}

/// A tab: its title, and a grid of its own.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct TabDef {
    /// The key of the title, in `labels`.
    pub label: String,
    /// The columns of the grid of the tab; by default, or empty, two, as for a form.
    #[serde(default)]
    pub columns: Vec<GridColumnDef>,
    #[serde(default)]
    pub elements: Vec<Element>,
}

/// A separator: a horizontal line.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct SeparatorDef {
    /// The cell of the separator; by default, the whole row.
    #[serde(default)]
    pub cell: Option<CellDef>,
    /// The condition under which the element is shown, checked against the class of the
    /// presentation and evaluated on the object shown, with its changes not yet applied. Without
    /// it, the element is always shown; while no object is shown, an element with a condition is
    /// hidden. A hidden element takes no room in the grid, and its values stay unchanged.
    #[serde(default)]
    pub visible: Option<ConditionDef>,
}

/// A fixed text.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct TextDef {
    /// The key of the text, in `labels`.
    pub label: String,
    #[serde(default)]
    pub cell: Option<CellDef>,
    /// The condition under which the element is shown, checked against the class of the
    /// presentation and evaluated on the object shown, with its changes not yet applied. Without
    /// it, the element is always shown; while no object is shown, an element with a condition is
    /// hidden. A hidden element takes no room in the grid, and its values stay unchanged.
    #[serde(default)]
    pub visible: Option<ConditionDef>,
}

/// The widget of a field, chosen by `_type_`. Each one accepts only the types of attribute it
/// suits.
//
// Structs without fields rather than unit variants, like `EmptyWidget`: a key of too many is
// refused, and an option added later does not change the shape of the JSON. The names of
// `_type_` are unique in the whole `app.json` (`TextField`, not `Text`, the fixed text).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(tag = "_type_", deny_unknown_fields)]
pub enum FieldWidget {
    /// A text on one line, for a text.
    TextField(NoOptions),
    /// A text on several lines, for a text.
    TextArea(TextAreaDef),
    /// A number, for an integer or a decimal.
    NumberField(NumberFieldDef),
    /// A check box, for a boolean.
    CheckBox(NoOptions),
    /// A drop-down list of the literals, for an enum.
    ComboBox(NoOptions),
    /// One radio button per literal, for an enum.
    RadioGroup(NoOptions),
    /// A date.
    DateField(DateFieldDef),
    /// A date and a time.
    DateTimeField(DateFieldDef),
    /// A colour, for a text that holds its code, as in CSS: a swatch, which opens a palette, then
    /// the code. The tables that show the attribute in read-only cells have the swatch too.
    ColorField(NoOptions),
    /// A drop-down list of the units that Ortelia and the application know, under the label of their
    /// quantity, for a text that holds the name of a unit.
    UnitField(NoOptions),
    /// A table of the objects of a list of contained objects, one row per object. The columns of a
    /// class are those of the section `table` of its presentation, as in a table of the window, or
    /// else the fields of its form; then its contents with the widget `ContentColumns`. Two fields
    /// of the same property, or of the same declared label, share a column.
    ContentTable(ContentTableDef),
    /// In the row of a table, a list of contained objects shown in columns: one per object that
    /// they can designate, for example the texts of a label, one per language. Out of a table,
    /// the objects are shown in rows.
    ContentColumns(ContentColumnsDef),
    /// The whole form of the object of a single containment reference, in a frame: that of its
    /// class, with its groups, its tabs and its tables. A check box, in the title of the frame,
    /// creates the object or removes it; a list of the classes if there are several. In a row, the
    /// object is shown in rows.
    ContentForm(ContentFormDef),
    /// The objects of a list of contained objects, and what they contain, in a tree: under each
    /// one, the children that the section `tree` of its class declares, as in a tree of the
    /// window. In a row, the objects are shown in rows.
    ContentTree(ContentTreeDef),
    /// A table or a tree of a list of contained objects and, beside it, the form of the object
    /// selected, without what the table or the tree shows already. In a row, the objects are shown
    /// in rows.
    ContentWithForm(ContentWithFormDef),
}

/// The options of a content shown with the form of its object selected.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct ContentWithFormDef {
    /// What shows the list.
    pub viewer: ContentViewer,
    /// The place of the form of the object selected.
    #[serde(default)]
    pub side: FormSide,
    /// `true`: the cells of the table are edited in place, and the form of a row has only what
    /// they do not show. Otherwise the table shows texts, and the form of the row selected is
    /// where they are edited. Without effect with a tree.
    #[serde(default, rename = "editInTable")]
    pub edit_in_table: bool,
}

/// The widgets that show a list and let one of its objects be selected, chosen by `_type_`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(tag = "_type_", deny_unknown_fields)]
pub enum ContentViewer {
    /// As the widget `ContentTable` of a field.
    ContentTable(ContentTableDef),
    /// As the widget `ContentTree` of a field.
    ContentTree(ContentTreeDef),
}

/// Where the form of the object selected is, from the table or the tree.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "lowercase")]
pub enum FormSide {
    #[default]
    Below,
    Right,
}

/// Where the buttons that add, remove and move the objects of a list are, from the table or the
/// tree.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "lowercase")]
pub enum ButtonsPlace {
    /// On a line, each with its text.
    #[default]
    Above,
    /// In a column, each with its icon, whose tooltip is the text.
    Left,
}

/// A widget without options.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct NoOptions {}

/// The options of the table of a content.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct ContentTableDef {
    /// Where the buttons of the table are: those that add, remove and move its objects.
    #[serde(default)]
    pub buttons: ButtonsPlace,
    /// The entries shown after the buttons of the table, as those of the toolbar of a table of
    /// the window: actions of the window only, for the rows are not the selection of a view.
    #[serde(default)]
    pub toolbar: Vec<MenuEntryDef>,
    /// The name of a single non-containment reference of the class of the objects: the table has
    /// one row per object that it can designate, even without object in the list. The first
    /// change of a row adds its object; an object left with this reference only is removed. The
    /// contents with the widget `ContentForm` are check boxes in the cells. The list has no order,
    /// and a single concrete class. Without effect in the form of an object contained.
    #[serde(default, rename = "rowPer")]
    pub row_per: Option<String>,
    /// `true`: a double click on a row sends its object on the channel of the view (`send` of a
    /// `Form`), and an object of this list received by a form is shown in its own form, not by this
    /// table. By default, an object received is shown by the form that has a row for it.
    #[serde(default, rename = "openRows")]
    pub open_rows: bool,
}

/// The options of the form of a content.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct ContentFormDef {
    /// How Ortelia fills the object that the check box creates: `ortelia:presentation`, for a
    /// section of a presentation, as it applies already to the class. Without it, the object
    /// has the default values of its class.
    #[serde(default)]
    pub prefill: Option<String>,
}

/// What Ortelia writes for the user, by the key `prefill` of a widget.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Prefill {
    /// Of a `ContentForm`: a section of a presentation.
    Presentation,
    /// Of a `ContentTree`: the default menu bar.
    MenuBar,
}

impl Prefill {
    /// The reserved name, the value of the key.
    pub fn name(self) -> &'static str {
        match self {
            Prefill::Presentation => "ortelia:presentation",
            Prefill::MenuBar => "ortelia:menu-bar",
        }
    }

    /// The contents that it can fill: a class of the model of `app.json`, and the names of its
    /// references.
    fn target(self) -> (&'static str, &'static [&'static str]) {
        match self {
            Prefill::Presentation => ("Presentation", &PREFILLED),
            Prefill::MenuBar => ("Window", &["menu"]),
        }
    }
}

/// The sections of a presentation that `prefill` can fill.
const PREFILLED: [&str; 6] = ["label", "icon", "style", "tree", "form", "table"];

/// The options of a content shown in a tree.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct ContentTreeDef {
    /// Where the buttons of the tree are: those that add, remove and move its objects.
    #[serde(default)]
    pub buttons: ButtonsPlace,
    /// A button that adds the objects that the tree lacks. Without it, no such button.
    #[serde(default)]
    pub fill: Option<FillDef>,
    /// `ortelia:menu-bar`: for the menu bar of a window only, a button writes the default menu
    /// bar. Without it, no such button.
    #[serde(default)]
    pub prefill: Option<String>,
}

/// The objects that a tree of a content can lack: one per answer of a chooser. Its button adds an
/// object for each answer that no object of the tree has yet.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct FillDef {
    /// The key of the text of the button, in `labels`.
    pub label: String,
    /// The class of the objects added: a concrete class that the tree can show.
    pub class: String,
    /// The name of the attribute of this class, a text, that receives the answer.
    pub attribute: String,
    /// The chooser whose answers are expected: a `TreeChooser` whose `result` is `Path`. Only
    /// its answers of a single name count.
    pub chooser: String,
}

/// The options of a content shown in columns. All its objects are of one class.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct ContentColumnsDef {
    /// The name of a single non-containment reference of the class of the objects: there is a
    /// column per object that it can designate, with its label as header.
    pub by: String,
    /// The name of the attribute of the class of the objects shown in the cells.
    pub value: String,
}

/// The options of a text area.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct TextAreaDef {
    /// The number of lines shown, from 1 to 50 (4 by default).
    #[serde(default)]
    pub rows: Option<u32>,
}

/// The options of a date or date-time field.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct DateFieldDef {
    /// An LDML pattern: `dd/MM/yyyy`, `d MMMM yyyy HH:mm`… By default, the one of the language.
    #[serde(default)]
    pub format: Option<String>,
}

impl FieldWidget {
    /// The name of the widget, its `_type_`, for the messages.
    pub fn name(&self) -> &'static str {
        match self {
            FieldWidget::TextField(_) => "TextField",
            FieldWidget::TextArea(_) => "TextArea",
            FieldWidget::NumberField(_) => "NumberField",
            FieldWidget::CheckBox(_) => "CheckBox",
            FieldWidget::ComboBox(_) => "ComboBox",
            FieldWidget::RadioGroup(_) => "RadioGroup",
            FieldWidget::DateField(_) => "DateField",
            FieldWidget::DateTimeField(_) => "DateTimeField",
            FieldWidget::ColorField(_) => "ColorField",
            FieldWidget::UnitField(_) => "UnitField",
            FieldWidget::ContentTable(_) => "ContentTable",
            FieldWidget::ContentColumns(_) => "ContentColumns",
            FieldWidget::ContentForm(_) => "ContentForm",
            FieldWidget::ContentTree(_) => "ContentTree",
            FieldWidget::ContentWithForm(_) => "ContentWithForm",
        }
    }

    /// The table that it is or holds.
    pub(crate) fn table(&self) -> Option<&ContentTableDef> {
        match self {
            FieldWidget::ContentTable(table) => Some(table),
            FieldWidget::ContentWithForm(both) => match &both.viewer {
                ContentViewer::ContentTable(table) => Some(table),
                ContentViewer::ContentTree(_) => None,
            },
            _ => None,
        }
    }

    /// The tree that it is or holds.
    pub(crate) fn tree(&self) -> Option<&ContentTreeDef> {
        match self {
            FieldWidget::ContentTree(tree) => Some(tree),
            FieldWidget::ContentWithForm(both) => match &both.viewer {
                ContentViewer::ContentTree(tree) => Some(tree),
                ContentViewer::ContentTable(_) => None,
            },
            _ => None,
        }
    }

    /// Where the buttons of its table or of its tree are.
    fn buttons(&self) -> ButtonsPlace {
        (self.table().map(|table| table.buttons))
            .or_else(|| self.tree().map(|tree| tree.buttons))
            .unwrap_or_default()
    }

    /// The place of the keys of its table or of its tree, in the field at `location`.
    pub(crate) fn viewer_place(&self, location: &str) -> String {
        match self {
            FieldWidget::ContentWithForm(_) => format!("{location}.widget.viewer"),
            _ => format!("{location}.widget"),
        }
    }
}

impl Element {
    /// The lists of elements that it holds, each with the key of its holder under it: that of a
    /// group (``), one per tab of `Tabs` (`.tabs[0]`), none for another element.
    fn nested(&self) -> Vec<(String, &[Element])> {
        match self {
            Element::Group(group) => vec![(String::new(), group.elements.as_slice())],
            Element::Tabs(tabs) => (tabs.tabs.iter().enumerate())
                .map(|(index, tab)| (format!(".tabs[{index}]"), tab.elements.as_slice()))
                .collect(),
            Element::Field(_) | Element::Separator(_) | Element::Text(_) => Vec::new(),
        }
    }
}

// --- The checked form ---

/// A grid, checked: at least one column, and its elements, every default resolved.
// `PartialEq` without `Eq`: the weights are `f32`.
#[derive(Debug, Clone, PartialEq)]
pub struct CheckedGrid {
    /// The weight of each column, finite and positive or zero.
    pub grow: Vec<f32>,
    pub elements: Vec<CheckedElement>,
}

impl CheckedGrid {
    /// The field that shows `shown`, the first one, groups and tabs included, with the conditions
    /// of these groups and its own.
    pub fn field_of(&self, shown: Shown) -> Option<(&CheckedField, Vec<&CheckedCondition>)> {
        self.elements.iter().find_map(|element| match element {
            CheckedElement::Field(field) if field.shown == shown => {
                Some((field, field.visible.iter().collect()))
            }
            CheckedElement::Group { visible, .. } | CheckedElement::Tabs { visible, .. } => {
                let found = (element.grids().into_iter()).find_map(|grid| grid.field_of(shown));
                found.map(|(field, mut conditions)| {
                    conditions.extend(visible);
                    (field, conditions)
                })
            }
            _ => None,
        })
    }
}

/// An element of a form, checked.
#[derive(Debug, Clone, PartialEq)]
pub enum CheckedElement {
    Field(CheckedField),
    /// A field that shows the content of a containment reference in rows.
    Content(CheckedContentField),
    Group {
        /// The key of the title.
        label: Option<String>,
        grid: CheckedGrid,
        cell: CheckedCell,
        /// The condition under which it is shown; `None`: always shown.
        visible: Option<CheckedCondition>,
    },
    Separator {
        cell: CheckedCell,
        visible: Option<CheckedCondition>,
    },
    Text {
        /// The key of the text.
        label: String,
        cell: CheckedCell,
        visible: Option<CheckedCondition>,
    },
    Tabs {
        /// At least one.
        tabs: Vec<CheckedTab>,
        cell: CheckedCell,
        visible: Option<CheckedCondition>,
    },
}

/// A tab, checked.
#[derive(Debug, Clone, PartialEq)]
pub struct CheckedTab {
    /// The key of the title.
    pub label: String,
    pub grid: CheckedGrid,
}

impl CheckedContentField {
    /// `true` if its objects are cells of the row that holds them.
    pub fn in_columns(&self) -> bool {
        matches!(self.widget, CheckedContentWidget::Columns { .. })
    }
}

impl CheckedElement {
    /// The grids that it holds: that of a group, one per tab of `Tabs`, none for another element.
    pub fn grids(&self) -> Vec<&CheckedGrid> {
        match self {
            CheckedElement::Group { grid, .. } => vec![grid],
            CheckedElement::Tabs { tabs, .. } => tabs.iter().map(|tab| &tab.grid).collect(),
            _ => Vec::new(),
        }
    }

    /// The same grids, to change them.
    fn grids_mut(&mut self) -> Vec<&mut CheckedGrid> {
        match self {
            CheckedElement::Group { grid, .. } => vec![grid],
            CheckedElement::Tabs { tabs, .. } => tabs.iter_mut().map(|tab| &mut tab.grid).collect(),
            _ => Vec::new(),
        }
    }
}

/// A field, checked.
// `PartialEq` without `Eq`: a condition may hold an `f64`.
#[derive(Debug, Clone, PartialEq)]
pub struct CheckedField {
    pub shown: Shown,
    /// Declared, or the default of the type of the attribute; it suits that type. For a
    /// non-containment reference: `ComboBox` (the default) or `TextField` for a single one,
    /// `TextField` for a list.
    pub widget: CheckedWidget,
    /// The key of the label; `None`: the label of the attribute.
    pub label: Option<String>,
    pub label_cell: CheckedCell,
    pub cell: CheckedCell,
    /// The condition under which the field (its label and its widget) is shown; `None`: always
    /// shown.
    pub visible: Option<CheckedCondition>,
}

/// A field of a containment reference, checked: it shows the content of the reference
/// (specification `form-contents`).
#[derive(Debug, Clone, PartialEq)]
pub struct CheckedContentField {
    pub reference: RefId,
    pub widget: CheckedContentWidget,
    /// For a table or a tree, the place of the form of its object selected; `None`: no such form.
    pub form_side: Option<FormSide>,
    /// For a table or a tree, where its buttons are.
    pub buttons: ButtonsPlace,
    /// The key of the label; `None`: the label of the reference.
    pub label: Option<String>,
    pub label_cell: CheckedCell,
    pub cell: CheckedCell,
    /// The condition under which the field is shown; `None`: always shown.
    pub visible: Option<CheckedCondition>,
}

/// The place of a cell, checked: `span` is between 1 and the number of columns of its grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CheckedCell {
    pub span: usize,
    pub new_row: bool,
}

impl CheckedCell {
    /// A cell of one column, on the current row.
    pub const ONE: CheckedCell = CheckedCell {
        span: 1,
        new_row: false,
    };
}

/// The widget of a field, checked, with its options.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CheckedWidget {
    TextField,
    TextArea {
        rows: u32,
    },
    NumberField {
        look: NumberLook,
        place: UnitPlace,
    },
    CheckBox,
    ComboBox,
    RadioGroup,
    /// `None`: the default pattern of the language.
    Date(Option<DatePattern>),
    DateTime(Option<DatePattern>),
    Color,
    Unit,
}

impl CheckedField {
    /// The field of `shown` that declares nothing but its widget: its own label, a cell for the
    /// label and one for the widget, always visible.
    pub fn with_defaults(shown: Shown, widget: CheckedWidget) -> CheckedField {
        CheckedField {
            shown,
            widget,
            label: None,
            label_cell: CheckedCell::ONE,
            cell: CheckedCell::ONE,
            visible: None,
        }
    }
}

/// The widget of a field of type `attr_type` that declares none.
pub fn default_widget(attr_type: AttrType) -> CheckedWidget {
    match attr_type {
        AttrType::String => CheckedWidget::TextField,
        AttrType::Int | AttrType::Float => CheckedWidget::NumberField {
            look: NumberLook::default(),
            place: UnitPlace::default(),
        },
        AttrType::Boolean => CheckedWidget::CheckBox,
        AttrType::Enum(_) => CheckedWidget::ComboBox,
        AttrType::Date => CheckedWidget::Date(None),
        AttrType::DateTime => CheckedWidget::DateTime(None),
    }
}

/// The widget of the field of a non-containment reference that declares none: a list of the
/// targets for a single reference, a text, not editable, for a list of references.
pub fn default_link_widget(reference: &Reference) -> CheckedWidget {
    if reference.is_many() {
        CheckedWidget::TextField
    } else {
        CheckedWidget::ComboBox
    }
}

/// The widget of the field that shows `shown` and declares none: for a list of values, a text, not
/// editable.
pub fn default_widget_of(model: &Model, shown: Shown) -> CheckedWidget {
    match shown {
        Shown::Attribute(attr) => {
            (model.attribute(attr).single_type()).map_or(CheckedWidget::TextField, default_widget)
        }
        Shown::Link(reference) => default_link_widget(model.reference(reference)),
    }
}

/// `true` if `widget` can show a non-containment reference: a list or a text for a single
/// reference, a text for a list of references.
pub fn accepts_link(widget: &CheckedWidget, reference: &Reference) -> bool {
    *widget == CheckedWidget::TextField
        || (*widget == CheckedWidget::ComboBox && !reference.is_many())
}

/// `true` if `widget` can show `attribute`: a list of values is a text, whatever their type.
fn accepts_attribute(widget: &CheckedWidget, attribute: &Attribute) -> bool {
    match attribute.single_type() {
        Some(attr_type) => accepts(widget, attr_type),
        None => *widget == CheckedWidget::TextField,
    }
}

/// `true` if `widget` can show a single value of type `attr_type`. The one rule of compatibility, for
/// the check and for its test against [`default_widget`].
pub fn accepts(widget: &CheckedWidget, attr_type: AttrType) -> bool {
    match widget {
        CheckedWidget::TextField
        | CheckedWidget::TextArea { .. }
        | CheckedWidget::Color
        | CheckedWidget::Unit => attr_type == AttrType::String,
        CheckedWidget::NumberField { .. } => attr_type.is_number(),
        CheckedWidget::CheckBox => attr_type == AttrType::Boolean,
        CheckedWidget::ComboBox | CheckedWidget::RadioGroup => {
            matches!(attr_type, AttrType::Enum(_))
        }
        CheckedWidget::Date(_) => attr_type == AttrType::Date,
        CheckedWidget::DateTime(_) => attr_type == AttrType::DateTime,
    }
}

/// How a content field shows the objects of its reference.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CheckedContentWidget {
    /// In rows, the default.
    Rows,
    /// In a table, for a list of at least one concrete class.
    Table {
        /// The entries shown after its buttons: actions of the window, by index.
        toolbar: Vec<CheckedMenuEntry>,
        /// The single non-containment reference that gives one row per object it can designate;
        /// `None`: one row per object of the list.
        row_per: Option<RefId>,
        /// `true`: its cells are texts, edited in the form of their row.
        texts: bool,
        /// `true`: its rows open, and do not stand for their objects.
        open_rows: bool,
    },
    /// In columns of the table of the object that holds them, for a list of a single concrete
    /// class: one column per object that `by`, a single non-containment reference of this
    /// class, can designate, with the attribute `value` in the cells.
    Columns {
        /// This class.
        class: ClassId,
        by: RefId,
        value: AttrId,
    },
    /// The whole form of the object, for a single reference of at least one concrete class.
    Form {
        /// `true`: the object, a section of a presentation, is created as it applies already.
        prefill: bool,
    },
    /// In a tree, for a list of at least one concrete class. The children that the classes
    /// reached declare are single containment references.
    /// `menu_bar`: with the button that writes the default menu bar.
    Tree {
        fill: Option<CheckedFill>,
        menu_bar: bool,
    },
}

/// The objects that a tree of a content can lack, checked (see [`FillDef`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckedFill {
    /// The key of the text of the button.
    pub label: String,
    /// The class of the objects added, concrete.
    pub class: ClassId,
    /// The attribute of type text that receives an answer.
    pub attribute: AttrId,
    /// A chooser that answers by a path.
    pub chooser: ChooserId,
}

/// What is wrong with the key `fill` of a widget `ContentTree`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FillFault {
    /// `class` names no class of the model.
    UnknownClass { class: String },
    /// `class` is abstract, or the tree cannot show its objects.
    ClassNotShown { class: String },
    /// `attribute` is not an attribute of type text of the class (`Champ.rang`).
    Attribute { attribute: String },
    /// `chooser` names no chooser.
    UnknownChooser { chooser: String },
    /// `chooser` is not a tree chooser that answers by a path.
    ChooserResult { chooser: String },
}

/// What is wrong with the key `rowPer` of a widget `ContentTable`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RowPerFault {
    /// It names no single non-containment reference of the class (`Personne.ville`).
    Reference { reference: String },
    /// The list is ordered: the rows follow the objects designated.
    Ordered,
    /// The list has an upper bound: some of the objects designated could have no row.
    Bounded,
    /// The list accepts several concrete classes: that of a new row is not known.
    NotOneClass,
}

/// Why a containment reference cannot have a widget of a content.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ContentRefusal {
    /// It holds a single object.
    NotAList,
    /// It is a list (`ContentForm`).
    List,
    /// It accepts no concrete class: the table would have no column, the form no field.
    NoClass,
    /// It accepts several concrete classes, or none (`ContentColumns`).
    NotOneClass,
    /// The forms of its rows give no column, but one of them shows the content `content`
    /// (`Employe.badges`): without cell, no row can be selected (`ContentTable`).
    NoColumn { content: String },
}

/// What is wrong with an entry of the toolbar of a widget `ContentTable`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ToolbarFault {
    /// It names an action that `actions` does not declare.
    UnknownAction { action: String },
    /// Its action is cited twice in the same list of entries.
    DuplicateAction { action: String },
    /// Its action needs the selection of a widget.
    WidgetAction { action: String },
    /// A menu without entry.
    EmptyMenu { label: String },
    /// `Languages` or `UnitMenus` out of a menu.
    EntryOutsideMenu { entry: &'static str },
}

/// A field that shows a content in a table, as declared.
pub(crate) struct TableField<'a> {
    /// Its place: `form.elements[0]`.
    pub(crate) location: String,
    /// The place of the keys of its table: `form.elements[0].widget`.
    pub(crate) table_place: String,
    pub(crate) path: &'a str,
    pub(crate) toolbar: &'a [MenuEntryDef],
    /// `true` with the key `rowPer`: its columns are the fields of the form of the rows.
    pub(crate) per_object: bool,
}

/// The fields of `form` that show a content in a table, groups and tabs included.
pub(crate) fn table_fields(form: &FormDef) -> Vec<TableField<'_>> {
    let tables = fields(form).into_iter().filter_map(|(location, field)| {
        let widget = field.widget.as_ref()?;
        let table = widget.table()?;
        Some(TableField {
            table_place: widget.viewer_place(&location),
            location,
            path: &field.path,
            toolbar: &table.toolbar,
            per_object: table.row_per.is_some(),
        })
    });
    tables.collect()
}

/// The fields of `form`, groups and tabs included, each with its place, in the order of the
/// file.
pub(crate) fn fields(form: &FormDef) -> Vec<(String, &FieldDef)> {
    fn collect<'a>(at: &str, elements: &'a [Element], found: &mut Vec<(String, &'a FieldDef)>) {
        for (index, element) in elements.iter().enumerate() {
            let at = format!("{at}.elements[{index}]");
            for (holder, elements) in element.nested() {
                collect(&format!("{at}{holder}"), elements, found);
            }
            if let Element::Field(field) = element {
                found.push((at, field));
            }
        }
    }
    let mut found = Vec::new();
    collect("form", &form.elements, &mut found);
    found
}

/// Gives to each table of a content of `grid`, groups and tabs included, its toolbar: `toolbars` has one
/// per table, in the order of [`table_fields`].
pub(crate) fn set_table_toolbars(
    grid: &mut CheckedGrid,
    toolbars: &mut std::vec::IntoIter<Vec<CheckedMenuEntry>>,
) {
    for element in &mut grid.elements {
        if let CheckedElement::Content(content) = element
            && let CheckedContentWidget::Table { toolbar, .. } = &mut content.widget
        {
            *toolbar = toolbars.next().unwrap_or_default();
        }
        for grid in element.grids_mut() {
            set_table_toolbars(grid, toolbars);
        }
    }
}

/// `true` if the form `grid` of a row gives columns to a table: a field, or a content in columns,
/// groups and tabs included.
pub(crate) fn has_column(grid: &CheckedGrid) -> bool {
    grid.elements.iter().any(|element| match element {
        CheckedElement::Field(_) => true,
        CheckedElement::Content(content) => content.in_columns(),
        element => element.grids().into_iter().any(has_column),
    })
}

/// The first content that the form `grid` of a row shows otherwise than in columns, groups and
/// tabs included: a table does not show it, and the dialog of a creator refuses it.
pub(crate) fn content_in_rows(grid: &CheckedGrid) -> Option<RefId> {
    grid.elements.iter().find_map(|element| match element {
        CheckedElement::Content(content) => match content.widget {
            CheckedContentWidget::Columns { .. } => None,
            CheckedContentWidget::Rows
            | CheckedContentWidget::Table { .. }
            | CheckedContentWidget::Tree { .. }
            | CheckedContentWidget::Form { .. } => Some(content.reference),
        },
        element => element.grids().into_iter().find_map(content_in_rows),
    })
}

/// The grid of a form, a group or a tab without `columns`: the labels, then the values, which grow.
pub fn default_grid() -> Vec<f32> {
    vec![0.0, 1.0]
}

/// The form deduced from the model: one field per attribute, inherited ones first, with the
/// widget of its type, then one per non-containment reference, then, for the form of a row
/// (`contents`), one content field per containment reference, on the default grid. Then a
/// single path of code, as for a declared form.
pub fn deduced_form(model: &Model, class: ClassId, contents: bool) -> CheckedGrid {
    // A list of the targets for a single reference, a text of their identifiers for a list.
    let fields = Shown::all_of(model, class).map(|shown| {
        let widget = default_widget_of(model, shown);
        CheckedElement::Field(CheckedField::with_defaults(shown, widget))
    });
    let contents = (model.class(class))
        .references()
        .iter()
        .filter(move |reference| contents && reference.is_containment())
        .map(|reference| {
            CheckedElement::Content(CheckedContentField {
                reference: reference.id(),
                widget: CheckedContentWidget::Rows,
                form_side: None,
                buttons: ButtonsPlace::default(),
                label: None,
                label_cell: CheckedCell::ONE,
                cell: CheckedCell::ONE,
                visible: None,
            })
        });
    CheckedGrid {
        grow: default_grid(),
        elements: fields.chain(contents).collect(),
    }
}

/// Checks the form of the presentation of `class`, and resolves its defaults. Every error is
/// reported; `None` if one was found.
pub(crate) fn check_form(
    model: &Model,
    class: ClassId,
    form: &FormDef,
    (choosers, units): (&Choosers, &UnitCatalog),
    errors: &mut Errors<'_>,
) -> Option<CheckedGrid> {
    let error_count = errors.len();
    let mut checker = FormChecker {
        model,
        class,
        choosers,
        units,
        errors,
    };
    let grid = checker.grid(&form.columns, &form.elements, "form");
    (errors.len() == error_count).then_some(grid)
}

/// The keys of labels cited by the forms of `presentations` (titles of groups and of tabs, texts,
/// labels of fields), on the definitions as read: a key stays known even if its form has another error.
pub(crate) fn form_label_keys(presentations: &[PresentationDef]) -> Vec<&str> {
    fn collect<'a>(elements: &'a [Element], keys: &mut Vec<&'a str>) {
        for element in elements {
            match element {
                Element::Field(field) => {
                    keys.extend(field.label.as_deref());
                    let widget = field.widget.as_ref();
                    if let Some(table) = widget.and_then(FieldWidget::table) {
                        keys.extend(MenuEntryDef::label_keys(&table.toolbar));
                    }
                    let tree = widget.and_then(FieldWidget::tree);
                    let fill = tree.and_then(|tree| tree.fill.as_ref());
                    keys.extend(fill.map(|fill| fill.label.as_str()));
                }
                Element::Group(group) => keys.extend(group.label.as_deref()),
                Element::Text(text) => keys.push(&text.label),
                Element::Tabs(tabs) => keys.extend(tabs.tabs.iter().map(|tab| tab.label.as_str())),
                Element::Separator(_) => {}
            }
            for (_, elements) in element.nested() {
                collect(elements, keys);
            }
        }
    }
    let mut keys = Vec::new();
    for form in presentations.iter().filter_map(|p| p.form.as_ref()) {
        collect(&form.elements, &mut keys);
    }
    keys
}

/// The state of the check of one form: what every step needs, so that the recursion passes
/// only the grid and the location.
struct FormChecker<'a, 'e> {
    model: &'a Model,
    class: ClassId,
    choosers: &'a Choosers,
    units: &'a UnitCatalog,
    errors: &'a mut Errors<'e>,
}

impl FormChecker<'_, '_> {
    fn class_name(&self) -> String {
        self.model.class(self.class).name().to_owned()
    }

    /// Reports `error` about the key `key` of the object at `place`.
    fn report(&mut self, place: &str, key: &str, error: ConfigError) {
        self.errors.at(place).push(key, error);
    }

    /// Checks a grid and its elements, at `location` (`form`, `form.elements[0]`). Gives a grid
    /// even with errors, which the caller then drops.
    fn grid(
        &mut self,
        columns: &[GridColumnDef],
        elements: &[Element],
        location: &str,
    ) -> CheckedGrid {
        let mut grow: Vec<f32> = columns
            .iter()
            .enumerate()
            .map(|(index, column)| {
                let grow = column.grow.unwrap_or(0.0);
                // Checked as the `f32` the grid computes with: a weight beyond its range
                // (1e39) would become infinite there.
                let weight = grow as f32;
                if !(weight.is_finite() && grow >= 0.0) {
                    self.report(
                        &format!("{location}.columns[{index}]"),
                        "grow",
                        ConfigError::GrowValue {
                            class: self.class_name(),
                            location: location.to_owned(),
                            index,
                        },
                    );
                }
                weight
            })
            .collect();
        // An empty list is the same as an absent one, everywhere in `app.json`.
        if grow.is_empty() {
            grow = default_grid();
        }
        let width = grow.len();
        let elements = elements
            .iter()
            .enumerate()
            .filter_map(|(index, element)| {
                let location = format!("{location}.elements[{index}]");
                self.element(element, width, &location)
            })
            .collect();
        CheckedGrid { grow, elements }
    }

    /// Checks an element of a grid of `columns` columns.
    fn element(
        &mut self,
        element: &Element,
        columns: usize,
        location: &str,
    ) -> Option<CheckedElement> {
        // A group, tabs and a separator take the whole row by default, a field and a text a column.
        match element {
            Element::Field(field) => self.field(field, columns, location),
            Element::Group(group) => {
                let cell = self.cell(group.cell.as_ref(), columns, columns, location, "cell");
                let visible = self.visible(group.visible.as_ref(), location);
                // The elements are checked even after an error of the condition.
                let grid = self.grid(&group.columns, &group.elements, location);
                Some(CheckedElement::Group {
                    label: group.label.clone(),
                    grid,
                    cell,
                    visible: visible?,
                })
            }
            Element::Separator(separator) => {
                let cell = self.cell(separator.cell.as_ref(), columns, columns, location, "cell");
                Some(CheckedElement::Separator {
                    cell,
                    visible: self.visible(separator.visible.as_ref(), location)?,
                })
            }
            Element::Text(text) => {
                let cell = self.cell(text.cell.as_ref(), 1, columns, location, "cell");
                Some(CheckedElement::Text {
                    label: text.label.clone(),
                    cell,
                    visible: self.visible(text.visible.as_ref(), location)?,
                })
            }
            Element::Tabs(def) => {
                let cell = self.cell(def.cell.as_ref(), columns, columns, location, "cell");
                let visible = self.visible(def.visible.as_ref(), location);
                if def.tabs.is_empty() {
                    let error = ConfigError::NoTab {
                        class: self.class_name(),
                        location: location.to_owned(),
                    };
                    self.report(location, "tabs", error);
                }
                let tabs = (def.tabs.iter().enumerate())
                    .map(|(index, tab)| CheckedTab {
                        label: tab.label.clone(),
                        grid: self.grid(
                            &tab.columns,
                            &tab.elements,
                            &format!("{location}.tabs[{index}]"),
                        ),
                    })
                    .collect();
                Some(CheckedElement::Tabs {
                    tabs,
                    cell,
                    visible: visible?,
                })
            }
        }
    }

    /// Checks the condition `visible` of the element at `location` against the class of the
    /// form. `Some(None)` without condition, `Some(Some(..))` for a valid one, `None` after
    /// errors, which are reported.
    fn visible(
        &mut self,
        visible: Option<&ConditionDef>,
        location: &str,
    ) -> Option<Option<CheckedCondition>> {
        let Some(def) = visible else {
            return Some(None);
        };
        check_condition_at(
            self.model,
            self.class,
            def,
            &format!("{location}.visible"),
            self.errors,
        )
        .map(Some)
    }

    /// Checks a cell: its span, `default` if it declares none, is between 1 and `columns`.
    /// `key` names it in the messages (`cell`, `labelCell`).
    fn cell(
        &mut self,
        cell: Option<&CellDef>,
        default: usize,
        columns: usize,
        location: &str,
        key: &str,
    ) -> CheckedCell {
        let Some(cell) = cell else {
            return CheckedCell {
                span: default,
                new_row: false,
            };
        };
        let span = cell.span.map_or(default, |span| span as usize);
        if span == 0 || span > columns {
            self.report(
                &format!("{location}.{key}"),
                "span",
                ConfigError::SpanOutOfGrid {
                    class: self.class_name(),
                    location: format!("{location}.{key}"),
                    span,
                    columns,
                },
            );
        }
        CheckedCell {
            span,
            new_row: cell.new_row,
        }
    }

    /// Checks a field: its attribute, its widget and its two cells. A field of a containment
    /// reference becomes a [`CheckedContentField`].
    fn field(
        &mut self,
        field: &FieldDef,
        columns: usize,
        location: &str,
    ) -> Option<CheckedElement> {
        let label_cell = self.cell(field.label_cell.as_ref(), 1, columns, location, "labelCell");
        let cell = self.cell(field.cell.as_ref(), 1, columns, location, "cell");
        // Checked before the attribute, so that both errors are reported.
        let visible = self.visible(field.visible.as_ref(), location);
        let Some(shown) = resolve_shown(self.model, self.class, &field.path) else {
            let content = self
                .model
                .class(self.class)
                .reference(&field.path)
                .filter(|&reference| self.model.reference(reference).is_containment());
            if let Some(reference) = content {
                let widget = self.content_widget(field, reference, location)?;
                let form_side = match &field.widget {
                    Some(FieldWidget::ContentWithForm(both)) => Some(both.side),
                    _ => None,
                };
                return Some(CheckedElement::Content(CheckedContentField {
                    reference,
                    widget,
                    form_side,
                    buttons: (field.widget.as_ref())
                        .map(FieldWidget::buttons)
                        .unwrap_or_default(),
                    label: field.label.clone(),
                    label_cell,
                    cell,
                    visible: visible?,
                }));
            }
            self.report(
                location,
                "path",
                ConfigError::UnknownField {
                    class: self.class_name(),
                    location: location.to_owned(),
                    path: field.path.clone(),
                },
            );
            return None;
        };
        let widget = match &field.widget {
            None => default_widget_of(self.model, shown),
            Some(def) => {
                // The widgets of a content are those of no value.
                if let FieldWidget::ContentTable(_)
                | FieldWidget::ContentColumns(_)
                | FieldWidget::ContentForm(_)
                | FieldWidget::ContentTree(_)
                | FieldWidget::ContentWithForm(_) = def
                {
                    self.report_mismatch(shown, def, &field.path, location);
                    return None;
                }
                let widget = self.widget(def, shown, &field.path, location)?;
                // A reference is shown in a list of its targets or as a text of their
                // identifiers.
                let accepted = match shown {
                    Shown::Attribute(attr) => {
                        accepts_attribute(&widget, self.model.attribute(attr))
                    }
                    Shown::Link(reference) => {
                        accepts_link(&widget, self.model.reference(reference))
                    }
                };
                if !accepted {
                    self.report_mismatch(shown, def, &field.path, location);
                }
                widget
            }
        };
        Some(CheckedElement::Field(CheckedField {
            shown,
            widget,
            label: field.label.clone(),
            label_cell,
            cell,
            visible: visible?,
        }))
    }

    /// Checks the widget of `field`, the field of the containment reference `reference`. `None`
    /// after an error.
    fn content_widget(
        &mut self,
        field: &FieldDef,
        reference: RefId,
        location: &str,
    ) -> Option<CheckedContentWidget> {
        // The reference copied out of `self`, so that the model stays borrowed while an error is
        // reported.
        let model = self.model;
        let target = model.reference(reference);
        let classes: Vec<_> = model.concrete_classes_of(target.target()).collect();
        let Some(widget) = &field.widget else {
            return Some(CheckedContentWidget::Rows);
        };
        let place = widget.viewer_place(location);
        let refusal = match widget {
            FieldWidget::ContentTable(_)
            | FieldWidget::ContentColumns(_)
            | FieldWidget::ContentTree(_)
            | FieldWidget::ContentWithForm(_)
                if !target.is_many() =>
            {
                ContentRefusal::NotAList
            }
            FieldWidget::ContentForm(_) if target.is_many() => ContentRefusal::List,
            FieldWidget::ContentForm(form) => {
                if !classes.is_empty() {
                    let prefill = self.prefill(
                        field,
                        form.prefill.as_deref(),
                        Prefill::Presentation,
                        reference,
                        location,
                        &place,
                    )?;
                    return Some(CheckedContentWidget::Form { prefill });
                }
                ContentRefusal::NoClass
            }
            FieldWidget::ContentColumns(columns) => {
                if let [class] = classes[..] {
                    let class = class.id();
                    return self.content_columns(field, columns, class, location);
                }
                ContentRefusal::NotOneClass
            }
            widget
                if classes.is_empty() && (widget.table().is_some() || widget.tree().is_some()) =>
            {
                ContentRefusal::NoClass
            }
            widget => {
                if let Some(table) = widget.table() {
                    let row_per = match &table.row_per {
                        Some(name) => Some(self.row_per(field, reference, name, location, &place)?),
                        None => None,
                    };
                    return Some(CheckedContentWidget::Table {
                        row_per,
                        // Later, once the actions are checked.
                        toolbar: Vec::new(),
                        texts: matches!(
                            widget,
                            FieldWidget::ContentWithForm(both) if !both.edit_in_table
                        ),
                        open_rows: table.open_rows,
                    });
                }
                if let Some(tree) = widget.tree() {
                    let fill = match &tree.fill {
                        Some(fill) => Some(self.fill(field, fill, location, &place)?),
                        None => None,
                    };
                    let menu_bar = self.prefill(
                        field,
                        tree.prefill.as_deref(),
                        Prefill::MenuBar,
                        reference,
                        location,
                        &place,
                    )?;
                    return Some(CheckedContentWidget::Tree { fill, menu_bar });
                }
                let error = ConfigError::ContentWidget {
                    class: self.class_name(),
                    location: location.to_owned(),
                    path: field.path.clone(),
                };
                self.report(location, "widget", error);
                return None;
            }
        };
        let error = ConfigError::ContentTarget {
            class: self.class_name(),
            location: location.to_owned(),
            path: field.path.clone(),
            widget: widget.name(),
            reason: refusal,
        };
        self.report(location, "widget", error);
        None
    }

    /// Checks the key `rowPer` of a table of `list`, whose keys are at `place`.
    fn row_per(
        &mut self,
        field: &FieldDef,
        list: RefId,
        name: &str,
        location: &str,
        place: &str,
    ) -> Option<RefId> {
        let model = self.model;
        let classes: Vec<_> = (model.concrete_classes_of(model.reference(list).target())).collect();
        let fault = if let [class] = classes[..] {
            let single = class.reference(name).filter(|&reference| {
                let reference = model.reference(reference);
                !reference.is_containment() && !reference.is_many()
            });
            match single {
                None => RowPerFault::Reference {
                    reference: format!("{}.{name}", class.name()),
                },
                Some(_) if model.reference(list).is_ordered() => RowPerFault::Ordered,
                Some(_) if model.reference(list).upper_bound().is_some() => RowPerFault::Bounded,
                Some(reference) => return Some(reference),
            }
        } else {
            RowPerFault::NotOneClass
        };
        let error = ConfigError::ContentRowPer {
            class: self.class_name(),
            location: location.to_owned(),
            path: field.path.clone(),
            fault,
        };
        self.report(place, "rowPer", error);
        None
    }

    /// Checks the key `prefill` of a widget of `reference`, `declared`, which can only be the name
    /// of `expected`: `true` if declared. The keys of the widget are at `place`.
    #[allow(clippy::too_many_arguments)] // What names the field, then the key.
    fn prefill(
        &mut self,
        field: &FieldDef,
        declared: Option<&str>,
        expected: Prefill,
        reference: RefId,
        location: &str,
        place: &str,
    ) -> Option<bool> {
        let Some(prefill) = declared else {
            return Some(false);
        };
        let (class, path) = (self.class_name(), field.path.clone());
        let field_location = location.to_owned();
        let error = if prefill != expected.name() {
            ConfigError::UnknownPrefill {
                class,
                location: field_location,
                path,
                prefill: prefill.to_owned(),
                expected,
            }
        } else {
            let (owner, names) = expected.target();
            let owner = self.model.builtin_class(BuiltinModel::App, owner);
            let name = self.model.reference(reference).name();
            if owner == Some(reference.owner()) && names.contains(&name) {
                return Some(true);
            }
            ConfigError::PrefillTarget {
                class,
                location: field_location,
                path,
                prefill: expected,
            }
        };
        self.report(place, "prefill", error);
        None
    }

    /// Checks the key `fill` of a tree, whose keys are at `place`. Every error is reported. That the tree can
    /// show the class depends on the presentations: it is checked once they are all known.
    fn fill(
        &mut self,
        field: &FieldDef,
        fill: &FillDef,
        location: &str,
        place: &str,
    ) -> Option<CheckedFill> {
        let (model, choosers) = (self.model, self.choosers);
        let owner = self.class_name();
        let error = |fault: FillFault| ConfigError::ContentFill {
            class: owner.clone(),
            location: location.to_owned(),
            path: field.path.clone(),
            fault,
        };
        let errors = &mut self.errors.at(&format!("{place}.fill"));
        let unknown = || {
            error(FillFault::UnknownClass {
                class: fill.class.clone(),
            })
        };
        let class = find_class(model, &fill.class, "class", errors, unknown);
        let attribute = class.and_then(|class| {
            let found = model.class(class).attribute(&fill.attribute);
            let attribute = found.filter(|&attr| is_single_text(model, attr));
            if attribute.is_none() {
                let attribute = format!("{}.{}", model.class(class).name(), fill.attribute);
                let error = error(FillFault::Attribute { attribute });
                errors.push("attribute", not_single(model, found, error));
            }
            attribute
        });
        let chooser = match choosers.path_chooser(&fill.chooser) {
            Ok(chooser) => chooser,
            Err(fault) => {
                errors.push("chooser", error(fault));
                None
            }
        };
        Some(CheckedFill {
            label: fill.label.clone(),
            class: class?,
            attribute: attribute?,
            chooser: chooser?,
        })
    }

    /// Checks the keys of a widget `ContentColumns` against `objects`, the class of the objects
    /// of the content. Both errors are reported.
    fn content_columns(
        &mut self,
        field: &FieldDef,
        columns: &ContentColumnsDef,
        objects: ClassId,
        location: &str,
    ) -> Option<CheckedContentWidget> {
        let model = self.model;
        let class = model.class(objects);
        let by = class.reference(&columns.by).filter(|&reference| {
            let reference = model.reference(reference);
            !reference.is_containment() && !reference.is_many()
        });
        let value = class.attribute(&columns.value);
        let place = format!("{location}.widget");
        if by.is_none() {
            let error = ConfigError::ContentColumnsBy {
                class: self.class_name(),
                location: location.to_owned(),
                path: field.path.clone(),
                by: format!("{}.{}", class.name(), columns.by),
            };
            self.report(&place, "by", error);
        }
        if value.is_none() {
            let error = ConfigError::ContentColumnsValue {
                class: self.class_name(),
                location: location.to_owned(),
                path: field.path.clone(),
                value: format!("{}.{}", class.name(), columns.value),
            };
            self.report(&place, "value", error);
        }
        Some(CheckedContentWidget::Columns {
            class: objects,
            by: by?,
            value: value?,
        })
    }

    /// The widget `def` cannot show `shown`: the error names the type of the attribute, or the
    /// class of the target of the reference.
    fn report_mismatch(&mut self, shown: Shown, def: &FieldWidget, path: &str, location: &str) {
        let attr_type = match shown {
            Shown::Attribute(attr) => {
                let attribute = self.model.attribute(attr);
                let name = self.model.type_name(attribute.attr_type());
                match attribute.is_many() {
                    true => format!("{name} [*]"),
                    false => name.to_owned(),
                }
            }
            Shown::Link(reference) => {
                let target = self.model.reference(reference).target();
                self.model.class(target).name().to_owned()
            }
        };
        self.report(
            location,
            "widget",
            ConfigError::WidgetMismatch {
                class: self.class_name(),
                location: location.to_owned(),
                path: path.to_owned(),
                widget: def.name(),
                attr_type,
            },
        );
    }

    /// Checks the options of a widget of `shown`: the number of lines of a text area, the pattern
    /// of a date, the unit of a number. Its compatibility with the attribute is checked apart.
    /// `None` after an error.
    fn widget(
        &mut self,
        def: &FieldWidget,
        shown: Shown,
        path: &str,
        location: &str,
    ) -> Option<CheckedWidget> {
        let pattern = |checker: &mut Self, format: &Option<String>, with_time: bool| {
            let Some(pattern) = format else {
                return Some(None);
            };
            match DatePattern::parse(pattern, with_time) {
                Ok(parsed) => Some(Some(parsed)),
                Err(error) => {
                    checker.report(
                        &format!("{location}.widget"),
                        "format",
                        ConfigError::FieldPattern {
                            class: checker.class_name(),
                            location: location.to_owned(),
                            path: path.to_owned(),
                            pattern: pattern.clone(),
                            error: Box::new(error),
                        },
                    );
                    None
                }
            }
        };
        Some(match def {
            FieldWidget::TextField(_) => CheckedWidget::TextField,
            FieldWidget::TextArea(area) => {
                let rows = area.rows.unwrap_or(DEFAULT_TEXT_AREA_ROWS);
                if !TEXT_AREA_ROWS.contains(&rows) {
                    self.report(
                        &format!("{location}.widget"),
                        "rows",
                        ConfigError::TextAreaRows {
                            class: self.class_name(),
                            location: location.to_owned(),
                            rows,
                        },
                    );
                    return None;
                }
                CheckedWidget::TextArea { rows }
            }
            FieldWidget::NumberField(def) => {
                let attribute = shown.attribute().map(|attr| self.model.attribute(attr));
                // Another property does not accept this widget: one error is enough.
                let number = attribute.filter(|attribute| attribute.attr_type().is_number());
                let class = self.class_name();
                let look = number.map(|attribute| {
                    check_look(
                        attribute,
                        (def.unit.as_deref(), def.decimals),
                        self.units,
                        || (class.clone(), path.to_owned()),
                        &mut self.errors.at(&format!("{location}.widget")),
                    )
                });
                CheckedWidget::NumberField {
                    look: look.unwrap_or_default(),
                    place: def.unit_place,
                }
            }
            FieldWidget::CheckBox(_) => CheckedWidget::CheckBox,
            FieldWidget::ComboBox(_) => CheckedWidget::ComboBox,
            FieldWidget::RadioGroup(_) => CheckedWidget::RadioGroup,
            FieldWidget::DateField(date) => {
                CheckedWidget::Date(pattern(self, &date.format, false)?)
            }
            FieldWidget::DateTimeField(date) => {
                CheckedWidget::DateTime(pattern(self, &date.format, true)?)
            }
            FieldWidget::ColorField(_) => CheckedWidget::Color,
            FieldWidget::UnitField(_) => CheckedWidget::Unit,
            FieldWidget::ContentTable(_)
            | FieldWidget::ContentColumns(_)
            | FieldWidget::ContentForm(_)
            | FieldWidget::ContentTree(_)
            | FieldWidget::ContentWithForm(_) => unreachable!("refused by its caller"),
        })
    }
}

#[cfg(test)]
mod tests;
