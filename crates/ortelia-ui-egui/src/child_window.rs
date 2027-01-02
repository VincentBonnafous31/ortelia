//! A native window beside the main one: that of design (`design`), or one that `app.json` declares
//! (`windows`). Drawn by `show_viewport_immediate` after the main window: drawing one window
//! draws them all.
//!
//! In the tests, egui_kittest cannot open a native window: egui draws it as an `egui::Window`
//! inside the main one.

use egui::{Pos2, Rect, Ui, Vec2, ViewportBuilder, ViewportClass, ViewportCommand, ViewportId};
use ortelia_presentation::{Intent, WindowGeometry};

use crate::layout::LayoutTiles;
use crate::{has_own_size, is_user_action, same_place};

/// What the interface keeps of such a window while it is open.
pub(crate) struct ChildWindow {
    id: ViewportId,
    /// The tiles of its layout; `None`: nothing to draw.
    pub(crate) layout: Option<LayoutTiles>,
    /// The size and position given at the opening, in points of egui: the builder of the
    /// viewport stays the same afterwards, so that egui never moves or resizes a window the
    /// user moved.
    size: Vec2,
    position: Option<Pos2>,
    /// The last demand for which it was brought to the front.
    fronts: u64,
    /// When its size and position are signalled.
    follow: Follow,
}

/// When the size and the position of a window are signalled.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Follow {
    Always,
    /// Once the user acted in the window, or moved it from the position given here, the first one
    /// seen: before, the system may not have applied the size asked yet.
    FromFirstAction(Option<Pos2>),
}

/// What one frame of the window gives.
pub(crate) struct Shown {
    pub(crate) intents: Vec<Intent>,
    /// The system asked to close it: cancelled, the presentation decides.
    pub(crate) close_asked: bool,
    /// Its new size or position.
    pub(crate) geometry: Option<WindowGeometry>,
}

impl ChildWindow {
    /// The window `id`, which opens at the place `at` and draws the tiles `layout`. The demands up
    /// to `fronts` were met.
    pub(crate) fn new(
        ctx: &egui::Context,
        frame: &eframe::Frame,
        id: ViewportId,
        at: WindowGeometry,
        layout: Option<LayoutTiles>,
        fronts: u64,
        follow: Follow,
    ) -> ChildWindow {
        // The geometry is kept for a zoom of 1, and egui multiplies that of a builder by the
        // zoom (Ctrl+plus).
        let zoom = ctx.zoom_factor();
        ChildWindow {
            id,
            layout,
            size: egui::vec2(at.width, at.height) / zoom,
            position: at
                .position
                .filter(|&(x, y)| on_a_monitor(Pos2::new(x, y), at.width, &monitors(frame)))
                .map(|(x, y)| Pos2::new(x, y) / zoom),
            fronts,
            follow,
        }
    }

    /// Brings it to the front if `fronts` tells a new demand: it may be behind another window, or
    /// minimized.
    pub(crate) fn follow_fronts(&mut self, ctx: &egui::Context, fronts: u64) {
        if self.fronts != fronts {
            self.fronts = fronts;
            ctx.send_viewport_cmd_to(self.id, ViewportCommand::Minimized(false));
            ctx.send_viewport_cmd_to(self.id, ViewportCommand::Focus);
        }
    }

