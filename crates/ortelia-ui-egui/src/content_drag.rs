//! The drag of a content in design mode, a view by its band or a tab by its title, to another place
//! of its window or to another window of the application.
//!
//! The window where the button was pressed keeps receiving the pointer, even out of its edges,
//! until the release: it notes it while it is drawn. Once all the windows are drawn,
//! [`ContentDrag`] finds the one that the pointer is over, and asks the presentation for the place
//! there: the mark is drawn at the next frame, the intent given at the release. Under Wayland,
//! which does not tell where the windows are, a content stays in its window.
//!
//! The windows are found in pixels of the screen: egui gives the place of each in points, which
//! depend on the scale of its monitor.

use egui::{Context, DragAndDrop, PointerButton, Pos2, Rect, Ui, ViewportId};
use ortelia_presentation::{AppState, Area, Intent};

use crate::body::WindowBody;
use crate::drag;
use crate::windows::Windows;

/// A content held by the pointer, by its identifier, kept by egui until the button is released or
/// Escape pressed. Never dropped by egui_tiles, which would change its own tree.
struct HeldContent(String);

/// The content held, seen from its window in a frame.
pub(crate) struct Held {
    pub(crate) content: String,
    /// The pointer, in points of its window; it may be out of it.
    at: Option<Pos2>,
    /// The button is released in this frame.
    pub(crate) released: bool,
}

/// Holds the content `id` from the start of a drag of `grip`, its band or its title.
pub(crate) fn hold_from(grip: &egui::Response, id: &str) {
    if grip.drag_started_by(PointerButton::Primary) {
        DragAndDrop::set_payload(&grip.ctx, HeldContent(id.to_owned()));
    }
}

/// The content held, if it is one of the window being drawn, which `is_here` tells. Only this
/// window knows if the button is still down: for any other it is up.
pub(crate) fn held(ui: &Ui, is_here: impl FnOnce(&str) -> bool) -> Option<Held> {
    let held = DragAndDrop::payload::<HeldContent>(ui.ctx())?;
    if !is_here(&held.0) {
        return None;
    }
    let (at, released) = drag::held_pointer(ui)?;
    Some(Held {
        content: held.0.clone(),
        at,
        released,
    })
}

/// A window of the application where a content can be dropped.
pub(crate) struct DropWindow<'a> {
    pub(crate) viewport: ViewportId,
    pub(crate) body: &'a mut WindowBody,
}

/// What the drags keep from one frame to the next.
#[derive(Default)]
pub(crate) struct ContentDrag {
    /// The windows, the last one that had the focus first: the best that is known of which one is
    /// over the others.
    by_focus: Vec<ViewportId>,
}

impl ContentDrag {
    /// After all the windows are drawn, the main one, of body `main`, and the others: marks where
    /// the content held would go, and gives its intent if it is dropped. The window `design` hides
    /// those that it is over.
    pub(crate) fn follow(
        &mut self,
        ctx: &Context,
        state: &AppState,
        main: &mut WindowBody,
        windows: &mut Windows,
        design: Option<ViewportId>,
    ) -> Option<Intent> {
        let main = DropWindow {
            viewport: ViewportId::ROOT,
            body: main,
        };
        let mut windows: Vec<_> = std::iter::once(main)
            .chain(windows.drop_windows())
            .collect();
        self.follow_focus(ctx, windows.iter().map(|w| w.viewport).chain(design));
        let held = (windows.iter_mut()).find_map(|w| Some((w.viewport, w.body.held.take()?)));
        if held.is_none() && DragAndDrop::has_payload_of_type::<HeldContent>(ctx) {
            // No window shows it any more.
            DragAndDrop::clear_payload(ctx);
        }
        let place = held.as_ref().and_then(|(from, held)| {
            let at = held.at?;
            let (rank, at) = if ctx.embed_viewports() {
                // Drawn inside the main window, the first one, which is under them (tests).
                let over = |w: &DropWindow<'_>| w.body.place().contains(at);
                (windows.iter().rposition(over)?, at)
            } else {
                let (viewport, at) = self.window_at(ctx, *from, at)?;
                // None for the window of design.
                let rank = windows.iter().position(|w| w.viewport == viewport)?;
                (rank, at)
            };
            let body = &windows[rank].body;
            let target = body.target_at(at)?;
            let area = area_of(body.place());
            let (mark, intent) = state.drop_content(&held.content, target, (at.x, at.y), area)?;
            Some((rank, rect_of(mark), intent))
        });
        let is_released = held.as_ref().is_some_and(|(_, held)| held.released);
        let (mark, dropped) = match place {
            Some((_, _, intent)) if is_released => (None, Some(intent)),
            Some((rank, rect, _)) => (Some((rank, rect)), None),
            None => (None, None),
        };
        let mut changed = dropped.is_some();
        for (rank, window) in windows.iter_mut().enumerate() {
            let here = mark.and_then(|(marked, rect)| (marked == rank).then_some(rect));
            changed |= window.body.mark != here || window.body.has_place != mark.is_some();
            window.body.mark = here;
            window.body.has_place = mark.is_some();
        }
        if changed {
            ctx.request_repaint();
        }
        dropped
    }

