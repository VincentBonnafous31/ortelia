//! The actions of a table or a tree, as egui draws them: the buttons of the toolbar, the
//! entries of a context menu, and the keyboard shortcuts.
//!
//! Drawing only: the entries, whether they apply and the texts of their shortcuts come from the
//! presentation (`AppState::toolbar`, `context_menu`, `shortcuts`), drawn by `menu::draw_entries`;
//! a click gives the intent of its entry, a shortcut the identifier of its action, which the caller
//! turns into `Intent::Action` of its view.

use egui::{Key, KeyboardShortcut, Modifiers, Popup, PopupCloseBehavior, ScrollArea};
use ortelia_presentation::{AppState, Intent, MenuNode, Shortcut, ShortcutKey};

use crate::menu::{self, Place};

/// The room left under the boxes of the menu of the columns, in lines: for the separator, the last
/// entry and the frame of the menu.
const OTHERS_LINES: f32 = 4.0;

/// What a widget of rows needs to draw the actions of its view, for one frame.
pub(crate) struct ViewActions<'a> {
    /// The entries of the toolbar, in their order; empty for a tree.
    pub(crate) toolbar: Vec<MenuNode<'a>>,
    /// The state and the view, for the entries of the context menu: asked only for a right click,
    /// or while a menu is open, not for each row at each frame.
    state: &'a AppState,
    view: &'a str,
    /// The row right-clicked in this frame, when the whole view has the menu (design mode).
    clicked_row: Option<usize>,
    /// `true` if the menu of the columns opened in this frame.
    column_menu: bool,
    /// The intents of the entries chosen in this frame.
    pub(crate) chosen: Vec<Intent>,
}

impl<'a> ViewActions<'a> {
    /// The actions of the view `view` of `state`.
    pub(crate) fn of(state: &'a AppState, view: &'a str) -> ViewActions<'a> {
        ViewActions {
            toolbar: state.toolbar(view),
            state,
            view,
            clicked_row: None,
            column_menu: false,
            chosen: Vec::new(),
        }
    }

    /// Draws the entries of the toolbar: a button greyed out when its action does not apply, the
    /// shortcut in the tooltip; a drop-down button for a menu.
    pub(crate) fn draw_toolbar(&mut self, ui: &mut egui::Ui) {
        menu::draw_entries(ui, &self.toolbar, Place::Toolbar, &mut self.chosen);
    }

    /// The place under the rows of a table or a tree: a right click there opens the context menu
    /// of the current selection, by which an object is added to an empty list. `true` if it was
    /// right-clicked.
    pub(crate) fn context_menu_below_rows(&mut self, ui: &mut egui::Ui) -> bool {
        let rest = ui.available_rect_before_wrap();
        if rest.height() <= 0.0 {
            return false;
        }
        let response = ui.allocate_rect(rest, egui::Sense::click());
        self.context_menu(&response, None)
    }

    /// Attaches the context menu of `row` (`None`: outside the rows) to `response`, if it is
    /// not empty: no empty menu opens. `true` if `response` was right-clicked (secondary click),
    /// whether a menu opens or not. The menu is computed only for a right click, or while it is
    /// open. In design mode, the whole view has the menu ([`ViewActions::view_menu`]): only the
    /// row is noted.
    pub(crate) fn context_menu(&mut self, response: &egui::Response, row: Option<usize>) -> bool {
        let right_clicked = response.secondary_clicked();
        if self.state.arranges() {
            if right_clicked {
                self.clicked_row = row;
            }
            return right_clicked;
        }
        if !right_clicked && !response.context_menu_opened() {
            return false;
        }
        let entries = self.state.context_menu(self.view, row);
        if entries.is_empty() {
            return right_clicked;
        }
        response.context_menu(|ui| {
            menu::draw_entries(ui, &entries, Place::Menu, &mut self.chosen);
        });
        right_clicked
    }

    /// Attaches to `headers`, those of the table together, the menu of its columns, if the user
    /// chooses them. It stays open while the user checks its boxes, even that of the header
    /// clicked. Asked as the context menu, but kept in design mode.
    pub(crate) fn column_menu(&mut self, headers: &egui::Response) {
        if !headers.secondary_clicked() && !headers.context_menu_opened() {
            return;
        }
        let entries = self.state.column_menu(self.view);
        // The boxes scroll; what follows them stays in sight.
        let Some(end) = entries.iter().rposition(|e| *e == MenuNode::Separator) else {
            return;
        };
        let (boxes, others) = entries.split_at(end);
        self.column_menu = headers.secondary_clicked();
        let menu = Popup::context_menu(headers);
        let menu = menu.close_behavior(PopupCloseBehavior::CloseOnClickOutside);
        menu.show(|ui| {
            let room = OTHERS_LINES * (ui.spacing().interact_size.y + ui.spacing().item_spacing.y);
            let height = (ui.ctx().content_rect().height() - room).max(room);
            ScrollArea::vertical().max_height(height).show(ui, |ui| {
                menu::draw_entries(ui, boxes, Place::Choices, &mut self.chosen);
            });
            menu::draw_entries(ui, others, Place::Choices, &mut self.chosen);
        });
    }

    /// In design mode, the context menu of the whole view, `container`, whichever widget was
    /// right-clicked, but the headers that have the menu of their columns; to call after the widgets
    /// of the view. Gives the view or the split to outline.
    pub(crate) fn view_menu(&mut self, container: &egui::Response) -> Option<&'a str> {
        if !self.state.arranges() || self.column_menu {
            return None;
        }
        // After the frame of the click, the row clicked is selected: no row is needed.
        let (state, view, row) = (self.state, self.view, self.clicked_row);
        container_menu(
            container,
            || state.context_menu(view, row),
            &mut self.chosen,
        )
    }
}