    /// Shows the window, its content drawn by `draw`, which gives the intents of the user.
    /// `reported` is the last size and position signalled.
    pub(crate) fn show(
        &mut self,
        ctx: &egui::Context,
        title: &str,
        reported: WindowGeometry,
        mut draw: impl FnMut(&mut Ui, Option<&mut LayoutTiles>) -> Vec<Intent>,
    ) -> Shown {
        let mut builder = ViewportBuilder::default()
            .with_title(title)
            .with_inner_size(self.size);
        if let Some(position) = self.position {
            builder = builder.with_position(position);
        }
        let (id, layout, follow) = (self.id, &mut self.layout, &mut self.follow);
        ctx.show_viewport_immediate(id, builder, |ui, class| {
            // Drawn inside the main window (tests): the input and the geometry read are those of
            // the main window, never of this one.
            let native = class != ViewportClass::EmbeddedWindow;
            let close_asked = native && ui.ctx().input(|i| i.viewport().close_requested());
            if close_asked {
                // Not shown any more at the next frame if the presentation closes it: egui closes
                // a viewport not shown.
                ui.ctx().send_viewport_cmd(ViewportCommand::CancelClose);
            }
            // A salt of the `Ui`: the panels and the scroll areas of its views have other
            // identifiers than those of the other windows.
            let intents = ui.push_id(id, |ui| draw(ui, layout.as_mut())).inner;
            if !intents.is_empty() || close_asked {
                // The state changes after the drawing: the next frame shows it. Asked for this
                // window: eframe slows the frames of the main one while it is minimized.
                ui.ctx().request_repaint();
            }
            let geometry = native
                .then(|| new_geometry(ui.ctx(), reported, follow))
                .flatten();
            Shown {
                intents,
                close_asked,
                geometry,
            }
        })
    }
}

/// The rectangles of the monitors, each in points of its own scale, as the position of a window
/// is kept. None without native window (tests).
fn monitors(frame: &eframe::Frame) -> Vec<Rect> {
    let Some(window) = frame.winit_window() else {
        return Vec::new();
    };
    window
        .available_monitors()
        .map(|monitor| {
            let (position, size) = (monitor.position(), monitor.size());
            let scale = monitor.scale_factor() as f32;
            Rect::from_min_size(
                Pos2::new(position.x as f32, position.y as f32) / scale,
                egui::vec2(size.width as f32, size.height as f32) / scale,
            )
        })
        .collect()
}

/// `true` if a window of width `width` at `position` shows enough of its title bar on one of
/// `monitors` to be seen and moved: a monitor may have been unplugged since the position was
/// kept.
fn on_a_monitor(position: Pos2, width: f32, monitors: &[Rect]) -> bool {
    let title_bar = Rect::from_min_size(position, egui::vec2(width, 30.0));
    monitors.iter().any(|monitor| {
        let seen = monitor.intersect(title_bar);
        seen.width() >= 100.0 && seen.height() >= 10.0
    })
}

/// The size and position of the window being drawn, if they differ from `reported` by more than
/// [`SIZE_TOLERANCE`] and are to be signalled (`follow`). Not while it is maximized, in full
/// screen or minimized.
fn new_geometry(
    ctx: &egui::Context,
    reported: WindowGeometry,
    follow: &mut Follow,
) -> Option<WindowGeometry> {
    // For a zoom of 1, as the size of the main window.
    let zoom = ctx.zoom_factor();
    let size = ctx.viewport_rect().size() * zoom;
    ctx.input(|input| {
        let viewport = input.viewport();
        // Never given under Wayland.
        let position = viewport.outer_rect.map(|rect| rect.min * zoom);
        if let Follow::FromFirstAction(first) = *follow {
            let first = first.or(position);
            let moved = first.zip(position).is_some_and(|(a, b)| !same_place(a, b));
            if !moved && !input.events.iter().any(is_user_action) {
                *follow = Follow::FromFirstAction(first);
                return None;
            }
            *follow = Follow::Always;
        }
        if !has_own_size(size, viewport) {
            return None;
        }
        let same = same_place(size.to_pos2(), Pos2::new(reported.width, reported.height))
            && match (position, reported.position) {
                (Some(position), Some((x, y))) => same_place(position, Pos2::new(x, y)),
                (None, _) => true,
                (Some(_), None) => false,
            };
        (!same).then_some(WindowGeometry {
            width: size.x,
            height: size.y,
            position: position.map(|at| (at.x, at.y)),
        })
    })
}

#[cfg(test)]
mod tests;
