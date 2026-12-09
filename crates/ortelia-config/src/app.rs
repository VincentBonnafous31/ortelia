//! The file `app.json`, as read by serde, and the errors of `app.json`.

use std::fmt;

use ortelia_model::condition::ConditionError;
use ortelia_model::json_error::{JsonError, declared_format_version};
use serde::{Deserialize, Serialize};

use crate::form::{FormDef, TEXT_AREA_ROWS};
use crate::icon::{IconDef, IconSectionDef};
use crate::pattern::PatternError;

/// The version of the format of `app.json` that this version of Ortelia reads.
pub const APP_FORMAT_VERSION: &str = "0.20";

/// The largest number of levels a tree unfolds when it opens (`expandLevels`).
pub const MAX_EXPAND_LEVELS: u32 = 10;
/// The number of levels a tree unfolds when it opens, by default: its start node only.
pub const DEFAULT_EXPAND_LEVELS: u32 = 1;

/// The range of the width and the height of the window, in points.
pub const MIN_WINDOW_SIZE: u32 = 200;
pub const MAX_WINDOW_SIZE: u32 = 10_000;
/// The range of the width of a column, in points.
pub const MIN_COLUMN_WIDTH: u32 = 20;
pub const MAX_COLUMN_WIDTH: u32 = 2_000;

/// A whole `app.json`: the definition of an application.
//
// Like the model file, it refuses a misspelt key (`deny_unknown_fields`), and
// `rename_all = "camelCase"` maps `formatVersion` to `format_version`. Plain comments, not doc
// comments: those become the descriptions of the JSON Schema, shown by text editors.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct AppFile {
    pub format_version: String,
    /// The identifier of the application.
    pub id: String,
    /// Its name, for the user.
    pub name: String,
    /// The languages of the application, as codes (`fr`, `en`). The first one is the current
    /// language.
    pub languages: Vec<String>,
    /// The labels of the classes, attributes and enum literals, one group per language.
    #[serde(default)]
    pub labels: Vec<LabelGroup>,
    /// The icons of the application, as SVG files: the presentations cite them by their
    /// identifier.
    #[serde(default)]
    pub icons: Vec<IconDef>,
    pub model: ModelSection,
    #[serde(default)]
    pub sources: Vec<SourceDef>,
    /// The channels of the events between widgets: a widget sends on one of them (`send`), and
    /// receives some (`receive`).
    #[serde(default)]
    pub channels: Vec<ChannelDef>,
    /// The actions that the menus propose, in the menu bar, the toolbar of a table or a context
    /// menu: create an object, delete the selected objects, save, quit.
    #[serde(default)]
    pub actions: Vec<ActionDef>,
    /// How the objects of a class are presented: their label, their table, their form, their
    /// children in a tree.
    #[serde(default)]
    pub presentations: Vec<PresentationDef>,
    /// The main window.
    pub window: WindowDef,
}

/// An action, chosen by `_type_`: defined once, cited by the entries of the menus that propose
/// it.
//
// Each variant repeats `id`, `label` and `shortcut` rather than sharing a flattened struct:
// serde cannot combine `#[serde(flatten)]` with `deny_unknown_fields`. Like a sealed interface
// in Java implemented by several records, with the common accessors below.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(tag = "_type_", deny_unknown_fields)]
pub enum ActionDef {
    /// Creates an empty object in a containment reference.
    Create(CreateActionDef),
    /// Deletes the selected objects, with their content.
    Delete(DeleteActionDef),
    /// Empties the branch of a source, which loses its location.
    NewSource(SourceActionDef),
    /// Reads into the branch of a source a file chosen in a dialog.
    OpenSource(SourceActionDef),
    /// Reads again the location of a source.
    ReloadSource(SourceActionDef),
    /// Writes a source to its location, or asks for one if it has none.
    SaveSource(SourceActionDef),
    /// Writes a source to a file chosen in a dialog, which becomes its location.
    SaveSourceAs(SourceActionDef),
    /// Saves the sources modified since they were read or last saved.
    SaveAll(WindowActionDef),
    /// Asks to close the window, after the question of the unsaved changes if there are some.
    Quit(WindowActionDef),
}

impl ActionDef {
    pub fn id(&self) -> &str {
        match self {
            ActionDef::Create(action) => &action.id,
            ActionDef::Delete(action) => &action.id,
            ActionDef::SaveAll(action) | ActionDef::Quit(action) => &action.id,
            ActionDef::NewSource(action)
            | ActionDef::OpenSource(action)
            | ActionDef::ReloadSource(action)
            | ActionDef::SaveSource(action)
            | ActionDef::SaveSourceAs(action) => &action.id,
        }
    }

    /// The key of its label; `None` for an action of the window without one, shown by a text of
    /// Ortelia.
    pub fn label(&self) -> Option<&str> {
        match self {
            ActionDef::Create(action) => Some(&action.label),
            ActionDef::Delete(action) => Some(&action.label),
            ActionDef::SaveAll(action) | ActionDef::Quit(action) => action.label.as_deref(),
            ActionDef::NewSource(action)
            | ActionDef::OpenSource(action)
            | ActionDef::ReloadSource(action)
            | ActionDef::SaveSource(action)
            | ActionDef::SaveSourceAs(action) => action.label.as_deref(),
        }
    }

    pub fn shortcut(&self) -> Option<&str> {
        match self {
            ActionDef::Create(action) => action.shortcut.as_deref(),
            ActionDef::Delete(action) => action.shortcut.as_deref(),
            ActionDef::SaveAll(action) | ActionDef::Quit(action) => action.shortcut.as_deref(),
            ActionDef::NewSource(action)
            | ActionDef::OpenSource(action)
            | ActionDef::ReloadSource(action)
            | ActionDef::SaveSource(action)
            | ActionDef::SaveSourceAs(action) => action.shortcut.as_deref(),
        }
    }
}

