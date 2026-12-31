//! The design mode: the model of the application edited, beside it, by the application of
//! design built into Ortelia (the model editor), drawn in a second window.
//!
//! The application holds the application of design while the design mode is on
//! ([`DesignSession`]): an [`AppState`] of its own, opened on the file of the root model of the
//! application. The interface draws it as it draws the application, and wraps its intents in
//! [`Intent::Design`], which the application hands to it. The application decides when the
//! design mode ends: the toggle ([`Intent::ToggleDesign`]), in either window, or the close
//! button of the window of design ([`Intent::CloseDesign`]), ask the application of design to
//! close, as its own window would: at once without unsaved changes, else after its dialog of the
//! unsaved changes, whose answers save, give up or stay. Its closing ends the design mode.
//!
//! The closing of the main window asks first for the models, then for the data, each by its own
//! dialog ([`Closing`]). The application of design is held until the last answer: Annuler to
//! either keeps both windows, and the changes of the models.

use std::path::{Path, PathBuf};

use ortelia_service::app::{AppContext, DesignFile, DesignFiles, SourceLocation, repairable_files};
use tracing::{info, warn};

use crate::language::Initial;
use crate::session::{self, DesignWindowSession, SessionFile, ViewSession};
use crate::state::{DialogKind, bounded_window_size, form_session, restore_form};
use crate::texts::Message;
use crate::units::UnitChoices;
use crate::view_config::ViewStates;
use crate::{AppState, Intent, language};

/// The size of the window of design, in points, and its position on the screen when known: kept
/// in the session state, and given to the window at its opening.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DesignWindow {
    pub width: f32,
    pub height: f32,
    pub position: Option<(f32, f32)>,
}

impl DesignWindow {
    /// The window of the session state: a size that is not finite is ignored, the position kept
    /// only if finite.
    pub(crate) fn restored(saved: &DesignWindowSession) -> Option<DesignWindow> {
        let (width, height) = (saved.width?, saved.height?);
        if !(width.is_finite() && height.is_finite()) {
            return None;
        }
        let position = saved
            .x
            .zip(saved.y)
            .filter(|(x, y)| x.is_finite() && y.is_finite());
        Some(DesignWindow {
            width,
            height,
            position,
        })
    }

    /// The window to open: its size within the bounds of that of the main window.
    fn bounded(self) -> DesignWindow {
        DesignWindow {
            width: bounded_window_size(self.width),
            height: bounded_window_size(self.height),
            ..self
        }
    }

    /// Its size and its position, for the session state, without the views.
    fn session(self) -> DesignWindowSession {
        DesignWindowSession {
            width: Some(self.width),
            height: Some(self.height),
            x: self.position.map(|(x, _)| x),
            y: self.position.map(|(_, y)| y),
            views: Vec::new(),
        }
    }
}

/// Where the closing of the main window is, in design mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Closing {
    /// Not asked.
    No,
    /// The dialog of the application of design asks for the models.
    Models,
    /// The question of the models is answered, or had no reason to be: the application asks
    /// for its data. The window of design waits, as under a dialog.
    Data,
}

/// An application that does not open, but whose files the window of design can show: what is
/// needed to edit them, then to show the application once they are corrected.
#[derive(Debug)]
pub(crate) struct Repair {
    pub(crate) files: DesignFiles,
    app_file: PathBuf,
    /// Its session state, restored when it is shown; the files where the user had its sources.
    pub(crate) saved: Option<SessionFile>,
    pub(crate) locations: Vec<SourceLocation>,
    /// The file of the session state, written only once the application was shown; `None` for
    /// one opened without session state.
    pub(crate) session_file: Option<PathBuf>,
}

impl Repair {
    /// The application of `app_file`, which does not open, if it can be repaired.
    pub(crate) fn of(app_file: &Path, locations: &[SourceLocation]) -> Option<Box<Repair>> {
        Some(Box::new(Repair {
            files: repairable_files(app_file)?,
            app_file: app_file.to_owned(),
            saved: None,
            locations: locations.to_vec(),
            session_file: None,
        }))
    }

