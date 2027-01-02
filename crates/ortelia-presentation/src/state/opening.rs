//! The opening of an application, from its folder to its views, and the state kept from one session
//! to the next.

use std::path::Path;

use ortelia_config::{MAX_WINDOW_SIZE, MIN_WINDOW_SIZE};
use ortelia_model::metamodel::Model;
use ortelia_service::app::{AppContext, OpenError, SourceLocation, SourceStatus};
use ortelia_service::fs::same_file;

use super::dialogs::DialogKind;
use super::{AppState, DEFAULT_SIZE, DEFAULT_TITLE, OpenedApp, WindowViewModel};
use crate::labels::LabelLookup;
use crate::language::Initial;
use crate::layout::{LayoutNode, ViewContent, ViewNode, WindowLayout};
use crate::session::{
    ContainerSession, FollowSession, SessionFile, SourceSession, SplitSession, TabsSession,
    ViewSession, WindowSession, saved_follow,
};
use crate::texts::{Catalog, TextLanguage};
use crate::units::{self, UnitChoices};
use crate::windows::SecondaryWindow;
use crate::{UiTexts, design, image_chooser, language, layout, session};

impl AppState {
    /// Opens the application of the `app.json` at `path`, without session state: the layout
    /// of `app.json`, and nothing written at the closing (tests, snapshots, measures). Cannot
    /// fail: an application that does not open gives the state "in error", with the dialog of
    /// its errors.
    ///
    /// Without session state nor languages of the system, the current language is the first of
    /// `languages`, whatever the computer: the tests do not depend on it.
    pub fn open(path: &Path) -> AppState {
        AppState::open_in(path, None, &[], &[])
    }

    /// Opens the application of the `app.json` at `path` like [`AppState::open`], with its
    /// session state file, if there is one; [`AppState::save_session`] writes it. `system`: the
    /// preferred languages of the system, in order (BCP 47 codes, as `fr-FR`), read by the
    /// program. Rust has no overloading: two named functions, like two static factories in
    /// Java.
    ///
    /// The file is read before the opening: its language is that of the views from their
    /// construction, and that of the dialog if the opening fails. The rest is restored after.
    pub fn open_with_session(path: &Path, system: &[String]) -> AppState {
        let file = session::file_for(path);
        let saved = session::load(&file);
        // The locations of the sources, read in place of their `file`.
        let locations: Vec<SourceLocation> = saved
            .iter()
            .flat_map(|s| &s.sources)
            .map(|s| SourceLocation {
                source: s.id.clone(),
                file: s.file.clone(),
            })
            .collect();
        let mut state = AppState::open_in(path, saved.as_ref(), system, &locations);
        state.system_languages = system.to_vec();
        if state.app.is_some() {
            if let Some(saved) = &saved {
                state.restore(saved, &file);
            }
            state.session_file = Some(file);
        } else if let Some(repair) = &mut state.repair {
            repair.saved = saved;
            repair.session_file = Some(file);
        }
        state
    }

    /// Opens the application at `path` in the language and the units of `saved`, else of `system`, its
    /// sources read from `locations` when given there.
    fn open_in(
        path: &Path,
        saved: Option<&SessionFile>,
        system: &[String],
        locations: &[SourceLocation],
    ) -> AppState {
        let units = saved.map_or(&[][..], |saved| &saved.units);
        let saved = saved.and_then(|saved| saved.language.as_deref());
        match AppContext::open_with(path, locations) {
            Ok(context) => {
                let initial = language::initial(&context.app().languages, saved, system);
                AppState::opened_with(context, initial, UnitChoices::restored(units))
            }
            Err(error) => {
                let texts = language::texts_without_app(saved, system);
                let mut state = AppState::with_open_error(error, texts);
                state.repair = design::Repair::of(path, locations);
                state
            }
        }
    }

    /// Restores the size of the window, the tables, the shares of the splits and the tabs of `saved`,
    /// and logs how many views and containers were restored. The views and splits that the
    /// application does not have are ignored, as are the shares of a split that are not one
    /// per child, each finite and strictly positive.
    fn restore(&mut self, saved: &SessionFile, file: &Path) {
        self.restore_design(saved);
        if let Some(window) = &saved.window {
            if let Some(width) = window
                .width
                .filter(|w| w.is_finite())
                .map(bounded_window_size)
            {
                self.window.width = width;
            }
            if let Some(height) = window
                .height
                .filter(|h| h.is_finite())
                .map(bounded_window_size)
            {
                self.window.height = height;
            }
        }
        let (views, containers) = self.restore_views(saved);
        tracing::info!(path = %file.display(), views, containers, "session state restored");
    }