/// An action of the window: it needs no selection, and may be cited by any menu.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct WindowActionDef {
    /// The identifier of the action, unique among the actions, cited by the menus.
    pub id: String,
    /// The key of the label of the action (in `labels`). By default, the text of Ortelia:
    /// « Enregistrer » or « Quitter », in the current language.
    #[serde(default)]
    pub label: Option<String>,
    /// The keyboard shortcut, as for the other actions. It acts wherever the focus is, and no
    /// other action may have it.
    #[serde(default)]
    pub shortcut: Option<String>,
}

/// An action on a source: create it empty, open a file in it, read it again, save it, save it
/// elsewhere.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct SourceActionDef {
    /// The identifier of the action, unique among the actions, cited by the menus.
    pub id: String,
    /// The key of the label of the action (in `labels`). By default, a text of Ortelia:
    /// « Nouveau », « Ouvrir… », « Recharger », « Enregistrer » or « Enregistrer sous… ».
    #[serde(default)]
    pub label: Option<String>,
    /// The keyboard shortcut, as for the other actions.
    #[serde(default)]
    pub shortcut: Option<String>,
    /// The identifier of the source it acts on. With it, the action is an action of the window,
    /// which the menu bar may cite and whose shortcut acts everywhere; without it, the source
    /// is that of the objects selected in the widget that proposes the action.
    #[serde(default)]
    pub source: Option<String>,
}

/// An entry of a menu, chosen by `_type_`: in the menu bar, the toolbar of a table, a context
/// menu.
//
// Recursive through the `Vec` of `MenuDef`, like `Content` through the children of a split.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(tag = "_type_", deny_unknown_fields)]
pub enum MenuEntryDef {
    /// A menu: a submenu in a menu, a drop-down button in a toolbar.
    Menu(MenuDef),
    /// An action: its label and its shortcut are those of the action.
    Item(ItemDef),
    /// A line between the entries around it.
    Separator(NoKeys),
    /// One entry per language of `languages`, the current one marked. Only in a menu.
    Languages(NoKeys),
}

impl MenuEntryDef {
    /// The keys of the labels of the menus of `entries`, submenus included.
    pub fn label_keys(entries: &[MenuEntryDef]) -> Vec<&str> {
        let mut keys = Vec::new();
        for entry in entries {
            if let MenuEntryDef::Menu(menu) = entry {
                keys.push(menu.label.as_str());
                keys.extend(MenuEntryDef::label_keys(&menu.entries));
            }
        }
        keys
    }
}

/// A menu and its entries.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct MenuDef {
    /// The key of its label (in `labels`).
    pub label: String,
    /// Its entries, from top to bottom: at least one.
    pub entries: Vec<MenuEntryDef>,
}

/// The entry of an action.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ItemDef {
    /// The identifier of an action of `actions`.
    pub action: String,
}

/// An entry without keys.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct NoKeys {}

/// An action that creates an empty object of a class in a containment reference. In a table,
/// the reference is the list of the table; in a tree, the one of the selected object.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct CreateActionDef {
    /// The identifier of the action, unique among the actions, cited by the widgets.
    pub id: String,
    /// The key of the label of the action (in `labels`), shown in the toolbar and the menus.
    pub label: String,
    /// The keyboard shortcut: modifiers `Ctrl`, `Shift`, `Alt`, optional and in this order, then
    /// a key (`A` to `Z`, `0` to `9`, `F1` to `F12`, `Delete`, `Insert`), separated by `+`:
    /// `Ctrl+N`, `Delete`.
    #[serde(default)]
    pub shortcut: Option<String>,
    /// The class of the object that holds the reference, or one of its super classes.
    pub owner: String,
    /// The name of a containment reference of `owner`, inherited ones included.
    pub reference: String,
    /// The concrete class of the object created: the type of the reference or one of its
    /// subclasses. By default, the type of the reference, which must then be concrete.
    #[serde(default)]
    pub class: Option<String>,
}

/// An action that deletes the selected objects, with their content.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct DeleteActionDef {
    /// The identifier of the action, unique among the actions, cited by the widgets.
    pub id: String,
    /// The key of the label of the action (in `labels`), shown in the toolbar and the menus.
    pub label: String,
    /// The keyboard shortcut: modifiers `Ctrl`, `Shift`, `Alt`, optional and in this order, then
    /// a key (`A` to `Z`, `0` to `9`, `F1` to `F12`, `Delete`, `Insert`), separated by `+`:
    /// `Ctrl+N`, `Delete`.
    #[serde(default)]
    pub shortcut: Option<String>,
    /// The class of the objects the action deletes, subclasses included. By default, any object
    /// but the root.
    #[serde(default)]
    pub class: Option<String>,
}

/// The model of the application.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ModelSection {
    /// The model files, relative to the folder of `app.json`.
    pub files: Vec<String>,
    /// The name of the class of the root object.
    pub root: String,
}

/// A source of data, chosen by `_type_` after the way it is reached: it fills a branch of the
/// data. `File` is the only kind.
//
// Like a sealed interface in Java with one implementation today; `Rest` and `Plugin` will add
// variants, each with its own keys.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(tag = "_type_", deny_unknown_fields)]
pub enum SourceDef {
    /// A file, read when the application opens and written by the actions that save.
    File(FileSourceDef),
}

impl SourceDef {
    /// The keys of the source, whatever its kind (only `File` today).
    pub fn file_def(&self) -> &FileSourceDef {
        match self {
            SourceDef::File(def) => def,
        }
    }
}

/// A source read from a file.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct FileSourceDef {
    pub id: String,
    pub format: SourceFormat,
    /// The file opened when the application starts, relative to the folder of `app.json`.
    /// Without it, the source starts empty.
    #[serde(default)]
    pub file: Option<String>,
    /// The key of the label that names the source in the dialogs; without it, the source is
    /// named by its identifier.
    #[serde(default)]
    pub label: Option<String>,
    /// The branch it fills: `/` for the root, or `/r1/…/rn`, names of containment references.
    pub target: String,
    /// `true` if the source is only read: never written, its objects cannot be modified.
    #[serde(default)]
    pub read_only: bool,
}

