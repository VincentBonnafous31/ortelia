//! The body of a window of an application: what it shows between its bars. Its content, drawn by
//! the tiles of `layout`; without content, nothing, but in design mode the button that adds the
//! first view. Over them, in design mode, what the drag of a content shows (`content_drag`).

use egui::{Id, Pos2, Rect, Stroke, StrokeKind, Ui};
use ortelia_presentation::{AppState, DropTarget, Intent, LayoutNode};

use crate::content_drag::{self, Held};
use crate::layout::{LayoutTiles, main_layout};
use crate::scope::{self, Scope};
use crate::{actions, drag};

/// What the interface keeps of the body of a window from one frame to the next.
pub(crate) struct WindowBody {
    /// The identifier of the window; `None` for the main one.
    window: Option<String>,
    /// The tiles of its content; `None` without content.
    tiles: Option<LayoutTiles>,
    /// Where it was drawn.
    place: Rect,
    /// The content held by the pointer, if it is one of this window.
    pub(crate) held: Option<Held>,
    /// The content held would go somewhere if it was dropped now.
    pub(crate) has_place: bool,
    /// Where the content held, of this window or of another, would go in this one.
    pub(crate) mark: Option<Rect>,
}

impl WindowBody {
    /// The body of the main window of `state`, drawn in the scope `scope`.
    pub(crate) fn of(state: &AppState, scope: Scope) -> WindowBody {
        let id = Id::unique((scope, "ortelia-layout"));
        WindowBody::new(None, main_layout(state), id)
    }

    /// The body of the window `window`, `None` for the main one, whose content is `content`, its
    /// tiles drawn under the identifier `id`.
    pub(crate) fn new(window: Option<&str>, content: Option<&LayoutNode>, id: Id) -> WindowBody {
        WindowBody {
            window: window.map(str::to_owned),
            tiles: content.map(|content| LayoutTiles::new(content, id)),
            place: Rect::NOTHING,
            held: None,
            has_place: false,
            mark: None,
        }
    }

    pub(crate) fn place(&self) -> Rect {
        self.place
    }

    /// Draws this body, of a window of `state` whose content is `content`, from which it was built.
    pub(crate) fn draw(
        &mut self,
        ui: &mut Ui,
        state: &AppState,
        content: Option<&LayoutNode>,
    ) -> Vec<Intent> {
        // Without margin: the tiles reach the edges of the window, each view has its own.
        let frame = egui::Frame::central_panel(ui.style()).inner_margin(0);
        let panel = egui::CentralPanel::default().frame(frame);
        (panel.show(ui, |ui| {
            self.place = ui.available_rect_before_wrap();
            let intents = match (&mut self.tiles, content) {
                (Some(tiles), Some(content)) => tiles.draw(ui, state, content),
                _ => draw_no_content(ui, state, self.window.as_deref()),
            };
            // Never in the window of design, whose views may have the same identifiers.
            if state.arranges() {
                self.draw_drag(ui);
            }
            intents
        }))
        .inner
    }

    /// Notes what the pointer holds of this window, and draws over the views what the drag shows.
    fn draw_drag(&mut self, ui: &Ui) {
        self.held = (self.tiles.as_ref())
            .and_then(|tiles| content_drag::held(ui, |content| tiles.holds(content)));
        if let Some(held) = &self.held
            && !held.released
        {
            drag::show_cursor(ui, self.has_place);
            // What is held is dimmed: it stays there until the drop.
            if let Some(rect) = (self.tiles.as_ref()).and_then(|t| t.rect_of(&held.content)) {
                ui.painter().rect_filled(rect, 0.0, drag::dim_color(ui));
            }
        }
        if let Some(mark) = self.mark {
            let color = ui.visuals().selection.bg_fill;
            (ui.painter()).rect_filled(mark, 0.0, color.gamma_multiply(0.5));
            let stroke = Stroke::new(2.0, color);
            (ui.painter()).rect_stroke(mark, 0.0, stroke, StrokeKind::Inside);
        }
    }

    /// What is at the point `at` of this body.
    pub(crate) fn target_at(&self, at: Pos2) -> Option<DropTarget<'_>> {
        if !self.place.contains(at) {
            return None;
        }
        match &self.tiles {
            Some(tiles) => tiles.target_at(at),
            None => Some(DropTarget::Window(self.window.as_deref())),
        }
    }
}

/// Draws the window `window` without content: nothing, but in design mode the button that adds its
/// first view, and its context menu.
fn draw_no_content(ui: &mut Ui, state: &AppState, window: Option<&str>) -> Vec<Intent> {
    let mut intents = Vec::new();
    let container = actions::container(ui, scope::id(ui.ctx(), ("no content", window)));
    if let Some(button) = state.first_view_button(window) {
        // Placed by hand: a centered layout would stretch the button.
        let size = egui::vec2(200.0, 32.0);
        let place = Rect::from_center_size(ui.max_rect().center(), size);
        ui.add_enabled_ui(button.enabled, |ui| {
            if ui.put(place, egui::Button::new(button.text)).clicked() {
                intents.push(button.intent);
            }
        });
    }
    actions::container_menu(&container, || state.window_menu(window), &mut intents);
    intents
}