    /// The language that the user had chosen.
    pub(crate) fn chosen_language(&self) -> Option<&str> {
        self.saved.as_ref()?.language.as_deref()
    }

    /// The units that the user had chosen.
    pub(crate) fn chosen_units(&self) -> UnitChoices {
        (self.saved.as_ref()).map_or_else(UnitChoices::default, |saved| {
            UnitChoices::restored(&saved.units)
        })
    }
}

/// The application of design held while the design mode is on.
#[derive(Debug)]
pub(crate) struct DesignSession {
    /// The application of design, opened on the model of the application.
    pub(crate) state: AppState,
    closing: Closing,
    /// How many times it had to be seen, for a question or for an object to show: the interface
    /// brings the window to the front when it changes.
    questions: u64,
    /// The views of the main window that show their configuration, or have settings in progress.
    pub(crate) views: ViewStates,
}

impl DesignSession {
    /// Asks the interface to bring the window to the front.
    pub(crate) fn bring_to_front(&mut self) {
        self.questions += 1;
    }

    /// Asks the application of design to close, as its own window would.
    fn request_close(&mut self) {
        self.state.dispatch(Intent::RequestClose);
        if self.state.dialog == Some(DialogKind::UnsavedChanges) {
            self.questions += 1;
        }
    }
}

impl AppState {
    /// The application of design, while the design mode is on: the interface draws it in the
    /// window of design. `None` out of the design mode.
    pub fn design(&self) -> Option<&AppState> {
        self.design.as_deref().map(|session| &session.state)
    }

    /// The title of the window of design: that of the application in the current language,
    /// then ` — Design`, preceded by `*` while the models have unsaved changes. `None` out of
    /// the design mode.
    pub fn design_title(&self) -> Option<String> {
        let session = self.design.as_deref()?;
        let app = self.app.as_ref()?;
        let title = self.catalog.text(
            self.text_language,
            &Message::DesignTitle { title: &app.title },
        );
        Some(if session.state.is_modified() {
            format!("*{title}")
        } else {
            title
        })
    }

    /// `true` while the window of design waits for the answer to the question of the main window
    /// on its data, when closing: it receives nothing.
    pub fn design_waits(&self) -> bool {
        self.design
            .as_deref()
            .is_some_and(|session| session.closing == Closing::Data)
    }

    /// A number that changes each time the window of design has a question to ask, or an object
    /// to show: the main window may be the cause, and the window of design be behind it or
    /// minimized.
    pub fn design_questions(&self) -> u64 {
        self.design
            .as_deref()
            .map_or(0, |session| session.questions)
    }

    /// The size and the position of the window of design at its opening: those it had when
    /// last closed, within the bounds of a window, else the size of the window of the
    /// application of design. `None` out of the design mode.
    pub fn design_window(&self) -> Option<DesignWindow> {
        self.reported_design_window().map(DesignWindow::bounded)
    }

    /// The last size and position given by [`Intent::DesignWindowChanged`], as received, or
    /// else those of the opening: the interface signals those that differ from them.
    pub fn reported_design_window(&self) -> Option<DesignWindow> {
        let design = self.design()?;
        Some(self.design_window.unwrap_or(DesignWindow {
            width: design.window.width,
            height: design.window.height,
            position: None,
        }))
    }

    /// The window of design changed size or place: kept for its next opening and for the
    /// session state.
    pub(crate) fn design_window_changed(
        &mut self,
        width: f32,
        height: f32,
        position: Option<(f32, f32)>,
    ) {
        if self.design.is_none() {
            return;
        }
        let window = DesignWindow {
            width,
            height,
            position,
        };
        self.design_window = DesignWindow::restored(&window.session()).or(self.design_window);
    }

    /// Takes the size, the position and the views of the window of design from the session state
    /// `saved`, if it has them.
    pub(crate) fn restore_design(&mut self, saved: &SessionFile) {
        if let Some(design) = &saved.design {
            self.design_window = DesignWindow::restored(design);
            self.design_views = Some(design.views.clone());
        }
    }

