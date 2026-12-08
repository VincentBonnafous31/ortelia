//! The actions of a table or a tree, as egui draws them: the buttons of the toolbar, the
//! entries of a context menu, and the keyboard shortcuts.
//!
//! Drawing only: the entries, whether they apply and the texts of their shortcuts come from the
//! presentation (`AppState::toolbar`, `context_menu`, `shortcuts`), drawn by `menu::draw_entries`;
//! a click gives the intent of its entry, a shortcut the identifier of its action, which the caller
//! turns into `Intent::Action` of its view.

use egui::{Key, KeyboardShortcut, Modifiers};
use ortelia_presentation::{AppState, Intent, MenuNode, Shortcut, ShortcutKey};

use crate::menu::{self, Place};

/// What a widget of rows needs to draw the actions of its view, for one frame.
pub(crate) struct ViewActions<'a> {
    /// The entries of the toolbar, in their order; empty for a tree.
    pub(crate) toolbar: Vec<MenuNode<'a>>,
    /// The state and the view, for the entries of the context menu: asked only for a right click,
    /// or while a menu is open, not for each row at each frame.
    state: &'a AppState,
    view: &'a str,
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
            chosen: Vec::new(),
        }
    }

    /// Draws the entries of the toolbar: a button greyed out when its action does not apply, the
    /// shortcut in the tooltip; a drop-down button for a menu. A separator after them, before the
    /// filter.
    pub(crate) fn draw_toolbar(&mut self, ui: &mut egui::Ui) {
        menu::draw_entries(ui, &self.toolbar, Place::Toolbar, &mut self.chosen);
        if !self.toolbar.is_empty() {
            ui.separator();
        }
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
    /// open.
    pub(crate) fn context_menu(&mut self, response: &egui::Response, row: Option<usize>) -> bool {
        let right_clicked = response.secondary_clicked();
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
mod tests {
    use super::*;

    #[test]
    fn shortcuts_of_egui() {
        let of = |text: &str| keyboard_shortcut(Shortcut::parse(text).expect(text)).expect(text);
        assert_eq!(
            of("Ctrl+N"),
            KeyboardShortcut::new(Modifiers::COMMAND, Key::N)
        );
        assert_eq!(
            of("Delete"),
            KeyboardShortcut::new(Modifiers::NONE, Key::Delete)
        );
        assert_eq!(
            of("Insert"),
            KeyboardShortcut::new(Modifiers::NONE, Key::Insert)
        );
        assert_eq!(
            of("Ctrl+Shift+Alt+7"),
            KeyboardShortcut::new(
                Modifiers::COMMAND | Modifiers::SHIFT | Modifiers::ALT,
                Key::Num7
            )
        );
        assert_eq!(of("F12"), KeyboardShortcut::new(Modifiers::NONE, Key::F12));
    }
}
