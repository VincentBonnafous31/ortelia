//! The presentations of `app.json`, as they are written: how the objects of a class are shown in a
//! table, a tree, a title.

use ortelia_model::condition::ConditionDef;
use serde::{Deserialize, Serialize};

use crate::form::FormDef;
use crate::icon::{ColumnIconDef, IconSectionDef};
use crate::style::StyleSectionDef;

/// The range of the width of a column, in points.
pub const MIN_COLUMN_WIDTH: u32 = 20;
pub const MAX_COLUMN_WIDTH: u32 = 2_000;

/// The presentations of the classes: the default set.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct PresentationsDef {
    /// How the objects of a class are presented: their label, their table, their form, their
    /// children in a tree. One per class at most; their order has no meaning.
    #[serde(default)]
    pub items: Vec<PresentationDef>,
}

/// A named set of presentations.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct PresentationSetDef {
    /// Its name, distinct from those of the other sets: the key `presentations` of a widget or
    /// of a chooser cites it.
    pub name: String,
    /// The name of the set it extends; without it, the default set (`presentations` of the
    /// application). A section the set does not declare, for a class and its super classes, is
    /// searched in its parent, and so on up to the default set.
    #[serde(default)]
    pub extends: Option<String>,
    /// Its presentations, one per class at most, checked as those of the default set.
    #[serde(default)]
    pub presentations: Vec<PresentationDef>,
}

/// The presentation of a class: how its objects are shown. Each section (`label`, `table`,
/// `form`, `tree`, `icon`, `style`) is taken from the nearest class that declares it: the class itself, then its
/// super classes, the nearest first.
// `PartialEq` without `Eq`: the weights of the columns of a form are `f64`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct PresentationDef {
    /// The name of the class.
    pub class: String,
    /// The text that names an object of the class, in a tree. Declared by no class: the label
    /// of the class.
    #[serde(default)]
    pub label: Option<LabelDef>,
    /// The table of the objects of the class. Declared by no class: the columns are the
    /// attributes of the class, in the order of the model.
    #[serde(default)]
    pub table: Option<TableDef>,
    /// The form of an object of the class. Declared by no class: one field per attribute, in the
    /// order of the model.
    #[serde(default)]
    pub form: Option<FormDef>,
    /// The children of an object of the class in a tree. Declared by no class: the objects of
    /// all the containment references of the class, in the order of the model.
    #[serde(default)]
    pub tree: Option<TreeDef>,
    /// The icon of an object of the class, in a tree and in the banner of a form. Declared by
    /// no class: no icon.
    #[serde(default)]
    pub icon: Option<IconSectionDef>,
    /// The style of the row of an object of the class, in the tables of the views and of the
    /// forms. Declared by no class: no style.
    #[serde(default)]
    pub style: Option<StyleSectionDef>,
    /// The descriptions of attributes of the class, one entry per attribute. For each
    /// attribute, the class takes the entry of the nearest class that describes it, the class
    /// itself then its super classes, as a whole. An attribute described by no class can be
    /// edited, and all its values are formatted.
    #[serde(default)]
    pub features: Vec<FeatureDef>,
}

/// The description of a property of a class: whether the field of an attribute can be edited,
/// whether the objects of a list can be deleted, the stored values shown by a text, and the
/// chooser of its field.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct FeatureDef {
    /// The name of a property of the class, inherited ones included, described once by the
    /// presentation: an attribute, or a reference described only by its `chooser`, its `creator`
    /// and `removable`.
    pub path: String,
    /// `false`: the field of the attribute is disabled in every form of the class; with a
    /// `chooser`, its value is then only chosen in the dialog. `true` by default.
    #[serde(default)]
    pub editable: Option<bool>,
    /// `false`, for a containment reference with several objects: they are not deleted one by one,
    /// neither by an action nor in a form; they may still move. `true` by default.
    #[serde(default)]
    pub removable: Option<bool>,
    /// Stored values shown by a text, in the cells of a table, the fields of a form and the
    /// labels of objects; typing this text in a field gives the value. Only for an integer, a
    /// decimal, a date or a date-time.
    #[serde(default)]
    pub values: Vec<ValueTextDef>,
    /// The identifier of a chooser: the field has a button that opens its dialog, whose answer
    /// becomes the value of the field. A `Path` chooser for an attribute of type text, an
    /// `Objects` chooser for a single non-containment reference.
    #[serde(default)]
    pub chooser: Option<String>,
    /// The identifier of a creator: the field has a button that opens its dialog, and designates
    /// the object created. For a single non-containment reference to its class, or for an
    /// attribute of type text, which gets the identifier of the object.
    #[serde(default)]
    pub creator: Option<String>,
}

