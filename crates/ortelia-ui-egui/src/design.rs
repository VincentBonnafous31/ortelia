//! The window of design: a second native window, drawn by `show_viewport_immediate` after the
//! main window (`docs/essais/fenetres.md`). Its content is the application of design that the
//! presentation holds while the design mode is on, drawn by the same function as the main
//! window, in its own scope (`scope`): its views and icons do not share their identifiers with
//! those of the application. Its intents are wrapped in `Intent::Design` before being
//! dispatched to the main state, which hands them over.
//!
//! In the tests, egui_kittest cannot open a native window: egui draws it as an `egui::Window`
//! inside the main one.

use egui::{Pos2, Rect, Vec2, ViewportBuilder, ViewportClass, ViewportCommand, ViewportId, vec2};
use ortelia_presentation::{AppState, DesignWindow as Geometry, Intent};

use crate::layout::LayoutTiles;
use crate::scope::{self, Scope};
use crate::{SIZE_TOLERANCE, draw_main_window, has_own_size};

/// The identifier of the viewport of the window of design.
fn viewport_id() -> ViewportId {
    ViewportId::from_hash_of("ortelia design window")
}

/// What the interface keeps of the window of design while it is open.
pub(crate) struct DesignWindow {
    /// The tiles of the layout of the application of design.
    layout: Option<LayoutTiles>,
    /// The size and position given at the opening, in points of egui: the builder of the
    /// viewport stays the same afterwards, so that egui never moves or resizes a window the
    /// user moved.
    size: Vec2,
    position: Option<Pos2>,
    /// The last question of the window for which it was brought to the front.
    questions: u64,
}

impl DesignWindow {
    fn new(ctx: &egui::Context, frame: &eframe::Frame, design: &AppState, at: Geometry) -> Self {
        // The geometry is kept for a zoom of 1, and egui multiplies that of a builder by the
        // zoom (Ctrl+plus).
        let zoom = ctx.zoom_factor();
        DesignWindow {
            layout: LayoutTiles::of(design, Scope::Design),
            size: vec2(at.width, at.height) / zoom,
            position: at
                .position
                .filter(|&(x, y)| on_a_monitor(Pos2::new(x, y), at.width, &monitors(frame)))
                .map(|(x, y)| Pos2::new(x, y) / zoom),
            questions: 0,
        }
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
                vec2(size.width as f32, size.height as f32) / scale,
            )
        })
        .collect()
}

/// `true` if a window of width `width` at `position` shows enough of its title bar on one of
/// `monitors` to be seen and moved: a monitor may have been unplugged since the position was
/// kept.
fn on_a_monitor(position: Pos2, width: f32, monitors: &[Rect]) -> bool {
    let title_bar = Rect::from_min_size(position, vec2(width, 30.0));
    monitors.iter().any(|monitor| {
        let seen = monitor.intersect(title_bar);
        seen.width() >= 100.0 && seen.height() >= 10.0
    })
}

