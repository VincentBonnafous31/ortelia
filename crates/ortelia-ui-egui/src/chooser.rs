//! The drawing of the choice dialog: a modal dialog whose title is the label of the field, with
//! the rows of its tree in a scroll area, drawn as the rows of a tree view, then the buttons
//! « Choisir » and « Annuler ».
//!
//! Drawing only: the rows, their texts and the state of « Choisir » come from the presentation
//! (`ChooserRef`), and every interaction becomes an intent of the dialog.

use egui::{Layout, Role, Sense, UiBuilder};
use egui_extras::TableBuilder;
use ortelia_presentation::{ChooserIntent, ChooserRef, Intent, UiTexts};

use crate::rows;
use crate::scope;
use crate::tree::draw_node_rows;

/// The size of the dialog, in points: wide enough for the label of a property, high enough for
/// the properties of a class and those of a target.
const WIDTH: f32 = 420.0;
const ROWS_HEIGHT: f32 = 300.0;

/// Draws the choice dialog; gives the intents of the user. Escape and a click outside cancel
/// it.
pub(crate) fn draw_chooser(
    ctx: &egui::Context,
    chooser: ChooserRef<'_>,
    texts: &UiTexts,
) -> Vec<Intent> {
    let mut intents = Vec::new();
    let response = egui::Modal::new(scope::id(ctx, "chooser")).show(ctx, |ui| {
        ui.set_width(WIDTH);
        ui.heading(chooser.title());
        ui.separator();
        // The rows in a node of role `Tree`, where the tests look for them: the tree of the
        // window shows the same labels behind the dialog.
        let builder = UiBuilder::new().accessibility_role(Role::Tree);
        ui.scope_builder(builder, |ui| {
            egui::ScrollArea::horizontal()
                .id_salt("chooser_rows")
                .max_height(ROWS_HEIGHT)
                .show(ui, |ui| intents.extend(draw_rows(ui, chooser, texts)));
        });
        ui.separator();
        // Right to left: « Annuler » first, so that « Choisir » comes before it.
        ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button(chooser.cancel_text()).clicked() {
                intents.push(chooser.intent(ChooserIntent::Cancel));
            }
            let choose = ui.add_enabled(
                chooser.can_choose(),
                egui::Button::new(chooser.choose_text()),
            );
            if choose.clicked() {
                intents.push(chooser.intent(ChooserIntent::Choose));
            }
        });
    });
    if intents.is_empty() && response.should_close() {
        intents.push(chooser.intent(ChooserIntent::Cancel));
    }
    intents
}

/// The rows of the tree, in a table of one column of the height of the dialog.
fn draw_rows(ui: &mut egui::Ui, chooser: ChooserRef<'_>, texts: &UiTexts) -> Vec<Intent> {
    let mut intents = Vec::new();
    // The first time an opening is drawn, the row selected (the current value) is brought into
    // view: egui keeps the offset of the previous opening under the same identifier.
    let id = scope::id(ui.ctx(), "chooser_table");
    let scroll_to = rows::counter_changed(ui, id, chooser.opening(), true)
        .then(|| chooser.selected_row())
        .flatten();
    let builder = TableBuilder::new(ui)
        .id_salt(id)
        .sense(Sense::click())
        .min_scrolled_height(ROWS_HEIGHT)
        .max_scroll_height(ROWS_HEIGHT);
    let node = |row| chooser.node(row);
    draw_node_rows(
        builder,
        chooser.row_count(),
        scroll_to,
        texts,
        node,
        |click| {
            let row = click.row;
            if click.toggled {
                intents.push(chooser.intent(ChooserIntent::Toggle { row }));
            }
            if click.response.double_clicked() {
                intents.push(chooser.intent(ChooserIntent::DoubleClick { row }));
            } else if click.response.clicked() {
                intents.push(chooser.intent(ChooserIntent::Click { row }));
            }
        },
    );
    intents
}

#[cfg(test)]
pub(crate) mod tests;