/// The area of `ui`, to interact with before its widgets, whose menu [`container_menu`] opens.
pub(crate) fn container(ui: &egui::Ui, id: egui::Id) -> egui::Response {
    ui.interact(ui.max_rect(), id, egui::Sense::hover())
}

/// The context menu of `container`, opened by a right click on it or on any widget in it. Its
/// entries are asked only for a right click, or while it is open; no empty menu opens. Gives the
/// view or the split to outline.
pub(crate) fn container_menu<'a>(
    container: &egui::Response,
    entries: impl FnOnce() -> Vec<MenuNode<'a>>,
    chosen: &mut Vec<Intent>,
) -> Option<&'a str> {
    if !container.container_secondary_clicked() && !container.context_menu_opened() {
        return None;
    }
    let entries = entries();
    if entries.is_empty() {
        return None;
    }
    let mut outlined = None;
    container.container_context_menu(|ui| {
        outlined = menu::draw_entries(ui, &entries, Place::Menu, chosen);
    });
    outlined
}

/// The actions whose shortcut was pressed in this frame, for the view `view`, whose widget has
/// the focus: the shortcuts with more modifiers first, each consumed. egui ignores the Shift and
/// Alt in excess (`Modifiers::matches_logically`): Ctrl+Shift+N, declared, is read before
/// Ctrl+N, which would take it.
pub(crate) fn pressed_actions(ctx: &egui::Context, state: &AppState, view: &str) -> Vec<String> {
    let shortcuts = state.shortcuts(view);
    ctx.input_mut(|input| {
        shortcuts
            .iter()
            .filter(|s| keyboard_shortcut(s.shortcut).is_some_and(|k| input.consume_shortcut(&k)))
            .map(|s| s.action.to_owned())
            .collect()
    })
}

/// The shortcut of egui of a shortcut of `app.json`: Ctrl is Cmd on a Mac.
pub(crate) fn keyboard_shortcut(shortcut: Shortcut) -> Option<KeyboardShortcut> {
    let mut modifiers = Modifiers::NONE;
    if shortcut.ctrl {
        modifiers |= Modifiers::COMMAND;
    }
    if shortcut.shift {
        modifiers |= Modifiers::SHIFT;
    }
    if shortcut.alt {
        modifiers |= Modifiers::ALT;
    }
    let key = match shortcut.key {
        ShortcutKey::Delete => Key::Delete,
        ShortcutKey::Insert => Key::Insert,
        // `A`, `7`, `F4`: names that egui knows, as `Display` writes them; `None` never happens
        // for a shortcut read by `Shortcut::parse` (test below).
        key => Key::from_name(&key.to_string())?,
    };
    Some(KeyboardShortcut::new(modifiers, key))
}

#[cfg(test)]
mod tests;
