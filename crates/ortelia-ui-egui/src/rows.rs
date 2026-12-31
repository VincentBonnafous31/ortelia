//! What the widgets drawn as rows (the table, the tree) have in common: the focus of the keyboard,
//! the arrows it keeps for itself, the scrolling to the current row, the filter bar and the
//! headers.
//!
//! A widget calls [`scroll_target`] and [`read_arrows`] before its `TableBuilder` borrows the
//! `Ui`, and [`register_focus`] after it, once its rows are drawn.

use egui::text::{LayoutJob, TextWrapping};
use egui::{Align, Align2, EventFilter, Id, Key, Layout, Role, Sense, WidgetInfo};
use egui_extras::Column;
use ortelia_presentation::{ObjectIcon, RowHeight, UiTexts};

use crate::icon::{self, ICON_SIZE};

/// The width of the filter field, and its smallest width after the buttons (below it, the field
/// goes to the next line); the room kept on its right for the clear button and the counter.
const FILTER_WIDTH: f32 = 240.0;
const FILTER_MIN_WIDTH: f32 = 120.0;
const FILTER_RESERVE: f32 = 90.0;
/// The room kept for the clear button alone, on the right of a filter without counter.
const CLEAR_RESERVE: f32 = 32.0;
/// The room kept for the button "Follow selection", on the right of the counter.
const FOLLOW_RESERVE: f32 = 32.0;

/// The room around the icon of the object of a row, and the width of the column that it then has,
/// before the others and without header.
const ICON_MARGIN: f32 = 2.0;
pub(crate) const ICON_COLUMN: f32 = ICON_SIZE + 2.0 * ICON_MARGIN;

/// The room on each side of a header, above cells of texts.
pub(crate) const HEADER_MARGIN: f32 = 4.0;
/// The gap between the label of a header and the indicator of its sort, at the least.
const INDICATOR_GAP: f32 = 4.0;

/// The height of the headers of a table, in points.
pub(crate) const HEADER_HEIGHT: f32 = 24.0;
/// A change of the width of a column below this is a rounding of egui, not a resize.
pub(crate) const WIDTH_TOLERANCE: f32 = 0.5;

/// The number of rows that a view keeps in sight when a separator makes it lower.
const LEAST_ROWS: f32 = 2.0;

/// What the drawing of a view with rows gives.
pub(crate) struct RowsDrawn<I> {
    pub(crate) intents: Vec<I>,
    /// The bottom of the last row to keep in sight: see [`least_bottom`].
    pub(crate) least_bottom: f32,
}

/// The height of a row of texts, in points. A cell shows as many lines of its text as it holds.
pub(crate) const fn row_height(height: RowHeight) -> f32 {
    match height {
        RowHeight::Compact => ICON_SIZE,
        RowHeight::Normal => 20.0,
        RowHeight::Medium => 28.0,
        RowHeight::Large => 36.0,
    }
}

/// The column of the icons of the objects, before the others.
pub(crate) fn icon_column() -> Column {
    Column::exact(ICON_COLUMN).resizable(false)
}

/// Draws the icon of the object of a row in the column of the icons.
pub(crate) fn draw_row_icon(ui: &mut egui::Ui, object_icon: &ObjectIcon) -> egui::Response {
    ui.add_space(ICON_MARGIN);
    icon::draw(ui, object_icon, None)
}

/// The height that the headers of a table take above its rows: none without header.
pub(crate) fn header_room(ui: &egui::Ui, has_header: bool) -> f32 {
    match has_header {
        true => HEADER_HEIGHT + ui.spacing().item_spacing.y,
        false => 0.0,
    }
}

/// Where the rows to keep in sight end, when the first one starts at `top` and each has the
/// height `row_height`, with the scroll bar under them if it takes a place.
pub(crate) fn least_bottom(ui: &egui::Ui, top: f32, row_height: f32) -> f32 {
    let pitch = row_height + ui.spacing().item_spacing.y;
    top + LEAST_ROWS * pitch + ui.spacing().scroll.allocated_width()
}

/// The arrows a widget keeps while it has the focus.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Arrows {
    /// Up and down: a table.
    Vertical,
    /// The four: a tree, whose left and right arrows fold and unfold.
    All,
}

/// The arrows pressed in this frame, while the widget had the focus.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct ArrowKeys {
    pub(crate) up: bool,
    pub(crate) down: bool,
    pub(crate) left: bool,
    pub(crate) right: bool,
}

