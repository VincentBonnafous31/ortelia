//! What follows the widget of a number: its unit, or the list of the units in which its value can
//! be shown.

use egui::TextWrapMode;
use ortelia_presentation::{FieldCell, FormRef, UnitAfter};

use super::content::combo_extra;
use super::{Drawer, text_width};

impl Drawer<'_> {
    /// Draws the widget of `field` by `draw` and, on its right, what its unit asks for. The list is
    /// enabled even if the value cannot be changed: it only changes the way it is shown.
    pub(super) fn with_unit(
        &mut self,
        ui: &mut egui::Ui,
        field: &FieldCell,
        draw: impl FnOnce(&mut Self, &mut egui::Ui) -> egui::Response,
    ) -> egui::Response {
        let form = self.form;
        let after = form.unit_after(field);
        if after == UnitAfter::Nothing {
            return draw(self, ui);
        }
        let room = unit_extra(ui, form, field);
        self.with_side(ui, room, draw, |drawer, ui| match after {
            UnitAfter::Nothing => {}
            UnitAfter::Text(symbol) => {
                ui.add(egui::Label::new(symbol).extend());
            }
            UnitAfter::List(symbol) => drawer.draw_unit_list(ui, field, symbol),
        })
    }

    /// Draws the list of the units of `field`, closed on `symbol`.
    fn draw_unit_list(&mut self, ui: &mut egui::Ui, field: &FieldCell, symbol: &str) {
        let form = self.form;
        let list = egui::ComboBox::from_id_salt("unit")
            .selected_text(symbol)
            .width(ui.available_width())
            .show_ui(ui, |ui| {
                ui.style_mut().wrap_mode = Some(TextWrapMode::Extend);
                let entries = form.unit_entries(field);
                let is_default = !entries.iter().any(|entry| entry.is_chosen);
                if ui
                    .selectable_label(is_default, &self.texts.unit_default)
                    .clicked()
                {
                    self.intents.push(form.choose_unit(field, None));
                }
                for entry in entries {
                    if ui.selectable_label(entry.is_chosen, entry.symbol).clicked() {
                        self.intents.push(form.choose_unit(field, Some(entry.name)));
                    }
                }
            });
        list.response.accessible_name(&self.texts.unit_list);
    }
}

/// The room that the unit of `field` takes on the right of its widget: that of its widest unit, for
/// a list, whose choice then moves nothing.
pub(super) fn unit_extra(ui: &egui::Ui, form: FormRef<'_>, field: &FieldCell) -> f32 {
    match form.unit_after(field) {
        UnitAfter::Nothing => 0.0,
        UnitAfter::Text(symbol) => text_width(ui, symbol) + ui.spacing().item_spacing.x,
        UnitAfter::List(symbol) => {
            let entries = form.unit_entries(field);
            let widest = (entries.iter().map(|entry| entry.symbol))
                .chain([symbol])
                .map(|symbol| text_width(ui, symbol))
                .fold(0.0, f32::max);
            widest + combo_extra(ui)
        }
    }
}
