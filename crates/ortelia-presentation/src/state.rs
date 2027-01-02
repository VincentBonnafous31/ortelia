//! The state of the application shown by the interface, and what the interface reads of it.

mod choosing;
mod dialogs;
mod dispatch;
mod opening;
mod refresh;

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

use ortelia_config::{CheckedView, TableDocument};
use ortelia_model::condition::reach;
use ortelia_model::metamodel::Model;
use ortelia_model::store::ObjectId;
use ortelia_model::validation::Edits;
use ortelia_service::app::{AppContext, OpenError, SaveError};
use ortelia_service::icons::LoadedIcon;

use crate::broker::Broker;
use crate::chart::ChartRef;
use crate::form::FormRef;
use crate::images::{ImageFiles, Images};
use crate::labels::LabelLookup;
use crate::language::Initial;
use crate::layout::{LayoutNode, ViewContent, WindowLayout};
use crate::session::{SessionFile, ViewSession};
use crate::sources::FileRequest;
use crate::table::{TableRef, TableView};
use crate::texts::{Catalog, TextLanguage};
use crate::tree::TreeRef;
use crate::units::{UnitChoices, UnitMenu, UnitsInForce};
use crate::validation::ValidationState;
use crate::windows::WindowGeometry;
use crate::{
    UiTexts, actions, broker, chooser, creator, design, form, image_chooser, menu, model_import,
    preview, problems, sources, sync, units,
};
use opening::{check_constraint_messages, check_source_labels};

pub(crate) use dialogs::DialogKind;
pub use dialogs::{DialogButton, DialogViewModel};
pub(crate) use opening::{
    bounded_window_size, chosen_locations, declared_size, declared_state, form_session,
    restore_form, source_sessions,
};

/// The object at `data`, single containment references from the root, each step taking the
/// first child; `None` if an object of the path is missing. The start object of a tree, and the
/// holder of the list of a table.
pub(crate) fn object_at_path(
    store: &ortelia_model::store::Store,
    data: &[ortelia_model::metamodel::RefId],
) -> Option<ObjectId> {
    reach(store, store.root()?, data, &Edits::default())
}

/// The title of the window when no application could be opened.
const DEFAULT_TITLE: &str = "Ortelia";
/// The initial size of the window, when `app.json` does not give it.
pub(crate) const DEFAULT_SIZE: (f32, f32) = (1000.0, 700.0);

/// The main window: its title and its initial size.
#[derive(Debug, Clone, PartialEq)]
pub struct WindowViewModel {
    /// Title requested from the operating system for the native window: the title of the
    /// application in the current language, preceded by `*` while it has unsaved changes.
    pub title: String,
    /// Initial size, in points.
    pub width: f32,
    pub height: f32,
}

/// What the main window shows.
pub enum MainContent<'a> {
    /// The layout of the window: its splits and views. The widget of a view is read by
    /// [`AppState::view`].
    Layout(&'a LayoutNode),
    /// An application that declares no content, whose window shows only its menu bar; or no
    /// application, and only the dialog of the error.
    Nothing,
}

