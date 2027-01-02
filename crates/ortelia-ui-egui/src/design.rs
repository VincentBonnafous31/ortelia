//! The window of design: a second native window (`child_window`). Its content is the application
//! of design that the presentation holds while the design mode is on, drawn by the same function
//! as the main window, in its own scope (`scope`): its views and icons do not share their
//! identifiers with those of the application. Its intents are wrapped in `Intent::Design` before
//! being dispatched to the main state, which hands them over.

use egui::{ViewportCommand, ViewportId};
use ortelia_presentation::{AppState, Intent};

use crate::child_window::{ChildWindow, Follow};
use crate::draw_main_window;
use crate::layout::LayoutTiles;
use crate::scope::{self, Scope};

/// The identifier of the viewport of the window of design.
fn viewport_id() -> ViewportId {
    ViewportId::from_hash_of("ortelia design window")
}

/// Shows the window of design if the presentation is in design mode, and dispatches its intents
/// to `state`; forgets it once the design mode is left (egui closes a viewport not shown).
pub(crate) fn show(
    ctx: &egui::Context,
    frame: &eframe::Frame,
    state: &mut AppState,
    window: &mut Option<ChildWindow>,
) {
    let (Some(design), Some(geometry), Some(reported)) = (
        state.design(),
        state.design_window(),
        state.reported_design_window(),
    ) else {
        *window = None;
        return;
    };
    let window = window.get_or_insert_with(|| {
        let layout = LayoutTiles::of(design, Scope::Design);
        let follow = Follow::Always;
        ChildWindow::new(ctx, frame, viewport_id(), geometry, layout, 0, follow)
    });
    // A question asked from the main window.
    window.follow_fronts(ctx, state.design_questions());
    let title = state.design_title().unwrap_or_default();
    let waits = state.design_waits();
    let shown = window.show(ctx, &title, reported, |ui, layout| {
        scope::set(ui.ctx(), Scope::Design);
        if waits {
            ui.disable();
        }
        let intents = draw_main_window(ui, design, layout);
        scope::set(ui.ctx(), Scope::Main);
        intents
    });
    let wrapped = shown.intents.into_iter();
    let mut intents: Vec<Intent> = wrapped.map(|i| Intent::Design(Box::new(i))).collect();
    if shown.close_asked {
        // After its question if the models were modified.
        intents.push(Intent::CloseDesign);
    }
    let asked = state.dialog().is_some();
    let geometry = shown.geometry.map(Intent::DesignWindowChanged);
    for intent in intents.into_iter().chain(geometry) {
        state.dispatch(intent);
    }
    // The models answered, the main window asks for its data: it may be behind this one.
    if !asked && state.dialog().is_some() {
        ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
        ctx.send_viewport_cmd(ViewportCommand::Focus);
    }
}
