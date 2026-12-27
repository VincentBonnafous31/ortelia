//! The file `app.json`, as read by serde, and the errors of `app.json`.

use std::fmt;

use ortelia_model::condition::{ConditionDef, ConditionError};
use ortelia_model::json_error::{JsonError, declared_format_version};
use ortelia_model::naming::quoted_list;
use serde::{Deserialize, Serialize};

use crate::form::{
    ContentRefusal, FillFault, FormDef, Prefill, RowPerFault, ShownColumnFault, TEXT_AREA_ROWS,
    ToolbarFault,
};
use crate::icon::{ColumnIconDef, IconDef, IconSectionDef};
use crate::image_chooser::ImageLibrary;
use crate::pattern::PatternError;

/// The version of the format of `app.json` that this version of Ortelia reads.
pub const APP_FORMAT_VERSION: &str = "0.43";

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
    /// The languages of the application, and its texts in each of them.
    pub labels: LabelsDef,
    /// The icons of the application.
    pub icons: IconsDef,
    /// The model; without it, the application has no data.
    #[serde(default)]
    pub model: Option<ModelSection>,
    #[serde(default)]
    pub sources: Vec<SourceDef>,
    /// The channels of the events between widgets: a widget sends on one of them (`send`), and
    /// receives some (`receive`).
    #[serde(default)]
    pub channels: Vec<ChannelDef>,
    /// The actions that the menus propose, in the menu bar, the toolbar of a table or a context
    /// menu: create an object, delete the selected objects, save, quit.
    pub actions: ActionsDef,
    /// How the objects of each class are presented.
    pub presentations: PresentationsDef,
    /// Named sets of presentations, which a view or a chooser can use instead of the
    /// presentations above (the default set). A set holds only the presentations that change:
    /// a section it does not declare is taken from its parent, then from the default set.
    #[serde(default)]
    pub presentation_sets: Vec<PresentationSetDef>,
    /// The choosers: choice dialogs that show a tree of the objects, or the images of a folder. A
    /// description of property (`features`) cites one by its identifier, and its field then has a
    /// button that opens it.
    #[serde(default)]
    pub choosers: Vec<ChooserDef>,
    /// The creators: dialogs that create an object. A description of property (`features`) cites
    /// one by its identifier, and its field then has a button `+` that opens it.
    #[serde(default)]
    pub creators: Vec<CreatorDef>,
    /// The main window.
    pub window: WindowDef,
}

/// The languages and the labels of the application.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct LabelsDef {
    /// The languages of the application, at least one. The first one is the current language
    /// when neither the user nor the system chooses another.
    pub languages: Vec<LanguageDef>,
    /// The labels of the elements of the model, and the texts cited by their keys. Their order
    /// has no meaning.
    #[serde(default)]
    pub items: Vec<LabelItem>,
}

/// The actions of the application.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ActionsDef {
    /// The actions: the menus and the toolbars cite them by their identifier. Their order has no
    /// meaning.
    #[serde(default)]
    pub items: Vec<ActionDef>,
}

/// The icons of the application.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct IconsDef {
    /// The icons, as SVG files: the presentations cite them by their identifier. Their order has
    /// no meaning.
    #[serde(default)]
    pub items: Vec<IconDef>,
}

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

/// A chooser, chosen by `_type_`: a choice dialog, opened by the button of a field whose property
/// cites it.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(tag = "_type_", deny_unknown_fields)]
pub enum ChooserDef {
    /// Shows a tree of the objects, and gives back a path or an object.
    TreeChooser(TreeChooserDef),
    /// Shows the images of a folder, and gives back the object that designates one, or its file.
    ImageChooser(ImageChooserDef),
}

impl ChooserDef {
    pub fn id(&self) -> &str {
        match self {
            ChooserDef::TreeChooser(chooser) => &chooser.id,
            ChooserDef::ImageChooser(chooser) => &chooser.id,
        }
    }
}

/// A choice dialog that shows a tree of the objects.
// A key `multiple` (false by default) may come later, for a choice of several objects.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct TreeChooserDef {
    /// Its identifier, distinct from those of the other choosers: a description cites it.
    pub id: String,
    /// The name of the set of presentations of its tree (children, labels, icons); without it,
    /// the default set.
    #[serde(default)]
    pub presentations: Option<String>,
    /// The object at the top of its tree: `.` the object shown by the form, `..` its container,
    /// `/` the root, or `/r1/…/rn`, single containment references from the root. A chooser has
    /// either a source or origins.
    #[serde(default)]
    pub source: Option<String>,
    /// Where to look for the object at the top of its tree, from the object of the field: the
    /// nearest container of one of these classes, itself included.
    #[serde(default)]
    pub origins: Vec<OriginDef>,
    /// The classes whose objects can be chosen, at least one: an object of one of them, or of a
    /// subclass, that meets its condition.
    pub selectable: Vec<SelectableDef>,
    /// What the dialog gives back: `Path`, the identifiers of the objects from the source to the
    /// object chosen, joined by points (for an attribute of type text); `DataPath`, the same
    /// each after a `/`; `Objects`, the object chosen (for a single non-containment reference).
    pub result: ChooserResult,
}

/// A choice dialog that shows the images of a folder: a reference gets the object that designates
/// the image chosen, created at the end of a list if there is none; an attribute of type text
/// gets the path of the file. The paths are relative to the folder of the file of the source that
/// holds the list.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ImageChooserDef {
    /// Its identifier, distinct from those of the other choosers: a description cites it.
    pub id: String,
    /// The list of the objects that designate the images: `/r1/…/rn`, single containment
    /// references from the root, then a containment list.
    pub target: String,
    /// The name of the class of these objects: that of the objects of the list or a subclass,
    /// concrete, with an identifier.
    pub class: String,
    /// The attribute of this class that holds the path of the file: of type text, and not the
    /// identifier.
    pub file: String,
    /// The folder of the images, `icons` or `images/icons`: its SVG files are shown, and the
    /// files imported are copied there.
    pub folder: String,
    /// The library of images that the dialog also offers: `ortelia:icons`, the icons built into
    /// Ortelia. The one chosen is written in the folder. Without it, the folder alone.
    #[serde(default)]
    pub library: Option<String>,
}

