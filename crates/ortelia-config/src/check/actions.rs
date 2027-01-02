//! The check of the actions, of the menus and toolbars that cite them, and of their shortcuts.

use std::collections::HashMap;

use ortelia_model::metamodel::{ClassId, Model};

use super::checked::{
    CheckedAction, CheckedActionKind, CheckedMenuEntry, CheckedView, ExportFormat, SourceOp,
};
use super::paths::find_class;
use super::window::{ShownData, widget_accepts};
use crate::app::{ActionDef, AppFile, MenuEntryDef, SourceActionDef, SourceDef, ViewDef};
use crate::error::ConfigError;
use crate::form::ToolbarFault;
use crate::location::Errors;
use crate::sets::{CheckedSet, SetNames};
use crate::shortcut::{DESIGN_SHORTCUT, SAVE_SHORTCUT, Shortcut};

/// The actions and the sets of presentations, as the check of the widgets sees them.
pub(super) struct ActionScope<'a> {
    /// The actions as declared, for the place of an error about one of them.
    pub(super) defs: &'a [ActionDef],
    /// The actions checked without error, in the order of `actions`.
    pub(super) actions: &'a [CheckedAction],
    /// For each identifier of `actions`, the index of its action in `actions`, or `None` if it
    /// has an error (already reported).
    pub(super) by_id: HashMap<&'a str, Option<usize>>,
    /// The sets of presentations, checked: the children of a tree.
    pub(super) sets: &'a [CheckedSet],
    /// The names of the sets, which a widget cites.
    pub(super) set_names: &'a SetNames,
    /// The class of the root, if it is correct.
    pub(super) root: Option<ClassId>,
}

/// Checks the actions of `app` against the model: each identifier once, the classes and the
/// reference of a creation, the class of a deletion, the source, the window, the shortcut. Gives
/// the actions checked without error, and, for each identifier, the index of its action among them
/// (`None`: it has an error).
pub(super) fn check_actions<'a>(
    app: &'a AppFile,
    model: &Model,
    errors: &mut Errors<'_>,
) -> (Vec<CheckedAction>, HashMap<&'a str, Option<usize>>) {
    let defs = &app.actions.items;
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
        let kind = check_action_kind(def, app, model, errors);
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
    app: &AppFile,
    model: &Model,
    errors: &mut Errors<'_>,
) -> Option<CheckedActionKind> {
    let action = def.id();
    let sources = &app.sources;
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
        ActionDef::SyncPresentations(_) => Some(CheckedActionKind::SyncPresentations),
        ActionDef::ImportModel(_) => Some(CheckedActionKind::ImportModel),
        ActionDef::ExportCsv(csv) => Some(CheckedActionKind::Export(ExportFormat::Csv {
            separator: csv.separator,
            decimal: csv.decimal_separator,
        })),
        ActionDef::ExportJson(_) => Some(CheckedActionKind::Export(ExportFormat::Json)),
        ActionDef::ExportXml(_) => Some(CheckedActionKind::Export(ExportFormat::Xml)),
        ActionDef::OpenWindow(open) => {
            let window = app.windows.iter().position(|w| w.id == open.window);
            if window.is_none() {
                errors.push(
                    "window",
                    ConfigError::UnknownActionWindow {
                        action: action.to_owned(),
                        window: open.window.clone(),
                    },
                );
            }
            window.map(|window| CheckedActionKind::OpenWindow { window })
        }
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
pub(super) fn check_widget_actions(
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
            let accepts = |shown| widget_accepts(scope.sets, model, shown, action.kind);
            match checked {
                CheckedView::Table(table) => {
                    let start = table.from.or(scope.root);
                    let shown = ShownData::list(&table.data, start, model);
                    if !accepts(shown) {
                        let (view, action) = error();
                        errors.push("action", ConfigError::TableActionMismatch { view, action });
                    }
                }
                CheckedView::Tree(tree) => {
                    if !accepts(ShownData::Tree(tree.set)) {
                        let (view, action) = error();
                        errors.push(
                            "action",
                            match scope.actions[index].kind {
                                CheckedActionKind::Export(_) => {
                                    ConfigError::TreeExport { view, action }
                                }
                                _ => ConfigError::TreeActionHidden { view, action },
                            },
                        );
                    }
                }
                CheckedView::Empty { .. } | CheckedView::Form { .. } | CheckedView::Chart(_) => {}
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
        Some(CheckedView::Empty { .. } | CheckedView::Form { .. } | CheckedView::Chart(_))
        | None => {}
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
            MenuEntryDef::MenuSeparator(_)
            | MenuEntryDef::Languages(_)
            | MenuEntryDef::UnitMenus(_) => None,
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
pub(super) enum MenuPlace<'a> {
    View(&'a str),
    MenuBar,
    Content { class: &'a str, location: &'a str },
}

impl MenuPlace<'_> {
    /// `true` if its actions have no selection to act on.
    fn has_no_selection(self) -> bool {
        !matches!(self, MenuPlace::View(_))
    }

    /// The error of the entry `entry`, which only a menu can hold, at the first level of the entries
    /// of a view or of a content; `None` where it has its place.
    fn outside_menu(self, entry: &'static str, first_level: bool) -> Option<ConfigError> {
        match self {
            MenuPlace::View(view) if first_level => Some(ConfigError::EntryOutsideMenu {
                view: view.to_owned(),
                entry,
            }),
            MenuPlace::Content { class, location } if first_level => {
                let fault = ToolbarFault::EntryOutsideMenu { entry };
                Some(content_toolbar(class, location, fault))
            }
            _ => None,
        }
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
/// menu with an entry, `Languages` and `UnitMenus` in a menu. In the menu bar, `first_level` holds menus only;
/// there and in a content, no action needs a widget. Gives the entries checked; an entry with an
/// error is left out.
pub(super) fn check_entries(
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
                MenuEntryDef::UnitMenus(_) => Some("UnitMenus"),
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
            MenuEntryDef::Languages(_) => match place.outside_menu("Languages", first_level) {
                Some(error) => errors.push_here(error),
                None => checked.push(CheckedMenuEntry::Languages),
            },
            MenuEntryDef::UnitMenus(_) => match place.outside_menu("UnitMenus", first_level) {
                Some(error) => errors.push_here(error),
                None => checked.push(CheckedMenuEntry::UnitMenus),
            },
        }
    }
    checked
}

/// Checks the shortcuts of the actions of the window: each one is the shortcut of no other
/// action, whatever it is. Without a declared menu bar (`default_bar`), the default one counts
/// as an action `SaveAll` of shortcut Ctrl+S and an action `ToggleDesign` of shortcut
/// Ctrl+Shift+D, which a declared action of the same kind may share: both do the same.
pub(super) fn check_window_shortcuts(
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