/// A channel of events between widgets: a widget sends on it, and the widgets that receive it
/// get the events.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ChannelDef {
    /// The identifier of the channel, unique among the channels. The views and the splits have
    /// their own identifiers.
    pub id: String,
}

/// The labels of one language.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct LabelGroup {
    /// The language, one of `languages`.
    pub lang: String,
    pub entries: Vec<LabelEntry>,
}

/// A label: the text shown for a class (`Personne`), an attribute (`Personne.nom`) or an enum
/// literal (`SituationFamiliale.MARIE`).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct LabelEntry {
    pub key: String,
    pub text: String,
}

/// The presentation of a class: how its objects are shown. Each section (`label`, `table`,
/// `form`, `tree`) is taken from the nearest class that declares it: the class itself, then its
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
    /// The descriptions of attributes of the class, one entry per attribute. For each
    /// attribute, the class takes the entry of the nearest class that describes it, the class
    /// itself then its super classes, as a whole. An attribute described by no class can be
    /// edited, and all its values are formatted.
    #[serde(default)]
    pub features: Vec<FeatureDef>,
}

/// The description of an attribute of a class: whether its field can be edited, and the stored
/// values shown by a text.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct FeatureDef {
    /// The name of an attribute of the class, inherited ones included, described once by the
    /// presentation.
    pub path: String,
    /// `false`: the field of the attribute is disabled in every form of the class. `true` by
    /// default.
    #[serde(default)]
    pub editable: Option<bool>,
    /// Stored values shown by a text, in the cells of a table, the fields of a form and the
    /// labels of objects; typing this text in a field gives the value. Only for an integer, a
    /// decimal, a date or a date-time.
    #[serde(default)]
    pub values: Vec<ValueTextDef>,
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
    /// write a brace. An object without a value for any attribute of its template is named by
    /// the label of its class.
    #[serde(default)]
    pub text: Option<String>,
}

/// The children of an object of a class in a tree.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct TreeDef {
    /// The containment references whose objects are the children, in this order. Empty: the
    /// objects of the class are leaves.
    pub children: Vec<TreeChildDef>,
}

/// A child reference of a tree.
// An object rather than a name: each child may get options later (an intermediate node, a
// sort) without a change of format.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct TreeChildDef {
    /// The name of a containment reference of the class, inherited ones included.
    pub reference: String,
}

/// The table of a class: its columns and its initial sort.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct TableDef {
    pub columns: Vec<ColumnDef>,
    /// The initial sort: columns of the table, the first one first.
    #[serde(default)]
    pub sort: Vec<SortDef>,
}

/// A column of a table.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ColumnDef {
    /// The name of an attribute of the class, inherited ones included.
    pub path: String,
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
    pub path: String,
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

/// The main window.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct WindowDef {
    /// The key of the label of the title of the window (in `labels`), looked up in the current
    /// language. By default, the title is the name of the application, as it is.
    #[serde(default)]
    pub title: Option<String>,
    /// The initial width, in points (200 to 10000).
    #[serde(default)]
    pub width: Option<u32>,
    /// The initial height, in points (200 to 10000).
    #[serde(default)]
    pub height: Option<u32>,
    /// The menu bar: menus only, at the first level. By default, the menu « Fichier »
    /// (Enregistrer, Ctrl+S; Quitter) and the menu « Affichage » (Langue), with the texts of
    /// Ortelia.
    #[serde(default)]
    pub menu: Option<Vec<MenuEntryDef>>,
    pub content: Content,
}

/// The content of a window, or a child of a split, chosen by `_type_`.
//
// An internally tagged enum: serde reads `_type_` and gives the other keys to the variant, like
// `@JsonTypeInfo(use = NAME, property = "_type_")` in Jackson. Tab stacks will be another
// variant. `PartialEq` without `Eq`, like every type that holds weights: `f64` is not `Eq`
// (NaN is not equal to itself).
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(tag = "_type_", deny_unknown_fields)]
pub enum Content {
    /// A view: a place in the window that holds a widget.
    View(ViewDef),
    /// A split: children side by side, or one above the other, each with a share of the space.
    Split(SplitDef),
}

impl Content {
    /// The identifier of the view or of the split.
    pub fn id(&self) -> &str {
        match self {
            Content::View(view) => &view.id,
            Content::Split(split) => &split.id,
        }
    }
}

/// A view: a place in the window that holds a widget. The widget carries its data and its
/// channels.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ViewDef {
    /// The identifier of the view, unique among the views and splits of the window.
    pub id: String,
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
    /// The identifier of the split, unique among the views and splits of the window.
    pub id: String,
    pub direction: Direction,
    /// One weight per child, each strictly positive: a child gets its weight divided by the sum
    /// of the weights (`[65, 35]`: 65 % and 35 %). By default, equal shares.
    #[serde(default)]
    pub weights: Option<Vec<f64>>,
    /// At least two children: views or splits.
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
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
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
}

impl Widget {
    /// The channel on which the widget sends its events, if any: only a table or a tree sends.
    pub fn send(&self) -> Option<&str> {
        match self {
            Widget::Table(table) => table.send.as_deref(),
            Widget::Tree(tree) => tree.send.as_deref(),
            Widget::Empty(_) | Widget::Form(_) => None,
        }
    }

    /// The channels whose events the widget receives: none for an empty view.
    pub fn receive(&self) -> &[String] {
        match self {
            Widget::Table(table) => &table.receive,
            Widget::Tree(tree) => &tree.receive,
            Widget::Form(form) => &form.receive,
            Widget::Empty(_) => &[],
        }
    }

    /// The entries of the toolbar of the widget: only a table has one.
    pub fn toolbar(&self) -> &[MenuEntryDef] {
        match self {
            Widget::Table(table) => &table.toolbar,
            Widget::Tree(_) | Widget::Empty(_) | Widget::Form(_) => &[],
        }
    }