/// A stored value shown by a text.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ValueTextDef {
    /// The value, in the form of the data files: a number written with a point (`-1`, `1.5`),
    /// a date `yyyy-MM-dd`, a date-time RFC 3339 with its offset.
    pub value: String,
    /// The key of its text in `labels`, distinct in each language from the texts of the other
    /// values of the attribute, spaces around and case ignored.
    pub label: String,
}

/// The label of the objects of a class: the value of one of its attributes (`path`), or a
/// template (`text`), exactly one of the two.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct LabelDef {
    /// The name of an attribute of the class, inherited ones included, not a boolean. An object
    /// without a value for it is named by the label of its class.
    #[serde(default)]
    pub path: Option<String>,
    /// The key of a template in `labels`: a text where `{name}` stands for the value of the
    /// attribute `name` of the class, inherited ones included, not a boolean; `{{` and `}}`
    /// write a brace. A part between `<i>` and `</i>` is in italics in a tree, and disappears
    /// when no attribute that it cites has a value. An object without a value for any attribute
    /// of its template is named by the label of its class.
    #[serde(default)]
    pub text: Option<String>,
}

/// The children of an object of a class in a tree.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct TreeDef {
    /// The children, in this order: the objects reached by each path. Empty: the objects of the
    /// class are leaves.
    #[serde(default)]
    pub children: Vec<TreeChildDef>,
}

/// A child of a tree: the objects reached by a path of references.
// An object rather than a name: each child has options, and may get others later (a sort) without
// a change of format.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct TreeChildDef {
    /// Names of references separated by points (`superClass.attributes`): each one a reference
    /// of the class reached by the previous ones, inherited ones included, all single but the
    /// last. In a tree of the window, a single containment reference of the class; a path
    /// through other references is only for the tree of a choice dialog.
    pub path: String,
    /// `true`: the objects reached are under an intermediate node, named by the label of the
    /// reference. For a tree view only: without effect elsewhere. `false` by default.
    #[serde(default)]
    pub group: bool,
    /// The icon of the intermediate node (`group`): the `id` of a declared icon.
    #[serde(default)]
    pub icon: Option<String>,
    /// `true`: the objects reached are not shown, their own children take their place.
    /// Not in the tree of a content. `false` by default.
    #[serde(default)]
    pub inline: bool,
    /// The class of the objects shown, among those reached: the target of the last reference, or
    /// a subclass. For the tree of a choice dialog only.
    #[serde(default)]
    pub class: Option<String>,
    /// The condition under which the child is followed, checked against the class of the
    /// presentation and evaluated on the object of the node. For the tree of a choice dialog
    /// only.
    #[serde(default)]
    pub when: Option<ConditionDef>,
}

/// The tables of a class, in the views and in the forms: what they have around their rows, what the
/// user can change in them, their columns and their initial sort. In a list of several classes, one
/// section gives the options and the prepared filters: that of the class of the list, or else the
/// first one of its concrete classes.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct TableDef {
    /// `true`: a text above the table filters its rows.
    #[serde(default)]
    pub filter: bool,
    /// `true`: a funnel in each header of a view filters its column, by its values or between two
    /// bounds.
    #[serde(default)]
    pub column_filter: bool,
    /// `true`: the number of its rows is shown above the table.
    #[serde(default)]
    pub counter: bool,
    /// `true`: each row begins with the icon of its object, as in a tree.
    #[serde(default)]
    pub object_icon: bool,
    /// `false` removes the headers of the columns, by which they are sorted, filtered, moved and
    /// chosen; `true` by default.
    #[serde(default)]
    pub header: Option<bool>,
    /// `false`: a click on a header does not sort. `true` by default.
    #[serde(default)]
    pub sortable: Option<bool>,
    /// `false`: the columns keep their width. `true` by default.
    #[serde(default)]
    pub resizable: Option<bool>,
    /// `false`: the columns of a view keep their order. `true` by default.
    #[serde(default)]
    pub movable: Option<bool>,
    /// `true`: a right click on a header of a view chooses the columns shown, among those below and
    /// the other properties of the class.
    #[serde(default)]
    pub column_choice: bool,
    /// `false`: a view opens as declared here, whatever the user changed before (columns, sort,
    /// filters). `true` by default.
    #[serde(default)]
    pub keep_settings: Option<bool>,
    /// `false`: every row has the background of the window. `true` by default: one row out of two
    /// is tinted.
    #[serde(default)]
    pub striped: Option<bool>,
    /// The height of the rows, the same for all.
    #[serde(default)]
    pub row_height: RowHeight,
    /// Filters ready to be chosen, one at a time, in a list above a view: in this order, after "All
    /// rows".
    #[serde(default)]
    pub prepared_filters: Vec<PreparedFilterDef>,
    /// Without column, those of a class without this section: in a view its attributes, in a form
    /// the fields of its own form.
    #[serde(default)]
    pub columns: Vec<ColumnDef>,
    /// The initial sort: columns of the table, or attributes of the class if it declares none, the
    /// first one first.
    #[serde(default)]
    pub sort: Vec<SortDef>,
}

