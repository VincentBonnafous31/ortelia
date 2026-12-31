//! The filter of a column of a table view: the funnel at the right of its header, and what it
//! opens under it, over the window: a box per value, or two bounds.
//!
//! The presentation holds everything, as for the calendar of a date field: which filter is open,
//! what it lists, the texts typed. Here, the popup of egui draws it, and says when the user
//! closed it (Escape, a click outside).

use egui::{
    Align, Checkbox, Key, Layout, Popup, PopupCloseBehavior, Rect, RectAlign, Response, Role,
    ScrollArea, Sense, TextEdit, TextWrapMode, Ui, Vec2, WidgetInfo,
};
use ortelia_presentation::{
    Bound, BoundView, FilterContent, FilterIntent, FilterValues, OpenFilterRef, UiTexts,
    ValueChoice,
};

use crate::form::text_width;
use crate::icon::{self, ICON_SIZE};
use crate::rows;

/// The room of the funnel at the right of a header, that of the handle that resizes the column
/// included.
pub(crate) const FUNNEL_ROOM: f32 = 22.0;
/// The room of that handle.
const HANDLE_ROOM: f32 = 4.0;

/// The width of the filter open, and the greatest height of its list of values.
const WIDTH: f32 = 230.0;
const VALUES_HEIGHT: f32 = 260.0;

/// Draws the funnel of the column `label` over the right of its header, `header`: full if the
/// column is `filtered`. The header does not receive its clicks.
pub(crate) fn draw_funnel(
    ui: &Ui,
    header: &Response,
    label: &str,
    filtered: bool,
    texts: &UiTexts,
) -> Response {
    let mut rect = header.rect;
    rect.max.x -= HANDLE_ROOM;
    rect.min.x = rect.max.x - (FUNNEL_ROOM - HANDLE_ROOM);
    let funnel = ui.interact(rect, header.id.with("filter"), Sense::click());
    funnel.widget_info(|| {
        let name = &texts.filter_column;
        let mut info = WidgetInfo::selected(Role::Button, ui.is_enabled(), filtered, name);
        info.current_text_value = Some(label.to_owned());
        info
    });
    if funnel.hovered() || funnel.has_focus() {
        let visuals = ui.visuals().widgets.hovered;
        let rect = Rect::from_center_size(rect.center(), Vec2::splat(rect.width()));
        ui.painter()
            .rect_filled(rect, visuals.corner_radius, visuals.weak_bg_fill);
    }
    let uri = match filtered {
        true => icon::FILTER_ACTIVE_URI,
        false => icon::FILTER_URI,
    };
    let place = Rect::from_center_size(rect.center(), Vec2::splat(ICON_SIZE));
    icon::builtin(uri).paint_at(ui, place);
    funnel.on_hover_text(&texts.filter_column)
}

/// Draws the filter open under `funnel`, that of its column.
pub(crate) fn draw_open_filter(
    ui: &Ui,
    funnel: &Response,
    filter: OpenFilterRef<'_>,
    texts: &UiTexts,
) -> Vec<FilterIntent> {
    let mut intents = Vec::new();
    // The open state is that of the presentation: egui sets it to false at Escape or at a click
    // outside, and the presentation is told.
    let mut open = true;
    let is_new = rows::counter_changed(ui, funnel.id, filter.opening(), true);
    Popup::from_response(funnel)
        .open_bool(&mut open)
        .align(RectAlign::BOTTOM_START)
        .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
        .width(WIDTH)
        .show(|ui| {
            // A long value is cut, never the list widened.
            ui.style_mut().wrap_mode = Some(TextWrapMode::Truncate);
            match filter.content() {
                FilterContent::Values(values) => {
                    draw_values(ui, values, is_new, texts, &mut intents);
                }
                FilterContent::Mixed => {
                    ui.add(egui::Label::new(&texts.mixed_units).wrap());
                }
                FilterContent::Bounds {
                    bounds,
                    unit,
                    absent,
                } => {
                    draw_bounds(ui, (bounds, unit), is_new, texts, &mut intents);
                    if let Some(kept) = draw_choice(ui, &absent, texts) {
                        intents.push(FilterIntent::KeepAbsent { kept });
                    }
                }
            }
            ui.separator();
            let clear = egui::Button::new(&texts.clear_filter);
            if ui.add_enabled(filter.is_active(), clear).clicked() {
                intents.push(FilterIntent::Clear);
            }
            if filter.has_others() && ui.button(&texts.clear_filters).clicked() {
                intents.push(FilterIntent::ClearAll);
            }
        });
    // A click on the funnel closes the filter too: its intent already says so.
    if !open && !funnel.clicked() {
        intents.push(FilterIntent::Close);
    }
    intents
}