    /// Brings to the front of the order the one of `viewports`, all the windows, that has the
    /// focus.
    fn follow_focus(&mut self, ctx: &Context, viewports: impl Iterator<Item = ViewportId>) {
        let viewports: Vec<ViewportId> = viewports.collect();
        self.by_focus.retain(|known| viewports.contains(known));
        for viewport in viewports {
            if !self.by_focus.contains(&viewport) {
                self.by_focus.push(viewport);
            }
        }
        // The others keep their order.
        (self.by_focus).sort_by_key(|&viewport| !ctx.input_for(viewport, |i| i.focused));
    }

    /// The window that the point `at` of the window `from`, which has the pointer, is over, and
    /// this point in it. `None` over the title bar or the border of a window: they hide what is
    /// behind.
    fn window_at(&self, ctx: &Context, from: ViewportId, at: Pos2) -> Option<(ViewportId, Pos2)> {
        if ctx.input_for(from, |i| i.viewport_rect()).contains(at) {
            return Some((from, at));
        }
        let source = Frame::of(ctx, from)?;
        let on_screen = source.to_screen(at);
        if source.outer.contains(on_screen) {
            return None;
        }
        let others = self.by_focus.iter().filter(|&&other| other != from);
        others
            .filter_map(|&other| Some((other, Frame::of(ctx, other)?)))
            .find(|(_, frame)| frame.outer.contains(on_screen))
            .filter(|(_, frame)| frame.inside.contains(on_screen))
            .map(|(other, frame)| (other, frame.point_at(on_screen)))
    }
}

/// The place of a native window on the screen, in pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Frame {
    inside: Rect,
    /// With its title bar and its borders.
    outer: Rect,
    /// The pixels of one of its points.
    scale: f32,
}

impl Frame {
    /// `None` while the window is minimized, and if the system does not tell where it is.
    fn of(ctx: &Context, viewport: ViewportId) -> Option<Frame> {
        ctx.input_for(viewport, |i| {
            let scale = i.pixels_per_point();
            let info = i.viewport();
            let inside = info.inner_rect.filter(|_| info.minimized != Some(true))?;
            Some(Frame {
                inside: inside * scale,
                outer: info.outer_rect.unwrap_or(inside) * scale,
                scale,
            })
        })
    }

    fn to_screen(self, at: Pos2) -> Pos2 {
        self.inside.min + at.to_vec2() * self.scale
    }

    /// The point of this window at the point `at` of the screen.
    fn point_at(self, at: Pos2) -> Pos2 {
        ((at - self.inside.min) / self.scale).to_pos2()
    }
}

pub(crate) fn area_of(rect: Rect) -> Area {
    Area {
        left: rect.left(),
        top: rect.top(),
        right: rect.right(),
        bottom: rect.bottom(),
    }
}

fn rect_of(area: Area) -> Rect {
    Rect::from_min_max(
        egui::pos2(area.left, area.top),
        egui::pos2(area.right, area.bottom),
    )
}

#[cfg(test)]
mod tests;