    /// Restores the windows beside the main one, the tables, the sizes of the lists of the forms,
    /// the following of the trees and of the charts and the shares of the splits of `saved`: the
    /// numbers of the views and of the splits restored.
    pub(crate) fn restore_views(&mut self, saved: &SessionFile) -> (usize, usize) {
        let mut restored = 0;
        let mut restored_containers = 0;
        if let Some(OpenedApp {
            context, layout, ..
        }) = &mut self.app
        {
            // Two fields borrowed apart: the model read, the tables changed.
            let model = context.document().model();
            for window in &mut layout.windows {
                if let Some(saved) = saved.windows.iter().find(|saved| saved.id == window.id) {
                    window.restore(saved);
                }
            }
            for view in layout.views_mut() {
                restored += usize::from(restore_form(view, &saved.views, model));
                // The following of the selection of a tree or of a chart that still has the button.
                let of_tree = saved_follow(&saved.trees, view.id());
                let of_chart = saved_follow(&saved.charts, view.id());
                match (&mut view.content, of_tree, of_chart) {
                    (ViewContent::Tree(tree), Some(active), _) => tree.restore_follow(active),
                    (ViewContent::Chart(chart), _, Some(active)) => chart.restore_follow(active),
                    _ => {}
                }
                // The first table of the identifier counts: a newer version may describe
                // another widget of the same view, without `table`, before it.
                let saved_table = saved
                    .views
                    .iter()
                    .filter(|v| v.id == view.id())
                    .find_map(|v| v.table.as_ref());
                if let ViewContent::Table(table) = &mut view.content
                    && let Some(saved_table) = saved_table
                    // The settings of a table that does not keep them only come back while the
                    // application is open: those of a file are older than the option.
                    && (table.keeps_settings() || saved_table.unkept)
                {
                    table.restore(saved_table, layout::table_model(table.document(), model));
                    restored += 1;
                }
            }
            layout.for_each_container_mut(&mut |container| {
                // The first split of the identifier counts, as for the tables. An entry that
                // names a view is not reached: only the containers of the layout are looked up.
                let id = container.id().to_owned();
                let mut entries = saved.containers.iter().filter(|c| c.id == id);
                let restored = match container {
                    // Ignored, without warning, if they are not one per child, each finite and
                    // positive: the shares of `app.json` stay.
                    LayoutNode::Split(split) => (entries.find_map(|c| c.split.as_ref()))
                        .is_some_and(|saved| split.set_parts(&saved.weights)),
                    LayoutNode::TabStack(stack) => (entries.find_map(|c| c.tabs.as_ref()))
                        .is_some_and(|saved| {
                            stack.show_rank(saved.rank);
                            stack.show(&saved.current)
                        }),
                    LayoutNode::View(_) => false,
                };
                restored_containers += usize::from(restored);
            });
        }
        (restored, restored_containers)
    }

    /// The session state of the application: the size of the window, kept within bounds, the other
    /// windows, the layout of each table, the shares of each split, and the locations of the
    /// sources that differ from their `file`. `None` if no application is open.
    pub fn session(&self) -> Option<SessionFile> {
        let app = self.app.as_ref()?;
        let model = app.context.document().model();
        Some(SessionFile {
            // The choice of the user only: a language of the system is not saved, so that the
            // application keeps following the system.
            language: (app.wanted.chosen).then(|| app.wanted.language.clone()),
            units: app.units.session(),
            sources: source_sessions(chosen_locations(&app.context)),
            design: self.design_session(),
            ..layout_state(&app.layout, model, self.reported_window_size())
        })
    }

    /// Writes the session state file, at the closing of the window. Does nothing without an
    /// application, or for one opened without session state. `&self`: saving does not change
    /// the state.
    pub fn save_session(&self) {
        // Nothing beside an `app.json` that the design mode did not create.
        let app = self.app.as_ref();
        if !app.is_some_and(|app| app.context.app_file().exists()) {
            return;
        }
        if let (Some(file), Some(state)) = (&self.session_file, self.session()) {
            let mut state = self.with_saved_declarations(state);
            (state.views).retain(|view| !view.table.as_ref().is_some_and(|table| table.unkept));
            session::save(file, &state);
        }
    }

    /// The last size of the window given by
    /// [`Intent::WindowResized`](crate::Intent::WindowResized), as received, or else
    /// its initial size: the interface signals a size that differs from it.
    pub fn reported_window_size(&self) -> (f32, f32) {
        self.reported_size
            .unwrap_or((self.window.width, self.window.height))
    }

