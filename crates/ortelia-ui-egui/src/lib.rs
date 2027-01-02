//! Layer 4: the egui user interface. It only draws the view-models of `ortelia-presentation`
//! and turns clicks and keys into intents. No display logic lives here.
//!
//! Each frame: the presentation prepares its indexes, the window is drawn from the state (read
//! only), and the intents gathered while drawing are dispatched to the state afterwards.

mod actions;
mod calendar;
mod cell_style;
mod chart;
mod child_window;
mod chooser;
mod color_field;
mod column_filter;
mod creator;
mod design;
mod dialogs;
mod drag;
mod file_dialog;
mod file_opener;
mod form;
mod icon;
mod image_chooser;
mod layout;
mod look;
mod menu;
mod model_import;
mod rows;
mod scope;
mod sync;
mod table;
mod tabs;
mod tree;
mod view_config;
mod windows;

use ortelia_presentation::{AppState, Intent, LayoutNode, ViewRef};

use child_window::ChildWindow;
use file_dialog::{Dialogs, FileChooser};
use file_opener::{FileOpener, Openings};
use layout::LayoutTiles;
use menu::TitleTracker;
use scope::Scope;
use windows::Windows;

/// Opens the main window and runs the event loop until the window is closed.
///
/// `Box<dyn Error>` plays the role of `throws Exception` in Java: the executable only prints
/// the error and does not need to know eframe's error type.
pub fn run(state: AppState) -> Result<(), Box<dyn std::error::Error>> {
    let options = native_options(&state);
    // The application name is also the key eframe uses for its own settings.
    eframe::run_native(
        "Ortelia",
        options,
        Box::new(|_creation_context| Ok(Box::new(OrteliaApp::new(state)))),
    )?;
    Ok(())
}

/// Options of the native window, computed from the presentation.
fn native_options(state: &AppState) -> eframe::NativeOptions {
    let window = state.window();
    eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(&window.title)
            .with_inner_size([window.width, window.height]),
        ..Default::default()
    }
}

/// The eframe application: owns the presentation state and draws it at each frame.
struct OrteliaApp {
    state: AppState,
    /// The tiles of the layout; `None` without application.
    layout: Option<LayoutTiles>,
    /// Set after the first frame, so that "main window shown" is logged only once.
    first_frame_logged: bool,
    /// Set once the closing of the window was asked of the system.
    close_sent: bool,
    window: WindowTracker,
    /// The generation of the state that `layout` was built from: the design mode may build the
    /// application again, with other splits.
    generation: u64,
    /// The title of the native window, which follows the language.
    title: TitleTracker,
    /// The file chooser dialogs of the requests of the presentation.
    dialogs: Dialogs,
    /// The images that the presentation asks to open in another program.
    openings: Openings,
    /// The windows open beside the main one.
    windows: Windows,
    /// The window of design, while the design mode is on.
    design: Option<ChildWindow>,
}

/// The file chooser of the program: the dialog of the system.
#[cfg(not(test))]
fn default_chooser() -> Box<dyn FileChooser> {
    Box::new(file_dialog::RfdChooser::default())
}

/// The file chooser of the tests: no dialog of the system ever opens; the tests that answer give
/// their own chooser to [`OrteliaApp::with_system`].
#[cfg(test)]
fn default_chooser() -> Box<dyn FileChooser> {
    Box::new(file_dialog::ScriptedChooser::default())
}

/// What opens an image in another program: the system.
#[cfg(not(test))]
fn default_opener() -> Box<dyn FileOpener> {
    Box::new(file_opener::SystemOpener::default())
}

/// In the tests, no program is ever launched.
#[cfg(test)]
fn default_opener() -> Box<dyn FileOpener> {
    Box::new(file_opener::ScriptedOpener::default())
}

impl OrteliaApp {
    fn new(state: AppState) -> Self {
        OrteliaApp::with_system(state, default_chooser(), default_opener())
    }

    /// The application, whose file requests are answered by `chooser`, and whose images are
    /// opened by `opener`.
    fn with_system(
        state: AppState,
        chooser: Box<dyn FileChooser>,
        opener: Box<dyn FileOpener>,
    ) -> Self {
        OrteliaApp {
            dialogs: Dialogs::new(chooser),
            openings: Openings::new(opener),
            // Built from the layout of the state, session state restored, once per generation. A
            // change of language keeps the layout: the tiles stay.
            layout: LayoutTiles::of(&state, Scope::Main),
            generation: state.generation(),
            title: TitleTracker::new(&state.window().title),
            state,
            first_frame_logged: false,
            close_sent: false,
            window: WindowTracker::default(),
            windows: Windows::default(),
            design: None,
        }
    }
}

