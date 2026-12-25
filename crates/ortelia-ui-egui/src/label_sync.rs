//! The drawing of the dialog of the synchronization of the labels: a modal dialog with a checkbox
//! per group of gaps, the lines of the group below it, then the buttons.
//!
//! Drawing only: the groups, their texts and the state of « Synchroniser » come from the
//! presentation (`LabelSyncRef`), and every click becomes an intent.

use egui::{Key, Layout, Modifiers};
use ortelia_presentation::{Intent, LabelSyncIntent, LabelSyncRef};

use crate::scope;

/// The width of the dialog, in points.
const WIDTH: f32 = 420.0;
/// The height beyond which the groups scroll.
const GROUPS_HEIGHT: f32 = 300.0;

/// Draws the dialog; gives the intents of the user. Escape closes it, but not a click outside,
/// which would lose the checkboxes, as in the creation dialog.
pub(crate) fn draw_label_sync(ctx: &egui::Context, sync: LabelSyncRef<'_>) -> Vec<Intent> {
    let mut intents = Vec::new();
    let response = egui::Modal::new(scope::id(ctx, "label_sync")).show(ctx, |ui| {
        ui.set_width(WIDTH);
        ui.heading(sync.title());
        ui.separator();
        if let Some(text) = sync.up_to_date() {
            ui.label(text);
        }
        // A row per group and per line, of the same height: only those in view are drawn, a model
        // without labels having hundreds of them.
        let groups = sync.groups();
        let rows: Vec<(usize, Option<&str>)> = (groups.iter().enumerate())
            .flat_map(|(index, group)| {
                let lines = group.lines.iter().map(move |&line| (index, Some(line)));
                std::iter::once((index, None)).chain(lines)
            })
            .collect();
        let height = ui.spacing().interact_size.y;
        // An identifier per opening: the lines start again from the top.
        egui::ScrollArea::vertical()
            .id_salt(sync.opening())
            .max_height(GROUPS_HEIGHT)
            .show_rows(ui, height, rows.len(), |ui, visible| {
                ui.set_width(ui.available_width());
                for &(index, line) in &rows[visible] {
                    let size = egui::vec2(ui.available_width(), height);
                    let layout = Layout::left_to_right(egui::Align::Center);
                    ui.allocate_ui_with_layout(size, layout, |ui| {
                        ui.set_min_height(height);
                        let Some(line) = line else {
                            let group = &groups[index];
                            // The state comes from the presentation: the copy changed by egui is
                            // dropped.
                            let mut checked = group.checked;
                            if ui.checkbox(&mut checked, &group.text).clicked() {
                                intents.push(sync.intent(LabelSyncIntent::Toggle(group.group)));
                            }
                            return;
                        };
                        ui.add_space(ui.spacing().indent + ui.spacing().icon_spacing);
                        ui.add(egui::Label::new(line).truncate());
                    });
                }
            });
        ui.separator();
        // Right to left: the button that changes nothing first, so that « Synchroniser » comes
        // before it.
        ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button(sync.cancel_text()).clicked() {
                intents.push(sync.intent(LabelSyncIntent::Cancel));
            }
            if sync.up_to_date().is_none() {
                let apply = egui::Button::new(sync.apply_text());
                if ui.add_enabled(sync.can_apply(), apply).clicked() {
                    intents.push(sync.intent(LabelSyncIntent::Apply));
                }
            }
        });
    });
    if response.is_top_modal && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
        intents.push(sync.intent(LabelSyncIntent::Cancel));
    }
    intents
}

#[cfg(test)]
mod tests;