/// The widget of a view, as the user interface reads it.
pub enum ViewRef<'a> {
    Table(TableRef<'a>),
    Form(FormRef<'a>),
    Tree(TreeRef<'a>),
    Chart(ChartRef<'a>),
    /// Nothing to draw.
    Empty,
}

/// The state of the application shown by the user interface.
#[derive(Debug)]
pub struct AppState {
    pub(crate) window: WindowViewModel,
    /// `None` if the opening failed.
    pub(crate) app: Option<OpenedApp>,
    pub(crate) dialog: Option<DialogKind>,
    /// The error of the opening, `None` if the application is opened.
    open_error: Option<OpenError>,
    /// The lines of `open_error` in the language of the texts, for its dialog; rendered by
    /// `refresh_texts`.
    open_lines: Vec<String>,
    /// The catalogs of the texts of Ortelia.
    pub(crate) catalog: Catalog,
    /// The language of the texts of Ortelia: that of the current language, or, without
    /// application, that of the saved language or of the system.
    pub(crate) text_language: TextLanguage,
    /// The texts below are rendered in `text_language` by `refresh_texts`, at the opening and
    /// at each change of language; the dialog borrows them.
    pub(crate) texts: UiTexts,
    /// The errors of the sources that failed, one per line.
    pub(crate) source_errors: Vec<String>,
    /// The errors of the last Save, and their lines in the language of the texts.
    pub(crate) save_errors: Vec<SaveError>,
    save_lines: Vec<String>,
    /// The warnings: configuration, missing labels.
    pub(crate) warnings: Vec<String>,
    /// The text of the status bar: the number of warnings; `None` without warning.
    status_bar: Option<String>,
    /// The number of validation errors, as the status bar shows it; `None` without error.
    validation_count: Option<String>,
    /// The lines of the dialog of the validation errors while it is open: the first problems,
    /// rendered at its opening, then at each change of language or of revision.
    validation_lines: Vec<String>,
    pub(crate) quit_requested: bool,
    /// The last size of the window given by the interface, as received: not kept within
    /// bounds, so that the interface, which compares it to the real size, sends it only once.
    pub(crate) reported_size: Option<(f32, f32)>,
    /// The session state file, for an application opened with its session state.
    pub(crate) session_file: Option<PathBuf>,
    /// The deletion that waits for the answer of its dialog, and the text of the dialog, in the
    /// language of the texts.
    pub(crate) pending_deletion: Option<actions::PendingDeletion>,
    /// The view whose deletion waits for the answer of its dialog, in design mode.
    pub(crate) pending_removal: Option<String>,
    pub(crate) deletion_lines: Vec<String>,
    /// The lines of the dialogs of the sources (`SaveSourceFirst`, `SourceOpenFailed`), in
    /// the language of the texts.
    pub(crate) dialog_lines: Vec<String>,
    /// The file that could not be read, for its dialog.
    pub(crate) open_failure: Option<sources::OpenFailure>,
    /// The file request that waits for its answer, and what waits with it.
    pub(crate) waiting: Option<(FileRequest, sources::Pending)>,
    /// The folder of the last image imported, where the next file request for an image starts.
    pub(crate) import_folder: Option<PathBuf>,
    /// The folder of the last export, where the next one starts.
    pub(crate) export_folder: Option<PathBuf>,
    /// The settings of the library of icons, kept from one dialog of images to the next.
    library: image_chooser::LibrarySettings,
    /// The application of design, while the design mode is on.
    pub(crate) design: Option<Box<design::DesignSession>>,
    /// `true` for the application of design itself.
    pub(crate) is_design: bool,
    /// The preferred languages of the system, given at the opening: those of the application
    /// of design when it does not offer the current language.
    pub(crate) system_languages: Vec<String>,
    /// The window of the last gesture, where a dialog opens; `None` for the main one.
    pub(crate) acting_window: Option<String>,
    /// The size and position of the window of design given last, or restored from the session
    /// state; `None` before.
    pub(crate) design_window: Option<WindowGeometry>,
    /// The state of the views of the window of design, as it was when last closed or restored from
    /// the session state: the sizes of the lists of its forms; `None` before.
    pub(crate) design_views: Option<Vec<ViewSession>>,
    /// The preview of the models edited, from the design mode until the application follows the
    /// model of the file again.
    pub(crate) preview: Option<Box<preview::Preview>>,
    /// Why the application does not follow the models, for both windows, and the lines of its
    /// dialog in the language of the texts.
    pub(crate) stale: Option<Arc<preview::Stale>>,
    pub(crate) stale_lines: Vec<String>,
    /// The number of values absent from the preview, as the status bar shows it.
    pub(crate) lost_text: Option<String>,
    /// The writing that waits for the answer of the dialog `SaveModelWithData`.
    pub(crate) pending_save: Option<preview::SaveStep>,
    /// The declarations that the application followed at the end of the last design mode;
    /// `None` for those of its opening.
    pub(crate) followed_files: Option<preview::ModelFiles>,
    /// `true` if the application could not follow the model of the file at that end: a warning
    /// says it.
    pub(crate) left_behind: bool,
    /// See [`AppState::generation`] and [`AppState::window_resize`].
    pub(crate) generation: u64,
    pub(crate) window_resize: Option<WindowResize>,
    /// See [`AppState::icons_generation`].
    pub(crate) icons_generation: u64,
    /// The application that does not open, if the window of design can show its files; then,
    /// while they are corrected there, until the application is shown.
    pub(crate) repair: Option<Box<design::Repair>>,
}

/// A size that the main window must take: that of `app.json` changed in design mode.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WindowResize {
    /// Grows at each demand: the interface obeys each one once.
    pub number: u64,
    pub width: f32,
    pub height: f32,
}

#[derive(Debug)]
pub(crate) struct OpenedApp {
    pub(crate) context: AppContext,
    /// The splits and views of the windows, with the tables.
    pub(crate) layout: WindowLayout,
    /// What the views were just after their construction, before any setting of the user: what
    /// `app.json` declares, to know what a new configuration changes.
    pub(crate) declared: SessionFile,
    /// The icons that the views were built with: the context may get others before the views are
    /// built again.
    pub(crate) icons: Arc<[LoadedIcon]>,
    /// The images of the files that the objects designate.
    pub(crate) images: ImageFiles,
    /// The routes of the events between the widgets of the views.
    pub(crate) broker: Broker,
    /// The current language, one of `languages`.
    pub(crate) language: String,
    /// The language wanted, and whether the user chose it, in the menu or in a former session:
    /// the current one, or another that the configuration edited in design mode no longer has,
    /// taken again if it comes back.
    pub(crate) wanted: Initial,
    /// The units that the user chose.
    pub(crate) units: UnitChoices,
    /// The menus of the quantities of the model, with their texts and the units shown.
    pub(crate) unit_menus: Vec<UnitMenu>,
    /// The keys of the labels missing in the current language, in the order found. Kept as
    /// keys: their warnings are rendered in the language of the texts.
    pub(crate) missing_labels: Vec<String>,
    /// The title of the window in the current language, without the asterisk.
    pub(crate) title: String,
    /// For each source, in the order of `sources`, `true` while it has unsaved changes. Once
    /// modified, a source stays so until it is written, read again or emptied: a change brought
    /// back to its value still counts.
    pub(crate) modified: Vec<bool>,
    /// The revision of the document at which `modified` was last computed: the journal is read
    /// again only for a new revision, and only for the sources not modified yet.
    checked_at: u64,
    /// The creation of the files of the sources to create was tried: those that still have none
    /// wait for Enregistrer.
    pub(crate) creation_tried: bool,
    /// `true` while the application follows a model not saved: no source is read (module
    /// `preview`).
    pub(crate) reads_blocked: bool,
    /// The objects that hold the branch of a modified source, marked by the tree.
    modified_holders: Vec<ObjectId>,
    /// The actions of `app.json`, by their index in `CheckedApp::actions`, then those of the
    /// default menu bar, with their texts.
    pub(crate) actions: Vec<actions::Action>,
    /// The entries of the menu bar: declared, or the default ones.
    pub(crate) menu_bar: Vec<ortelia_config::CheckedMenuEntry>,
    /// The texts of the labels of the declared menus in the current language, by key.
    pub(crate) menu_labels: HashMap<String, String>,
    /// The validation problems of the document, at its current revision.
    pub(crate) validation: ValidationState,
    /// The document of the problems, if a view shows it: built from `validation`, again at each
    /// revision validated and at each change of language.
    pub(crate) problems: Option<problems::ProblemsDocument>,
    /// The children by class, the labels and the icons of the tree of each chooser, by the index
    /// of the chooser.
    pub(crate) chooser_trees: Vec<chooser::ChooserTree>,
    /// The choosers of the paths, by class.
    path_choosers: chooser::PathChoosers,
    /// The choice dialog open, if any.
    pub(crate) chooser: Option<chooser::ChooserState>,
    /// The dialog of images open, if any: alone too.
    pub(crate) image_chooser: Option<image_chooser::ImageChooserState>,
    /// The creators, by their index in `CheckedApp::creators`: their titles, and their lists.
    creators: Vec<form::CreatorEntry>,
    /// The creation dialog open, if any: never with a choice dialog.
    creator: Option<creator::CreatorState>,
    /// The dialog of a synchronization, if it is open: alone too.
    pub(crate) sync: Option<sync::SyncState>,
    /// The dialog that creates a model from a file, if it is open: alone too.
    pub(crate) model_import: Option<model_import::ModelImportState>,
    /// Whether the action `ToggleDesign` applies: the root model has a file to edit, or this is
    /// the application of design, where it leaves the design mode.
    pub(crate) can_toggle_design: bool,
}

impl OpenedApp {
    /// The views of the application of `context`, in the language `initial` and the units
    /// `units`: at its opening,
    /// and when the preview rebuilds it.
    pub(crate) fn new(
        context: AppContext,
        initial: Initial,
        units: UnitChoices,
        catalog: &Catalog,
    ) -> OpenedApp {
        let app = context.app();
        let model = context.document().model();
        let text_language = TextLanguage::of(&initial.language);
        let mut lookup = LabelLookup::new(&app.labels, model, &initial.language)
            .with_units(UnitsInForce::new(app, &units))
            .with_texts((catalog, text_language));
        let problem_labels = problems::labels(catalog, text_language, &initial.language);
        let layout = WindowLayout::build(app, model, &mut lookup, &problem_labels);
        let declared = declared_state(app, model, &layout);
        let title = window_title(app, &mut lookup);
        let (actions, menu_bar) = actions::Action::all(app, &mut lookup);
        let menu_labels = menu::menu_labels(app, &mut lookup);
        let texts = (catalog, text_language);
        let unit_menus = units::unit_menus(app, &units, model, &mut lookup, texts);
        let chooser_trees = chooser::ChooserTree::all(app, model, &layout, &mut lookup);
        let path_choosers = chooser::PathChoosers::new(app, model);
        let mut creators = creator::entries(app, model, &mut lookup);
        creator::refresh_entries(&mut creators, &context);
        check_constraint_messages(model, &mut lookup);
        check_source_labels(app, &mut lookup);
        let missing_labels = lookup.missing().to_vec();

        let can_toggle_design = context.can_design();
        let source_count = context.sources().len();
        let images = ImageFiles::default();
        let mut validation = ValidationState::default();
        validation.refresh(&context, &images);
        // Built only if a view shows it.
        let shows_problems = app.views().into_iter().any(|view| {
            matches!(view, CheckedView::Table(table) if table.document == TableDocument::Problems)
        });
        let problems = shows_problems.then(|| {
            problems::ProblemsDocument::new().rebuild(&problems::Sources {
                app,
                store: context.document().store(),
                validation: &validation,
                language: &initial.language,
                units: &units,
                catalog,
                text_language,
            })
        });
        OpenedApp {
            broker: Broker::new(&app.channels),
            icons: context.configuration().icons,
            images,
            context,
            layout,
            declared,
            language: initial.language.clone(),
            wanted: initial,
            units,
            unit_menus,
            missing_labels,
            title,
            modified: vec![false; source_count],
            checked_at: 0,
            creation_tried: false,
            reads_blocked: false,
            modified_holders: Vec::new(),
            actions,
            menu_bar,
            menu_labels,
            validation,
            problems,
            chooser_trees,
            path_choosers,
            chooser: None,
            image_chooser: None,
            creators,
            creator: None,
            sync: None,
            model_import: None,
            can_toggle_design,
        }
    }
}

impl OpenedApp {
    /// Reads again the files of images that changed on the disk, and the folder of the dialog of
    /// images open.
    pub(crate) fn refresh_images(&mut self) {
        if let Some(state) = &mut self.image_chooser {
            state.refresh(&self.context);
        }
        self.images.refresh();
    }

    /// The images of its objects.
    fn images(&self) -> Images<'_> {
        Images::new(&self.images, &self.context)
    }

    /// The units in which its values are shown.
    pub(crate) fn units_in_force(&self) -> UnitsInForce<'_> {
        UnitsInForce::new(self.context.app(), &self.units)
    }

    /// `form`, with the problems of its object and their texts.
    fn validated<'a>(&'a self, form: FormRef<'a>) -> FormRef<'a> {
        form.validation(
            &self.validation,
            &self.context.app().labels,
            &self.language,
            self.units_in_force(),
        )
    }

    /// `true` if a form has changes to apply.
    pub(crate) fn form_modified(&self) -> bool {
        let store = self.context.document().store();
        self.layout.forms().any(|form| form.read(store).modified())
    }
}