/// A creator: a dialog that creates an object at the end of a list, opened by the button `+` of a
/// field whose property cites it. The field then designates the object created.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct CreatorDef {
    /// Its identifier, distinct from those of the other creators: a description cites it.
    pub id: String,
    /// The key of its text in `labels`: the title of the dialog, and the name of the button.
    pub label: String,
    /// The name of the set of presentations of the form of the dialog; without it, the default
    /// set.
    #[serde(default)]
    pub presentations: Option<String>,
    /// The list that receives the object: `/r1/…/rn`, single containment references from the
    /// root, then a containment list.
    pub target: String,
    /// The name of the class of the object: that of the objects of the list or a subclass,
    /// concrete, with an identifier.
    pub class: String,
}

/// A class of containers from which a chooser finds the object at the top of its tree.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct OriginDef {
    /// The name of a class of the model, abstract or not, named once.
    pub class: String,
    /// The object reached from the container: single references, contained or not, joined by
    /// points; without it, the container itself.
    #[serde(default)]
    pub path: Option<String>,
}

/// A class whose objects can be chosen in a choice dialog.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct SelectableDef {
    /// The name of a class of the model, abstract or not.
    pub class: String,
    /// The condition an object of the class must meet to be chosen, checked against the class.
    #[serde(default)]
    pub when: Option<ConditionDef>,
}

/// What a choice dialog gives back.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
pub enum ChooserResult {
    /// The identifiers of the objects from the source to the object chosen, joined by points.
    Path,
    /// The same identifiers, each after a `/`: a path of data, `/annuaire/personnes`; `/` for
    /// the source itself.
    DataPath,
    /// The object chosen.
    Objects,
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
    /// Enters the design mode, or leaves it: the model of the application edited in a second
    /// window.
    ToggleDesign(WindowActionDef),
    /// Asks, in the window of design, to bring the labels in line with the model edited: the
    /// labels missing, and those in excess. Never applies elsewhere.
    SyncLabels(WindowActionDef),
}

impl ActionDef {
    pub fn id(&self) -> &str {
        match self {
            ActionDef::Create(action) => &action.id,
            ActionDef::Delete(action) => &action.id,
            ActionDef::SaveAll(action)
            | ActionDef::Quit(action)
            | ActionDef::ToggleDesign(action)
            | ActionDef::SyncLabels(action) => &action.id,
            ActionDef::NewSource(action)
            | ActionDef::OpenSource(action)
            | ActionDef::ReloadSource(action)
            | ActionDef::SaveSource(action)
            | ActionDef::SaveSourceAs(action) => &action.id,
        }
    }

    /// The model, if the action cites a class.
    pub(crate) fn need(&self) -> Need {
        match self {
            ActionDef::Create(_) => Need::Model,
            ActionDef::Delete(action) if action.class.is_some() => Need::Model,
            ActionDef::Delete(_)
            | ActionDef::SaveAll(_)
            | ActionDef::Quit(_)
            | ActionDef::ToggleDesign(_)
            | ActionDef::SyncLabels(_)
            // Their source, declared, needs a root.
            | ActionDef::NewSource(_)
            | ActionDef::OpenSource(_)
            | ActionDef::ReloadSource(_)
            | ActionDef::SaveSource(_)
            | ActionDef::SaveSourceAs(_) => Need::Nothing,
        }
    }

    /// The key of its label; `None` for an action of the window without one, shown by a text of
    /// Ortelia.
    pub fn label(&self) -> Option<&str> {
        match self {
            ActionDef::Create(action) => Some(&action.label),
            ActionDef::Delete(action) => Some(&action.label),
            ActionDef::SaveAll(action)
            | ActionDef::Quit(action)
            | ActionDef::ToggleDesign(action)
            | ActionDef::SyncLabels(action) => action.label.as_deref(),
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
            ActionDef::SaveAll(action)
            | ActionDef::Quit(action)
            | ActionDef::ToggleDesign(action)
            | ActionDef::SyncLabels(action) => action.shortcut.as_deref(),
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
    // Not `Separator`, which is an element of a form: a `_type_` names one class of the format.
    MenuSeparator(NoKeys),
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
    /// The root model file, relative to the folder of `app.json`, or the reserved name of a
    /// model built into Ortelia (`ortelia:metamodel`). The other model files are those that it
    /// imports, from file to file.
    pub file: String,
    /// The name of the class of the root object; without it, the application has no data, only
    /// the model.
    #[serde(default)]
    pub root: Option<String>,
}

/// A source of data, chosen by `_type_` after the way it is reached: it fills a branch of the
/// data. `File` reads a file; `ModelImports` reads the models that a model imports.
//
// Like a sealed interface in Java with one implementation today; `Rest` and `Plugin` will add
// variants, each with its own keys.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(tag = "_type_", deny_unknown_fields)]
pub enum SourceDef {
    /// A file, read when the application opens and written by the actions that save.
    File(FileSourceDef),
    /// The models that the model of another source imports, from file to file, one object per
    /// file; only read.
    ModelImports(ModelImportsSourceDef),
}

impl SourceDef {
    /// The identifier of the source, whatever its kind.
    pub fn id(&self) -> &str {
        match self {
            SourceDef::File(def) => &def.id,
            SourceDef::ModelImports(def) => &def.id,
        }
    }

    /// The branch it fills.
    pub fn target(&self) -> &str {
        match self {
            SourceDef::File(def) => &def.target,
            SourceDef::ModelImports(def) => &def.target,
        }
    }

    /// The key of its label, if it declares one.
    pub fn label(&self) -> Option<&str> {
        match self {
            SourceDef::File(def) => def.label.as_deref(),
            SourceDef::ModelImports(def) => def.label.as_deref(),
        }
    }

    /// The keys of a source read from a file; `None` for another kind.
    pub fn as_file(&self) -> Option<&FileSourceDef> {
        match self {
            SourceDef::File(def) => Some(def),
            SourceDef::ModelImports(_) => None,
        }
    }
}

/// A source of the models imported by the model of another source: one object `Model` per
/// file that its imports reach, from file to file, each once. Never written.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ModelImportsSourceDef {
    pub id: String,
    /// The identifier of the source of kind `File` that reads the model whose imports are
    /// followed.
    pub of: String,
    /// The key of the label that names the source; without it, the source is named by its
    /// identifier.
    #[serde(default)]
    pub label: Option<String>,
    /// The branch it fills: a containment list of models (`/r1/…/rn`).
    pub target: String,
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

/// A language of the application.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct LanguageDef {
    /// Its code (`fr`, `en`, `en-GB`).
    pub code: String,
}

/// A label, chosen by `_type_`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(tag = "_type_", deny_unknown_fields)]
pub enum LabelItem {
    /// The label of an element of the model: a class, an attribute, a reference or an enum
    /// literal.
    ElementLabel(ElementLabelDef),
    /// A text cited by its key: the title of the window, the label of an action or of a menu,
    /// the title of a group, a template, the message of a constraint.
    TextLabel(TextLabelDef),
}

impl LabelItem {
    /// What the label names, for the messages: its element or its key.
    pub fn name(&self) -> &str {
        match self {
            LabelItem::ElementLabel(label) => &label.element,
            LabelItem::TextLabel(label) => &label.key,
        }
    }