    /// The state of an application that could not be opened, with its error, and the texts of
    /// Ortelia in `language`.
    pub fn with_open_error(error: OpenError, language: TextLanguage) -> AppState {
        AppState::new(
            WindowViewModel {
                title: DEFAULT_TITLE.to_owned(),
                width: DEFAULT_SIZE.0,
                height: DEFAULT_SIZE.1,
            },
            None,
            Some(error),
            language,
            Catalog::new(),
        )
    }

    /// The state of an opened application, in the language `initial`.
    pub(crate) fn opened(context: AppContext, initial: Initial) -> AppState {
        AppState::opened_with(context, initial, UnitChoices::default())
    }

    /// [`AppState::opened`], with the units `units` that the user chose.
    fn opened_with(context: AppContext, initial: Initial, units: UnitChoices) -> AppState {
        let catalog = Catalog::new();
        let text_language = TextLanguage::of(&initial.language);
        let app = OpenedApp::new(context, initial, units, &catalog);
        let declared = &app.context.app().window;
        let (width, height) = declared_size(declared.width, declared.height);
        let window = WindowViewModel {
            title: app.title.clone(),
            width,
            height,
        };
        let sources_failed =
            (app.context.sources().iter()).any(|s| matches!(s.status, SourceStatus::Failed(_)));
        let mut state = AppState::new(window, Some(app), None, text_language, catalog);
        if sources_failed {
            state.dialog = Some(DialogKind::SourcesFailed);
        }
        state
    }

    /// A state with its texts rendered: the dialog of the opening if there is no application.
    fn new(
        window: WindowViewModel,
        app: Option<OpenedApp>,
        open_error: Option<OpenError>,
        text_language: TextLanguage,
        catalog: Catalog,
    ) -> AppState {
        let mut state = AppState {
            window,
            dialog: app.is_none().then_some(DialogKind::OpenFailed),
            app,
            open_error,
            open_lines: Vec::new(),
            // Rendered by `refresh_texts`, below.
            texts: UiTexts::default(),
            catalog,
            text_language,
            source_errors: Vec::new(),
            save_errors: Vec::new(),
            save_lines: Vec::new(),
            warnings: Vec::new(),
            status_bar: None,
            validation_count: None,
            validation_lines: Vec::new(),
            quit_requested: false,
            reported_size: None,
            session_file: None,
            pending_deletion: None,
            pending_removal: None,
            deletion_lines: Vec::new(),
            dialog_lines: Vec::new(),
            open_failure: None,
            waiting: None,
            import_folder: None,
            export_folder: None,
            library: image_chooser::LibrarySettings::default(),
            design: None,
            is_design: false,
            system_languages: Vec::new(),
            acting_window: None,
            design_window: None,
            design_views: None,
            preview: None,
            stale: None,
            stale_lines: Vec::new(),
            lost_text: None,
            pending_save: None,
            followed_files: None,
            left_behind: false,
            generation: 0,
            window_resize: None,
            icons_generation: 0,
            repair: None,
        };
        state.refresh_texts();
        state
    }
}

/// The locations of the sources that differ from the files they declare, absolute.
pub(crate) fn chosen_locations(context: &AppContext) -> Vec<SourceLocation> {
    (context.sources().iter())
        .filter_map(|source| {
            let location = source.location.as_deref()?;
            let same = |default: &Path| same_file(location, default);
            if source.default_file.as_deref().is_some_and(same) {
                return None;
            }
            Some(SourceLocation {
                source: source.id.clone(),
                file: std::path::absolute(location).unwrap_or_else(|_| location.to_owned()),
            })
        })
        .collect()
}

/// `locations` as the session state keeps them.
pub(crate) fn source_sessions(locations: Vec<SourceLocation>) -> Vec<SourceSession> {
    let session = |location: SourceLocation| SourceSession {
        id: location.source,
        file: location.file,
    };
    locations.into_iter().map(session).collect()
}

/// The size of a window that declares `width` and `height`: the default one for what it lacks.
pub(crate) fn declared_size(width: Option<u32>, height: Option<u32>) -> (f32, f32) {
    (
        width.map_or(DEFAULT_SIZE.0, |w| w as f32),
        height.map_or(DEFAULT_SIZE.1, |h| h as f32),
    )
}