    /// The size, the position and the views of the window of design, for the session state; `None`
    /// if nothing is known of them.
    pub(crate) fn design_session(&self) -> Option<DesignWindowSession> {
        let views = self.current_design_views().unwrap_or_default();
        if self.design_window.is_none() && views.is_empty() {
            return None;
        }
        let window = self.design_window.map(DesignWindow::session);
        Some(DesignWindowSession {
            views,
            ..window.unwrap_or_default()
        })
    }

    /// The state of the views of the window of design: now in the design mode, else when it was
    /// last left; `None` if it is not known.
    fn current_design_views(&self) -> Option<Vec<ViewSession>> {
        let Some(app) = self.design().and_then(|design| design.app.as_ref()) else {
            return self.design_views.clone();
        };
        let model = app.context.document().model();
        let views = app.layout.views();
        let states = views.iter().filter_map(|view| form_session(view, model));
        Some(states.collect())
    }

    /// `true` if the design mode can be entered: an application opened, whose root model is not
    /// a reserved name. Used by the executable for `--design`.
    pub fn can_toggle_design(&self) -> bool {
        !self.is_design && self.app.as_ref().is_some_and(|app| app.can_toggle_design)
    }

    /// `true` if the entry « Mode design » is checked: the design mode is on, which the
    /// application of design always is.
    pub(crate) fn design_checked(&self) -> bool {
        self.is_design || self.design.is_some()
    }

    /// Enters the design mode, or leaves it: the action `ToggleDesign`, in either window.
    pub(crate) fn toggle_design(&mut self) {
        if self.design.is_some() {
            self.leave_design();
        } else {
            self.enter_design();
        }
    }

    /// Opens the application of design on the file of the root model and `app.json`, in the current language
    /// if it offers it. Nothing over a dialog, without application, or for a root model built
    /// into Ortelia.
    fn enter_design(&mut self) {
        if self.dialog_shown() || self.is_design {
            return;
        }
        let Some(app) = &self.app else {
            return;
        };
        let files = match &self.repair {
            Some(repair) => repair.files.clone(),
            None => match app.context.design_files() {
                Some(files) => files,
                None => return,
            },
        };
        let mut state = AppState::open_design_in(
            files.model,
            Some(files.configuration),
            Some(&app.language),
            &self.system_languages,
            self.text_language,
        );
        if let (Some(design), Some(views)) = (&mut state.app, &self.design_views) {
            let model = design.context.document().model();
            for view in design.layout.views_mut() {
                restore_form(view, views, model);
            }
        }
        info!(app = %app.context.app_file().display(), "design mode entered");
        self.design = Some(Box::new(DesignSession {
            state,
            closing: Closing::No,
            questions: 0,
            views: ViewStates::new(),
        }));
        self.start_preview();
    }

    /// Opens the application of design alone on the model file `model`, without configuration,
    /// in its first language, without session state: the model editor of the tests and of the
    /// snapshots.
    pub fn open_design_on(model: &Path) -> AppState {
        let model = DesignFile::Existing(model.to_owned());
        AppState::open_design_in(model, None, None, &[], crate::texts::TextLanguage::of(""))
    }

    /// The application of `folder`, which has no `app.json` yet: an empty window named after the
    /// folder. The design mode builds it, and its Enregistrer creates its files; nothing is
    /// written before. `system`: as for [`AppState::open_with_session`], the first one being
    /// the language of the application.
    pub fn new_application(folder: &Path, system: &[String]) -> AppState {
        let app_file = folder.join("app.json");
        let language = language::of_new_application(None, system);
        let context = AppContext::empty(&app_file, &language, true);
        let mut state = AppState::opened(context, Initial::proposed(language));
        state.system_languages = system.to_vec();
        state.session_file = Some(session::file_for(&app_file));
        state
    }

    /// `true` if the application does not open, but can be repaired in the window of design
    /// ([`Intent::Repair`]).
    pub fn can_repair(&self) -> bool {
        self.app.is_none() && self.repair.is_some()
    }

