//! The drawing of the dialog of images: a modal dialog whose title is the label of the field,
//! with a filter, the images in a grid, each above its name, then the buttons « Importer un
//! fichier… », « Modifier… », « Choisir » and « Annuler ».
//!
//! Drawing only: the cells, their texts and the state of the buttons come from the presentation
//! (`ImageChooserRef`), and every interaction becomes an intent of the dialog.

use egui::emath::GuiRounding as _;
use egui::load::TexturePoll;
use egui::{
    Align, Align2, Color32, FontId, Image, Layout, Rect, Role, ScrollArea, Sense, StrokeKind,
    TextWrapMode, UiBuilder, Vec2, WidgetInfo, WidgetText, pos2, vec2,
};
use ortelia_presentation::{ImageCell, ImageChooserIntent, ImageChooserRef, Intent, UiTexts};

use crate::icon;
use crate::rows;
use crate::scope;

/// The size of the dialog, in points: five cells wide, four rows of them high.
const WIDTH: f32 = 500.0;
const GRID_HEIGHT: f32 = 280.0;
const FILTER_WIDTH: f32 = 240.0;

/// The size of a cell, its image and its name, and the space around it.
const CELL: Vec2 = vec2(92.0, 64.0);
const SPACING: f32 = 4.0;
const IMAGE_SIDE: f32 = 32.0;
/// The space between the edge of a cell and its content.
const PADDING: f32 = 6.0;
/// The size of a name: smaller than a text, larger than the small one of egui.
const NAME_SIZE: f32 = 11.0;

/// Draws the dialog of images; gives the intents of the user. Escape and a click outside cancel
/// it.
pub(crate) fn draw_image_chooser(
    ctx: &egui::Context,
    chooser: ImageChooserRef<'_>,
    texts: &UiTexts,
) -> Vec<Intent> {
    let mut intents = Vec::new();
    let id = scope::id(ctx, "image_chooser");
    let response = egui::Modal::new(id).show(ctx, |ui| {
        ui.set_width(WIDTH);
        ui.heading(chooser.title());
        ui.separator();
        ui.horizontal(|ui| {
            // The filter has the focus when the dialog opens. Not in the pass where egui measures
            // it, whose widgets are disabled.
            let focus =
                !ui.is_sizing_pass() && rows::counter_changed(ui, id, chooser.opening(), true);
            let filter = rows::draw_filter(ui, chooser.filter(), FILTER_WIDTH, texts, focus);
            intents.extend(filter.map(ImageChooserIntent::Filter));
        });
        // In a node of role `ListBox`, where the tests look for the cells.
        let builder = UiBuilder::new().accessibility_role(Role::ListBox);
        ui.scope_builder(builder, |ui| intents.extend(draw_grid(ui, chooser)));
        if let Some(failure) = chooser.failure() {
            ui.colored_label(ui.visuals().error_fg_color, failure);
        }
        ui.separator();
        ui.horizontal(|ui| {
            if ui.button(chooser.import_text()).clicked() {
                intents.push(ImageChooserIntent::Import);
            }
            let edit = egui::Button::new(chooser.edit_text());
            if ui.add_enabled(chooser.can_edit(), edit).clicked() {
                intents.push(ImageChooserIntent::Edit);
            }
            // Right to left: « Annuler » first, so that « Choisir » comes before it.
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.button(chooser.cancel_text()).clicked() {
                    intents.push(ImageChooserIntent::Cancel);
                }
                let choose = egui::Button::new(chooser.choose_text());
                if ui.add_enabled(chooser.can_choose(), choose).clicked() {
                    intents.push(ImageChooserIntent::Choose);
                }
            });
        });
    });
    if intents.is_empty() && response.should_close() {
        intents.push(ImageChooserIntent::Cancel);
    }
    let intents = intents.into_iter();
    intents.map(|intent| chooser.intent(intent)).collect()
}

