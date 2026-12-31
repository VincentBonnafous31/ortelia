//! The menus of the window: the menu bar, the toolbar of a table and the context menus, with one
//! structure of entries from `app.json` to the interface.
//!
//! The entries of `app.json` (a menu, the entry of an action, a separator, the languages, the units) are
//! kept as checked by `ortelia-config` ([`CheckedMenuEntry`]), with their actions by index. At
//! each frame, the presentation turns them into [`MenuNode`]: the labels in the current language,
//! whether each entry can be chosen, and the intent of a click. Two ways to show what does not
//! apply: greyed out in the menu bar and the toolbar, left out of a context menu (`prune`). The
//! interface only draws the nodes, recursively.
//!
//! Without `window.menu`, or with an empty one, the menu bar is the default one: « Fichier » (Enregistrer, Ctrl+S;
//! Quitter) and « Affichage » (Mode design, Ctrl+Shift+D; Langue), whose three actions are added
//! after those of `app.json`.
//! The default menu bar and a declared one go through the same code.

use std::borrow::Cow;
use std::collections::{HashMap, HashSet};

use ortelia_config::{
    CheckedAction, CheckedActionKind, CheckedApp, CheckedContentWidget, CheckedElement,
    CheckedGrid, CheckedMenuEntry, CheckedView, DESIGN_SHORTCUT, SAVE_SHORTCUT, Shortcut,
};

use crate::actions::Action;
use crate::labels::LabelLookup;
use crate::state::OpenedApp;
use crate::sync::SyncSubject;
use crate::texts::Message;
use crate::units::UnitMenu;
use crate::{AppState, Intent, UiTexts, language, sources, sync};

// The keys of the labels of the menus of the default menu bar, texts of Ortelia. `app.json`
// cannot hold them: its keys never start with `#`.
const FILE: &str = "#File";
const VIEW: &str = "#View";
const LANGUAGE: &str = "#Language";

/// The menu bar of `app`: the declared one, or else the default one, whose three actions
/// (`SaveAll` of shortcut Ctrl+S, `Quit`, `ToggleDesign` of shortcut Ctrl+Shift+D) are added at
/// the end of `actions`.
pub(crate) fn menu_bar(
    app: &CheckedApp,
    actions: &mut Vec<CheckedAction>,
) -> Vec<CheckedMenuEntry> {
    match &app.window.menu {
        Some(menu) => menu.clone(),
        None => default_bar(actions),
    }
}

/// The default menu bar; its actions are added at the end of `actions`.
pub(crate) fn default_bar(actions: &mut Vec<CheckedAction>) -> Vec<CheckedMenuEntry> {
    let save = actions.len();
    // Identifiers that `app.json` cannot hold (they start with `#`), never looked up: their
    // entries give `Intent::Save` and `Intent::RequestClose`.
    actions.push(CheckedAction {
        id: "#SaveAll".to_owned(),
        label: None,
        kind: CheckedActionKind::SaveAll,
        shortcut: Some(SAVE_SHORTCUT),
    });
    actions.push(CheckedAction {
        id: "#Quit".to_owned(),
        label: None,
        kind: CheckedActionKind::Quit,
        shortcut: None,
    });
    actions.push(CheckedAction {
        id: "#ToggleDesign".to_owned(),
        label: None,
        kind: CheckedActionKind::ToggleDesign,
        shortcut: Some(DESIGN_SHORTCUT),
    });
    let menu = |label: &str, entries| CheckedMenuEntry::Menu {
        label: label.to_owned(),
        entries,
    };
    vec![
        menu(
            FILE,
            vec![
                CheckedMenuEntry::Item(save),
                CheckedMenuEntry::Item(save + 1),
            ],
        ),
        menu(
            VIEW,
            vec![
                CheckedMenuEntry::Item(save + 2),
                menu(LANGUAGE, vec![CheckedMenuEntry::Languages]),
            ],
        ),
    ]
}

/// The text of the menu `label` of the default bar, in any language; [`NodeBuilder::label`] gives
/// it in the current one, for the same menus.
pub(crate) fn default_menu_text(label: &str) -> Message<'static> {
    match label {
        FILE => Message::MenuFile,
        VIEW => Message::MenuView,
        LANGUAGE => Message::MenuLanguage,
        _ => unreachable!("a menu that the default bar does not have"),
    }
}

