//! The windows of the application beside the main one, declared by `windows` in `app.json`: which
//! are open, their titles, their places on the screen, and the window of the last gesture, where a
//! dialog opens.
//!
//! Their trees belong to the same [`WindowLayout`](crate::layout::WindowLayout) as that of the
//! main window: a view does not know in which window it is, and the channels join them all. A
//! closed window is like a hidden tab: its views stay alive, and compute their rows once it opens.

use ortelia_config::{CheckedApp, CheckedSecondaryWindow, Labels};
use ortelia_model::metamodel::Model;
use ortelia_model::store::Store;

use crate::labels::LabelLookup;
use crate::layout::{LayoutNode, WindowLayout};
use crate::session::{GeometrySession, SecondaryWindowSession};
use crate::state::{bounded_window_size, declared_size};
use crate::{AppState, Intent};

/// The size of a window other than the main one, in points, and its position on the screen when
/// known: kept in the session state, and given to the window at its opening.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WindowGeometry {
    pub width: f32,
    pub height: f32,
    pub position: Option<(f32, f32)>,
}

impl WindowGeometry {
    /// That of the session state, [checked](Self::checked): `None` if it has no size.
    pub(crate) fn restored(saved: &GeometrySession) -> Option<WindowGeometry> {
        let geometry = WindowGeometry {
            width: saved.width?,
            height: saved.height?,
            position: saved.x.zip(saved.y),
        };
        geometry.checked()
    }

    /// `None` if the size is not one; the position is kept only if finite.
    pub(crate) fn checked(self) -> Option<WindowGeometry> {
        let is_size = |size: f32| size.is_finite() && size > 0.0;
        let position = (self.position).filter(|(x, y)| x.is_finite() && y.is_finite());
        (is_size(self.width) && is_size(self.height)).then_some(WindowGeometry { position, ..self })
    }

    /// Its size within the bounds of that of a window.
    pub(crate) fn bounded(self) -> WindowGeometry {
        WindowGeometry {
            width: bounded_window_size(self.width),
            height: bounded_window_size(self.height),
            ..self
        }
    }

    pub(crate) fn session(self) -> GeometrySession {
        GeometrySession {
            width: Some(self.width),
            height: Some(self.height),
            x: self.position.map(|(x, _)| x),
            y: self.position.map(|(_, y)| y),
        }
    }
}

/// A window of `windows`, open or not.
#[derive(Debug)]
pub(crate) struct SecondaryWindow {
    pub(crate) id: String,
    /// In the current language.
    title: String,
    /// `None`: an empty window.
    pub(crate) root: Option<LayoutNode>,
    is_open: bool,
    /// As the interface gave it last; before, that of the session state, or declared.
    geometry: WindowGeometry,
    /// How many times it was asked again while open.
    fronts: u64,
}

impl SecondaryWindow {
    /// The windows of `app`, each open or not as `app.json` declares.
    pub(crate) fn all(
        app: &CheckedApp,
        model: &Model,
        lookup: &mut LabelLookup<'_>,
        problem_labels: &Labels,
    ) -> Vec<SecondaryWindow> {
        (app.windows.iter())
            .map(|window| {
                let (width, height) = declared_size(window.width, window.height);
                let build =
                    |content| LayoutNode::build(app, content, model, lookup, problem_labels);
                SecondaryWindow {
                    id: window.id.clone(),
                    root: window.content.as_ref().map(build),
                    title: title_of(window, lookup),
                    is_open: window.open_at_start,
                    geometry: WindowGeometry {
                        width,
                        height,
                        position: None,
                    },
                    fronts: 0,
                }
            })
            .collect()
    }

    pub(crate) fn title(&self) -> &str {
        &self.title
    }

    pub(crate) fn size(&self) -> (f32, f32) {
        (self.geometry.width, self.geometry.height)
    }

    pub(crate) fn is_open(&self) -> bool {
        self.is_open
    }

    /// Opens it, or asks for it at the front if it is open.
    fn open(&mut self) {
        if self.is_open {
            self.fronts += 1;
        }
        self.is_open = true;
    }

    fn close(&mut self, store: &Store) {
        self.is_open = false;
        if let Some(root) = &mut self.root {
            root.hide(store);
        }
    }

    pub(crate) fn session(&self) -> SecondaryWindowSession {
        SecondaryWindowSession {
            id: self.id.clone(),
            open: Some(self.is_open),
            geometry: self.geometry.session(),
        }
    }

    /// Takes the state that `saved` gives; what it lacks stays.
    pub(crate) fn restore(&mut self, saved: &SecondaryWindowSession) {
        self.is_open = saved.open.unwrap_or(self.is_open);
        let geometry = WindowGeometry::restored(&saved.geometry).map(WindowGeometry::bounded);
        self.geometry = geometry.unwrap_or(self.geometry);
    }
}

/// The title of `window` in the language of `lookup`, or its identifier without one.
pub(crate) fn title_of(window: &CheckedSecondaryWindow, lookup: &mut LabelLookup<'_>) -> String {
    match &window.title {
        Some(key) => lookup.key(key),
        None => window.id.clone(),
    }
}

/// An open window of the application beside the main one, as the interface draws it.
#[derive(Debug)]
pub struct WindowRef<'a> {
    pub id: &'a str,
    pub title: &'a str,
    /// `None`: nothing to draw.
    pub content: Option<&'a LayoutNode>,
    /// That of its opening, then the last one given by [`Intent::SecondaryWindowChanged`]: the
    /// interface signals one that differs from it.
    pub geometry: WindowGeometry,
    /// A number that changes each time the window, already open, is asked again: the interface then
    /// brings it to the front.
    pub fronts: u64,
}

