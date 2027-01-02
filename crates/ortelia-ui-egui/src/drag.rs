//! What the drags of Ortelia share: the nodes of a content in a tree (module `form::tree`), the
//! contents of the windows (module `content_drag`) and the edge of a list (module `form::split`).
//! Each finds its places and draws their mark.

use egui::{Color32, CursorIcon, DragAndDrop, Pos2, Sense, Ui};

/// A click or a drag, without the focus of the keyboard: a drag starts beyond a small distance.
pub(crate) const GRAB: Sense = Sense::CLICK.union(Sense::DRAG);

/// While something is held: the position of the pointer, and `true` in the frame where the
/// button is released. Forgets what is held once the button is up; `None` if the release was
/// lost: a later one must not drop it. To call in the window of what is held only: in any other,
/// the button is up.
pub(crate) fn held_pointer(ui: &Ui) -> Option<(Option<Pos2>, bool)> {
    let (pointer, down, released) = ui.input(|i| {
        let released = i.pointer.primary_released();
        // The pointer may leave the window in the frame of the release.
        let at = if released {
            i.pointer.interact_pos()
        } else {
            i.pointer.latest_pos()
        };
        (at, i.pointer.primary_down(), released)
    });
    if !down {
        DragAndDrop::clear_payload(ui.ctx());
    }
    (down || released).then_some((pointer, released))
}

/// The cursor over a place where what is held can go, or not.
pub(crate) fn show_cursor(ui: &Ui, has_place: bool) {
    ui.ctx().set_cursor_icon(if has_place {
        CursorIcon::Grabbing
    } else {
        CursorIcon::NotAllowed
    });
}

/// Drawn over what is held, which stays there until the drop.
pub(crate) fn dim_color(ui: &Ui) -> Color32 {
    ui.visuals().panel_fill.gamma_multiply(0.6)
}