    /// The entries of the context menu of the widget: a table or a tree.
    pub fn context_menu(&self) -> &[MenuEntryDef] {
        match self {
            Widget::Table(table) => &table.context_menu,
            Widget::Tree(tree) => &tree.context_menu,
            Widget::Empty(_) | Widget::Form(_) => &[],
        }
    }
}

/// A table of the objects of a list, presented as their class says.
// Each widget refuses the keys it does not accept (`deny_unknown_fields`): a `send` in a form,
// a `data` in an empty view, like any misspelt key.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct TableWidget {
    /// The data shown: `/r1/…/rn`, containment references from the root, the last one a list.
    pub data: String,
    /// The channel on which the table sends its selection, at each change.
    #[serde(default)]
    pub send: Option<String>,
    /// The channels whose selections the table receives, sent by other widgets.
    #[serde(default)]
    pub receive: Vec<String>,
    /// The entries shown above the table, on the line of its filter: a button per action, a
    /// drop-down button per menu, a line per separator.
    #[serde(default)]
    pub toolbar: Vec<MenuEntryDef>,
    /// The entries of the menu opened by a right click. The menu shows the actions that apply
    /// to the selection.
    #[serde(default, rename = "contextMenu")]
    pub context_menu: Vec<MenuEntryDef>,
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
    /// The entries of the menu opened by a right click. The menu shows the actions that apply
    /// to the selection.
    #[serde(default)]
    pub context_menu: Vec<MenuEntryDef>,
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
    /// The channels whose events the form receives: it shows the selected object, if only one.
    #[serde(default)]
    pub receive: Vec<String>,
    /// `false` removes the banner above the form, which shows the icon and the label of the
    /// object shown; `true` by default.
    #[serde(default)]
    pub banner: Option<bool>,
}

/// The format of a source.
// serde refuses any other value, and its error names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "lowercase")]
pub enum SourceFormat {
    Json,
}

impl AppFile {
    /// Reads the text of an `app.json`, and checks its version.
    pub fn parse(text: &str) -> Result<AppFile, ConfigError> {
        // The version first: a file of another format is refused for its version, not for a
        // key that its format allowed. A file whose version cannot be read fails the reading
        // below.
        if let Some(found) = declared_format_version(text)
            && found != APP_FORMAT_VERSION
        {
            return Err(ConfigError::Version { found });
        }
        // The JSON error keeps the key or the value that serde_json names in its sentence
        // ("unknown field `sourcse`", "missing field `target`", "unknown variant `xml`").
        serde_json::from_str(text)
            .map_err(|error| ConfigError::Syntax(JsonError::from_serde(&error)))
    }
}