/// The state that `app` declares: that of its views `layout`, just built.
pub(crate) fn declared_state(
    app: &ortelia_config::CheckedApp,
    model: &Model,
    layout: &WindowLayout,
) -> SessionFile {
    let size = declared_size(app.window.width, app.window.height);
    SessionFile {
        units: units::declared(app),
        ..layout_state(layout, model, size)
    }
}

/// The part of the session state that `app.json` declares too: the size of the window, kept within
/// bounds, the other windows, the layout of each table, the shares of each split, the following of
/// each table, of each tree and of each chart; and the current tab of each tab stack, which is not
/// declared: the first one when the application opens.
fn layout_state(layout: &WindowLayout, model: &Model, (width, height): (f32, f32)) -> SessionFile {
    let views = layout.views();
    let follows = |follow: &dyn Fn(&ViewContent) -> Option<bool>| -> Vec<FollowSession> {
        (views.iter())
            .filter_map(|view| {
                Some(FollowSession {
                    view: view.id().to_owned(),
                    follow_selection: follow(&view.content)?,
                })
            })
            .collect()
    };
    SessionFile {
        format_version: session::FORMAT_VERSION.to_owned(),
        language: None,
        units: Vec::new(),
        window: Some(WindowSession {
            width: Some(bounded_window_size(width)),
            height: Some(bounded_window_size(height)),
        }),
        views: (views.iter())
            .filter_map(|view| match &view.content {
                ViewContent::Table(table) => Some(ViewSession {
                    id: view.id().to_owned(),
                    table: Some(table.session(layout::table_model(table.document(), model))),
                    form: None,
                }),
                ViewContent::Form(_) => form_session(view, model),
                // Nothing of the objects of a tree: their identifiers last only for the session.
                // Nor the period of a chart: it is that of the measurements of one of them.
                ViewContent::Tree(_) | ViewContent::Chart(_) | ViewContent::Empty => None,
            })
            .collect(),
        containers: (layout.splits().into_iter())
            .map(|split| ContainerSession {
                id: split.id().to_owned(),
                split: Some(SplitSession {
                    weights: split.parts().to_vec(),
                }),
                tabs: None,
            })
            .chain((layout.tab_stacks().into_iter()).map(|stack| {
                let rank = stack.current();
                let current = stack.children()[rank].id().to_owned();
                ContainerSession {
                    id: stack.id().to_owned(),
                    split: None,
                    tabs: Some(TabsSession { current, rank }),
                }
            }))
            .collect(),
        sources: Vec::new(),
        trees: follows(&|content| match content {
            ViewContent::Tree(tree) => tree.follow(),
            _ => None,
        }),
        charts: follows(&|content| match content {
            ViewContent::Chart(chart) => chart.follow(),
            _ => None,
        }),
        design: None,
        windows: (layout.windows.iter())
            .map(SecondaryWindow::session)
            .collect(),
    }
}

/// The state of `view`, if it is a form whose lists the user sized.
pub(crate) fn form_session(view: &ViewNode, model: &Model) -> Option<ViewSession> {
    let ViewContent::Form(form) = &view.content else {
        return None;
    };
    Some(ViewSession {
        id: view.id().to_owned(),
        table: None,
        form: Some(form.session(model)?),
    })
}

/// Restores the sizes of the lists of `view`, if it is a form that `saved` names: `true` then.
pub(crate) fn restore_form(view: &mut ViewNode, saved: &[ViewSession], model: &Model) -> bool {
    let mut entries = saved.iter().filter(|saved| saved.id == view.id());
    let saved = entries.find_map(|saved| saved.form.as_ref());
    let (Some(saved), ViewContent::Form(form)) = (saved, &mut view.content) else {
        return false;
    };
    form.restore(saved, model);
    true
}

/// A size of the window, kept within the bounds of `window` in `app.json`.
pub(crate) fn bounded_window_size(size: f32) -> f32 {
    size.clamp(MIN_WINDOW_SIZE as f32, MAX_WINDOW_SIZE as f32)
}

/// Looks up the label of the message of each constraint of the model, so that a missing one
/// is reported when the application opens or changes language, and not at the first problem.
pub(super) fn check_constraint_messages(model: &Model, lookup: &mut LabelLookup<'_>) {
    for key in model.constraints().iter().filter_map(|c| c.message()) {
        lookup.key(key);
    }
}

/// Looks up the label of each source that declares one, so that a missing one is reported when
/// the application opens or changes language, and not at the first dialog that names it.
pub(super) fn check_source_labels(app: &ortelia_config::CheckedApp, lookup: &mut LabelLookup<'_>) {
    for key in app.sources.iter().filter_map(|s| s.label.as_deref()) {
        lookup.key(key);
    }
}