/// The height of the rows of a table.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "lowercase")]
pub enum RowHeight {
    /// One line of text, with nothing around it: the most rows in sight.
    Compact,
    /// One line of text.
    #[default]
    Normal,
    /// One line of text, with room around it.
    Medium,
    /// Two lines of text: a long one goes on the second.
    Large,
}

/// A filter ready to be chosen: the rows whose object meets a condition.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct PreparedFilterDef {
    /// Its name, not empty and distinct from those of the other filters of the table: the session
    /// state cites it.
    pub name: String,
    /// The key of its text in `labels`.
    pub label: String,
    /// `true`: the filter is chosen at the opening. One of the table at most.
    #[serde(default)]
    pub active: bool,
    /// The condition, on the objects of the class. In a list of several classes, an object of
    /// another class does not meet it.
    pub when: ConditionDef,
}

/// A column of a table.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ColumnDef {
    /// The name of an attribute of the class, inherited ones included; of the class `of` for a
    /// column that declares one. Without `path`, such a column shows the label of its object.
    #[serde(default)]
    pub path: Option<String>,
    /// The class of an object that contains the one of the row, directly or not: the column shows
    /// this object, the nearest one, instead of that of the row. Not shown in the table of a form.
    #[serde(default)]
    pub of: Option<String>,
    /// The width of the column, in points (20 to 2000). By default, a width for its type.
    #[serde(default)]
    pub width: Option<u32>,
    /// By default, numbers are aligned to the right, booleans and dates centred, and texts to
    /// the left.
    #[serde(default)]
    pub align: Option<Align>,
    /// For a date or a date-time, an LDML pattern: `dd/MM/yyyy`, `d MMMM yyyy HH:mm`…
    #[serde(default)]
    pub format: Option<String>,
    /// For a number, the name of the unit in which it is shown, of the same quantity as that of the
    /// model. By default, the unit chosen in the menu of the units, else that of the model. Not for
    /// an attribute that reads its unit in the data (`unitFrom`).
    #[serde(default)]
    pub unit: Option<String>,
    /// For a number, the number of decimals shown, from 0 to 10, zeros included. By default, those
    /// that the value needs.
    #[serde(default)]
    pub decimals: Option<u32>,
    /// The icon of its cells, at their left edge. By default, none.
    #[serde(default)]
    pub icon: Option<ColumnIconDef>,
    /// The style of its cells, which completes that of their row: a colour of both is that of the
    /// column. By default, none.
    #[serde(default)]
    pub style: Option<StyleSectionDef>,
    /// `true`: its cells show their icon only, and their value in a tooltip. The sort and the
    /// filter still use the value. The column must have an icon.
    #[serde(default)]
    pub hide_value: bool,
    /// `true`: the column is not shown at first. The user shows it if the table has
    /// `columnChoice`. Not all the columns of a table.
    #[serde(default)]
    pub hidden: bool,
}

/// The alignment of the values of a column.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "lowercase")]
pub enum Align {
    Left,
    Center,
    Right,
}

/// A criterion of the initial sort.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct SortDef {
    /// The path of a column of the table.
    #[serde(default)]
    pub path: Option<String>,
    /// The class `of` of this column, if it declares one.
    #[serde(default)]
    pub of: Option<String>,
    #[serde(default)]
    pub order: SortOrder,
}

/// The direction of a sort.
// `Serialize`: the presentation writes it in the session state file, with the same names.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "lowercase")]
pub enum SortOrder {
    /// Ascending, the default.
    #[default]
    Asc,
    Desc,
}
