//! What the widgets drawn as rows (the table, the tree) have in common: the focus of the keyboard,
//! the arrows it keeps for itself, and the scrolling to the current row.
//!
//! A widget calls [`scroll_target`] and [`read_arrows`] before its `TableBuilder` borrows the
//! `Ui`, and [`register_focus`] after it, once its rows are drawn.

use egui::{EventFilter, Id, Key, Sense};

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
/// another widget does not move it, and does not scroll, except in a tree that follows the
/// selection, whose counter it advances. `cursor_row` is called only then: it searches the rows.
pub(crate) fn scroll_target(
    ui: &egui::Ui,
    id: Id,
    cursor_moves: u64,
    cursor_row: impl FnOnce() -> Option<usize>,
) -> Option<usize> {
    counter_changed(ui, id, cursor_moves, false)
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