    /// Its text in each language.
    pub fn texts(&self) -> &[LabelText] {
        match self {
            LabelItem::ElementLabel(label) => &label.texts,
            LabelItem::TextLabel(label) => &label.texts,
        }
    }
}

/// The label of an element of the model.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ElementLabelDef {
    /// The name of the element: a class (`Personne`), an attribute or a reference with the class
    /// that declares it (`Personne.nom`), or an enum literal (`SituationFamiliale.MARIE`).
    pub element: String,
    /// For an inherited attribute or reference: the subclass for which this label replaces that
    /// of the class that declares it.
    #[serde(default)]
    pub class: Option<String>,
    /// Its texts, at most one per language.
    #[serde(default)]
    pub texts: Vec<LabelText>,
}

/// A text cited by its key.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct TextLabelDef {
    /// Its key, without `.` (`annuaire-titre`).
    pub key: String,
    /// Its texts, at most one per language.
    #[serde(default)]
    pub texts: Vec<LabelText>,
}

/// The text of a label in a language.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct LabelText {
    /// The language, one of `languages`.
    pub lang: String,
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

/// The description of a property of a class: whether the field of an attribute can be edited,
/// the stored values shown by a text, and the chooser of its field.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct FeatureDef {
    /// The name of a property of the class, inherited ones included, described once by the
    /// presentation: an attribute, or a reference described only by its `chooser` and its
    /// `creator`.
    pub path: String,
    /// `false`: the field of the attribute is disabled in every form of the class; with a
    /// `chooser`, its value is then only chosen in the dialog. `true` by default.
    #[serde(default)]
    pub editable: Option<bool>,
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
    /// The children, in this order: the objects reached by each path. Empty: the objects of the
    /// class are leaves.
    #[serde(default)]
    pub children: Vec<TreeChildDef>,
}

/// A child of a tree: the objects reached by a path of references.
// An object rather than a name: each child has options (`inline`, `when`), and may get others
// later (an intermediate node, a sort) without a change of format.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct TreeChildDef {
    /// Names of references separated by points (`superClass.attributes`): each one a reference
    /// of the class reached by the previous ones, inherited ones included, all single but the
    /// last. In a tree of the window, a single containment reference of the class; a path
    /// through other references is only for the tree of a choice dialog.
    pub path: String,
    /// `true`: the objects reached are not shown, their own children take their place. For the
    /// tree of a choice dialog only. `false` by default.
    #[serde(default)]
    pub inline: bool,
    /// The condition under which the child is followed, checked against the class of the
    /// presentation and evaluated on the object of the node. For the tree of a choice dialog
    /// only.
    #[serde(default)]
    pub when: Option<ConditionDef>,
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
    /// The icon of its cells, at their left edge. By default, none.
    #[serde(default)]
    pub icon: Option<ColumnIconDef>,
    /// `true`: its cells show their icon only, and their value in a tooltip. The sort and the
    /// filter still use the value. The column must have an icon.
    #[serde(default)]
    pub hide_value: bool,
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

    /// The root, if the widget shows the data of the application from it (a tree, a table but
    /// that of a document of Ortelia); the model, if it names a class.
    pub(crate) fn need(&self) -> Need {
        match self {
            Widget::Table(table) if table.document.is_some() => Need::Nothing,
            Widget::Table(_) | Widget::Tree(_) => Need::Root,
            Widget::Form(form) if form.class.is_some() => Need::Model,
            Widget::Form(_) | Widget::Empty(_) => Need::Nothing,
        }
    }

    /// The name of the set of presentations of the widget, if it names one: none for an empty
    /// view.
    pub fn presentations(&self) -> Option<&str> {
        match self {
            Widget::Table(table) => table.presentations.as_deref(),
            Widget::Tree(tree) => tree.presentations.as_deref(),
            Widget::Form(form) => form.presentations.as_deref(),
            Widget::Empty(_) => None,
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
    /// The document shown: `ortelia:problems`, the problems of validation of the application,
    /// computed by Ortelia, whose list is `/problems`; without it, the document of the
    /// application.
    #[serde(default)]
    pub document: Option<String>,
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

/// What a declaration of `app.json` needs: in order, what needs the root needs the model too.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Need {
    Nothing,
    Model,
    /// The root object, whose class is one of the model.
    Root,
}

/// The kind of a declaration of `app.json` that needs a model or a root object.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeclarationKind {
    Source,
    Presentation,
    Chooser,
    Creator,
    Action,
    View,
}

impl fmt::Display for DeclarationKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