/// The identifier of the zone of focus of the widget of identifier `id`.
pub(crate) fn focus_id(id: Id) -> Id {
    id.with("focus")
}

/// The row to scroll to in this frame: the current row, once, when the counter of its moves by
/// the arrows (`cursor_moves`) changed since the previous frame. A selection received from
/// another widget does not scroll, except in a widget that follows the selection and in one that a
/// tab hid when it received it, whose counter advances. `cursor_row` is called only then: it
/// searches the rows.
pub(crate) fn scroll_target(
    ui: &egui::Ui,
    id: Id,
    cursor_moves: u64,
    cursor_row: impl FnOnce() -> Option<usize>,
) -> Option<usize> {
    // The first time, a row moved to while the widget was not drawn, in a hidden tab.
    counter_changed(ui, id, cursor_moves, cursor_moves != 0)
        .then(cursor_row)
        .flatten()
}

/// `true` if the counter `counter` of the widget `id` changed since the last frame that read it;
/// the first time it is seen, `first`.
pub(crate) fn counter_changed(ui: &egui::Ui, id: Id, counter: u64, first: bool) -> bool {
    let key = id.with("cursor_moves");
    let seen = ui.data(|d| d.get_temp::<u64>(key));
    ui.data_mut(|d| d.insert_temp(key, counter));
    seen.map_or(first, |seen| seen != counter)
}

/// The arrows pressed, if the zone of focus `focus_id` has the focus; it then keeps `arrows`,
/// which egui would otherwise use to move the focus to another widget. The filter takes effect
/// one frame after the focus is taken.
pub(crate) fn read_arrows(ui: &egui::Ui, focus_id: Id, arrows: Arrows) -> ArrowKeys {
    if !ui.memory(|m| m.has_focus(focus_id)) {
        return ArrowKeys::default();
    }
    let horizontal = arrows == Arrows::All;
    ui.memory_mut(|m| {
        m.set_focus_lock_filter(
            focus_id,
            EventFilter {
                vertical_arrows: true,
                horizontal_arrows: horizontal,
                ..Default::default()
            },
        );
    });
    ui.input(|i| ArrowKeys {
        up: i.key_pressed(Key::ArrowUp),
        down: i.key_pressed(Key::ArrowDown),
        left: horizontal && i.key_pressed(Key::ArrowLeft),
        right: horizontal && i.key_pressed(Key::ArrowRight),
    })
}

/// Registers the zone of focus `focus_id` over all that `ui` holds, at each frame: egui takes
/// the focus away from an identifier that no widget uses during a frame. It senses no click:
/// the rows keep theirs. After a click on a row (`clicked`), the zone takes the focus.
pub(crate) fn register_focus(ui: &mut egui::Ui, focus_id: Id, clicked: bool) {
    let rect = ui.min_rect();
    ui.interact(rect, focus_id, Sense::focusable_noninteractive());
    if clicked {
        ui.memory_mut(|m| m.request_focus(focus_id));
    }
}

/// What the user did in the bar of a table.
#[derive(Debug, Default)]
pub(crate) struct FilterBar {
    /// The new text of the filter, if the user changed it.
    pub(crate) filter: Option<String>,
    /// A click on the button "Follow selection".
    pub(crate) follow_clicked: bool,
}

/// The room left on the current line of a band, whose `ui` wraps. If it is less than `least`, the
/// band goes to its next line first, unless nothing is drawn on the current one yet.
pub(crate) fn band_room(ui: &mut egui::Ui, least: f32) -> f32 {
    // In a `ui` that wraps, `available_width` is that of a whole line, wherever the cursor is.
    let least = least.min(ui.available_width() - WIDTH_TOLERANCE);
    if ui.available_size_before_wrap().x < least {
        ui.end_row();
    }
    ui.available_size_before_wrap().x
}

