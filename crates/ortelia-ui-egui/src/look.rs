//! The look that the whole application has besides that of egui: a bold font, the alternate
//! background of the rows and the background of the boxes.

use egui::{Color32, Id, Theme, Ui};

use crate::cell_style;

/// The background of one row out of two of a table or of a tree, in the light theme and in the dark
/// one: that of egui can hardly be told from the background of the window (248 and 27).
pub(crate) const STRIPE_LIGHT: Color32 = Color32::from_gray(236);
pub(crate) const STRIPE_DARK: Color32 = Color32::from_gray(38);

/// The background of a check box or of a radio button at rest in the light theme: that of egui
/// (230) is lost on a tinted row, for a box has no border.
const BOX_LIGHT: Color32 = Color32::from_gray(210);

/// Gives this look to egui, once per context, and to `ui`, whose style was read before. To be called
/// before anything is drawn in a frame, which then has it at once.
pub(crate) fn install(ui: &mut Ui) {
    let note = Id::unique("ortelia look installed");
    if ui.data(|data| data.get_temp::<()>(note)).is_some() {
        return;
    }
    let ctx = ui.ctx().clone();
    cell_style::add_font(&ctx);
    ctx.style_mut_of(Theme::Light, |style| {
        style.visuals.faint_bg_color = STRIPE_LIGHT;
        style.visuals.widgets.inactive.bg_fill = BOX_LIGHT;
    });
    ctx.style_mut_of(Theme::Dark, |style| {
        style.visuals.faint_bg_color = STRIPE_DARK
    });
    ui.set_style(ctx.global_style());
    ctx.data_mut(|data| data.insert_temp(note, ()));
}
