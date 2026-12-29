//! What the widgets drawn as rows (the table, the tree) have in common: the focus of the keyboard,
//! the arrows it keeps for itself, the scrolling to the current row, the filter bar and the
//! headers.
//!
//! A widget calls [`scroll_target`] and [`read_arrows`] before its `TableBuilder` borrows the
//! `Ui`, and [`register_focus`] after it, once its rows are drawn.

use egui::{Align, Align2, EventFilter, Id, Key, Layout, Role, Sense, WidgetInfo};
use ortelia_presentation::UiTexts;

/// The width of the filter field, and its smallest width after the buttons (below it, the field
/// goes to the next line); the room kept on its right for the clear button and the counter.
const FILTER_WIDTH: f32 = 240.0;
const FILTER_MIN_WIDTH: f32 = 120.0;
const FILTER_RESERVE: f32 = 90.0;
/// The room kept for the clear button alone, on the right of a filter without counter.
const CLEAR_RESERVE: f32 = 32.0;

/// The height of the headers of a table, in points.
pub(crate) const HEADER_HEIGHT: f32 = 24.0;
/// A change of the width of a column below this is a rounding of egui, not a resize.
pub(crate) const WIDTH_TOLERANCE: f32 = 0.5;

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
/// another widget does not scroll, except in a tree that follows the selection and in a view that
/// its tab stack shows for it, whose counter advances. `cursor_row` is called only then: it searches the rows.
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

/// `true` if the counter `counter` of the widget `id` changed since the previous frame; the
/// first time it is seen, `first`.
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

/// Draws the filter of a table after its buttons, on the same line if there is room, then the
/// counter of its rows on the right; gives the new text if the user changed it. `ui` wraps.
pub(crate) fn draw_filter_bar(
    ui: &mut egui::Ui,
    filter: &str,
    counter: String,
    texts: &UiTexts,
) -> Option<String> {
    if ui.available_width() < FILTER_MIN_WIDTH + FILTER_RESERVE {
        ui.end_row();
    }
    // Narrower after the buttons, so that the counter stays on the line.
    let width = (ui.available_width() - FILTER_RESERVE).clamp(FILTER_MIN_WIDTH, FILTER_WIDTH);
    let changed = draw_filter(ui, filter, width, texts, false);
    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
        ui.label(counter);
    });
    changed
}

/// Draws a filter alone at the end of a band, as wide as its room allows: gives the new text if the
/// user changed it.
pub(crate) fn draw_band_filter(ui: &mut egui::Ui, filter: &str, texts: &UiTexts) -> Option<String> {
    let room = ui.available_width() - CLEAR_RESERVE;
    draw_filter(ui, filter, room.clamp(0.0, FILTER_WIDTH), texts, false)
}

/// Draws the header of a column in the place of `response`: its label, then the indicator of its
/// sort on the right, both `margin` away from the edges.
pub(crate) fn draw_header(
    ui: &egui::Ui,
    response: &egui::Response,
    margin: f32,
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
    let left = rect.left_center() + egui::vec2(margin, 0.0);
    painter.text(left, Align2::LEFT_CENTER, label, font.clone(), color);
    if let Some(indicator) = indicator {
        let right = rect.right_center() - egui::vec2(margin, 0.0);
        painter.text(right, Align2::RIGHT_CENTER, indicator, font, color);
    }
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