/// Draws what a table has after its buttons, or a chart after its title, on the same line if there
/// is room: its filter, then on the right the counter of its rows, and after it the button "Follow
/// selection", in its state `follow`. `ui` wraps.
pub(crate) fn draw_filter_bar(
    ui: &mut egui::Ui,
    filter: Option<&str>,
    counter: Option<String>,
    follow: Option<bool>,
    texts: &UiTexts,
) -> FilterBar {
    let mut bar = FilterBar::default();
    if filter.is_none() && counter.is_none() && follow.is_none() {
        return bar;
    }
    let reserve = match counter {
        Some(_) => FILTER_RESERVE,
        None => CLEAR_RESERVE,
    } + follow.map_or(0.0, |_| FOLLOW_RESERVE);
    let least = filter.map_or(0.0, |_| FILTER_MIN_WIDTH) + reserve;
    let room = band_room(ui, least);
    if let Some(filter) = filter {
        // Narrower after the buttons, so that the counter stays on the line.
        let width = (room - reserve).clamp(FILTER_MIN_WIDTH, FILTER_WIDTH);
        bar.filter = draw_filter(ui, filter, width, texts, false);
    }
    if counter.is_some() || follow.is_some() {
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if let Some(active) = follow {
                bar.follow_clicked = draw_follow_button(ui, active, texts);
            }
            if let Some(counter) = counter {
                ui.label(counter);
            }
        });
    }
    bar
}

/// Draws the button "Follow selection" of a table, of a tree or of a chart, pressed while it is
/// `active`: `true` if the user clicked on it.
pub(crate) fn draw_follow_button(ui: &mut egui::Ui, active: bool, texts: &UiTexts) -> bool {
    let button = egui::Button::selectable(active, icon::builtin(icon::FOLLOW_URI));
    ui.add(button)
        .on_hover_text(&texts.follow_selection)
        // `selectable` gives the button its state for AccessKit (`Toggled`).
        .accessible_name(&texts.follow_selection)
        .clicked()
}

/// Draws a filter alone at the end of a band, as wide as its room allows: gives the new text if the
/// user changed it.
pub(crate) fn draw_band_filter(ui: &mut egui::Ui, filter: &str, texts: &UiTexts) -> Option<String> {
    let room = ui.available_width() - CLEAR_RESERVE;
    draw_filter(ui, filter, room.clamp(0.0, FILTER_WIDTH), texts, false)
}

/// Draws the header of a column in the place of `response`: its label, then the indicator of its
/// sort on the right, `left` and `right` away from the edges. A label too long for the place left is
/// cut, and shown whole under the pointer.
pub(crate) fn draw_header(
    ui: &egui::Ui,
    response: &egui::Response,
    left: f32,
    right: f32,
    label: &str,
    indicator: Option<&str>,
) {
    response.widget_info(|| {
        let mut info = WidgetInfo::labeled(Role::ColumnHeader, ui.is_enabled(), label);
        info.current_text_value = indicator.map(str::to_owned);
        info
    });
    let rect = response.rect;
    let painter = ui.painter();
    let font = egui::TextStyle::Button.resolve(ui.style());
    let color = ui.visuals().strong_text_color();
    let mut right = rect.right() - right;
    if let Some(indicator) = indicator {
        let place = egui::pos2(right, rect.center().y);
        let drawn = painter.text(place, Align2::RIGHT_CENTER, indicator, font.clone(), color);
        right = drawn.left() - INDICATOR_GAP;
    }
    let left = rect.left() + left;
    let mut text = LayoutJob::simple_singleline(label.to_owned(), font, color);
    text.wrap = TextWrapping::truncate_at_width((right - left).max(0.0));
    let galley = painter.layout_job(text);
    if galley.elided {
        response.clone().on_hover_text(label);
    }
    let top = rect.center().y - galley.size().y / 2.0;
    painter.galley(egui::pos2(left, top), galley, color);
}

/// Draws a filter of text, `width` wide, then its button that clears it: gives the new text if
/// the user changed it.
pub(crate) fn draw_filter(
    ui: &mut egui::Ui,
    filter: &str,
    width: f32,
    texts: &UiTexts,
    focus: bool,
) -> Option<String> {
    // The text of the presentation, edited in a copy: the change goes back as an intent.
    let mut text = filter.to_owned();
    let response = ui.add(
        egui::TextEdit::singleline(&mut text)
            .hint_text(&texts.filter_hint)
            .desired_width(width),
    );
    if focus {
        response.request_focus();
    }
    let changed = response.changed().then_some(text);
    let clear = !filter.is_empty() && ui.button("✖").on_hover_text(&texts.clear_filter).clicked();
    if clear { Some(String::new()) } else { changed }
}

#[cfg(test)]
mod tests;