impl OrteliaApp {
    /// The system asks to close the window (its close button): with unsaved changes, the
    /// closing is cancelled, and the presentation asks the question. Not when the closing comes
    /// from the presentation itself (`close_sent`): it has already been answered.
    fn intercept_close(&mut self, ctx: &egui::Context) {
        let close_requested = ctx.input(|input| input.viewport().close_requested());
        if close_requested && !self.close_sent && self.state.close_needs_question() {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.state.dispatch(Intent::RequestClose);
        }
    }
}

impl eframe::App for OrteliaApp {
    /// Called by eframe at each frame (immediate mode: the whole UI is redrawn each time).
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        self.intercept_close(ui.ctx());
        // The answer of a file chooser dialog, which came between two frames.
        if let Some(intent) = self.dialogs.answer() {
            self.state.dispatch(intent);
        }
        if let Some(intent) = self.openings.failure() {
            self.state.dispatch(intent);
        }
        self.state.prepare();
        image_chooser::release_closed(ui.ctx(), &self.state);
        if self.generation != self.state.generation() {
            self.generation = self.state.generation();
            self.layout = LayoutTiles::of(&self.state, Scope::Main);
            self.windows.build_again(&self.state);
        }
        // Two fields borrowed apart: the state read, the tiles changed.
        let intents = draw_main_window(ui, &self.state, self.layout.as_mut());
        // The other windows after it, each in its own viewport, from the same state.
        let from_windows = self.windows.draw(ui.ctx(), frame, &self.state);
        if !intents.is_empty() {
            // The state changes after the drawing: the next frame shows it.
            ui.ctx().request_repaint();
        }
        for intent in intents {
            self.state.dispatch(intent);
        }
        for (window, intent) in from_windows {
            self.state.dispatch_from(Some(&window), intent);
        }
        // The window of design, which shows another state.
        design::show(ui.ctx(), frame, &mut self.state, &mut self.design);
        // The dialog of a new file request, and the opening of an image, once each.
        self.dialogs.start(&self.state, frame, ui.ctx());
        self.openings.start(&self.state, ui.ctx());
        // The title, after a change of language or of the unsaved changes.
        if let Some(command) = self.title.command(&self.state.window().title) {
            ui.ctx().send_viewport_cmd(command);
        }
        // The size that `app.json` declares, changed in design mode.
        if let Some(command) = self.window.command(ui.ctx(), &self.state) {
            ui.ctx().send_viewport_cmd(command);
        }
        // The size of the window, for the session state. Nothing to draw again: no repaint.
        if let Some(intent) = self.window.intent(ui.ctx(), &self.state) {
            self.state.dispatch(intent);
        }
        if self.state.quit_requested() && !self.close_sent {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
            self.close_sent = true;
        }
        if !self.first_frame_logged {
            // The smoke test waits for this line: it proves that a frame was really drawn.
            tracing::info!("main window shown");
            self.first_frame_logged = true;
        }
    }

    /// Called once by eframe when the window closes, whatever the cause (button of the window,
    /// `ViewportCommand::Close`), after the end of the event loop; not when the process is
    /// killed. The only place where the session state is saved. (Without the `glow` feature of
    /// eframe, this method takes no argument.)
    fn on_exit(&mut self) {
        self.state.save_session();
    }
}

/// The largest difference, in points, between two sizes taken for the same.
const SIZE_TOLERANCE: f32 = 0.5;

/// `true` if `a` and `b`, two positions or two sizes, are taken for the same.
fn same_place(a: egui::Pos2, b: egui::Pos2) -> bool {
    (a.x - b.x).abs() < SIZE_TOLERANCE && (a.y - b.y).abs() < SIZE_TOLERANCE
}

/// Follows the size of the window, for the session state.
#[derive(Debug, Default)]
struct WindowTracker {
    /// Set at the first action of the user in the window. Before it, the first frames may show
    /// a provisional size, before the system applies the size asked (640 × 480 seen on WSLg): a
    /// closing just after would save it.
    user_seen: bool,
    /// The number of the last size asked by the presentation and sent to the window; 0 before.
    resized: u64,
}