impl AppState {
    /// The current language, a code of `languages`; `None` without application.
    pub fn language(&self) -> Option<&str> {
        self.app.as_ref().map(|app| app.language.as_str())
    }

    /// A number that changes each time the design mode builds the application again: the
    /// interface then forgets what it keeps of its layout.
    pub fn generation(&self) -> u64 {
        self.generation
    }

    /// A number that changes each time the design mode changes the icons: the interface then
    /// registers them again.
    pub fn icons_generation(&self) -> u64 {
        self.icons_generation
    }

    /// The last size asked to the main window because `app.json` declares another one; `None`
    /// before the first.
    pub fn window_resize(&self) -> Option<WindowResize> {
        self.window_resize
    }

    /// The icons of the application, in the order of `icons`: an [`IconId`](crate::IconId) of an
    /// [`ObjectIcon`](crate::ObjectIcon) is an index here. Empty when the application did not
    /// open. The interface registers their bytes once per [`AppState::icons_generation`].
    pub fn icons(&self) -> &[LoadedIcon] {
        self.app.as_ref().map_or(&[], |app| app.context.icons())
    }

    /// The fixed texts of Ortelia, in the current language.
    pub fn texts(&self) -> &UiTexts {
        &self.texts
    }

    /// The user interface only gets a shared reference: like a `const&` in C++, it cannot
    /// modify the view-model, which therefore needs no setters.
    pub fn window(&self) -> &WindowViewModel {
        &self.window
    }

