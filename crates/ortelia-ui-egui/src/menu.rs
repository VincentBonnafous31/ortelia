//! The menu bar of the window: the menu « Fichier », then the menu « Affichage » and its submenu
//! « Langue ». Drawing only: the texts, the entries greyed out, the languages and the current one
//! come from the presentation, and a click on an entry or a language becomes an intent.

use egui::{Key, KeyboardShortcut, Modifiers};
use ortelia_presentation::{Intent, MenuEntry, MenuViewModel};

/// The shortcut of « Enregistrer »: `COMMAND` is Ctrl under Windows and Linux.
const SAVE: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::S);

/// Draws the menu bar in a top panel. To call before the other panels: egui gives each panel
/// the space the earlier ones left.
pub(crate) fn draw_menu_bar(ui: &mut egui::Ui, menu: &MenuViewModel<'_>) -> Vec<Intent> {
    let mut intents = Vec::new();
    egui::Panel::top("menu_bar").show(ui, |ui| {
        egui::MenuBar::new().ui(ui, |ui| {
            ui.menu_button(menu.file, |ui| {
                for entry in &menu.file_entries {
                    if draw_entry(ui, entry) {
                        intents.push(entry.intent.clone());
                        ui.close();
                    }
                }
            });
            ui.menu_button(menu.view, |ui| {
                // Within a menu, `menu_button` gives a submenu, opened by a hover or a click.
                ui.add_enabled_ui(menu.enabled, |ui| {
                    ui.menu_button(menu.language, |ui| {
                        for item in &menu.items {
                            if ui.radio(item.selected, &item.name).clicked() {
                                intents.push(Intent::SetLanguage(item.code.to_owned()));
                                // Closes the whole menu, the submenu with it.
                                ui.close();
                            }
                        }
                    });
                });
            });
        });
    });
    intents
}

/// Draws an entry of a menu, greyed out if it is not enabled, with the text of its shortcut;
/// `true` if it was clicked.
fn draw_entry(ui: &mut egui::Ui, entry: &MenuEntry<'_>) -> bool {
    let mut button = egui::Button::new(entry.text);
    if let Some(shortcut) = entry.shortcut {
        button = button.shortcut_text(shortcut);
    }
    ui.add_enabled(entry.enabled, button).clicked()
}

/// The intent of a keyboard shortcut of the menu, menu closed or not: Ctrl+S gives that of
/// « Enregistrer », only while it is enabled (otherwise the keys are left to the widgets). Not with
/// Shift or Alt as well, which `consume_shortcut` would accept: Ctrl+Shift+S is not Save.
pub(crate) fn shortcut_intent(ctx: &egui::Context, menu: &MenuViewModel<'_>) -> Option<Intent> {
    let save = menu
        .file_entries
        .iter()
        .find(|entry| entry.enabled && entry.intent == Intent::Save)?;
    let pressed = ctx.input_mut(|input| {
        !input.modifiers.shift && !input.modifiers.alt && input.consume_shortcut(&SAVE)
    });
    pressed.then(|| save.intent.clone())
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