impl WindowTracker {
    /// The command of a new size asked by the presentation, once.
    fn command(&mut self, ctx: &egui::Context, state: &AppState) -> Option<egui::ViewportCommand> {
        let resize = state.window_resize()?;
        if resize.number == self.resized {
            return None;
        }
        self.resized = resize.number;
        // egui multiplies the size of a command by the zoom, which this size already includes.
        let size = egui::vec2(resize.width, resize.height) / ctx.zoom_factor();
        Some(egui::ViewportCommand::InnerSize(size))
    }

    /// The intent of a new size of the window, if it has one: see [`window_intent`].
    fn intent(&mut self, ctx: &egui::Context, state: &AppState) -> Option<Intent> {
        // `viewport_rect`, not `ViewportInfo::inner_rect`, which is always `None` on Wayland.
        // It is in points of egui, zoom included (Ctrl+plus): times the zoom, the size of the
        // window, which `with_inner_size` takes at the next opening (zoom 1 then). Read before
        // `input`: no lock of the context taken inside another.
        let size = ctx.viewport_rect().size() * ctx.zoom_factor();
        ctx.input(|input| {
            self.user_seen = self.user_seen || input.events.iter().any(is_user_action);
            if !self.user_seen {
                return None;
            }
            window_intent(size, input.viewport(), state.reported_window_size())
        })
    }
}

/// `true` for an event that only the user causes: the pointer, the wheel, the keyboard. Not the
/// gain of the focus, which the opening of the window may give.
fn is_user_action(event: &egui::Event) -> bool {
    matches!(
        event,
        egui::Event::PointerMoved(_)
            | egui::Event::PointerButton { .. }
            | egui::Event::MouseWheel { .. }
            | egui::Event::Key { .. }
            | egui::Event::Text(_)
            | egui::Event::Touch { .. }
    )
}

/// `true` if `size` is a size that the user gave to the window: not when it is maximized, in
/// full screen or minimized (an unknown state, `None`, counts as not), nor when its surface is
/// null (a minimized window may measure 0 × 0 on Windows without `minimized` being known).
fn has_own_size(size: egui::Vec2, viewport: &egui::ViewportInfo) -> bool {
    let set = |flag: Option<bool>| flag == Some(true);
    !(set(viewport.maximized) || set(viewport.fullscreen) || set(viewport.minimized))
        && size.x > 0.0
        && size.y > 0.0
}

/// The intent of the size `size` of the window, in points, if it is to be signalled: not when
/// the window has no size of its own ([`has_own_size`]), nor when it differs by less than
/// [`SIZE_TOLERANCE`] from the last size signalled, `reported`.
fn window_intent(
    size: egui::Vec2,
    viewport: &egui::ViewportInfo,
    reported: (f32, f32),
) -> Option<Intent> {
    if !has_own_size(size, viewport) {
        return None;
    }
    if same_place(size.to_pos2(), reported.into()) {
        return None;
    }
    Some(Intent::WindowResized {
        width: size.x,
        height: size.y,
    })
}

/// Draws the main window: the menu bar, the status bar, the layout of `state` by its tiles
/// `layout`, and the dialog over them. Drawing only: returns the intents of the user.
fn draw_main_window(
    ui: &mut egui::Ui,
    state: &AppState,
    layout: Option<&mut LayoutTiles>,
) -> Vec<Intent> {
    // The look and the icons, registered at the first frame of the application.
    look::install(ui);
    icon::register(ui.ctx(), state.icons(), state.icons_generation());
    if state.waits(None) {
        ui.disable();
    }
    let content = layout::main_layout(state);
    let mut intents = window_intents(ui.ctx(), state, content);
    // The top and bottom panels are added before the central panel, which takes the remaining
    // space. No menu bar without application.
    if let Some(menus) = state.menu_bar() {
        intents.extend(menu::draw_menu_bar(ui, &menus));
    }
    intents.extend(dialogs::draw_status_bar(ui, state));
    match (layout, content) {
        // Without margin: the tiles reach the edges of the window, each view has its own.
        (Some(layout), Some(content)) => {
            let frame = egui::Frame::central_panel(ui.style()).inner_margin(0);
            egui::CentralPanel::default().frame(frame).show(ui, |ui| {
                intents.extend(layout.draw(ui, state, content));
            });
        }
        _ => {
            egui::CentralPanel::default().show(ui, |ui| draw_no_content(ui, state, &mut intents));
        }
    }
    if state.dialog_window().is_none() {
        intents.extend(draw_dialogs(ui.ctx(), state));
    }
    intents
}

