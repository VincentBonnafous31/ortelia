//! The drawing of the creation dialog: a modal dialog whose title is the label of the creator,
//! with the fields of the new object, drawn as those of a form, then the buttons « Créer » and
//! « Annuler ».
//!
//! Drawing only: the fields, their values and the state of « Créer » come from the presentation
//! (`CreatorRef`), and every interaction becomes an intent.

use egui::{Key, Layout, Modifiers, Role, UiBuilder};
use ortelia_presentation::{CreatorIntent, CreatorRef, Intent, UiTexts};

use crate::form::draw_creation_fields;
use crate::rows;
use crate::scope;

/// The width of the dialog, in points.
const WIDTH: f32 = 420.0;
/// The height beyond which its fields scroll.
const FIELDS_HEIGHT: f32 = 300.0;

/// Draws the creation dialog; gives the intents of the user. Escape cancels it, but not a click
/// outside, which would lose what was typed: `ModalResponse::should_close`, true for both, is
/// not used.
pub(crate) fn draw_creator(
    ctx: &egui::Context,
    creator: CreatorRef<'_>,
    texts: &UiTexts,
) -> Vec<Intent> {
    let mut intents = Vec::new();
    let id = scope::id(ctx, "creator");
    let response = egui::Modal::new(id).show(ctx, |ui| {
        ui.set_width(WIDTH);
        ui.heading(creator.title());
        ui.separator();
        // The first field has the focus when the dialog opens. Not in the pass where egui
        // measures it, whose widgets are disabled.
        let focus = !ui.is_sizing_pass() && rows::counter_changed(ui, id, creator.opening(), true);
        // In a node of role `Form`, as the fields of a form.
        let builder = UiBuilder::new()
            .id_salt(creator.opening())
            .accessibility_role(Role::Form);
        ui.scope_builder(builder, |ui| {
            egui::ScrollArea::vertical()
                .max_height(FIELDS_HEIGHT)
                .show(ui, |ui| {
                    intents.extend(draw_creation_fields(ui, creator, texts, focus));
                });
        });
        ui.separator();
        // Right to left: « Annuler » first, so that « Créer » comes before it.
        ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button(creator.cancel_text()).clicked() {
                intents.push(creator.intent(CreatorIntent::Cancel));
            }
            let create = egui::Button::new(creator.create_text());
            if ui.add_enabled(creator.can_create(), create).clicked() {
                intents.push(creator.intent(CreatorIntent::Create));
            }
        });
    });
    // An open list takes Escape first.
    if response.is_top_modal
        && !response.any_popup_open
        && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape))
    {
        intents.push(creator.intent(CreatorIntent::Cancel));
    }
    intents
}

#[cfg(test)]
mod tests;