/// The lists of entries of the widgets of `app`: the toolbar and the context menu of each table,
/// the context menu of each tree, then the toolbars of the contents in a table of the forms.
fn widget_menus(app: &CheckedApp) -> Vec<&[CheckedMenuEntry]> {
    let mut lists: Vec<&[CheckedMenuEntry]> = Vec::new();
    for view in app.window.views() {
        match view {
            CheckedView::Table(table) => lists.extend([&table.toolbar[..], &table.context_menu]),
            CheckedView::Tree(tree) => lists.push(&tree.context_menu),
            CheckedView::Empty { .. } | CheckedView::Form { .. } | CheckedView::Chart(_) => {}
        }
    }
    for set in &app.sets {
        // In the order of the model: the labels missing are reported in the order found.
        let mut forms: Vec<_> = (set.presentations.iter())
            .filter_map(|(class, presentation)| Some((class, presentation.form.as_ref()?)))
            .collect();
        forms.sort_by_key(|(class, _)| class.index());
        for (_, form) in forms {
            add_toolbars(form, &mut lists);
        }
    }
    lists
}

/// Adds to `lists` the toolbars of the contents that `form` shows in a table, groups and tabs
/// included.
fn add_toolbars<'a>(form: &'a CheckedGrid, lists: &mut Vec<&'a [CheckedMenuEntry]>) {
    for element in &form.elements {
        if let CheckedElement::Content(content) = element
            && let CheckedContentWidget::Table { toolbar, .. } = &content.widget
        {
            lists.push(toolbar);
        }
        for grid in element.grids() {
            add_toolbars(grid, lists);
        }
    }
}

/// The actions that an entry cites: of the menu bar `bar`, of a toolbar or of a context menu.
/// The others are never shown: their labels are not looked up, and their shortcuts do nothing.
pub(crate) fn cited_actions(app: &CheckedApp, bar: &[CheckedMenuEntry]) -> HashSet<usize> {
    let mut cited: HashSet<usize> = CheckedMenuEntry::actions(bar).into_iter().collect();
    for list in widget_menus(app) {
        cited.extend(CheckedMenuEntry::actions(list));
    }
    cited
}

/// The texts of the labels of the menus declared by `app` (menu bar, toolbars, context menus),
/// by key, in the language of `lookup`, which reports those missing (shown `#key#`).
pub(crate) fn menu_labels(
    app: &CheckedApp,
    lookup: &mut LabelLookup<'_>,
) -> HashMap<String, String> {
    let mut lists = widget_menus(app);
    if let Some(menu) = &app.window.menu {
        lists.push(menu);
    }
    let mut labels = HashMap::new();
    for list in lists {
        add_labels(list, lookup, &mut labels);
    }
    labels
}

fn add_labels(
    entries: &[CheckedMenuEntry],
    lookup: &mut LabelLookup<'_>,
    labels: &mut HashMap<String, String>,
) {
    for entry in entries {
        if let CheckedMenuEntry::Menu { label, entries } = entry {
            if !labels.contains_key(label) {
                labels.insert(label.clone(), lookup.key(label));
            }
            add_labels(entries, lookup, labels);
        }
    }
}

/// An entry of a menu, as the interface draws it: the menu bar, the toolbar of a table, a context
/// menu. It borrows its texts from the state.
#[derive(Debug, Clone, PartialEq)]
pub enum MenuNode<'a> {
    /// A menu: a submenu in a menu, a drop-down button in a toolbar. Greyed out (`enabled`
    /// false) when none of its entries can be chosen; never at the first level of the menu bar.
    Menu {
        /// A text of the state, or one made for this node: a `Cow` holds either, without copy
        /// for the first.
        label: Cow<'a, str>,
        enabled: bool,
        entries: Vec<MenuNode<'a>>,
        /// The view or the split of the window to outline while the menu is open.
        outline: Option<&'a str>,
    },
    /// The entry of an action: its label, the text of its shortcut in the current language,
    /// whether it can be chosen, the intent of a click, and, for an action that is on or off
    /// (`ToggleDesign`), whether it is on: a check box in a menu.
    Item {
        label: &'a str,
        shortcut: Option<&'a str>,
        enabled: bool,
        intent: Intent,
        checked: Option<bool>,
    },
    /// A line: horizontal in a menu, vertical in a toolbar.
    Separator,
    /// One choice among several, `selected` for the current one: a language, by its name in that
    /// language itself, or a unit.
    Choice {
        name: String,
        selected: bool,
        enabled: bool,
        intent: Intent,
    },
}

impl MenuNode<'_> {
    /// `true` if the node, or one of its entries for a menu, can be chosen.
    fn can_be_chosen(&self) -> bool {
        match self {
            MenuNode::Menu { enabled, .. }
            | MenuNode::Item { enabled, .. }
            | MenuNode::Choice { enabled, .. } => *enabled,
            MenuNode::Separator => false,
        }
    }
}

/// What the nodes of a list of entries are made from.
#[derive(Clone, Copy)]
pub(crate) struct NodeBuilder<'a> {
    app: &'a OpenedApp,
    actions: &'a [Action],
    /// The texts of the labels of the declared menus, by key.
    labels: &'a HashMap<String, String>,
    /// The texts of Ortelia, for the menus of the default menu bar.
    texts: &'a UiTexts,
    languages: &'a [String],
    current: &'a str,
    /// `false` while a dialog is shown over the menu bar: nothing can be chosen.
    active: bool,
    /// Whether the design mode is on, for the entry of `ToggleDesign`.
    design: bool,
}

