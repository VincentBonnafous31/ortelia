//! The drawing of the dialog « Créer le modèle »: a modal dialog with the names to choose, what
//! was found in the file, then the buttons.
//!
//! Drawing only: the names, their problems and the lines come from the presentation
//! (`ModelImportRef`), and every interaction becomes an intent.

use egui::{Key, Layout, Modifiers, RichText, TextWrapMode};
use ortelia_presentation::{ImportField, Intent, ModelImportIntent, ModelImportRef};

use crate::{rows, scope};

/// The width of the dialog, in points.
const WIDTH: f32 = 480.0;
/// The height beyond which the lines scroll.
const LINES_HEIGHT: f32 = 300.0;

/// Draws the dialog; gives the intents of the user. Escape closes it, but not a click outside,
/// which would lose the names typed, as in the creation dialog.
pub(crate) fn draw_model_import(ctx: &egui::Context, import: ModelImportRef<'_>) -> Vec<Intent> {
    let mut intents = Vec::new();
    let id = scope::id(ctx, "model_import");
    let response = egui::Modal::new(id).show(ctx, |ui| {
        ui.set_width(WIDTH);
        ui.heading(import.title());
        ui.label(import.file());
        ui.separator();
        // The first field has the focus when the dialog opens. Not in the pass where egui
        // measures it, whose widgets are disabled.
        let focus = !ui.is_sizing_pass() && rows::counter_changed(ui, id, import.opening(), true);
        if let Some(name) = draw_field(ui, "package", &import.package(), focus) {
            intents.push(import.intent(ModelImportIntent::Package(name)));
        }
        if let Some(name) = draw_field(ui, "root class", &import.root_class(), false) {
            intents.push(import.intent(ModelImportIntent::RootClass(name)));
        }
        ui.separator();
        draw_lines(ui, import);
        ui.separator();
        ui.label(import.link_text());
        ui.separator();
        // Right to left: « Annuler » first, so that « Créer » comes before it.
        ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button(import.cancel_text()).clicked() {
                intents.push(import.intent(ModelImportIntent::Cancel));
            }
            let create = egui::Button::new(import.create_text());
            if ui.add_enabled(import.can_create(), create).clicked() {
                intents.push(import.intent(ModelImportIntent::Create));
            }
        });
    });
    if response.is_top_modal && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
        intents.push(import.intent(ModelImportIntent::Cancel));
    }
    intents
}

/// A name to choose, under its label, with its problem below; gives the text typed.
fn draw_field(
    ui: &mut egui::Ui,
    salt: &str,
    field: &ImportField<'_>,
    focus: bool,
) -> Option<String> {
    let label = ui.label(&field.label);
    let mut text = field.value.to_owned();
    let edit = egui::TextEdit::singleline(&mut text)
        .id_salt(salt)
        .desired_width(f32::INFINITY);
    let response = ui
        .add_enabled(field.is_editable, edit)
        .labelled_by(label.id);
    if focus {
        response.request_focus();
    }
    if let Some(problem) = &field.problem {
        ui.label(RichText::new(problem).color(ui.visuals().error_fg_color));
    }
    response.changed().then_some(text)
}

/// The lines of what was found, all of the same height: only those in view are drawn.
fn draw_lines(ui: &mut egui::Ui, import: ModelImportRef<'_>) {
    let lines = import.rows();
    // That of a horizontal layout, which each line is.
    let height = ui.spacing().interact_size.y;
    // An identifier per opening: the lines start again from the top.
    egui::ScrollArea::vertical()
        .id_salt(import.opening())
        .max_height(LINES_HEIGHT)
        .show_rows(ui, height, lines.len(), |ui, visible| {
            ui.set_width(ui.available_width());
            ui.style_mut().wrap_mode = Some(TextWrapMode::Truncate);
            for &row in &lines[visible] {
                let text = import.row_text(row);
                ui.horizontal(|ui| {
                    if row.is_title() {
                        ui.strong(text);
                    } else {
                        ui.add_space(ui.spacing().indent);
                        // Cut on the right if it is too long: egui then shows it whole on hover.
                        ui.label(text);
                    }
                });
            }
        });
}

#[cfg(test)]
mod tests;