/// The values: the text that searches them if there are many, the box of all of them, then a box
/// each. The first of these widgets takes the focus if the filter `is_new`.
fn draw_values(
    ui: &mut Ui,
    values: FilterValues<'_>,
    is_new: bool,
    texts: &UiTexts,
    intents: &mut Vec<FilterIntent>,
) {
    let search = values.search().map(|search| {
        let mut text = search.to_owned();
        let field = TextEdit::singleline(&mut text)
            .hint_text(&texts.search_values)
            .desired_width(f32::INFINITY);
        let response = ui.add(field);
        if response.changed() {
            intents.push(FilterIntent::Search(text));
        }
        close_at_enter(ui, &response, intents);
        response
    });
    let mut kept = values.all() == Some(true);
    let all = Checkbox::new(&mut kept, &texts.all_values).indeterminate(values.all().is_none());
    let all = ui.add_enabled(values.count() > 0, all);
    if all.changed() {
        intents.push(FilterIntent::KeepAll { kept });
    }
    if is_new {
        search.unwrap_or(all).request_focus();
    }
    let height = ui.spacing().interact_size.y;
    ScrollArea::vertical()
        .max_height(VALUES_HEIGHT)
        .auto_shrink([false, true])
        .show_rows(ui, height, values.count(), |ui, shown| {
            for value in shown {
                let Some(choice) = values.value(value) else {
                    continue;
                };
                if let Some(kept) = draw_choice(ui, &choice, texts) {
                    intents.push(FilterIntent::Keep { value, kept });
                }
            }
        });
}

/// The box of a value, and the number of its rows on the right: gives its new state if the user
/// changed it.
fn draw_choice(ui: &mut Ui, choice: &ValueChoice, texts: &UiTexts) -> Option<bool> {
    let label = choice.label.as_deref().unwrap_or(&texts.no_value);
    let size = egui::vec2(ui.available_width(), ui.spacing().interact_size.y);
    let layout = Layout::right_to_left(Align::Center);
    let drawn = ui.allocate_ui_with_layout(size, layout, |ui| {
        ui.weak(choice.count.to_string());
        let rest = Layout::left_to_right(Align::Center);
        let mut kept = choice.kept;
        let checked = ui.with_layout(rest, |ui| ui.checkbox(&mut kept, label).changed());
        checked.inner.then_some(kept)
    });
    drawn.inner
}

/// The fields of the bounds, each after its name and before the symbol of their unit, if there is
/// one; the first one takes the focus if the filter `is_new`.
fn draw_bounds(
    ui: &mut Ui,
    (bounds, unit): ([BoundView<'_>; 2], Option<&str>),
    is_new: bool,
    texts: &UiTexts,
    intents: &mut Vec<FilterIntent>,
) {
    let room = unit.map_or(0.0, |unit| {
        text_width(ui, unit) + ui.spacing().item_spacing.x
    });
    egui::Grid::new("bounds").num_columns(2).show(ui, |ui| {
        for view in bounds {
            let (name, first) = match view.bound {
                Bound::From => (&texts.bound_from, true),
                Bound::To => (&texts.bound_to, false),
            };
            let name = ui.label(name);
            let mut text = view.text.to_owned();
            let error = ui.visuals().error_fg_color;
            let field = TextEdit::singleline(&mut text)
                .hint_text(view.hint)
                .text_color_opt(view.unreadable.then_some(error))
                .desired_width(ui.available_width() - room);
            // In the same column: only the last one of a grid takes the width that remains.
            let response = ui.horizontal(|ui| {
                let response = ui.add(field).labelled_by(name.id);
                if let Some(unit) = unit {
                    ui.label(unit);
                }
                response
            });
            let response = response.inner;
            if response.changed() {
                let bound = view.bound;
                intents.push(FilterIntent::SetBound { bound, text });
            }
            close_at_enter(ui, &response, intents);
            if is_new && first {
                response.request_focus();
            }
            ui.end_row();
        }
    });
}

/// Enter in a field closes the filter: what it changed is already applied.
fn close_at_enter(ui: &Ui, field: &Response, intents: &mut Vec<FilterIntent>) {
    if field.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
        intents.push(FilterIntent::Close);
    }
}

#[cfg(test)]
pub(crate) mod tests;
