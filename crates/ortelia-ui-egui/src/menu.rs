//! The menus of the window, as egui draws them: the menu bar, and the entries of the toolbar of a
//! table and of the context menus (module `actions`), by one recursive function. Drawing only:
//! the entries, their texts, whether they can be chosen and the intent of each come from the
//! presentation (`MenuNode`); a click gives the intent of its entry.

use egui::IntoAtoms;
use egui::KeyboardShortcut;
use ortelia_presentation::{AppState, Intent, MenuNode};

use crate::actions::keyboard_shortcut;

/// Where entries are drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Place {
    /// In a menu (of the menu bar, a context menu, a submenu): an entry with the text of its
    /// shortcut on its right, a submenu opened by a hover or a click, a horizontal separator.
    Menu,
    /// As `Menu`, but its boxes are checked one after the other: they leave the menu open.
    Choices,
    /// In the toolbar of a table: a button with its shortcut in the tooltip, a drop-down button
    /// for a menu, a vertical separator.
    Toolbar,
}

/// Draws `nodes` in `ui`, at any depth, and adds to `chosen` the intent of the entry clicked.
/// A click in a menu closes the whole menu, its submenus with it. Gives the view or the split to
/// outline, that of the submenu open, if any.
pub(crate) fn draw_entries<'a>(
    ui: &mut egui::Ui,
    nodes: &[MenuNode<'a>],
    place: Place,
    chosen: &mut Vec<Intent>,
) -> Option<&'a str> {
    let mut outlined = None;
    for node in nodes {
        match node {
            MenuNode::Item {
                label,
                shortcut,
                enabled,
                intent,
                checked: Some(checked),
            } => {
                // A check box (« Mode design »): its state comes from the presentation, the copy
                // changed by egui is dropped; the click gives the intent, which toggles it.
                let mut value = *checked;
                let text = match shortcut {
                    Some(shortcut) if place != Place::Toolbar => {
                        (*label, egui::RichText::new(format!("   {shortcut}")).weak()).into_atoms()
                    }
                    _ => (*label).into_atoms(),
                };
                let response = ui.add_enabled(*enabled, egui::Checkbox::new(&mut value, text));
                if response.clicked() {
                    chosen.push(intent.clone());
                    if place == Place::Menu {
                        ui.close();
                    }
                }
            }
            MenuNode::Item {
                label,
                shortcut,
                enabled,
                intent,
                checked: None,
            } => {
                let mut button = egui::Button::new(*label);
                if place != Place::Toolbar
                    && let Some(shortcut) = shortcut
                {
                    button = button.shortcut_text(*shortcut);
                }
                let mut response = ui.add_enabled(*enabled, button);
                if place == Place::Toolbar
                    && let Some(shortcut) = shortcut
                {
                    response = response.on_hover_text(*shortcut);
                }
                if response.clicked() {
                    chosen.push(intent.clone());
                    if place != Place::Toolbar {
                        ui.close();
                    }
                }
            }
            MenuNode::Menu {
                label,
                enabled,
                entries,
                outline,
            } => {
                // Within a menu, `menu_button` gives a submenu; elsewhere (the menu bar, the
                // toolbar), a button that opens a menu. The entries of either are in a menu.
                let open = ui.add_enabled_ui(*enabled, |ui| {
                    ui.menu_button(&**label, |ui| {
                        draw_entries(ui, entries, Place::Menu, chosen);
                    })
                });
                // The content was drawn: the menu is open.
                if open.inner.inner.is_some() {
                    outlined = outlined.or(*outline);
                }
            }
            // Vertical in the horizontal layout of the toolbar.
            MenuNode::Separator => {
                ui.separator();
            }
            MenuNode::Language {
                name,
                selected,
                enabled,
                intent,
            } => {
                let radio = egui::RadioButton::new(*selected, name.as_str());
                if ui.add_enabled(*enabled, radio).clicked() {
                    chosen.push(intent.clone());
                    if place == Place::Menu {
                        ui.close();
                    }
                }
            }
        }
    }
    outlined
}

/// Draws the menu bar in a top panel. To call before the other panels: egui gives each panel
/// the space the earlier ones left.
pub(crate) fn draw_menu_bar(ui: &mut egui::Ui, menus: &[MenuNode<'_>]) -> Vec<Intent> {
    let mut intents = Vec::new();
    egui::Panel::top("menu_bar").show(ui, |ui| {
        egui::MenuBar::new().ui(ui, |ui| {
            draw_entries(ui, menus, Place::Menu, &mut intents);
        });
    });
    intents
}

/// The intents of the shortcuts of the actions of the window pressed in this frame, menu closed
/// or not, wherever the focus is: those that the presentation gives, cited by an entry and
/// applying. To read before those of the focused view. Not with Shift or Alt as well, which
/// `consume_shortcut` would accept: Ctrl+Shift+S is not Ctrl+S. While a text field has the
/// focus, the presentation gives only those with Ctrl or Alt.
pub(crate) fn window_shortcut_intents(ctx: &egui::Context, state: &AppState) -> Vec<Intent> {
    let shortcuts = state.window_shortcuts(ctx.egui_wants_keyboard_input());
    ctx.input_mut(|input| {
        shortcuts
            .into_iter()
            .filter(|s| keyboard_shortcut(s.shortcut).is_some_and(|k| consume_exact(input, &k)))
            .map(|s| s.intent)
            .collect()
    })
}

/// Consumes `shortcut` if it was pressed with its modifiers exactly, without Shift or Alt in
/// excess.
fn consume_exact(input: &mut egui::InputState, shortcut: &KeyboardShortcut) -> bool {
    let wanted = shortcut.modifiers;
    input.modifiers.shift == wanted.shift
        && input.modifiers.alt == wanted.alt
        && input.consume_shortcut(shortcut)
}

/// Follows the title of the native window: the title of the presentation is asked of the
/// system once per change, as `WindowTracker` does for the size.
#[derive(Debug)]
pub(crate) struct TitleTracker {
    /// The last title asked: that of `ViewportBuilder::with_title` at the start.
    asked: String,
}

impl TitleTracker {
    pub(crate) fn new(title: &str) -> TitleTracker {
        TitleTracker {
            asked: title.to_owned(),
        }
    }

    /// The command of the title `title`, if it differs from the last one asked.
    pub(crate) fn command(&mut self, title: &str) -> Option<egui::ViewportCommand> {
        if self.asked == title {
            return None;
        }
        title.clone_into(&mut self.asked);
        Some(egui::ViewportCommand::Title(title.to_owned()))
    }
}

#[cfg(test)]
mod tests;