/// An error of `app.json`: when reading it, or when checking it against its model.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConfigError {
    /// The file is not valid JSON, or does not have the expected keys and types.
    Syntax(JsonError),
    /// `formatVersion` is not the version this version of Ortelia reads.
    Version { found: String },
    /// `model.root` names no class of the model.
    UnknownRoot { class: String },
    /// `model.root` names an abstract class.
    AbstractRoot { class: String },
    /// A target is not `/` nor a path `/r1/…/rn` of names.
    InvalidTarget { source: String, target: String },
    /// A segment of a target names no containment reference of the class reached.
    UnknownSegment {
        source: String,
        segment: String,
        class: String,
    },
    /// An intermediate segment of a target is a list, which cannot be traversed.
    ListTraversed {
        source: String,
        segment: String,
        class: String,
    },
    /// An intermediate segment of a target has an abstract type: the object to create there
    /// would have no class.
    AbstractTraversed {
        source: String,
        segment: String,
        class: String,
    },
    /// Two sources have the same identifier.
    DuplicateSource { id: String },
    /// Two sources fill the same branch, or one fills a branch inside the other's.
    SourceConflict { first: String, second: String },
    /// `languages` is empty.
    NoLanguage,
    /// A language is declared twice in `languages`.
    DuplicateLanguage { lang: String },
    /// The width or the height of the window is out of its range.
    WindowSize { key: &'static str, value: u32 },
    /// The data of a view is not a path `/r1/…/rn` of names.
    InvalidData { view: String, data: String },
    /// A segment of the data of a view names no containment reference of the class reached.
    UnknownDataSegment {
        view: String,
        segment: String,
        class: String,
    },
    /// An intermediate segment of the data of a view is a list.
    DataListTraversed {
        view: String,
        segment: String,
        class: String,
    },
    /// The last segment of the data of a view is not a list.
    DataNotList { view: String, segment: String },
    /// A form view names no class of the model.
    UnknownFormClass { view: String, class: String },
    /// The data of a tree view ends with a list: a tree starts from a single object.
    TreeDataList { view: String, segment: String },
    /// The number of levels a tree unfolds is out of its range.
    ExpandLevels { view: String, value: u32 },
    /// Two channels have the same identifier.
    DuplicateChannel { channel: String },
    /// The widget of a view names a channel not declared in `channels`.
    UnknownChannel { view: String, channel: String },
    /// The widget of a view receives a channel twice.
    DuplicateReceive { view: String, channel: String },
    /// A split has fewer than two children.
    SplitChildren { split: String, count: usize },
    /// A split does not declare one weight per child.
    SplitWeightCount {
        split: String,
        children: usize,
        weights: usize,
    },
    /// A weight of a split is not a finite number strictly positive; `index` counts from 0.
    SplitWeightValue { split: String, index: usize },
    /// Two views or splits of the window have the same identifier.
    DuplicateContentId { id: String },
    /// A presentation names no class of the model.
    UnknownPresentationClass { class: String },
    /// Two presentations name the same class.
    DuplicatePresentation { class: String },
    /// The table of a presentation has no column.
    NoColumn { class: String },
    /// A column names no attribute of the class.
    UnknownColumn { class: String, path: String },
    /// Two columns name the same attribute.
    DuplicateColumn { class: String, path: String },
    /// The width of a column is out of its range.
    ColumnWidth {
        class: String,
        path: String,
        width: u32,
    },
    /// A column that is neither a date nor a date-time has a format.
    FormatNotDate { class: String, path: String },
    /// The format of a date column is not a valid pattern.
    InvalidPattern {
        class: String,
        path: String,
        pattern: String,
        error: PatternError,
    },
    /// The label of a presentation names no attribute of the class.
    UnknownLabelAttribute { class: String, path: String },
    /// The label of a presentation names a boolean attribute.
    BooleanLabel { class: String, path: String },
    /// The label of a presentation declares neither an attribute (`path`) nor a template
    /// (`text`), or both.
    LabelPathOrText { class: String },
    // The errors of a template name the key of the template and the language of its text.
    /// A template cites an attribute that the class does not have.
    UnknownTemplateAttribute {
        class: String,
        key: String,
        lang: String,
        path: String,
    },
    /// A template cites a boolean attribute.
    BooleanTemplateAttribute {
        class: String,
        key: String,
        lang: String,
        path: String,
    },
    /// A template has a lone brace, or an empty name between braces: `text` is the faulty part,
    /// from its brace.
    InvalidTemplate {
        class: String,
        key: String,
        lang: String,
        text: String,
    },
    /// An entry of the descriptions of a presentation names no attribute of the class.
    UnknownFeature { class: String, path: String },
    /// An attribute is described twice by a presentation.
    DuplicateFeature { class: String, path: String },
    /// An attribute that is neither an integer, a decimal, a date nor a date-time has values
    /// shown by a text.
    FeatureValuesType { class: String, path: String },
    /// A value of a description cannot be read as a value of its attribute.
    InvalidFeatureValue {
        class: String,
        path: String,
        value: String,
    },
    /// A value is cited twice by the description of an attribute.
    DuplicateFeatureValue {
        class: String,
        path: String,
        value: String,
    },
    /// Two values of the description of an attribute have the same text in a language.
    DuplicateValueText {
        class: String,
        path: String,
        lang: String,
    },
    /// A condition of the presentation of `class` is wrong, as the check of ortelia-model tells:
    /// the error names the condition by its location (`icon.rules[0].when.conditions[1]`).
    Condition {
        class: String,
        error: ConditionError,
    },
    /// Two icons have the same identifier.
    DuplicateIcon { icon: String },
    /// The section `icon` of a presentation cites an icon that `icons` does not declare.
    UnknownIcon {
        class: String,
        location: String,
        icon: String,
    },
    /// The section `icon` of a presentation has no default, no rule and no decoration.
    EmptyIconSection { class: String },
    /// A child of the tree of a presentation names no containment reference of the class.
    UnknownTreeChild { class: String, reference: String },
    /// A branch of the tree of objects (a target, the data of a view, a child of a tree, the
    /// reference of a creation) goes through a reference of `class` that does not contain its
    /// objects.
    NotContainment { class: String, reference: String },
    /// A description of attribute (`features`) names a reference.
    FeatureReference { class: String, path: String },
    /// A child reference appears twice in the tree of a presentation.
    DuplicateTreeChild { class: String, reference: String },
    /// A criterion of the sort names no column of the table.
    UnknownSortColumn { class: String, path: String },
    /// A column appears twice in the sort.
    DuplicateSort { class: String, path: String },
    // The errors of a form name the element by its `location`: `form.elements[0].elements[2]`.
    /// A field names no attribute of the class.
    UnknownField {
        class: String,
        location: String,
        path: String,
    },
    /// A field of a containment reference declares a widget: its rows are not chosen.
    ContentWidget {
        class: String,
        location: String,
        path: String,
    },
    /// The widget of a field does not suit the type of its attribute.
    WidgetMismatch {
        class: String,
        location: String,
        path: String,
        widget: &'static str,
        attr_type: String,
    },
    /// The span of a cell is 0, or more than the number of columns of its grid.
    SpanOutOfGrid {
        class: String,
        location: String,
        span: usize,
        columns: usize,
    },
    /// The grid of a form or a group declares no column.
    NoGridColumn { class: String, location: String },
    /// The weight of a column of a grid is not a finite number positive or zero; `index` counts
    /// from 0.
    GrowValue {
        class: String,
        location: String,
        index: usize,
    },
    /// The number of lines of a text area is out of its range.
    TextAreaRows {
        class: String,
        location: String,
        rows: u32,
    },
    /// The format of a date field is not a valid pattern.
    FieldPattern {
        class: String,
        location: String,
        path: String,
        pattern: String,
        // Boxed: four texts and the error would make `ConfigError` too large to return by value.
        error: Box<PatternError>,
    },
    /// A group of labels is in a language not in `languages`.
    UndeclaredLabelLanguage { lang: String },
    /// Two groups of labels have the same language.
    DuplicateLabelGroup { lang: String },
    /// A key appears twice in the group of a language.
    DuplicateLabel { lang: String, key: String },
    /// Two actions have the same identifier.
    DuplicateAction { id: String },
    /// An action names no class of the model (`owner` or `class`).
    UnknownActionClass { action: String, class: String },
    /// An action on a source names no source of `sources`.
    UnknownActionSource { action: String, source: String },
    /// The reference of a creation is not a containment reference of its owner.
    UnknownActionReference {
        action: String,
        class: String,
        reference: String,
    },
    /// The class a creation would instantiate is abstract: the declared one, or the type of
    /// the reference when none is declared.
    AbstractActionClass { action: String, class: String },
    /// The class of a creation is neither the type of the reference nor one of its subclasses.
    ActionClassMismatch {
        action: String,
        class: String,
        reference: String,
    },
    /// The shortcut of an action cannot be read.
    InvalidShortcut { action: String, shortcut: String },
    /// The shortcut of an action of the window is that of other actions too: `actions` names
    /// them all, in the order of `actions`; `SaveAll` stands for the default menu bar.
    WindowShortcutTaken {
        shortcut: String,
        actions: Vec<String>,
    },
    /// The widget of a view names an action not declared in `actions`.
    UnknownAction { view: String, action: String },
    /// The toolbar or the context menu of a widget names an action twice in the same list of
    /// entries.
    DuplicateWidgetAction { view: String, action: String },
    /// A menu of the toolbar or of the context menu of a widget has no entry.
    EmptyMenu { view: String, label: String },
    /// An entry `Languages` of the toolbar or of the context menu of a widget is not in a menu.
    LanguagesOutsideMenu { view: String },
    /// The menu bar names an action not declared in `actions`.
    MenuBarUnknownAction { action: String },
    /// The menu bar names an action twice in the same list of entries.
    MenuBarDuplicateAction { action: String },
    /// A menu of the menu bar has no entry.
    MenuBarEmptyMenu { label: String },
    /// An entry of the first level of the menu bar is not a menu: `entry` is its kind.
    MenuBarNotMenu { entry: &'static str },
    /// The menu bar names an action that needs the selection of a widget.
    MenuBarWidgetAction { action: String },
    /// An action proposed by a table could never apply to its list.
    TableActionMismatch { view: String, action: String },
    /// A creation proposed by a tree creates in a reference that the tree does not show.
    TreeActionHidden { view: String, action: String },
    /// Two actions proposed by the widget of a view have the same shortcut.
    DuplicateShortcut { view: String, shortcut: String },
}

/// Something odd in `app.json` that does not prevent the opening.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConfigWarning {
    /// A label key names no class, attribute or enum literal of the model.
    UnknownLabelKey { lang: String, key: String },
    /// A channel is received by a widget, but no widget sends on it.
    ChannelWithoutSender { channel: String },
    /// A channel is neither sent nor received by any widget.
    UnusedChannel { channel: String },
    /// An icon is cited by no presentation.
    UnusedIcon { icon: String },
}