    /// The answer « Ouvrir en mode design » of the dialog of the opening: an empty application
    /// takes the place of the one that does not open, and the window of design shows its files.
    /// The preview shows the application as soon as they have no error.
    pub(crate) fn begin_repair(&mut self) {
        let Some(repair) = self.repair.take() else {
            return;
        };
        let language =
            language::of_new_application(repair.chosen_language(), &self.system_languages);
        let context = AppContext::empty(&repair.app_file, &language, false);
        let mut state = AppState::opened(context, Initial::proposed(language));
        if let Some(saved) = &repair.saved {
            state.restore_design(saved);
        }
        state.repair = Some(repair);
        self.replace_by(state);
        self.enter_design();
    }

    /// The design mode is left, and the application was never shown: it is opened again from its
    /// files, as it was at first.
    fn open_again(&mut self) {
        let Some(repair) = self.repair.take() else {
            return;
        };
        let state = if repair.session_file.is_some() {
            AppState::open_with_session(&repair.app_file, &self.system_languages)
        } else {
            AppState::open(&repair.app_file)
        };
        self.replace_by(state);
    }

    /// Puts `state` in the place of this one, in the same window: it keeps its size, and the
    /// interface forgets what it knew of the former application.
    fn replace_by(&mut self, mut state: AppState) {
        state.reported_size = Some(self.reported_window_size());
        state.system_languages = std::mem::take(&mut self.system_languages);
        state.design_window = self.design_window.or(state.design_window);
        state.design_views = self.design_views.take().or(state.design_views);
        state.window_resize = self.window_resize;
        state.generation = self.generation + 1;
        state.icons_generation = self.icons_generation + 1;
        *self = state;
    }

    /// The application of design opened on `model` and `configuration`, in the language
    /// `current` if it offers it, else by the rule of the opening with the languages of the
    /// system `system`.
    pub(crate) fn open_design_in(
        model: DesignFile,
        configuration: Option<DesignFile>,
        current: Option<&str>,
        system: &[String],
        text_language: crate::texts::TextLanguage,
    ) -> AppState {
        let state = match AppContext::open_design_files(model, configuration) {
            Ok(context) => {
                let initial = language::initial(&context.app().languages, current, system);
                AppState::opened(context, initial)
            }
            // The application of design is part of Ortelia: an error here is one of Ortelia,
            // shown in the window of design by the dialog of the opening.
            Err(error) => {
                warn!("the application of design did not open: {error}");
                AppState::with_open_error(error, text_language)
            }
        };
        state.into_design()
    }

    /// The same application, as the one of the window of design.
    pub(crate) fn into_design(mut self) -> AppState {
        self.is_design = true;
        if let Some(opened) = &mut self.app {
            opened.can_toggle_design = true;
        }
        self
    }

    /// Asks the application of design to close: at once without unsaved changes, else after
    /// its dialog.
    fn leave_design(&mut self) {
        if self.design_waits() {
            return;
        }
        if let Some(session) = &mut self.design {
            session.request_close();
        }
        self.after_design();
    }

    /// Changes the application of design by `change`, for a gesture of the main window, and does
    /// what follows any intent of its window. `None` without it, or while it waits for the
    /// application.
    pub(crate) fn with_design<R>(&mut self, change: impl FnOnce(&mut AppState) -> R) -> Option<R> {
        if self.design_waits() {
            return None;
        }
        let design = &mut self.design.as_mut()?.state;
        let result = change(design);
        design.after_intent();
        self.after_design();
        Some(result)
    }

    /// An intent of the window of design: the toggle and its close button end the design mode,
    /// the others go to the application of design. None while it waits for the application.
    pub(crate) fn dispatch_design(&mut self, intent: Intent) {
        if self.design_waits() {
            return;
        }
        match intent {
            Intent::ToggleDesign | Intent::CloseDesign => self.leave_design(),
            // The images of both windows.
            Intent::RefreshImages => self.refresh_images(),
            // Only the application sees both the models and the data.
            Intent::Save => {
                // Data held back by the configuration take the form of the model to write.
                self.follow_model_alone();
                let asked = self.model_leaves_data() && !self.design_shows_dialog();
                let Some(session) = &mut self.design else {
                    return;
                };
                if asked {
                    session.state.dialog = Some(DialogKind::SaveDataWithModel);
                } else {
                    session.state.dispatch(Intent::Save);
                    self.after_design();
                }
            }
            Intent::SaveModelAndData | Intent::SaveModelOnly => {
                let Some(session) = &mut self.design else {
                    return;
                };
                if session.state.dialog != Some(DialogKind::SaveDataWithModel) {
                    return;
                }
                session.state.dialog = None;
                if self.save_model() && intent == Intent::SaveModelAndData {
                    self.save_all(false);
                }
            }
            intent => {
                if let Some(session) = &mut self.design {
                    session.state.dispatch(intent);
                }
                self.after_design();
            }
        }
    }