/// Shows the window of design if the presentation is in design mode, and dispatches its intents
/// to `state`; forgets it once the design mode is left (egui closes a viewport not shown).
pub(crate) fn show(
    ctx: &egui::Context,
    frame: &eframe::Frame,
    state: &mut AppState,
    window: &mut Option<DesignWindow>,
) {
    let (Some(design), Some(geometry)) = (state.design(), state.design_window()) else {
        *window = None;
        return;
    };
    let window = window.get_or_insert_with(|| DesignWindow::new(ctx, frame, design, geometry));
    // A question asked from the main window: this one may be behind it, or minimized.
    if window.questions != state.design_questions() {
        window.questions = state.design_questions();
        ctx.send_viewport_cmd_to(viewport_id(), ViewportCommand::Minimized(false));
        ctx.send_viewport_cmd_to(viewport_id(), ViewportCommand::Focus);
    }
    let title = state.design_title().unwrap_or_default();
    let mut builder = ViewportBuilder::default()
        .with_title(title)
        .with_inner_size(window.size);
    if let Some(position) = window.position {
        builder = builder.with_position(position);
    }
    let reported = state.reported_design_window();
    let waits = state.design_waits();
    let layout = &mut window.layout;
    let (intents, geometry) = ctx.show_viewport_immediate(viewport_id(), builder, |ui, class| {
        scope::set(ui.ctx(), Scope::Design);
        let mut intents = Vec::new();
        // Drawn inside the main window (tests): the input and the geometry read are those of
        // the main window, never of this one.
        let native = class != ViewportClass::EmbeddedWindow;
        // The cross of the window: the presentation decides, after its question if the models
        // were modified. Without design mode in the next frame, the window is no longer shown.
        if native && ui.ctx().input(|i| i.viewport().close_requested()) {
            ui.ctx().send_viewport_cmd(ViewportCommand::CancelClose);
            intents.push(Intent::CloseDesign);
        }
        // A salt of the `Ui`: the panels and the scroll areas of the views of the application
        // of design have other identifiers than those of the main window.
        ui.push_id("ortelia design", |ui| {
            if waits {
                ui.disable();
            }
            intents.extend(
                draw_main_window(ui, design, layout.as_mut())
                    .into_iter()
                    .map(|intent| Intent::Design(Box::new(intent))),
            );
        });
        let geometry = native
            .then(|| geometry_intent(ui.ctx(), reported))
            .flatten();
        scope::set(ui.ctx(), Scope::Main);
        (intents, geometry)
    });
    if !intents.is_empty() {
        ctx.request_repaint();
    }
    let asked = state.dialog().is_some();
    // The geometry changes nothing to draw: no repaint for it.
    for intent in intents.into_iter().chain(geometry) {
        state.dispatch(intent);
    }
    // The models answered, the main window asks for its data: it may be behind this one.
    if !asked && state.dialog().is_some() {
        ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
        ctx.send_viewport_cmd(ViewportCommand::Focus);
    }
}

/// The intent of a new size or position of the window of design, if it differs from `reported`
/// by more than [`SIZE_TOLERANCE`]. Not while it is maximized, in full screen or minimized, nor
/// in a test, where the window is drawn inside the main one.
fn geometry_intent(ctx: &egui::Context, reported: Option<Geometry>) -> Option<Intent> {
    // For a zoom of 1, as the size of the main window.
    let zoom = ctx.zoom_factor();
    let size = ctx.viewport_rect().size() * zoom;
    ctx.input(|input| {
        let viewport = input.viewport();
        if !has_own_size(size, viewport) {
            return None;
        }
        // Never given under Wayland.
        let position = viewport
            .outer_rect
            .map(|rect| (rect.min.x * zoom, rect.min.y * zoom));
        let near = |a: f32, b: f32| (a - b).abs() < SIZE_TOLERANCE;
        let same = reported.is_some_and(|r| {
            near(size.x, r.width)
                && near(size.y, r.height)
                && match (position, r.position) {
                    (Some((x, y)), Some((rx, ry))) => near(x, rx) && near(y, ry),
                    (None, _) => true,
                    (Some(_), None) => false,
                }
        });
        (!same).then_some(Intent::DesignWindowChanged {
            width: size.x,
            height: size.y,
            position,
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A position kept on a monitor unplugged since is not used: the window would not be seen.
    #[test]
    fn position_on_a_monitor() {
        let main = Rect::from_min_size(Pos2::ZERO, vec2(1920.0, 1080.0));
        let left = Rect::from_min_size(Pos2::new(-1280.0, 0.0), vec2(1280.0, 1024.0));
        let on_the_left = Pos2::new(-1000.0, 100.0);
        assert!(on_a_monitor(on_the_left, 800.0, &[main, left]));
        assert!(!on_a_monitor(on_the_left, 800.0, &[main]));
        assert!(on_a_monitor(Pos2::new(-8.0, 0.0), 800.0, &[main]));
        assert!(!on_a_monitor(Pos2::new(1900.0, 100.0), 800.0, &[main]));
        assert!(!on_a_monitor(Pos2::ZERO, 800.0, &[]));
    }
}