impl fmt::Display for ConfigWarning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConfigWarning::UnknownLabelKey { lang, key } => write!(
                f,
                "label `{key}` ({lang}) names no class, attribute or enum literal of the model"
            ),
            ConfigWarning::ChannelWithoutSender { channel } => write!(
                f,
                "channel `{channel}` is received, but no widget sends on it"
            ),
            ConfigWarning::UnusedChannel { channel } => {
                write!(f, "channel `{channel}` is neither sent nor received")
            }
            ConfigWarning::UnusedIcon { icon } => {
                write!(f, "icon `{icon}` is cited by no presentation")
            }
        }
    }
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConfigError::Syntax(error) => write!(f, "{error}"),
            ConfigError::Version { found } => write!(
                f,
                "unsupported formatVersion `{found}` (expected `{APP_FORMAT_VERSION}`)"
            ),
            ConfigError::UnknownRoot { class } => {
                write!(f, "model.root: no class `{class}` in the model")
            }
            ConfigError::AbstractRoot { class } => {
                write!(f, "model.root: class `{class}` is abstract")
            }
            ConfigError::InvalidTarget { source, target } => write!(
                f,
                "source `{source}`: invalid target `{target}` (expected `/` or `/r1/.../rn`)"
            ),
            ConfigError::UnknownSegment {
                source,
                segment,
                class,
            } => write!(
                f,
                "source `{source}`: `{segment}` is not a containment reference of `{class}`"
            ),
            ConfigError::ListTraversed {
                source,
                segment,
                class,
            } => write!(
                f,
                "source `{source}`: `{class}.{segment}` is a list and cannot be traversed"
            ),
            ConfigError::AbstractTraversed {
                source,
                segment,
                class,
            } => write!(
                f,
                "source `{source}`: `{segment}` cannot be traversed, its class `{class}` is \
                 abstract"
            ),
            ConfigError::DuplicateSource { id } => {
                write!(f, "two sources have the identifier `{id}`")
            }
            ConfigError::SourceConflict { first, second } => write!(
                f,
                "sources `{first}` and `{second}` fill the same branch, or one inside the other"
            ),
            ConfigError::NoLanguage => f.write_str("languages: at least one language is needed"),
            ConfigError::DuplicateLanguage { lang } => {
                write!(f, "languages: `{lang}` is declared twice")
            }
            ConfigError::WindowSize { key, value } => write!(
                f,
                "window.{key}: {value} is out of range ({MIN_WINDOW_SIZE} to {MAX_WINDOW_SIZE})"
            ),
            ConfigError::InvalidData { view, data } => write!(
                f,
                "view `{view}`: invalid data `{data}` (expected `/r1/.../rn`, the last one a list)"
            ),
            ConfigError::UnknownDataSegment {
                view,
                segment,
                class,
            } => write!(
                f,
                "view `{view}`: `{segment}` is not a containment reference of `{class}`"
            ),
            ConfigError::DataListTraversed {
                view,
                segment,
                class,
            } => write!(
                f,
                "view `{view}`: `{class}.{segment}` is a list and cannot be traversed"
            ),
            ConfigError::DataNotList { view, segment } => {
                write!(f, "view `{view}`: `{segment}` is not a list")
            }
            ConfigError::UnknownFormClass { view, class } => {
                write!(f, "view `{view}`: no class `{class}` in the model")
            }
            ConfigError::TreeDataList { view, segment } => write!(
                f,
                "view `{view}`: `{segment}` is a list, and a tree starts from a single object"
            ),
            ConfigError::ExpandLevels { view, value } => write!(
                f,
                "view `{view}`: `expandLevels` {value} is out of range (0 to {MAX_EXPAND_LEVELS})"
            ),
            ConfigError::DuplicateChannel { channel } => {
                write!(f, "channels: `{channel}` is declared twice")
            }
            ConfigError::UnknownChannel { view, channel } => {
                write!(f, "view `{view}`: no channel `{channel}` in `channels`")
            }
            ConfigError::DuplicateReceive { view, channel } => write!(
                f,
                "view `{view}`: `receive` names the channel `{channel}` twice"
            ),
            ConfigError::SplitChildren { split, count } => write!(
                f,
                "split `{split}`: `children` needs at least two views or splits (it has {count})"
            ),
            ConfigError::SplitWeightCount {
                split,
                children,
                weights,
            } => write!(
                f,
                "split `{split}`: `weights` needs one weight per child ({children} children, \
                 {weights} weights)"
            ),
            ConfigError::SplitWeightValue { split, index } => write!(
                f,
                "split `{split}`: weight {} of `weights` is not a number strictly positive",
                index + 1
            ),
            ConfigError::DuplicateContentId { id } => write!(
                f,
                "window: `{id}` names two views or splits (they share one set of identifiers)"
            ),
            ConfigError::UnknownPresentationClass { class } => {
                write!(
                    f,
                    "presentation of `{class}`: no class `{class}` in the model"
                )
            }
            ConfigError::DuplicatePresentation { class } => {
                write!(f, "two presentations of the class `{class}`")
            }
            ConfigError::NoColumn { class } => {
                write!(f, "presentation of `{class}`: the table has no column")
            }
            ConfigError::UnknownColumn { class, path } => write!(
                f,
                "presentation of `{class}`: column `{path}` is not an attribute of `{class}`"
            ),
            ConfigError::DuplicateColumn { class, path } => {
                write!(
                    f,
                    "presentation of `{class}`: column `{path}` appears twice"
                )
            }
            ConfigError::ColumnWidth { class, path, width } => write!(
                f,
                "presentation of `{class}`: column `{path}`: width {width} is out of range \
                 ({MIN_COLUMN_WIDTH} to {MAX_COLUMN_WIDTH})"
            ),
            ConfigError::FormatNotDate { class, path } => write!(
                f,
                "presentation of `{class}`: column `{path}`: a format applies only to a date or \
                 a date-time"
            ),
            ConfigError::InvalidPattern {
                class,
                path,
                pattern,
                error,
            } => write!(
                f,
                "presentation of `{class}`: column `{path}`: invalid format `{pattern}`: {error}"
            ),
            ConfigError::UnknownLabelAttribute { class, path } => write!(
                f,
                "presentation of `{class}`: label `{path}` is not an attribute of `{class}`"
            ),
            ConfigError::BooleanLabel { class, path } => write!(
                f,
                "presentation of `{class}`: label `{path}` is a boolean, which cannot name an \
                 object"
            ),
            ConfigError::LabelPathOrText { class } => write!(
                f,
                "presentation of `{class}`: the label declares either an attribute (`path`) or a \
                 template (`text`), exactly one of them"
            ),
            ConfigError::UnknownTemplateAttribute {
                class,
                key,
                lang,
                path,
            } => write!(
                f,
                "presentation of `{class}`: template `{key}` ({lang}): `{path}` is not an \
                 attribute of `{class}`"
            ),
            ConfigError::BooleanTemplateAttribute {
                class,
                key,
                lang,
                path,
            } => write!(
                f,
                "presentation of `{class}`: template `{key}` ({lang}): `{path}` is a boolean, \
                 which cannot name an object"
            ),
            ConfigError::InvalidTemplate {
                class,
                key,
                lang,
                text,
            } => write!(
                f,
                "presentation of `{class}`: template `{key}` ({lang}): `{text}` has a lone brace \
                 or an empty name (a brace is written `{{{{` or `}}}}`)"
            ),
            ConfigError::UnknownFeature { class, path } => write!(
                f,
                "presentation of `{class}`: feature `{path}` is not an attribute of `{class}`"
            ),
            ConfigError::DuplicateFeature { class, path } => write!(
                f,
                "presentation of `{class}`: feature `{path}` is described twice"
            ),
            ConfigError::FeatureValuesType { class, path } => write!(
                f,
                "presentation of `{class}`: feature `{path}`: values shown by a text apply only \
                 to an integer, a decimal, a date or a date-time"
            ),
            ConfigError::InvalidFeatureValue { class, path, value } => write!(
                f,
                "presentation of `{class}`: feature `{path}`: `{value}` is not a value of its \
                 type (expected a number with a point, a date `yyyy-MM-dd` or a date-time with \
                 its offset)"
            ),
            ConfigError::DuplicateFeatureValue { class, path, value } => write!(
                f,
                "presentation of `{class}`: feature `{path}`: the value `{value}` is cited twice"
            ),
            ConfigError::DuplicateValueText { class, path, lang } => write!(
                f,
                "presentation of `{class}`: feature `{path}`: two values have the same text in \
                 `{lang}`"
            ),
            ConfigError::Condition { class, error } => {
                write!(f, "presentation of `{class}`: {error}")
            }
            ConfigError::DuplicateIcon { icon } => {
                write!(f, "icons: `{icon}` is declared twice")
            }
            ConfigError::UnknownIcon {
                class,
                location,
                icon,
            } => write!(
                f,
                "presentation of `{class}`: `{location}`: icon `{icon}` is not declared in \
                 `icons`"
            ),
            ConfigError::EmptyIconSection { class } => write!(
                f,
                "presentation of `{class}`: the section `icon` has no default, no rule and no \
                 decoration"
            ),
            ConfigError::UnknownTreeChild { class, reference } => write!(
                f,
                "presentation of `{class}`: tree child `{reference}` is not a containment \
                 reference of `{class}`"
            ),
            ConfigError::NotContainment { class, reference } => write!(
                f,
                "reference `{reference}` of `{class}` does not contain its objects: it cannot be \
                 a branch of the tree of objects"
            ),
            ConfigError::FeatureReference { class, path } => write!(
                f,
                "presentation of `{class}`: `features` describes `{path}`, a reference, not an \
                 attribute"
            ),
            ConfigError::DuplicateTreeChild { class, reference } => write!(
                f,
                "presentation of `{class}`: tree child `{reference}` appears twice"
            ),
            ConfigError::UnknownSortColumn { class, path } => write!(
                f,
                "presentation of `{class}`: the sort names `{path}`, which is not a column of the \
                 table"
            ),
            ConfigError::DuplicateSort { class, path } => {
                write!(
                    f,
                    "presentation of `{class}`: `{path}` appears twice in the sort"
                )
            }
            ConfigError::UnknownField {
                class,
                location,
                path,
            } => write!(
                f,
                "presentation of `{class}`: {location}: field `{path}` is not an attribute of \
                 `{class}`"
            ),
            ConfigError::ContentWidget {
                class,
                location,
                path,
            } => write!(
                f,
                "presentation of `{class}`: {location}: field `{path}` shows a content and \
                 cannot declare a widget"
            ),
            ConfigError::WidgetMismatch {
                class,
                location,
                path,
                widget,
                attr_type,
            } => write!(
                f,
                "presentation of `{class}`: {location}: field `{path}`: widget `{widget}` cannot \
                 show a value of type `{attr_type}`"
            ),
            ConfigError::SpanOutOfGrid {
                class,
                location,
                span,
                columns,
            } => write!(
                f,
                "presentation of `{class}`: {location}: `span` {span} is out of the grid (1 to \
                 {columns} columns)"
            ),
            ConfigError::NoGridColumn { class, location } => write!(
                f,
                "presentation of `{class}`: {location}: `columns` needs at least one column"
            ),
            ConfigError::GrowValue {
                class,
                location,
                index,
            } => write!(
                f,
                "presentation of `{class}`: {location}: `grow` of column {} of `columns` is not a \
                 number positive or zero",
                index + 1
            ),
            ConfigError::TextAreaRows {
                class,
                location,
                rows,
            } => write!(
                f,
                "presentation of `{class}`: {location}: `rows` {rows} is out of range ({} to {})",
                TEXT_AREA_ROWS.start(),
                TEXT_AREA_ROWS.end()
            ),
            ConfigError::FieldPattern {
                class,
                location,
                path,
                pattern,
                error,
            } => write!(
                f,
                "presentation of `{class}`: {location}: field `{path}`: invalid format \
                 `{pattern}`: {error}"
            ),
            ConfigError::UndeclaredLabelLanguage { lang } => {
                write!(f, "labels: language `{lang}` is not in `languages`")
            }
            ConfigError::DuplicateLabelGroup { lang } => {
                write!(f, "labels: two groups for the language `{lang}`")
            }
            ConfigError::DuplicateLabel { lang, key } => {
                write!(
                    f,
                    "labels: key `{key}` appears twice in the language `{lang}`"
                )
            }
            ConfigError::DuplicateAction { id } => {
                write!(f, "actions: two actions have the identifier `{id}`")
            }
            ConfigError::UnknownActionClass { action, class } => {
                write!(f, "action `{action}`: no class `{class}` in the model")
            }
            ConfigError::UnknownActionSource { action, source } => {
                write!(f, "action `{action}`: no source `{source}`")
            }
            ConfigError::UnknownActionReference {
                action,
                class,
                reference,
            } => write!(
                f,
                "action `{action}`: `{reference}` is not a containment reference of `{class}`"
            ),
            ConfigError::AbstractActionClass { action, class } => write!(
                f,
                "action `{action}`: class `{class}` is abstract, and cannot be created"
            ),
            ConfigError::ActionClassMismatch {
                action,
                class,
                reference,
            } => write!(
                f,
                "action `{action}`: class `{class}` cannot be held by the reference `{reference}`"
            ),
            ConfigError::InvalidShortcut { action, shortcut } => write!(
                f,
                "action `{action}`: invalid shortcut `{shortcut}` (expected `Ctrl`, `Shift`, \
                 `Alt` in this order, then a key, separated by `+`)"
            ),
            ConfigError::WindowShortcutTaken { shortcut, actions } => write!(
                f,
                "shortcut `{shortcut}` of an action of the window is shared by the actions {}",
                quoted_list(actions)
            ),
            ConfigError::UnknownAction { view, action } => {
                write!(f, "view `{view}`: no action `{action}` in `actions`")
            }
            ConfigError::DuplicateWidgetAction { view, action } => write!(
                f,
                "view `{view}`: the action `{action}` is cited twice in the same list"
            ),
            ConfigError::EmptyMenu { view, label } => {
                write!(f, "view `{view}`: the menu `{label}` has no entry")
            }
            ConfigError::LanguagesOutsideMenu { view } => write!(
                f,
                "view `{view}`: an entry `Languages` must be placed in a menu"
            ),
            ConfigError::MenuBarUnknownAction { action } => {
                write!(f, "menu bar: no action `{action}` in `actions`")
            }
            ConfigError::MenuBarDuplicateAction { action } => write!(
                f,
                "menu bar: the action `{action}` is cited twice in the same list"
            ),
            ConfigError::MenuBarEmptyMenu { label } => {
                write!(f, "menu bar: the menu `{label}` has no entry")
            }
            ConfigError::MenuBarNotMenu { entry } => write!(
                f,
                "menu bar: an entry `{entry}` is at its first level, where only menus are allowed"
            ),
            ConfigError::MenuBarWidgetAction { action } => write!(
                f,
                "menu bar: the action `{action}` needs the selection of a widget, and cannot be \
                 in the menu bar"
            ),
            ConfigError::TableActionMismatch { view, action } => write!(
                f,
                "view `{view}`: the action `{action}` can never apply to the list of the table"
            ),
            ConfigError::TreeActionHidden { view, action } => write!(
                f,
                "view `{view}`: the action `{action}` creates in a reference that the tree does \
                 not show"
            ),
            ConfigError::DuplicateShortcut { view, shortcut } => write!(
                f,
                "view `{view}`: two actions have the shortcut `{shortcut}`"
            ),
        }
    }
}

impl std::error::Error for ConfigError {}

/// Names for the log: `` `a`, `b` ``.
fn quoted_list(names: &[String]) -> String {
    let quoted: Vec<String> = names.iter().map(|name| format!("`{name}`")).collect();
    quoted.join(", ")
}