impl AppState {
    /// The windows open beside the main one, in the order of `app.json`.
    pub fn windows(&self) -> Vec<WindowRef<'_>> {
        let windows = (self.app.iter()).flat_map(|app| &app.layout.windows);
        windows
            .filter(|window| window.is_open)
            .map(|window| WindowRef {
                id: &window.id,
                title: &window.title,
                content: window.root.as_ref(),
                geometry: window.geometry,
                fronts: window.fronts,
            })
            .collect()
    }

    /// The window where the dialog shown is, by its identifier; `None` for the main one. That of
    /// the last gesture, while it is open.
    pub fn dialog_window(&self) -> Option<&str> {
        let acting = self.acting_window.as_deref()?;
        let windows = &self.app.as_ref()?.layout.windows;
        (windows.iter())
            .any(|window| window.is_open && window.id == acting)
            .then_some(acting)
    }

    /// `true` while `window`, `None` for the main one, waits for an answer given out of it: in the
    /// dialog of another window, or in that of the system, attached to the main window only.
    pub fn waits(&self, window: Option<&str>) -> bool {
        let apart = window.is_some() && self.file_request().is_some();
        self.dialog_shown() && (apart || self.dialog_window() != window)
    }

    /// Applies an intent that comes from the window `window`, `None` for the main one: see
    /// [`AppState::dispatch`]. A dialog that it opens is in that window.
    pub fn dispatch_from(&mut self, window: Option<&str>, intent: Intent) {
        if self.is_new_gesture(&intent) {
            self.acting_window = window.map(str::to_owned);
        }
        self.apply(intent);
    }

    /// `true` if a dialog that `intent` opens is in the window that it comes from. Not for what the
    /// system says of a window, nor for its late answer to a former gesture; nor while a dialog is
    /// shown, which stays where it is with those that follow it, unless the window is asked to
    /// close.
    fn is_new_gesture(&self, intent: &Intent) -> bool {
        match intent {
            Intent::WindowResized { .. }
            | Intent::DesignWindowChanged { .. }
            | Intent::SecondaryWindowChanged { .. }
            | Intent::FileChosen { .. }
            | Intent::OpenFailed { .. }
            | Intent::RefreshImages => false,
            Intent::RequestClose => true,
            _ => !self.dialog_shown(),
        }
    }

    /// Opens the window of index `window` in `windows`, or brings it to the front.
    pub(crate) fn open_window(&mut self, window: usize) {
        if let Some(app) = &mut self.app {
            app.layout.windows[window].open();
        }
    }

    /// Opens the window `id`, or brings it to the front.
    pub(crate) fn open_window_named(&mut self, id: &str) {
        let window = (self.app.as_mut()).and_then(|app| app.layout.window_mut(id));
        if let Some(window) = window {
            window.open();
        }
    }

    /// The close button of the window `id`: nothing while a dialog is shown, in any window.
    pub(crate) fn close_window(&mut self, id: &str) {
        if self.dialog_shown() {
            return;
        }
        if let Some(app) = &mut self.app
            && let Some(window) = app.layout.window_mut(id)
        {
            window.close(app.context.document().store());
        }
    }

    /// The window `id` changed size or place.
    pub(crate) fn window_changed(&mut self, id: &str, geometry: WindowGeometry) {
        let window = (self.app.as_mut()).and_then(|app| app.layout.window_mut(id));
        if let (Some(window), Some(geometry)) = (window, geometry.checked()) {
            window.geometry = geometry;
        }
    }
}

impl WindowLayout {
    pub(crate) fn window(&self, id: &str) -> Option<&SecondaryWindow> {
        self.windows.iter().find(|window| window.id == id)
    }

    fn window_mut(&mut self, id: &str) -> Option<&mut SecondaryWindow> {
        self.windows.iter_mut().find(|window| window.id == id)
    }

    /// Gives each window the title that `app`, whose windows they are, declares, in the language
    /// of `lookup`.
    pub(crate) fn relabel_windows(&mut self, app: &CheckedApp, lookup: &mut LabelLookup<'_>) {
        for (window, declared) in self.windows.iter_mut().zip(&app.windows) {
            window.title = title_of(declared, lookup);
        }
    }

    /// Gives each window what the session state does not keep of the same one of `old`, the layout
    /// before the application was built again. A window renamed stays as it was. If `opens_new`, a
    /// new one opens: it was just added in design mode, and no entry may open it yet.
    pub(crate) fn carry_windows(&mut self, old: &WindowLayout, opens_new: bool) {
        let ids: Vec<String> = self.windows.iter().map(|w| w.id.clone()).collect();
        for (rank, window) in self.windows.iter_mut().enumerate() {
            if let Some(same) = old.window(&window.id) {
                window.fronts = same.fronts;
                continue;
            }
            // That of the same rank, gone from a list as long: the same one, renamed.
            let replaced = (old.windows.get(rank))
                .filter(|gone| old.windows.len() == ids.len() && !ids.contains(&gone.id));
            match replaced {
                Some(renamed) => {
                    window.is_open = renamed.is_open;
                    window.geometry = renamed.geometry;
                    window.fronts = renamed.fronts;
                }
                None => window.is_open |= opens_new,
            }
        }
    }
}

#[cfg(test)]
mod tests;