/// What is read in a window of `state` before drawing it: its return to the front, and the
/// shortcuts typed in it, `content` being its views.
fn window_intents(
    ctx: &egui::Context,
    state: &AppState,
    content: Option<&LayoutNode>,
) -> Vec<Intent> {
    let mut intents = Vec::new();
    // Back in the window: another program may have changed the images meanwhile.
    let focused = |event: &egui::Event| matches!(event, egui::Event::WindowFocused(true));
    if ctx.input(|i| i.events.iter().any(focused)) {
        intents.push(Intent::RefreshImages);
    }
    // The shortcuts of the window first, which act wherever the focus is, then those of the
    // focused view: a key is consumed once. The window reads its shortcuts exactly, so a
    // Ctrl+Shift+N of the window is not taken by a Ctrl+N of the view, which ignores the Shift in
    // excess, and a Ctrl+Shift+S of the view is left to it by a Ctrl+S of the window. Nothing to
    // look for in most frames: no key pressed.
    let key_pressed = ctx.input(|i| {
        i.events
            .iter()
            .any(|e| matches!(e, egui::Event::Key { pressed: true, .. }))
    });
    // The presentation gives none while a dialog is shown.
    if key_pressed {
        intents.extend(menu::window_shortcut_intents(ctx, state));
        intents.extend(action_shortcuts(ctx, state, content));
    }
    intents
}

/// Draws the dialog shown over the window of `ctx`, if there is one.
fn draw_dialogs(ctx: &egui::Context, state: &AppState) -> Vec<Intent> {
    let mut intents = Vec::new();
    if let Some(dialog) = state.dialog() {
        intents.extend(dialogs::draw_dialog(ctx, &dialog));
    }
    if let Some(chooser) = state.chooser() {
        intents.extend(chooser::draw_chooser(ctx, chooser, state.texts()));
    }
    if let Some(images) = state.image_chooser() {
        intents.extend(image_chooser::draw_image_chooser(
            ctx,
            images,
            state.texts(),
        ));
    }
    if let Some(creator) = state.creator() {
        intents.extend(creator::draw_creator(ctx, creator, state.texts()));
    }
    if let Some(sync) = state.sync() {
        intents.extend(sync::draw_sync(ctx, sync));
    }
    if let Some(import) = state.model_import() {
        intents.extend(model_import::draw_model_import(ctx, import));
    }
    intents
}

/// Draws a window without content: nothing, but in design mode the button that adds the first
/// view, and the context menu of the window.
fn draw_no_content(ui: &mut egui::Ui, state: &AppState, intents: &mut Vec<Intent>) {
    let container = actions::container(ui, scope::id(ui.ctx(), "no content"));
    if let Some(button) = state.first_view_button() {
        // Placed by hand: a centered layout would stretch the button.
        let size = egui::vec2(200.0, 32.0);
        let place = egui::Rect::from_center_size(ui.max_rect().center(), size);
        ui.add_enabled_ui(button.enabled, |ui| {
            if ui.put(place, egui::Button::new(button.text)).clicked() {
                intents.push(button.intent);
            }
        });
    }
    actions::container_menu(&container, || state.window_menu(), intents);
}

/// The actions whose shortcut was pressed, for the table or the tree of `content` that has the
/// focus. None over a dialog: the presentation gives no shortcut then.
fn action_shortcuts(
    ctx: &egui::Context,
    state: &AppState,
    content: Option<&LayoutNode>,
) -> Vec<Intent> {
    let views = content.map(LayoutNode::views).unwrap_or_default();
    let focused = views.into_iter().find(|view| {
        let focus_id = match state.view(view.id()) {
            Some(ViewRef::Table(_)) => table::focus_id(ctx, view.id()),
            Some(ViewRef::Tree(_)) => tree::focus_id(ctx, view.id()),
            _ => return false,
        };
        ctx.memory(|m| m.has_focus(focus_id))
    });
    let Some(view) = focused else {
        return Vec::new();
    };
    actions::pressed_actions(ctx, state, view.id())
        .iter()
        .map(|action| Intent::action(view.id(), action))
        .collect()
}

#[cfg(test)]
mod tests;