    /// Brings the indexes up to date, at the beginning of a frame. A table whose selection lost
    /// objects removed from the document sends its new selection.
    pub fn prepare(&mut self) {
        self.prepare_design();
        let Some(OpenedApp {
            context,
            layout,
            broker,
            problems,
            ..
        }) = &mut self.app
        else {
            return;
        };
        // Three fields borrowed apart: the document read, the layout changed, the broker read.
        let document = context.document();
        let problems = problems.as_ref().map(problems::ProblemsDocument::document);
        // All the widgets first, then the events.
        let events = layout.prepare(document, problems);
        let has_events = !events.is_empty();
        for (source, event) in events {
            // Delivered only: the tab stacks keep their tab, the user selected nothing.
            if let Some(channel) = broker.sent_by(&source) {
                broker::deliver(layout, document.store(), channel, Some(&source), &event);
            }
        }
        if has_events {
            // An event may have given its list to a table, whose rows are not computed yet. Nothing
            // more is sent: a selection received holds only objects of the list.
            layout.prepare(document, problems);
        }
        // A form whose object or document changed since its last intent shows the right cells,
        // with the analysis of the revision (validated once per revision).
        self.refresh_validation();
        self.refresh_forms();
    }

    /// The first form view that waits for the answer of the dialog of the unapplied changes:
    /// the forms that wait are answered one after the other. The dialog is not stored: it is
    /// shown as long as a form waits, whatever delivered the selection it keeps.
    fn waiting_form(&self) -> Option<&str> {
        let app = self.app.as_ref()?;
        app.layout
            .views()
            .into_iter()
            .find(|view| match &view.content {
                ViewContent::Form(form) => form.is_pending(),
                _ => false,
            })
            .map(|view| view.id())
    }

