//! The menu bar of the window: the menu « Affichage » and its submenu « Langue ». Drawing only:
//! the texts, the languages and the current one come from the presentation, and a click on a
//! language becomes an intent.

use ortelia_presentation::{Intent, MenuViewModel};

/// Draws the menu bar in a top panel. To call before the other panels: egui gives each panel
/// the space the earlier ones left.
pub(crate) fn draw_menu_bar(ui: &mut egui::Ui, menu: &MenuViewModel<'_>) -> Vec<Intent> {
    let mut intents = Vec::new();
    egui::Panel::top("menu_bar").show(ui, |ui| {
        egui::MenuBar::new().ui(ui, |ui| {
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
