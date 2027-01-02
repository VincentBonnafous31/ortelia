//! The actions of `app.json` and the entries of the menus and toolbars that cite them, as they are
//! written.

use serde::Deserialize;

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
    /// Asks, in the window of design, to bring the default presentations in line with the classes
    /// of the model edited: those missing, and those in excess. Never applies elsewhere.
    SyncPresentations(WindowActionDef),
    /// Asks for a JSON file or a JSON Schema, and adds a package that describes it to the model
    /// selected. Applies to an object `Model` of the metamodel, selected alone: never in an
    /// application that does not edit models.
    ImportModel(WindowActionDef),
    /// Writes what the table that proposes it shows to a file chosen in a dialog, for a
    /// spreadsheet: in CSV, with the texts shown.
    ExportCsv(ExportCsvActionDef),
    /// Writes what the table that proposes it shows to a file chosen in a dialog, for another
    /// program: in JSON, with the names and the values of the model.
    ExportJson(WindowActionDef),
    /// Writes what the table that proposes it shows to a file chosen in a dialog, for another
    /// program: in XML, with the names and the values of the model.
    ExportXml(WindowActionDef),
    /// Opens a window of `windows`, or brings it to the front if it is open.
    OpenWindow(OpenWindowActionDef),
}

impl ActionDef {
    pub fn id(&self) -> &str {
        match self {
            ActionDef::Create(action) => &action.id,
            ActionDef::Delete(action) => &action.id,
            ActionDef::SaveAll(action)
            | ActionDef::Quit(action)
            | ActionDef::ToggleDesign(action)
            | ActionDef::SyncLabels(action)
            | ActionDef::SyncPresentations(action)
            | ActionDef::ImportModel(action)
            | ActionDef::ExportJson(action)
            | ActionDef::ExportXml(action) => &action.id,
            ActionDef::ExportCsv(action) => &action.id,
            ActionDef::OpenWindow(action) => &action.id,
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
            | ActionDef::SyncPresentations(_)
            | ActionDef::ImportModel(_)
            | ActionDef::ExportCsv(_)
            | ActionDef::ExportJson(_)
            | ActionDef::ExportXml(_)
            | ActionDef::OpenWindow(_)
            // Their source, declared, needs a root.
            | ActionDef::NewSource(_)
            | ActionDef::OpenSource(_)
            | ActionDef::ReloadSource(_)
            | ActionDef::SaveSource(_)
            | ActionDef::SaveSourceAs(_) => Need::Nothing,
        }
    }

    /// The key of its label; `None` for an action of the window without one, shown by a text of
    /// Ortelia, or by the title of the window that it opens.
    pub fn label(&self) -> Option<&str> {
        match self {
            ActionDef::Create(action) => Some(&action.label),
            ActionDef::Delete(action) => Some(&action.label),
            ActionDef::SaveAll(action)
            | ActionDef::Quit(action)
            | ActionDef::ToggleDesign(action)
            | ActionDef::SyncLabels(action)
            | ActionDef::SyncPresentations(action)
            | ActionDef::ImportModel(action)
            | ActionDef::ExportJson(action)
            | ActionDef::ExportXml(action) => action.label.as_deref(),
            ActionDef::ExportCsv(action) => action.label.as_deref(),
            ActionDef::OpenWindow(action) => action.label.as_deref(),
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
            | ActionDef::SyncLabels(action)
            | ActionDef::SyncPresentations(action)
            | ActionDef::ImportModel(action)
            | ActionDef::ExportJson(action)
            | ActionDef::ExportXml(action) => action.shortcut.as_deref(),
            ActionDef::ExportCsv(action) => action.shortcut.as_deref(),
            ActionDef::OpenWindow(action) => action.shortcut.as_deref(),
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

/// The export of a table in CSV.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ExportCsvActionDef {
    /// The identifier of the action, unique among the actions, cited by the menus.
    pub id: String,
    /// The key of the label of the action (in `labels`). By default, the text of Ortelia:
    /// « Exporter en CSV… », in the current language.
    #[serde(default)]
    pub label: Option<String>,
    /// The keyboard shortcut, as for the other actions.
    #[serde(default)]
    pub shortcut: Option<String>,
    /// What separates the cells. By default, that of the current language: a semicolon in French,
    /// a comma in English.
    #[serde(default)]
    pub separator: Option<CsvSeparator>,
    /// What separates the decimals of a number. By default, that of the current language: a comma
    /// in French, a point in English.
    #[serde(default)]
    pub decimal_separator: Option<DecimalSeparator>,
}

/// The opening of a window.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct OpenWindowActionDef {
    /// The identifier of the action, unique among the actions, cited by the menus.
    pub id: String,
    /// The key of the label of the action (in `labels`). By default, the title of the window.
    #[serde(default)]
    pub label: Option<String>,
    /// The keyboard shortcut, as for the other actions. It acts wherever the focus is, and no
    /// other action may have it.
    #[serde(default)]
    pub shortcut: Option<String>,
    /// The identifier of the window of `windows` that it opens.
    pub window: String,
}

/// What separates the cells of a CSV file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "lowercase")]
pub enum CsvSeparator {
    Semicolon,
    Comma,
    Tab,
}

/// What separates the decimals of a number.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "lowercase")]
pub enum DecimalSeparator {
    Comma,
    Point,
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
    /// One menu per quantity that the attributes of the model use (distance, temperature…), with
    /// its units, the one shown marked. Only in a menu.
    UnitMenus(NoKeys),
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

/// What a declaration of `app.json` needs: in order, what needs the root needs the model too.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Need {
    Nothing,
    Model,
    /// The root object, whose class is one of the model.
    Root,
}