impl DeclarationKind {
    /// Its name: in the log, and the value that its translated messages select on.
    pub fn name(self) -> &'static str {
        match self {
            DeclarationKind::Source => "source",
            DeclarationKind::Presentation => "presentation",
            DeclarationKind::Chooser => "chooser",
            DeclarationKind::Creator => "creator",
            DeclarationKind::Action => "action",
            DeclarationKind::View => "view",
        }
    }
}

/// An error of `app.json`: when reading it, or when checking it against its model.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConfigError {
    /// The file is not valid JSON, or does not have the expected keys and types.
    Syntax(JsonError),
    /// `formatVersion` is not the version this version of Ortelia reads.
    Version { found: String },
    /// A declaration needs a model, and `app.json` declares none. `name`: its identifier, or the
    /// class of a presentation.
    NoModel { kind: DeclarationKind, name: String },
    /// A declaration needs a root object, and `app.json` declares no class for it.
    NoRoot { kind: DeclarationKind, name: String },
    /// `model.root` names no class of the model.
    UnknownRoot { class: String },
    /// A class name of the file (the root, a presentation, a form, an action, a chooser) fits
    /// several classes of the model (see [`ortelia_model::naming`]): `candidates`, their full
    /// names, sorted.
    AmbiguousClass {
        class: String,
        candidates: Vec<String>,
    },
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
    /// The widget of a table names a document that is not `ortelia:problems`.
    UnknownDocument { view: String, document: String },
    /// A table of the document of the problems has a key it does not accept: `receive`,
    /// `toolbar`, `contextMenu` or `presentations`.
    ProblemsTableKey { view: String, key: String },
    /// A tree declares `followSelection` but receives no channel: its button would do nothing.
    FollowWithoutReceive { view: String },
    /// Two channels have the same identifier.
    DuplicateChannel { channel: String },
    /// The widget of a view names a channel not declared in `channels`.
    UnknownChannel { view: String, channel: String },
    /// The widget of a view receives a channel twice.
    DuplicateReceive { view: String, channel: String },
    /// A split has fewer than two children.
    SplitChildren { split: String, count: usize },
    /// A tab stack has fewer than two children.
    TabStackChildren { stack: String, count: usize },
    /// The weight of the view or of the split `id` is not a finite number strictly positive.
    Weight { id: String },
    /// Two views or splits of the window have the same identifier.
    DuplicateContentId { id: String },
    /// A presentation names no class of the model.
    UnknownPresentationClass { class: String },
    /// Two presentations name the same class.
    DuplicatePresentation { class: String },
    /// An error in a presentation of the named set `set`: the error of the default set, with
    /// the name of the set.
    // A `Box`: `ConfigError` holds itself.
    InSet {
        set: String,
        error: Box<ConfigError>,
    },
    /// Two sets of presentations have the same name.
    DuplicatePresentationSet { set: String },
    /// A set of presentations extends a set that is not declared.
    UnknownParentSet { set: String, parent: String },
    /// Sets of presentations extend each other: `sets` lists the cycle, its first set again at
    /// its end.
    PresentationSetCycle { sets: Vec<String> },
    /// The widget of a view names a set of presentations that is not declared.
    UnknownWidgetSet { view: String, set: String },
    /// Two choosers have the same identifier.
    DuplicateChooser { chooser: String },
    /// A chooser names a set of presentations that is not declared.
    UnknownChooserSet { chooser: String, set: String },
    /// The source of a chooser is neither `.`, `..`, nor a path `/r1/…/rn`.
    InvalidChooserSource { chooser: String, source: String },
    /// A chooser has both a source and origins, or neither.
    ChooserStart { chooser: String },
    /// An origin of a chooser names a class that the model does not have.
    UnknownOriginClass { chooser: String, class: String },
    /// Two origins of a chooser name the same class.
    DuplicateOrigin { chooser: String, class: String },
    /// A segment of the source of a chooser names no reference of `class`.
    UnknownChooserSourceSegment {
        chooser: String,
        segment: String,
        class: String,
    },
    /// A reference of the source of a chooser is a list: the source is one object.
    ChooserSourceList { chooser: String, segment: String },
    /// A chooser has no selectable class.
    NoSelectableClass { chooser: String },
    /// A selectable class of a chooser is not in the model.
    UnknownSelectableClass { chooser: String, class: String },
    /// The condition of a selectable class of a chooser has an error.
    ChooserCondition {
        chooser: String,
        class: String,
        // Boxed: the variant would make every `ConfigError` larger (clippy `result_large_err`).
        error: Box<ConditionError>,
    },
    /// A description of property cites a chooser that is not declared.
    UnknownFeatureChooser {
        class: String,
        path: String,
        chooser: String,
    },
    /// A description of property cites a chooser whose answer does not fit the property: a
    /// `Path` for an attribute that is not a text, an `Objects` for a property that is not a
    /// single non-containment reference whose target is that of each selectable class or one
    /// of its super classes.
    FeatureChooserMismatch {
        class: String,
        path: String,
        chooser: String,
    },
    /// The key `file` of an image chooser names no attribute of type text of its class, or its
    /// identifier.
    ImageAttribute {
        chooser: String,
        file: String,
        class: String,
    },
    /// The folder of an image chooser is not a relative path without `..`.
    ImageFolder { chooser: String, folder: String },
    /// An image chooser names a library that Ortelia does not have.
    UnknownImageLibrary { chooser: String, library: String },
    /// Two creators have the same identifier.
    DuplicateCreator { creator: String },
    /// A creator names a set of presentations that is not declared.
    UnknownCreatorSet { creator: String, set: String },
    /// The target of a creator, or of an image chooser, is not a path `/r1/…/rn` of single
    /// references, then a list.
    InvalidListTarget {
        kind: DeclarationKind,
        name: String,
        target: String,
    },
    /// A segment of such a target names no reference of `class`.
    UnknownListSegment {
        kind: DeclarationKind,
        name: String,
        segment: String,
        class: String,
    },
    /// The class of a creator, or of an image chooser, is not in the model.
    UnknownListClass {
        kind: DeclarationKind,
        name: String,
        class: String,
    },
    /// The list of a creator, or of an image chooser, does not accept the objects of its class.
    ClassNotInList {
        kind: DeclarationKind,
        name: String,
        class: String,
        target: String,
    },
    /// The class of a creator, or of an image chooser, is abstract.
    AbstractListClass {
        kind: DeclarationKind,
        name: String,
        class: String,
    },
    /// The class of a creator, or of an image chooser, has no identifier: nothing could designate
    /// the object created.
    ListClassWithoutIdentifier {
        kind: DeclarationKind,
        name: String,
        class: String,
    },
    /// The dialog has no field for a content shown in rows: `content` is `Class.reference`.
    CreatorRowContent { creator: String, content: String },
    /// A description of property cites a creator that is not declared.
    UnknownFeatureCreator {
        class: String,
        path: String,
        creator: String,
    },
    /// A description of property cites a creator whose objects the property cannot designate: it
    /// is neither an attribute of type text, nor a single non-containment reference to the class
    /// of the creator or to one of its super classes.
    FeatureCreatorMismatch {
        class: String,
        path: String,
        creator: String,
    },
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
    /// The section `icon` of a presentation has no image, no default, no rule and no decoration.
    EmptyIconSection { class: String },
    /// The key `image` of a section `icon`, or of the icon of a column, at `location`, leads to
    /// no attribute of type text.
    IconImage {
        class: String,
        location: String,
        path: String,
    },
    /// The icon of the column `path` has no image, no default, no rule and no decoration.
    EmptyColumnIcon { class: String, path: String },
    /// The column `path` hides its value and has no icon: its cells would be empty.
    HiddenColumn { class: String, path: String },
    /// A link of the path of a child of the tree of a presentation names no reference of the
    /// class reached (`owner`).
    UnknownTreeChild {
        class: String,
        path: String,
        segment: String,
        owner: String,
    },
    /// A link before the last of the path of a child of a tree is a list.
    TreeChildList {
        class: String,
        path: String,
        segment: String,
    },
    /// A branch of the tree of objects (a target, the data of a view, the reference of a
    /// creation) goes through a reference of `class` that does not contain its objects.
    NotContainment { class: String, reference: String },
    /// A description of property (`features`) names a reference without `chooser` nor `creator`, or with
    /// `editable` or `values`.
    FeatureReference { class: String, path: String },
    /// A path appears twice among the children of the tree of a presentation.
    DuplicateTreeChild { class: String, path: String },
    /// A child of the tree of a presentation that a tree view of the window reads is not a
    /// single containment reference, or has `inline` or `when`.
    WindowTreeChild {
        view: String,
        class: String,
        path: String,
    },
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
    /// In design mode, the file of `model.file` is not the model edited beside the
    /// configuration. Reported by the design mode, never by the check: only it knows that model.
    OtherModelFile { file: String },
    /// A field of a containment reference declares the widget of a value.
    ContentWidget {
        class: String,
        location: String,
        path: String,
    },
    /// An element `Tabs` without tab.
    NoTab { class: String, location: String },
    /// The widget `ContentTable`, `ContentColumns`, `ContentForm` or `ContentTree` of a field cannot show its
    /// containment reference.
    ContentTarget {
        class: String,
        location: String,
        path: String,
        widget: &'static str,
        reason: ContentRefusal,
    },
    /// An entry of the toolbar of a widget `ContentTable` is not accepted.
    ContentToolbar {
        class: String,
        location: String,
        fault: ToolbarFault,
    },
    /// Under a tree of a content, the child `child` (`Class.reference`) is not a single containment
    /// reference, or has `inline` or `when`.
    ContentTreeChild {
        class: String,
        location: String,
        path: String,
        child: String,
    },
    /// The key `fill` of a widget `ContentTree` is not accepted.
    ContentFill {
        class: String,
        location: String,
        path: String,
        fault: FillFault,
    },
    /// `by` of a widget `ContentColumns` is not a single non-containment reference of the
    /// class of the objects of the content (`LabelText.lang`).
    ContentColumnsBy {
        class: String,
        location: String,
        path: String,
        by: String,
    },
    /// `value` of a widget `ContentColumns` is not an attribute of this class
    /// (`LabelText.text`).
    ContentColumnsValue {
        class: String,
        location: String,
        path: String,
        value: String,
    },
    /// The key `rowPer` of a widget `ContentTable` is not accepted.
    ContentRowPer {
        class: String,
        location: String,
        path: String,
        fault: RowPerFault,
    },
    /// The key `columns` of a widget `ContentTable` is not accepted.
    ContentShownColumn {
        class: String,
        location: String,
        path: String,
        fault: ShownColumnFault,
    },
    /// The key `prefill` of a widget is not the name of what Ortelia fills.
    UnknownPrefill {
        class: String,
        location: String,
        path: String,
        prefill: String,
        expected: Prefill,
    },
    /// A widget with `prefill` does not show what this name fills.
    PrefillTarget {
        class: String,
        location: String,
        path: String,
        prefill: Prefill,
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
    /// Texts of labels are in a language not in `languages`: reported once per language, with the
    /// first label (its element or its key) that has one.
    UndeclaredLabelLanguage { lang: String, label: String },
    /// A label (its element or its key) has two texts in the same language.
    DuplicateLabelLanguage { label: String, lang: String },
    /// Two texts have the same key.
    DuplicateText { key: String },
    /// The key of a text is empty, or holds a `.`, the separator of the qualified names.
    TextKey { key: String },
    /// Two actions have the same identifier.
    DuplicateAction { id: String },
    /// An action names no class of the model (`owner` or `class`).
    UnknownActionClass { action: String, class: String },
    /// An action on a source names no source of `sources`.
    UnknownActionSource { action: String, source: String },
    /// An action on a source names a source that is not read from a file.
    ActionSourceNotFile { action: String, source: String },
    /// The source `of` of a source of the imported models is not a source of kind `File` that
    /// reads a model of Ortelia.
    ModelImportsOf { source: String, of: String },
    /// The target of a source of the imported models is not a containment list of models.
    ModelImportsTarget { source: String, target: String },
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
    /// The element of a label is not in the model, or its class is unknown or does not have it:
    /// the label names nothing.
    UnknownElementLabel {
        element: String,
        class: Option<String>,
    },
    /// The element or the class `name` of a label fits several of the model (see
    /// [`ortelia_model::naming`]): the label names nothing. `candidates`: their full names,
    /// sorted.
    AmbiguousElementLabel {
        name: String,
        candidates: Vec<String>,
    },
    /// The element of a label, for the same class, already has one, the first of `labels`, which
    /// is kept: `element` is the name that the ignored label uses.
    DuplicateElementLabel { element: String },
    /// Nothing cites the key of a text.
    UnusedText { key: String },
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
            ConfigWarning::UnknownElementLabel {
                element,
                class: None,
            } => write!(
                f,
                "labels: `{element}` names no class, attribute, reference or enum literal of the \
                 model"
            ),
            ConfigWarning::UnknownElementLabel {
                element,
                class: Some(class),
            } => write!(
                f,
                "labels: `{element}` names no attribute or reference of a class `{class}` of the \
                 model"
            ),
            ConfigWarning::AmbiguousElementLabel { name, candidates } => write!(
                f,
                "labels: `{name}` is ambiguous: it fits {}",
                quoted_list(candidates)
            ),
            ConfigWarning::DuplicateElementLabel { element } => write!(
                f,
                "labels: `{element}` already has a label: the first one is kept"
            ),
            ConfigWarning::UnusedText { key } => {
                write!(f, "labels: nothing cites the text `{key}`")
            }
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
            ConfigError::NoModel { kind, name } => write!(
                f,
                "{} `{name}` needs a model, and the application declares no `model`",
                kind.name()
            ),
            ConfigError::NoRoot { kind, name } => write!(
                f,
                "{} `{name}` needs a root object, and the application declares no `model.root`",
                kind.name()
            ),
            ConfigError::UnknownRoot { class } => {
                write!(f, "model.root: no class `{class}` in the model")
            }
            ConfigError::AmbiguousClass { class, candidates } => write!(
                f,
                "class name `{class}` is ambiguous: it fits {}",
                quoted_list(candidates)
            ),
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
            ConfigError::UnknownDocument { view, document } => write!(
                f,
                "view `{view}`: unknown document `{document}` (expected `ortelia:problems`)"
            ),
            ConfigError::ProblemsTableKey { view, key } => write!(
                f,
                "view `{view}`: a table of the document of the problems cannot have `{key}`"
            ),
            ConfigError::FollowWithoutReceive { view } => write!(
                f,
                "view `{view}`: `followSelection` needs a channel received by the tree"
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
            ConfigError::TabStackChildren { stack, count } => write!(
                f,
                "tab stack `{stack}`: `children` needs at least two contents (it has {count})"
            ),
            ConfigError::SplitChildren { split, count } => write!(
                f,
                "split `{split}`: `children` needs at least two contents (it has {count})"
            ),
            ConfigError::Weight { id } => write!(
                f,
                "window: `{id}`: `weight` is not a number strictly positive"
            ),
            ConfigError::DuplicateContentId { id } => write!(
                f,
                "window: `{id}` names two contents: views, splits and tab stacks share one set of identifiers"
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
            ConfigError::InSet { set, error } => write!(f, "set `{set}`: {error}"),
            ConfigError::DuplicatePresentationSet { set } => {
                write!(f, "two sets of presentations are named `{set}`")
            }
            ConfigError::UnknownParentSet { set, parent } => write!(
                f,
                "set `{set}` extends `{parent}`, which is not a declared set of presentations"
            ),
            ConfigError::PresentationSetCycle { sets } => write!(
                f,
                "sets of presentations extend each other: {}",
                sets.join(" -> ")
            ),
            ConfigError::UnknownWidgetSet { view, set } => write!(
                f,
                "view `{view}`: `{set}` is not a declared set of presentations"
            ),
            ConfigError::DuplicateChooser { chooser } => {
                write!(f, "two choosers have the identifier `{chooser}`")
            }
            ConfigError::UnknownChooserSet { chooser, set } => write!(
                f,
                "chooser `{chooser}`: `{set}` is not a declared set of presentations"
            ),
            ConfigError::InvalidChooserSource { chooser, source } => write!(
                f,
                "chooser `{chooser}`: the source `{source}` is neither `.`, `..`, `/` nor a path \
                 `/r1/…/rn`"
            ),
            ConfigError::ChooserStart { chooser } => write!(
                f,
                "chooser `{chooser}`: it must have either a `source` or `origins`"
            ),
            ConfigError::UnknownOriginClass { chooser, class } => write!(
                f,
                "chooser `{chooser}`: `origins` names `{class}`, which is not a class of the \
                 model"
            ),
            ConfigError::DuplicateOrigin { chooser, class } => {
                write!(
                    f,
                    "chooser `{chooser}`: two origins name the class `{class}`"
                )
            }
            ConfigError::UnknownChooserSourceSegment {
                chooser,
                segment,
                class,
            } => write!(
                f,
                "chooser `{chooser}`: the source names `{segment}`, which is not a reference of \
                 `{class}`"
            ),
            ConfigError::ChooserSourceList { chooser, segment } => write!(
                f,
                "chooser `{chooser}`: the reference `{segment}` of the source is a list, the \
                 source must be one object"
            ),
            ConfigError::NoSelectableClass { chooser } => {
                write!(f, "chooser `{chooser}`: `selectable` names no class")
            }
            ConfigError::UnknownSelectableClass { chooser, class } => write!(
                f,
                "chooser `{chooser}`: `selectable` names `{class}`, which is not a class of the \
                 model"
            ),
            ConfigError::ChooserCondition {
                chooser,
                class,
                error,
            } => write!(f, "chooser `{chooser}`, class `{class}`: {error}"),
            ConfigError::ImageAttribute {
                chooser,
                file,
                class,
            } => write!(
                f,
                "chooser `{chooser}`: `{file}` is not an attribute of type text of `{class}`, \
                 other than its identifier"
            ),
            ConfigError::ImageFolder { chooser, folder } => write!(
                f,
                "chooser `{chooser}`: the folder `{folder}` is not a relative path without `..`, \
                 whose parts are joined by `/`"
            ),
            ConfigError::UnknownImageLibrary { chooser, library } => write!(
                f,
                "chooser `{chooser}`: the library of images `{library}` does not exist, \
                 expected `{}`",
                ImageLibrary::Icons.name()
            ),
            ConfigError::DuplicateCreator { creator } => {
                write!(f, "two creators have the identifier `{creator}`")
            }
            ConfigError::UnknownCreatorSet { creator, set } => write!(
                f,
                "creator `{creator}`: `{set}` is not a declared set of presentations"
            ),
            ConfigError::InvalidListTarget { kind, name, target } => write!(
                f,
                "{kind} `{name}`: the target `{target}` is not a path `/r1/…/rn` whose last \
                 reference alone is a list"
            ),
            ConfigError::UnknownListSegment {
                kind,
                name,
                segment,
                class,
            } => write!(
                f,
                "{kind} `{name}`: the target names `{segment}`, which is not a reference of \
                 `{class}`"
            ),
            ConfigError::UnknownListClass { kind, name, class } => {
                write!(f, "{kind} `{name}`: no class `{class}` in the model")
            }
            ConfigError::ClassNotInList {
                kind,
                name,
                class,
                target,
            } => write!(
                f,
                "{kind} `{name}`: the list `{target}` does not accept the class `{class}`"
            ),
            ConfigError::AbstractListClass { kind, name, class } => {
                write!(f, "{kind} `{name}`: the class `{class}` is abstract")
            }
            ConfigError::CreatorRowContent { creator, content } => write!(
                f,
                "creator `{creator}`: the form of its class shows the content `{content}` in rows or in a table; the dialog shows a content in columns only"
            ),
            ConfigError::ListClassWithoutIdentifier { kind, name, class } => write!(
                f,
                "{kind} `{name}`: the class `{class}` has no identifier, nothing could \
                 designate its objects"
            ),
            ConfigError::UnknownFeatureCreator {
                class,
                path,
                creator,
            } => write!(
                f,
                "presentation of `{class}`: `features` cites the creator `{creator}` for \
                 `{path}`, which is not declared"
            ),
            ConfigError::FeatureCreatorMismatch {
                class,
                path,
                creator,
            } => write!(
                f,
                "presentation of `{class}`: `{path}` cannot designate the objects of the creator \
                 `{creator}`"
            ),
            ConfigError::UnknownFeatureChooser {
                class,
                path,
                chooser,
            } => write!(
                f,
                "presentation of `{class}`: `features` cites the chooser `{chooser}` for \
                 `{path}`, which is not declared"
            ),
            ConfigError::FeatureChooserMismatch {
                class,
                path,
                chooser,
            } => write!(
                f,
                "presentation of `{class}`: the answer of the chooser `{chooser}` does not fit \
                 `{path}`"
            ),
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
                "presentation of `{class}`: the section `icon` has no image, no default, no rule and \
                 no decoration"
            ),
            ConfigError::EmptyColumnIcon { class, path } => write!(
                f,
                "presentation of `{class}`: column `{path}`: `icon` has no image, no default, no \
                 rule and no decoration"
            ),
            ConfigError::HiddenColumn { class, path } => write!(
                f,
                "presentation of `{class}`: column `{path}`: `hideValue` needs an icon"
            ),
            ConfigError::IconImage {
                class,
                location,
                path,
            } => write!(
                f,
                "presentation of `{class}`: `{location}`: `{path}` does not lead to an \
                 attribute of type text"
            ),
            ConfigError::UnknownTreeChild {
                class,
                path,
                segment,
                owner,
            } => write!(
                f,
                "presentation of `{class}`: in tree child `{path}`, `{segment}` is not a \
                 reference of `{owner}`"
            ),
            ConfigError::TreeChildList {
                class,
                path,
                segment,
            } => write!(
                f,
                "presentation of `{class}`: in tree child `{path}`, reference `{segment}` is a \
                 list: only the last link may be one"
            ),
            ConfigError::NotContainment { class, reference } => write!(
                f,
                "reference `{reference}` of `{class}` does not contain its objects: it cannot be \
                 a branch of the tree of objects"
            ),
            ConfigError::FeatureReference { class, path } => write!(
                f,
                "presentation of `{class}`: `features` describes the reference `{path}`, which \
                 only a `chooser` and a `creator` can describe"
            ),
            ConfigError::DuplicateTreeChild { class, path } => write!(
                f,
                "presentation of `{class}`: tree child `{path}` appears twice"
            ),
            ConfigError::WindowTreeChild { view, class, path } => write!(
                f,
                "view `{view}`: tree child `{path}` of `{class}` must be a single containment \
                 reference, without `inline` nor `when`, in a tree of the window"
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
                 accepts only the widgets `ContentTable`, `ContentColumns`, `ContentForm` and \
                 `ContentTree`"
            ),
            ConfigError::OtherModelFile { file } => {
                write!(f, "model.file: `{file}` is not the model edited")
            }
            ConfigError::NoTab { class, location } => write!(
                f,
                "presentation of `{class}`: {location}: `tabs` has no tab"
            ),
            ConfigError::ContentTarget {
                class,
                location,
                path,
                widget,
                reason,
            } => {
                write!(
                    f,
                    "presentation of `{class}`: {location}: field `{path}` cannot have the widget \
                     `{widget}`: "
                )?;
                match reason {
                    ContentRefusal::NotAList => f.write_str("it is not a list"),
                    ContentRefusal::List => f.write_str("it is a list"),
                    ContentRefusal::NoClass => f.write_str("no concrete class suits it"),
                    ContentRefusal::NoColumn { content } => write!(
                        f,
                        "the forms of its rows give no column, and the content `{content}` is \
                         shown for the row selected only"
                    ),
                    ContentRefusal::NotOneClass => {
                        f.write_str("its objects are not all of one concrete class")
                    }
                }
            }
            ConfigError::ContentToolbar {
                class,
                location,
                fault,
            } => {
                write!(f, "presentation of `{class}`: {location}: `toolbar`: ")?;
                match fault {
                    ToolbarFault::UnknownAction { action } => {
                        write!(f, "no action `{action}` in `actions`")
                    }
                    ToolbarFault::DuplicateAction { action } => {
                        write!(f, "the action `{action}` is cited twice in the same list")
                    }
                    ToolbarFault::WidgetAction { action } => write!(
                        f,
                        "the action `{action}` needs the selection of a widget: only the actions \
                         of the window are accepted here"
                    ),
                    ToolbarFault::EmptyMenu { label } => {
                        write!(f, "the menu `{label}` has no entry")
                    }
                    ToolbarFault::LanguagesOutsideMenu => {
                        f.write_str("an entry `Languages` must be in a menu")
                    }
                }
            }
            ConfigError::ContentTreeChild {
                class,
                location,
                path,
                child,
            } => write!(
                f,
                "presentation of `{class}`: {location}: field `{path}`: in the tree of a content, \
                 tree child `{child}` must be a single containment reference, \
                 without `inline` nor `when`"
            ),
            ConfigError::ContentFill {
                class,
                location,
                path,
                fault,
            } => {
                write!(f, "presentation of `{class}`: {location}: field `{path}`: ")?;
                match fault {
                    FillFault::UnknownClass { class } => {
                        write!(f, "`fill.class`: no class `{class}` in the model")
                    }
                    FillFault::ClassNotShown { class } => write!(
                        f,
                        "`fill.class`: `{class}` is not a concrete class that the tree can show"
                    ),
                    FillFault::Attribute { attribute } => write!(
                        f,
                        "`fill.attribute`: `{attribute}` is not an attribute of type text"
                    ),
                    FillFault::UnknownChooser { chooser } => {
                        write!(f, "`fill.chooser`: no chooser `{chooser}` in `choosers`")
                    }
                    FillFault::ChooserResult { chooser } => write!(
                        f,
                        "`fill.chooser`: `{chooser}` is not a tree chooser that answers by a path"
                    ),
                }
            }
            ConfigError::ContentColumnsBy {
                class,
                location,
                path,
                by,
            } => write!(
                f,
                "presentation of `{class}`: {location}: field `{path}`: `by`: `{by}` is not a \
                 single non-containment reference"
            ),
            ConfigError::ContentRowPer {
                class,
                location,
                path,
                fault,
            } => {
                write!(
                    f,
                    "presentation of `{class}`: {location}: field `{path}`: `rowPer`: "
                )?;
                match fault {
                    RowPerFault::Reference { reference } => {
                        write!(f, "`{reference}` is not a single non-containment reference")
                    }
                    RowPerFault::Ordered => f.write_str("the list is ordered"),
                    RowPerFault::Bounded => f.write_str("the list has an upper bound"),
                    RowPerFault::NotOneClass => {
                        f.write_str("its objects are not all of one concrete class")
                    }
                }
            }
            ConfigError::ContentShownColumn {
                class,
                location,
                path,
                fault,
            } => {
                write!(
                    f,
                    "presentation of `{class}`: {location}: field `{path}`: `columns`: "
                )?;
                match fault {
                    ShownColumnFault::Unknown { column } => write!(
                        f,
                        "`{column}` is not an attribute or a non-containment reference of its \
                         objects"
                    ),
                    ShownColumnFault::Duplicate { column } => {
                        write!(f, "`{column}` is there twice")
                    }
                    ShownColumnFault::NotShown { column } => {
                        write!(f, "no form of its objects shows `{column}`")
                    }
                    ShownColumnFault::WithRowPer => f.write_str("not with `rowPer`"),
                    ShownColumnFault::ListShownTwice => {
                        f.write_str("the form shows this list in another field too")
                    }
                }
            }
            ConfigError::UnknownPrefill {
                class,
                location,
                path,
                prefill,
                expected,
            } => write!(
                f,
                "presentation of `{class}`: {location}: field `{path}`: `prefill`: `{prefill}` \
                 does not exist, expected `{}`",
                expected.name()
            ),
            ConfigError::PrefillTarget {
                class,
                location,
                path,
                prefill,
            } => {
                let filled = match prefill {
                    Prefill::Presentation => "the sections of a presentation",
                    Prefill::MenuBar => "the menu bar of a window",
                };
                write!(
                    f,
                    "presentation of `{class}`: {location}: field `{path}`: `{}` fills {filled} \
                     only",
                    prefill.name()
                )
            }
            ConfigError::ContentColumnsValue {
                class,
                location,
                path,
                value,
            } => write!(
                f,
                "presentation of `{class}`: {location}: field `{path}`: `value`: `{value}` is not \
                 an attribute"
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
            ConfigError::UndeclaredLabelLanguage { lang, label } => write!(
                f,
                "labels: the language `{lang}` of a text of `{label}` is not in `languages`"
            ),
            ConfigError::DuplicateLabelLanguage { label, lang } => write!(
                f,
                "labels: `{label}` has two texts in the language `{lang}`"
            ),
            ConfigError::DuplicateText { key } => {
                write!(f, "labels: two texts have the key `{key}`")
            }
            ConfigError::TextKey { key } => write!(
                f,
                "labels: `{key}` is not the key of a text: a key is not empty, and has no `.`"
            ),
            ConfigError::DuplicateAction { id } => {
                write!(f, "actions: two actions have the identifier `{id}`")
            }
            ConfigError::UnknownActionClass { action, class } => {
                write!(f, "action `{action}`: no class `{class}` in the model")
            }
            ConfigError::UnknownActionSource { action, source } => {
                write!(f, "action `{action}`: no source `{source}`")
            }
            ConfigError::ActionSourceNotFile { action, source } => {
                write!(
                    f,
                    "action `{action}`: the source `{source}` is not read from a file"
                )
            }
            ConfigError::ModelImportsOf { source, of } => write!(
                f,
                "source `{source}`: `of` must name a source of kind `File` that reads a model of Ortelia, which `{of}` is not"
            ),
            ConfigError::ModelImportsTarget { source, target } => write!(
                f,
                "source `{source}`: the target `{target}` must be a containment list of models"
            ),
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