    /// `true` while a dialog is shown over the window of design.
    fn design_shows_dialog(&self) -> bool {
        self.design().is_some_and(AppState::dialog_shown)
    }

    /// Writes the model and the configuration of the application of design. `false` if the model
    /// could not be: the data that follow it must then wait. Its window shows what could not be
    /// written, and comes to the front.
    pub(crate) fn save_model(&mut self) -> bool {
        let Some(session) = &mut self.design else {
            return false;
        };
        session.state.save_all(false);
        if session.state.is_modified() {
            session.questions += 1;
        }
        (session.state.app.as_ref()).is_some_and(|app| !app.is_model_to_write())
    }

    /// Ends the design mode once the application of design asked to close; or, when the main
    /// window is closing, goes on with the question of the application. That closing is given up
    /// when the dialog of the application of design is answered Annuler, or its saving failed.
    pub(crate) fn after_design(&mut self) {
        // The model may have just been written: noted before its window goes.
        self.sync_preview();
        // Those of the sources just declared: the window of design may be about to go.
        self.create_data_files();
        let Some(session) = &mut self.design else {
            return;
        };
        if session.state.quit_requested {
            if session.closing == Closing::Models {
                // Kept until the answer on the data, which may be Annuler.
                session.state.quit_requested = false;
                session.state.dialog = None;
                session.closing = Closing::Data;
                self.request_close();
            } else {
                self.end_design();
            }
        } else if session.closing == Closing::Models
            && session.state.dialog != Some(DialogKind::UnsavedChanges)
        {
            session.closing = Closing::No;
        }
    }

    /// The closing of the main window asked while in design mode: the question of the models
    /// first. `true` if the closing waits for it (they have unsaved changes, and the question is
    /// not answered yet).
    pub(crate) fn close_design_first(&mut self) -> bool {
        let Some(session) = &mut self.design else {
            return false;
        };
        if session.closing == Closing::Data || !session.state.is_modified() {
            session.closing = Closing::Data;
            return false;
        }
        session.closing = Closing::Models;
        session.request_close();
        true
    }

    /// After each intent: the closing of the main window, once its question on the data is
    /// answered, ends the design mode, or is given up and leaves the window of design as it was.
    pub(crate) fn settle_design_closing(&mut self) {
        self.drop_trial();
        if !self.design_waits() {
            return;
        }
        if self.quit_requested {
            self.end_design();
        } else if self.dialog != Some(DialogKind::UnsavedChanges)
            // Enregistrer may wait for the file of a source without location.
            && self.waiting.is_none()
            && let Some(session) = &mut self.design
        {
            session.closing = Closing::No;
        }
    }

    fn end_design(&mut self) {
        self.design_views = self.current_design_views();
        self.design = None;
        info!("design mode left");
        if !self.quit_requested {
            self.open_again();
        }
    }

    /// The language of the application changed: the application of design follows, if it
    /// offers it.
    pub(crate) fn design_follows_language(&mut self, language: &str) {
        if let Some(session) = &mut self.design {
            session
                .state
                .dispatch(Intent::SetLanguage(language.to_owned()));
        }
    }

    /// Brings the application of design up to date at the beginning of a frame, as the
    /// application.
    pub(crate) fn prepare_design(&mut self) {
        if let Some(session) = &mut self.design {
            session.state.prepare();
        }
    }

    /// `true` if the closing of the main window needs a question: the data, or the models in
    /// design mode, have unsaved changes, or the data do not follow the model of the file yet.
    pub fn close_needs_question(&self) -> bool {
        self.is_modified()
            || self.design().is_some_and(AppState::is_modified)
            || self.data_behind_model()
    }
}

#[cfg(test)]
mod tests;