impl<'a> NodeBuilder<'a> {
    /// The nodes of `entries`, which cite only actions of the window: greyed out when they do not
    /// apply.
    pub(crate) fn build_window(&self, entries: &'a [CheckedMenuEntry]) -> Vec<MenuNode<'a>> {
        let applies = |kind| window_action_applies(kind, self.app);
        self.build(entries, None, false, &applies)
    }

    /// The nodes of `entries`, at any depth, proposed by the widget of the view `view` (`None`:
    /// the menu bar); `applies` tells whether an action applies. With `prune` (a context menu),
    /// what cannot be chosen is left out rather than greyed out, and so are a submenu left empty
    /// and the separators at the start, at the end, or after another.
    pub(crate) fn build(
        &self,
        entries: &'a [CheckedMenuEntry],
        view: Option<&str>,
        prune: bool,
        applies: &dyn Fn(CheckedActionKind) -> bool,
    ) -> Vec<MenuNode<'a>> {
        let mut nodes = Vec::new();
        for entry in entries {
            match entry {
                CheckedMenuEntry::Item(index) => {
                    let action = &self.actions[*index];
                    let def = &action.def;
                    nodes.push(MenuNode::Item {
                        label: &action.label,
                        shortcut: action.shortcut.as_deref(),
                        enabled: self.active && applies(def.kind),
                        intent: intent_of(def, view),
                        checked: (def.kind == CheckedActionKind::ToggleDesign)
                            .then_some(self.design),
                    });
                }
                CheckedMenuEntry::Menu { label, entries } => {
                    let entries = self.build(entries, view, prune, applies);
                    // Built before its menu: a submenu emptied by the pruning goes, without
                    // leaving a separator alone.
                    if prune && entries.is_empty() {
                        continue;
                    }
                    nodes.push(MenuNode::Menu {
                        label: Cow::Borrowed(self.label(label)),
                        enabled: entries.iter().any(MenuNode::can_be_chosen),
                        entries,
                        outline: None,
                    });
                }
                CheckedMenuEntry::Separator => nodes.push(MenuNode::Separator),
                CheckedMenuEntry::Languages => {
                    let enabled = self.active && self.languages.len() > 1;
                    nodes.extend(self.languages.iter().map(|code| MenuNode::Choice {
                        name: language::name(code),
                        selected: code == self.current,
                        enabled,
                        intent: Intent::SetLanguage(code.clone()),
                    }));
                }
                CheckedMenuEntry::UnitMenus => {
                    nodes.extend(self.app.unit_menus.iter().map(|menu| self.unit_menu(menu)));
                }
            }
        }
        if !prune {
            return nodes;
        }
        tidy(
            nodes
                .into_iter()
                .filter(|node| matches!(node, MenuNode::Separator) || node.can_be_chosen())
                .collect(),
        )
    }

    /// The menu of a quantity: its units, the one shown selected.
    fn unit_menu(&self, menu: &'a UnitMenu) -> MenuNode<'a> {
        let entries = menu.entries.iter().map(|entry| MenuNode::Choice {
            name: entry.text.clone(),
            selected: entry.shown,
            enabled: self.active,
            intent: Intent::SetUnit {
                quantity: menu.quantity.clone(),
                unit: entry.unit.clone(),
            },
        });
        MenuNode::Menu {
            label: Cow::Borrowed(&menu.label),
            enabled: self.active,
            entries: entries.collect(),
            outline: None,
        }
    }

    /// The text of the label `key` of a menu: a text of Ortelia for those of the default menu
    /// bar, else a label of `app.json`, looked up at the opening and at each change of language.
    fn label(&self, key: &str) -> &'a str {
        match key {
            FILE => &self.texts.menu_file,
            VIEW => &self.texts.menu_view,
            LANGUAGE => &self.texts.menu_language,
            _ => self.labels.get(key).map_or("", String::as_str),
        }
    }
}

/// The intent of the entry of `action`: an action of the window gives the intent of the window
/// that it stands for; an action of a widget, that of the view `view` that proposes it.
fn intent_of(action: &CheckedAction, view: Option<&str>) -> Intent {
    match action.kind {
        CheckedActionKind::SaveAll => Intent::Save,
        CheckedActionKind::Quit => Intent::RequestClose,
        CheckedActionKind::ToggleDesign => Intent::ToggleDesign,
        CheckedActionKind::SyncLabels => Intent::OpenSync(SyncSubject::Labels),
        CheckedActionKind::SyncPresentations => Intent::OpenSync(SyncSubject::Presentations),
        // An action on a source it names acts on no widget.
        CheckedActionKind::Source {
            source: Some(_), ..
        } => Intent::window_action(&action.id),
        CheckedActionKind::Create { .. }
        | CheckedActionKind::Delete { .. }
        | CheckedActionKind::ImportModel
        | CheckedActionKind::Export(_)
        | CheckedActionKind::Source { source: None, .. } => {
            Intent::action(view.unwrap_or_default(), &action.id)
        }
    }
}

