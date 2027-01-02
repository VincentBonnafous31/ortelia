//! The windows of the application beside the main one, which `app.json` declares: each in its
//! native window (`child_window`), with its content alone, drawn by the functions of the main
//! window. They show the same state, in the same scope: the identifiers of their views are
//! unique in the whole application.

use std::collections::HashMap;

use egui::ViewportId;
use ortelia_presentation::{AppState, Intent, WindowRef};

use crate::body::WindowBody;
use crate::child_window::{ChildWindow, Follow};
use crate::content_drag::DropWindow;
use crate::{draw_dialogs, window_intents};

/// The windows open, as drawn in the last frame, each by its identifier.
#[derive(Default)]
pub(crate) struct Windows {
    shown: HashMap<String, ChildWindow>,
}

impl Windows {
    /// Takes the contents of the windows of `state`, whose layout was built again.
    pub(crate) fn build_again(&mut self, state: &AppState) {
        for window in state.windows() {
            if let Some(child) = self.shown.get_mut(window.id) {
                child.body = body_of(&window);
            }
        }
    }

    /// Draws the windows open of `state`, and forgets the others. Gives their intents, each with
    /// the window it comes from, to dispatch once all the windows are drawn: they all read the same
    /// state.
    pub(crate) fn draw(
        &mut self,
        ctx: &egui::Context,
        frame: &eframe::Frame,
        state: &AppState,
    ) -> Vec<(String, Intent)> {
        let windows = state.windows();
        (self.shown).retain(|id, _| windows.iter().any(|window| window.id == id));
        let mut intents = Vec::new();
        for window in &windows {
            let id = window.id.to_owned();
            let child = self.shown.entry(id.clone()).or_insert_with(|| {
                let (viewport, body) = (viewport_id(window.id), body_of(window));
                let follow = Follow::FromFirstAction(None);
                let (at, fronts) = (window.geometry, window.fronts);
                ChildWindow::new(ctx, frame, viewport, at, body, fronts, follow)
            });
            child.follow_fronts(ctx, window.fronts);
            let shown = child.show(ctx, window.title, window.geometry, |ui, body| {
                draw_window(ui, state, window, body)
            });
            let mut given = shown.intents;
            // After what was typed in this frame.
            if shown.close_asked {
                given.push(Intent::CloseWindow { window: id.clone() });
            }
            given.extend(shown.geometry.map(|geometry| {
                let window = id.clone();
                Intent::SecondaryWindowChanged { window, geometry }
            }));
            intents.extend(given.into_iter().map(|intent| (id.clone(), intent)));
        }
        intents
    }

    /// The windows drawn, where a content can be dropped.
    pub(crate) fn drop_windows(&mut self) -> impl Iterator<Item = DropWindow<'_>> {
        self.shown.values_mut().map(|child| DropWindow {
            viewport: child.id,
            body: &mut child.body,
        })
    }
}

/// The identifier of the viewport of the window `id`.
fn viewport_id(id: &str) -> ViewportId {
    ViewportId::from_hash_of(("ortelia window", id))
}

fn body_of(window: &WindowRef<'_>) -> WindowBody {
    let id = egui::Id::unique(("ortelia-layout", window.id));
    WindowBody::new(Some(window.id), window.content, id)
}

/// Draws `window`, its body `body`, and the dialog if it is in this window.
fn draw_window(
    ui: &mut egui::Ui,
    state: &AppState,
    window: &WindowRef<'_>,
    body: &mut WindowBody,
) -> Vec<Intent> {
    if state.waits(Some(window.id)) {
        ui.disable();
    }
    let mut intents = window_intents(ui.ctx(), state, window.content);
    intents.extend(body.draw(ui, state, window.content));
    if state.dialog_window() == Some(window.id) {
        intents.extend(draw_dialogs(ui.ctx(), state));
    }
    intents
}

#[cfg(test)]
pub(crate) mod tests;