/// The cells, in as many columns as the width allows; only the rows in view are drawn, so a
/// folder of thousands of images costs no more than a small one.
fn draw_grid(ui: &mut egui::Ui, chooser: ImageChooserRef<'_>) -> Vec<ImageChooserIntent> {
    let mut intents = Vec::new();
    // The cell to bring into view, once per number of the presentation.
    let (place, number) = chooser.revealed();
    let id = scope::id(ui.ctx(), "image_chooser_grid");
    let revealed = (!ui.is_sizing_pass() && rows::counter_changed(ui, id, number, true))
        .then_some(place)
        .flatten();
    let stride = CELL + Vec2::splat(SPACING);
    ScrollArea::vertical()
        .id_salt(id)
        .max_height(GRID_HEIGHT)
        .min_scrolled_height(GRID_HEIGHT)
        .auto_shrink(false)
        .animated(false)
        .show_viewport(ui, |ui, viewport| {
            if let Some(text) = chooser.empty_text() {
                ui.weak(text);
                return;
            }
            let columns = ((ui.available_width() + SPACING) / stride.x)
                .floor()
                .max(1.0) as usize;
            let origin = ui.max_rect().min;
            let rect = |index: usize| {
                let (row, column) = (index / columns, index % columns);
                Rect::from_min_size(origin + vec2(column as f32, row as f32) * stride, CELL)
            };
            // The room of all the rows, for the scroll bar.
            ui.set_height(chooser.len().div_ceil(columns) as f32 * stride.y);
            if let Some(index) = revealed {
                ui.scroll_to_rect(rect(index), None);
            }
            let first = (viewport.min.y / stride.y).floor().max(0.0) as usize;
            let last = (viewport.max.y / stride.y).ceil().max(0.0) as usize;
            for cell in first * columns..(last * columns).min(chooser.len()) {
                let response = draw_cell(ui, rect(cell), cell, chooser.cell(cell));
                if response.double_clicked() {
                    intents.push(ImageChooserIntent::DoubleClick { cell });
                } else if response.clicked() {
                    intents.push(ImageChooserIntent::Click { cell });
                }
            }
        });
    intents
}

/// Draws the cell `cell` of place `index` in `rect`: its image, or the mark of an error, above
/// its name, cut if it is too long.
fn draw_cell(ui: &egui::Ui, rect: Rect, index: usize, cell: ImageCell<'_>) -> egui::Response {
    let response = ui.interact(rect, ui.scope_id().with(index), Sense::click());
    response.widget_info(|| {
        WidgetInfo::selected(
            Role::ListBoxOption,
            ui.is_enabled(),
            cell.selected,
            cell.name,
        )
    });
    let visuals = ui.style().interact_selectable(&response, cell.selected);
    if cell.selected || response.hovered() || response.has_focus() {
        let radius = visuals.corner_radius;
        let (fill, stroke) = (visuals.weak_bg_fill, visuals.bg_stroke);
        ui.painter()
            .rect(rect, radius, fill, stroke, StrokeKind::Inside);
    }
    let content = rect.shrink(PADDING);
    let image = Align2::CENTER_TOP.align_size_within_rect(Vec2::splat(IMAGE_SIDE), content);
    match &cell.image {
        Some(file) => paint_fitted(ui, icon::file_uri(ui.ctx(), file), image),
        None => {
            let mark = Rect::from_center_size(image.center(), Vec2::splat(icon::ICON_SIZE));
            Image::new(icon::ERROR_MARK_URI).paint_at(ui, mark);
        }
    }
    let name = WidgetText::from(cell.name).into_galley(
        ui,
        Some(TextWrapMode::Truncate),
        content.width(),
        FontId::proportional(NAME_SIZE),
    );
    let place = Align2::CENTER_BOTTOM.align_size_within_rect(name.size(), content);
    ui.painter().galley(place.min, name, visuals.text_color());
    response.on_hover_text(cell.tooltip)
}

/// Paints the image `uri` in the middle of `square`, as large as its proportions allow:
/// `Image::paint_at` would stretch it over the whole square.
fn paint_fitted(ui: &egui::Ui, uri: String, square: Rect) {
    let image = Image::new(uri).fit_to_exact_size(square.size());
    let loaded = image.load_for_size(ui.ctx(), square.size());
    if let Ok(TexturePoll::Ready { texture }) = loaded {
        let size = image.calc_size(square.size(), Some(texture.size));
        let place = Align2::CENTER_CENTER.align_size_within_rect(size, square);
        let place = place.round_to_pixels(ui.pixels_per_point());
        let whole = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
        (ui.painter()).image(texture.id, place, whole, Color32::WHITE);
    }
}

#[cfg(test)]
pub(crate) mod tests;