/// `nodes` without the separators at the start, at the end, or after another.
fn tidy(nodes: Vec<MenuNode<'_>>) -> Vec<MenuNode<'_>> {
    let mut tidied: Vec<MenuNode<'_>> = Vec::with_capacity(nodes.len());
    for node in nodes {
        let separator = matches!(node, MenuNode::Separator);
        if separator && matches!(tidied.last(), None | Some(MenuNode::Separator)) {
            continue;
        }
        tidied.push(node);
    }
    if matches!(tidied.last(), Some(MenuNode::Separator)) {
        tidied.pop();
    }
    tidied
}

/// Whether an action of the window applies in `app`: `SaveAll` while the application has
/// unsaved changes, `Quit` always, an action on the source it names as the state of the source
/// allows (see `sources::applies`). An action of a widget never applies outside its widget.
pub(crate) fn window_action_applies(kind: CheckedActionKind, app: &OpenedApp) -> bool {
    match kind {
        CheckedActionKind::SaveAll => app.has_to_write(),
        CheckedActionKind::Quit => true,
        CheckedActionKind::ToggleDesign => app.can_toggle_design,
        CheckedActionKind::SyncLabels => sync::applies(SyncSubject::Labels, app),
        CheckedActionKind::SyncPresentations => sync::applies(SyncSubject::Presentations, app),
        CheckedActionKind::Source {
            op,
            source: Some(source),
        } => sources::applies(op, source, &app.context, app.source_flags()),
        CheckedActionKind::Create { .. }
        | CheckedActionKind::Delete { .. }
        | CheckedActionKind::ImportModel
        | CheckedActionKind::Export(_)
        | CheckedActionKind::Source { source: None, .. } => false,
    }
}

/// The keyboard shortcut of an action of the window, and its intent.
#[derive(Debug, Clone, PartialEq)]
pub struct WindowShortcut {
    pub shortcut: Shortcut,
    pub intent: Intent,
}

impl AppState {
    /// The builder of the nodes of the entries of a widget (`menu_bar` false) or of the menu
    /// bar; `None` without application.
    pub(crate) fn node_builder(&self, menu_bar: bool) -> Option<NodeBuilder<'_>> {
        let app = self.app.as_ref()?;
        Some(NodeBuilder {
            app,
            actions: &app.actions,
            labels: &app.menu_labels,
            texts: &self.texts,
            languages: &app.context.app().languages,
            current: &app.language,
            // The menu bar is not used over a dialog; the toolbar and the context menus are
            // under the dialog, which takes the clicks.
            active: !menu_bar || !self.dialog_shown(),
            design: self.design_checked(),
        })
    }

    /// The menu bar: its menus, never greyed out, and their entries, greyed out when they do not
    /// apply, or while a dialog is shown. `None` without application: no menu bar.
    pub fn menu_bar(&self) -> Option<Vec<MenuNode<'_>>> {
        let app = self.app.as_ref()?;
        let builder = self.node_builder(true)?;
        let mut menus = builder.build_window(&app.menu_bar);
        for menu in &mut menus {
            if let MenuNode::Menu { enabled, .. } = menu {
                *enabled = true;
            }
        }
        Some(menus)
    }

    /// The shortcuts of the actions of the window that an entry cites (in the menu bar, a
    /// toolbar or a context menu) and that apply, those with more modifiers first. They act
    /// wherever the focus is; while the user types in a text field (`typing`), only those with
    /// Ctrl or Alt: a key alone (`Suppr`, a letter) goes to the field. None while a dialog is
    /// shown.
    pub fn window_shortcuts(&self, typing: bool) -> Vec<WindowShortcut> {
        let Some(app) = self.app.as_ref() else {
            return Vec::new();
        };
        if self.dialog_shown() {
            return Vec::new();
        }
        let mut shortcuts: Vec<WindowShortcut> = app
            .actions
            .iter()
            .filter(|action| action.cited)
            .filter_map(|action| {
                let shortcut = action.def.shortcut?;
                let read = !typing || shortcut.ctrl || shortcut.alt;
                (read && window_action_applies(action.def.kind, app)).then(|| WindowShortcut {
                    shortcut,
                    intent: intent_of(&action.def, None),
                })
            })
            .collect();
        // Stable: at equality, the order of the actions.
        shortcuts.sort_by_key(|s| std::cmp::Reverse(s.shortcut.modifier_count()));
        shortcuts
    }
}

#[cfg(test)]
mod tests;
