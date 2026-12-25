//! The drawing of the dialog of images: a modal dialog whose title is the label of the field,
//! with a filter, the images in a grid, each above its name, then the buttons « Importer un
//! fichier… », « Modifier… », « Choisir » and « Annuler ». A chooser with a library has two tabs
//! above them; the settings of the library are in the module [`library`].
//!
//! Drawing only: the cells, their texts and the state of the buttons come from the presentation
//! (`ImageChooserRef`), and every interaction becomes an intent of the dialog.

mod library;

use std::collections::HashSet;

use egui::emath::GuiRounding as _;
use egui::load::TexturePoll;
use egui::{
    Align, Align2, Color32, FontId, Id, Image, Layout, Rect, Role, ScrollArea, Sense, StrokeKind,
    TextWrapMode, UiBuilder, Vec2, WidgetInfo, WidgetText, pos2, vec2,
};
use ortelia_presentation::{
    AppState, ImageCell, ImageChooserIntent, ImageChooserRef, ImageTab, Intent, UiTexts,
};

use crate::icon;
use crate::rows;
use crate::scope::{self, Scope};

/// The size of the dialog, in points: five cells wide, four rows of them high.
const WIDTH: f32 = 500.0;
const GRID_HEIGHT: f32 = 280.0;
/// The height of what is under the cells in the tab of the library; that of the folder has as
/// much more room for its cells, so that the dialog keeps its size.
const SETTINGS_HEIGHT: f32 = 66.0;
/// The height of the line of the filter, that of the list of the themes included.
const FILTER_HEIGHT: f32 = 24.0;
const FILTER_WIDTH: f32 = 200.0;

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
        // Those of the library, if its tab is shown.
        let settings = chooser.settings();
        ui.set_width(WIDTH);
        ui.heading(chooser.title());
        ui.separator();
        let tab = chooser
            .tabs()
            .and_then(|tabs| draw_tabs(ui, tabs, chooser.tab()));
        intents.extend(tab.map(ImageChooserIntent::ShowTab));
        ui.horizontal(|ui| {
            ui.set_min_height(FILTER_HEIGHT);
            // The filter has the focus when the dialog opens, and after a click on a tab. Not in
            // the pass where egui measures it, whose widgets are disabled.
            let opened =
                !ui.is_sizing_pass() && rows::counter_changed(ui, id, chooser.opening(), true);
            let focus = opened || tab.is_some();
            let filter = rows::draw_filter(ui, chooser.filter(), FILTER_WIDTH, texts, focus);
            intents.extend(filter.map(ImageChooserIntent::Filter));
            let theme = settings.and_then(|settings| library::draw_themes(ui, settings));
            intents.extend(theme.map(ImageChooserIntent::Library));
        });
        // In a node of role `ListBox`, where the tests look for the cells.
        let builder = UiBuilder::new().accessibility_role(Role::ListBox);
        let height = match (chooser.tabs(), settings) {
            (Some(_), None) => GRID_HEIGHT + ui.spacing().item_spacing.y + SETTINGS_HEIGHT,
            _ => GRID_HEIGHT,
        };
        ui.scope_builder(builder, |ui| {
            intents.extend(draw_grid(ui, chooser, height));
        });
        if let Some(settings) = settings {
            let size = vec2(ui.available_width(), SETTINGS_HEIGHT);
            ui.allocate_ui(size, |ui| {
                ui.set_min_height(SETTINGS_HEIGHT);
                let changed = library::draw_settings(ui, settings);
                intents.extend(changed.into_iter().map(ImageChooserIntent::Library));
            });
        }
        if let Some(failure) = chooser.failure() {
            ui.colored_label(ui.visuals().error_fg_color, failure);
        }
        ui.separator();
        ui.horizontal(|ui| {
            // The buttons of the folder.
            if settings.is_none() {
                if ui.button(chooser.import_text()).clicked() {
                    intents.push(ImageChooserIntent::Import);
                }
                let edit = egui::Button::new(chooser.edit_text());
                if ui.add_enabled(chooser.can_edit(), edit).clicked() {
                    intents.push(ImageChooserIntent::Edit);
                }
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
    // A click outside a list, or the licences, first closes them.
    if intents.is_empty() && !response.any_popup_open && response.should_close() {
        intents.push(ImageChooserIntent::Cancel);
    }
    let intents = intents.into_iter();
    intents.map(|intent| chooser.intent(intent)).collect()
}

/// The tabs, `shown` being the one shown; gives another one that is clicked.
fn draw_tabs(ui: &mut egui::Ui, tabs: [(ImageTab, &str); 2], shown: ImageTab) -> Option<ImageTab> {
    let draw = |ui: &mut egui::Ui| {
        tabs.map(|(tab, text)| {
            let selected = tab == shown;
            let response = ui.selectable_label(selected, text);
            let info = || WidgetInfo::selected(Role::Tab, ui.is_enabled(), selected, text);
            response.widget_info(info);
            (response.clicked() && !selected).then_some(tab)
        })
    };
    ui.horizontal(draw).inner.into_iter().flatten().next()
}

/// The images that the dialog of the application `scope` drew since it opened.
fn drawn_images(scope: Scope) -> Id {
    Id::unique(("ortelia images of the dialog", scope))
}

/// Forgets the images drawn by the dialog of each application that shows none, at the start of a
/// frame: one that is shown elsewhere is registered again when this frame draws it.
pub(crate) fn release_closed(ctx: &egui::Context, state: &AppState) {
    for (scope, app) in [(Scope::Main, Some(state)), (Scope::Design, state.design())] {
        if app.is_none_or(|app| app.image_chooser().is_none()) {
            release_images(ctx, scope);
        }
    }
}

fn release_images(ctx: &egui::Context, scope: Scope) {
    let drawn = ctx.data_mut(|data| data.remove_temp::<HashSet<u64>>(drawn_images(scope)));
    for number in drawn.into_iter().flatten() {
        icon::forget_file(ctx, number);
    }
}

/// The cells, in as many columns as the width allows; only the rows in view are drawn, so a
/// folder of thousands of images costs no more than a small one.
fn draw_grid(
    ui: &mut egui::Ui,
    chooser: ImageChooserRef<'_>,
    height: f32,
) -> Vec<ImageChooserIntent> {
    let mut intents = Vec::new();
    // Each tab scrolls on its own. Once per number of the presentation, its cells are shown from
    // the first one: egui keeps the place of the former ones, even of another opening. The cell
    // selected is then brought into view.
    let (place, number) = chooser.revealed();
    let library = chooser.tab() == ImageTab::Library;
    let id = scope::id(ui.ctx(), "image_chooser_grid").with(library);
    let changed = !ui.is_sizing_pass() && rows::counter_changed(ui, id, number, true);
    let revealed = place.filter(|_| changed);
    let mut area = ScrollArea::vertical();
    if changed {
        area = area.vertical_scroll_offset(0.0);
    }
    let stride = CELL + Vec2::splat(SPACING);
    area.id_salt(id)
        .max_height(height)
        .min_scrolled_height(height)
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
        Some(file) => {
            let drawn = drawn_images(scope::current(ui.ctx()));
            ui.data_mut(|data| {
                (data.get_temp_mut_or_default::<HashSet<u64>>(drawn)).insert(file.number)
            });
            paint_fitted(ui, icon::file_uri(ui.ctx(), file), image);
        }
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