    /// What the main window shows.
    pub fn content(&self) -> MainContent<'_> {
        match self.app.as_ref().and_then(|app| app.layout.root.as_ref()) {
            Some(layout) => MainContent::Layout(layout),
            None => MainContent::Nothing,
        }
    }

    /// The titles of the tabs of the tab stack `stack`, in order; empty if there is none.
    pub fn tab_titles(&self, stack: &str) -> Vec<String> {
        let titles = |app: &OpenedApp| {
            let stack = app.layout.tab_stack(stack)?;
            Some(stack.titles(app.context.document().store()))
        };
        self.app.as_ref().and_then(titles).unwrap_or_default()
    }

    /// The widget of the view `id`, in any window; `None` without application, or if no window has
    /// such a view.
    pub fn view(&self, id: &str) -> Option<ViewRef<'_>> {
        let app = self.app.as_ref()?;
        let view = app.layout.view(id)?;
        Some(match &view.content {
            ViewContent::Table(table) => {
                let read = (table.read(app.table_document(table)?))
                    .booleans([&self.texts.value_true, &self.texts.value_false]);
                ViewRef::Table(match table.document() {
                    TableDocument::App => read.images(app.images()),
                    TableDocument::Problems => read,
                })
            }
            ViewContent::Form(form) => {
                let read_only = shows_read_only(&app.context, form);
                let form = form
                    .read(app.context.document().store())
                    .read_only(read_only)
                    .creators(&app.creators)
                    .images(app.images())
                    .menus(self.node_builder(false))
                    .texts(&self.catalog, self.text_language);
                ViewRef::Form(app.validated(form))
            }
            ViewContent::Tree(tree) => ViewRef::Tree(
                tree.read(app.context.document())
                    .validation(&app.validation)
                    .modified(&app.modified_holders)
                    .images(app.images()),
            ),
            ViewContent::Chart(chart) => {
                let store = app.context.document().store();
                ViewRef::Chart(chart.read(store, &self.catalog, self.text_language))
            }
            ViewContent::Empty => ViewRef::Empty,
        })
    }

    /// The text of the status bar: the number of warnings; `None` without warning. The status
    /// bar also has [`AppState::validation_count`], [`AppState::preview_stale`] and
    /// [`AppState::preview_lost`]; without any of them, it is not shown.
    pub fn status_bar(&self) -> Option<&str> {
        self.status_bar.as_deref()
    }

    /// The number of validation errors, as the status bar shows it after the warnings:
    /// `✖ 2 erreurs`; `None` without error.
    pub fn validation_count(&self) -> Option<&str> {
        self.validation_count.as_deref()
    }

    /// Changes the document of the application by `change`, outside the user interface: for the
    /// programs of measure (`table-bench`), which time the `prepare` that follows. Nothing else
    /// follows until then. Nothing without an application.
    #[doc(hidden)]
    pub fn change_document(&mut self, change: impl FnOnce(&mut ortelia_model::document::Document)) {
        if let Some(app) = &mut self.app {
            change(app.context.document_mut());
        }
    }

    /// The partial model compiled from the models of Ortelia that the document holds (the model
    /// the editor of models edits), at the revision validated: its sound elements compiled, its
    /// faulty ones left out. `None` without such a model. It serves the analysis of the
    /// document, never to run an application.
    pub fn analysis_model(&self) -> Option<&Arc<Model>> {
        self.app.as_ref()?.validation.analysis_model()
    }

    /// `true` while the application has changes that its files do not hold yet: the branch of a
    /// loaded source changed since it was read or last written. The unapplied copy of a form
    /// does not count: it is not in the document.
    pub fn is_modified(&self) -> bool {
        self.app.as_ref().is_some_and(OpenedApp::is_modified)
    }

    /// `true` once the user asked to quit: the interface closes the window.
    pub fn quit_requested(&self) -> bool {
        self.quit_requested
    }

    /// The errors of an opening that failed, for the standard error and the log.
    pub fn open_errors(&self) -> Vec<String> {
        self.open_error
            .as_ref()
            .map(OpenError::lines)
            .unwrap_or_default()
    }

    /// The exit code of the program: 1 if the application could not be opened, 0 otherwise,
    /// whatever the way the window is closed.
    pub fn exit_code(&self) -> u8 {
        if self.app.is_some() { 0 } else { 1 }
    }
}

/// The title of the window in the language of `lookup`: the text of the key of `window`, or
/// `#key#`, else the name of the application, as it is.
fn window_title(app: &ortelia_config::CheckedApp, lookup: &mut LabelLookup<'_>) -> String {
    match &app.window.title {
        Some(key) => lookup.key(key),
        None => app.name.clone(),
    }
}

impl OpenedApp {
    /// The document that the table `table` shows: that of the application, or that of the
    /// problems; `None` for a table of the problems that has none (cannot happen: it is built
    /// when a view shows it).
    fn table_document(&self, table: &TableView) -> Option<&ortelia_model::document::Document> {
        match table.document() {
            TableDocument::App => Some(self.context.document()),
            TableDocument::Problems => self.problems.as_ref().map(|p| p.document()),
        }
    }
}

/// `true` if the form `form` shows an object of a source in read-only mode: none of its fields
/// can be edited, and an intent that would change one is ignored.
fn shows_read_only(context: &AppContext, form: &form::FormView) -> bool {
    form.read(context.document().store())
        .object()
        .is_some_and(|obj| context.is_read_only(obj))
}

#[cfg(test)]
mod tests;
