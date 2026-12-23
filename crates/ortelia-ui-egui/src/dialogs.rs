//! The modal dialogs and the status bar.

use egui::Layout;
use ortelia_presentation::{AppState, DialogViewModel, Intent};

use crate::scope;

/// Draws a modal dialog; gives the intent of a button when it is clicked, or the closing of
/// the dialog when the user presses Escape or clicks outside (the presentation decides whether
/// it closes).
pub(crate) fn draw_dialog(ctx: &egui::Context, dialog: &DialogViewModel<'_>) -> Option<Intent> {
    let mut intent = None;
    let response = egui::Modal::new(scope::id(ctx, "dialog")).show(ctx, |ui| {
        ui.set_max_width(560.0);
        ui.heading(dialog.title);
        ui.separator();
        egui::ScrollArea::vertical()
            .max_height(320.0)
            .show(ui, |ui| {
                for line in dialog.lines {
                    ui.label(line);
                }
                if let Some(more) = &dialog.more {
                    ui.label(more);
                }
                if let Some(warning) = dialog.warning {
                    ui.label(warning);
                }
            });
        ui.separator();
        // Right to left: the last button first, so that they read from left to right.
        ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
            for button in dialog.buttons.iter().rev() {
                if ui.button(button.text).clicked() {
                    intent = Some(button.intent.clone());
                }
            }
        });
    });
    if intent.is_none() && response.should_close() {
        intent = Some(Intent::CloseDialog);
    }
    intent
}

/// Draws the status bar, if it has something to say. In design mode, the preview first: the
/// button of a preview not up to date, which opens its reasons, then the number of values it
/// does not have. Then the button of the number of warnings, which opens their list, and that
/// of the number of validation errors, which opens theirs.
pub(crate) fn draw_status_bar(ui: &mut egui::Ui, state: &AppState) -> Option<Intent> {
    let (stale, lost) = (state.preview_stale(), state.preview_lost());
    let (warnings, errors) = (state.status_bar(), state.validation_count());
    if [stale, lost, warnings, errors].iter().all(Option::is_none) {
        return None;
    }
    let mut intent = None;
    egui::Panel::bottom("status_bar").show(ui, |ui| {
        ui.horizontal(|ui| {
            if let Some(text) = stale
                && ui.button(text).clicked()
            {
                intent = Some(Intent::ShowPreview);
            }
            if let Some(text) = lost {
                ui.label(text);
            }
            if let Some(text) = warnings
                && ui.button(text).clicked()
            {
                intent = Some(Intent::ShowWarnings);
            }
            if let Some(text) = errors
                && ui.button(text).clicked()
            {
                intent = Some(Intent::ShowValidation);
            }
        });
    });
    intent
}
