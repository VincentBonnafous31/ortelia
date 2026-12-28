//! Layer 3: the presentation layer. It computes *what* to display (view-models, selection
//! broker, intents, labels, formats, session state, design mode) without knowing *how* it is
//! drawn. User interfaces (`ortelia-ui-*`) only read the view-models and draw them.
//!
//! This crate must never depend on a UI library: everything here is tested without a window.
//!
//! Each frame has three steps: [`AppState::prepare`] (brings the indexes up to date), the
//! drawing, which only reads the state (`&AppState`) and gathers intents, then
//! [`AppState::dispatch`] of each intent. Reading and writing apart: the interface never holds
//! a reference to the state while changing it, which is what the borrow checker of Rust asks.

mod actions;
pub mod broker;
mod chooser;
mod configuration;
mod creator;
mod design;
pub mod fold;
pub mod form;
pub mod format;
pub mod grid;
mod icon_names;
mod image_chooser;
mod images;
mod label_sync;
pub mod labels;
mod language;
pub mod layout;
mod layout_editor;
mod menu;
mod menu_bar_copy;
mod menu_entries;
mod object_icon;
mod object_label;
mod prefill;
mod preview;
mod problems;
mod renames;
mod selection;
pub mod session;
mod shown;
mod sources;
pub mod table;
mod texts;
pub mod tree;
mod validation;
mod view_config;
mod view_moves;

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use ortelia_config::{MAX_WINDOW_SIZE, MIN_WINDOW_SIZE, SetId, SourceOp, TableDocument};
use ortelia_model::draft::Draft;
use ortelia_model::message::{ToUserMessage, UserMessage};
use ortelia_model::metamodel::Model;
use ortelia_service::app::{AppContext, OpenError, SaveError, SourceLocation, SourceStatus};
use ortelia_service::builtin::DESIGN_MODEL_SOURCE;
use ortelia_service::fs::same_file;

use label_sync::Followed;

pub use actions::ActionShortcut;
pub use broker::{Event, EventKind};
pub use form::{
    AddButton, AddLine, Banner, CalendarDay, CalendarViewModel, CellProblems, ContentCell,
    ContentForm, ContentId, ContentLine, ContentPath, ContentTree, CreationField, CreatorButton,
    DetailContent, DropMark, DropPlace, FieldCell, FieldKind, FieldValue, FormCell, FormGrid,
    FormIntent, FormLayout, FormProblemSet, FormProblems, FormRef, FormTab, LinkCell, LinkEntry,
    LinkTarget, MenuBarButton, Owner, Resolution, RevealedRow, RowField, RowForm, RowIcons,
    RowLine, Slot, TableButtons, TableCell, TableColumn, TableDetail, TabsCell, TabsKey,
    TabsLayout, TreeAction, TreeArrow, TreeButtons, TreeDetail, TreePointer,
};
pub use format::Cell;
pub use grid::{ColumnWidths, Grid, Placement};
pub use label_sync::{LabelGroup, LabelGroupRef, LabelSyncIntent, LabelSyncRef};
pub use layout::{LayoutNode, SplitNode, TabStackNode, ViewNode};
pub use menu::{MenuNode, WindowShortcut};
use sources::same_name;
pub use sources::{FileMode, FileRequest};
// Re-exported, so that the user interfaces need not depend on `ortelia-config` nor on
// `ortelia-model`.
pub use chooser::{ChooserButton, ChooserIntent, ChooserRef};
pub use creator::{CreatorIntent, CreatorRef};
pub use design::DesignWindow;
pub use image_chooser::{
    ImageCell, ImageChooserIntent, ImageChooserRef, ImageColor, ImageLibraryRef, ImageTab,
    LibraryIntent, OpenRequest,
};
pub use images::FileImage;
pub use object_icon::{IconImage, ObjectIcon};
pub use ortelia_config::{
    Align, Corner, Direction, IconId, MAX_COLUMN_WIDTH, MIN_COLUMN_WIDTH, Shortcut, ShortcutKey,
};
pub use ortelia_model::document::OwnedValue;
pub use ortelia_model::metamodel::{AttrId, ClassId, RefId};
pub use ortelia_model::store::ObjectId;
use ortelia_model::validation::Feature;
pub use ortelia_model::validation::Severity;
pub use ortelia_service::icons::LoadedIcon;
pub use ortelia_service::images::ImageError;
pub use table::{CELL_ICON_ROOM, CellView, Column, TableIntent, TableRef, TableView};
pub use tree::{NodeView, TreeIntent, TreeRef, TreeView};

pub use layout_editor::{ArrangeIntent, ArrangeTexts, ChildrenLayout, FirstViewButton, Side};
pub use view_config::{
    ActionBox, ActionKey, ActionLine, ActionPlace, Choice, Choices, DataFile, FileSetting,
    SharedWith, ViewBand, ViewConfigIntent, ViewConfigRef, ViewConfigTexts, ViewKind, ViewSettings,
};
pub use view_moves::{Area, ContentPlace, DropTarget};

use broker::Broker;
use images::{ImageFiles, Images};
use labels::LabelLookup;
use language::Initial;
use layout::{ViewContent, WindowLayout};
use session::{
    ContainerSession, SessionFile, SourceSession, SplitSession, TabsSession, TreeSession,
    ViewSession, WindowSession,
};
pub use texts::TextLanguage;
use texts::{Catalog, Message};
use validation::ValidationState;

/// The object at `data`, single containment references from the root, each step taking the
/// first child; `None` if an object of the path is missing. The start object of a tree, and the
/// holder of the list of a table.
pub(crate) fn object_at_path(
    store: &ortelia_model::store::Store,
    data: &[ortelia_model::metamodel::RefId],
) -> Option<ObjectId> {
    let mut obj = store.root()?;
    for &reference in data {
        obj = *store.children(obj, reference).first()?;
    }
    Some(obj)
}

/// The title of the window when no application could be opened.
const DEFAULT_TITLE: &str = "Ortelia";
/// The initial size of the window, when `app.json` does not give it.
const DEFAULT_SIZE: (f32, f32) = (1000.0, 700.0);
/// The number of lines a dialog shows at most; then, the number of the others.
const MAX_DIALOG_LINES: usize = 20;
/// The number of problems the dialog of the validation errors shows at most.
const MAX_VALIDATION_LINES: usize = 100;

/// The fixed texts of Ortelia in the current language, rendered once per language: the
/// interface reads them at each frame. The details of the errors come from the lower layers,
/// in English.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UiTexts {
    pub title_open_failed: String,
    pub title_sources_failed: String,
    pub title_warnings: String,
    pub button_quit: String,
    pub button_repair: String,
    pub button_continue: String,
    pub button_close: String,
    /// The hint of the field of the filter of a table.
    pub filter_hint: String,
    /// The tooltip of the button that clears the filter.
    pub clear_filter: String,
    /// The menu « Fichier ».
    pub menu_file: String,
    /// The menu « Affichage ».
    pub menu_view: String,
    /// Its submenu « Langue ».
    pub menu_language: String,
    pub button_apply: String,
    pub button_cancel: String,
    pub button_discard: String,
    /// The names of the list of the classes and of the buttons of a row of a content.
    pub content_class: String,
    pub content_add: String,
    pub content_remove: String,
    pub content_move_up: String,
    pub content_move_down: String,
    /// The buttons that move the node selected of a tree into the previous one, or out of the one
    /// that holds it.
    pub content_enter: String,
    pub content_leave: String,
    /// The button that writes the default menu bar, and its tooltip.
    pub menu_bar_default: String,
    pub menu_bar_default_tip: String,
    /// The buttons of the choice dialog, and the name of the button of a field that opens it.
    pub chooser_choose: String,
    pub chooser_cancel: String,
    pub chooser_open: String,
    /// In a form view without class that shows no object.
    pub form_select_object: String,
    /// The button of the creation dialog that creates.
    pub creator_create: String,
    /// The buttons of the dialog of images, and its text without image.
    pub image_import: String,
    pub image_edit: String,
    pub image_none: String,
    /// Its two tabs, and the texts of that of the library.
    pub image_tab_folder: String,
    pub image_tab_library: String,
    pub image_theme: String,
    pub image_all_themes: String,
    pub image_color: String,
    pub image_color_invalid: String,
    pub image_background: String,
    pub image_background_none: String,
    pub image_background_square: String,
    pub image_background_disc: String,
    pub image_no_icon: String,
    pub image_credits: String,
    /// The dialog of the synchronization of the labels.
    pub title_sync_labels: String,
    pub sync_apply: String,
    pub sync_up_to_date: String,
    pub title_unapplied_changes: String,
    pub text_unapplied_changes: String,
    pub title_content_changed: String,
    pub text_content_changed: String,
    /// The names of the buttons of the calendar, for the accessibility.
    pub calendar: String,
    pub previous_month: String,
    pub next_month: String,
    pub calendar_month: String,
    pub calendar_year: String,
    /// The name of the empty entry of a list, which removes the value.
    pub no_value: String,
    /// The entries of the list of a boolean value of a condition: `vrai`, `faux`.
    pub value_true: String,
    pub value_false: String,
    /// The entry « parmi » of the list of the operators of a comparison.
    pub operator_among: String,
    /// The names of the triangle of a node of a tree, for the accessibility: it unfolds a
    /// folded node, and folds an unfolded one.
    pub tree_expand: String,
    pub tree_collapse: String,
    /// The name and the tooltip of the button of a tree that follows the selection.
    pub follow_selection: String,
    pub button_save: String,
    pub button_dont_save: String,
    pub title_save_failed: String,
    pub title_unsaved_changes: String,
    pub text_unsaved_changes: String,
    /// The title of the dialog that confirms a deletion, and its button.
    pub title_delete: String,
    pub button_delete: String,
    pub button_delete_clear: String,
    pub button_delete_keep: String,
    /// The title of the dialog of the validation errors.
    pub title_validation: String,
    /// The title of the dialog « Enregistrer les modifications ? », before an operation that
    /// replaces the branch of a modified source.
    pub title_save_source_first: String,
    /// The title of the dialog of a file that Ouvrir or Recharger could not read.
    pub title_source_open_failed: String,
    /// The name of the filter of the file chooser for the JSON files.
    pub filter_json: String,
    pub filter_svg: String,
    /// The status bar, and the title of its dialog, when the preview does not follow the models.
    pub preview_stale: String,
    /// The dialog of a model written alone or with the data, in the window of design.
    pub title_save_model: String,
    pub text_save_model: String,
    pub button_save_both: String,
    pub button_save_model_only: String,
    /// The dialogs of data that follow a model not saved.
    pub title_save_data: String,
    pub text_save_data: String,
    pub title_invalid_configuration: String,
    pub text_invalid_configuration: String,
    pub button_save_anyway: String,
    pub text_model_to_fix: String,
    pub text_form_first: String,
    /// The entries of the layout of the window, in design mode.
    pub arrange: ArrangeTexts,
    pub view_config: ViewConfigTexts,
}

impl UiTexts {
    fn new(catalog: &Catalog, language: TextLanguage) -> UiTexts {
        let text = |message| catalog.text(language, &message);
        UiTexts {
            title_open_failed: text(Message::OpenFailed),
            title_sources_failed: text(Message::SourcesFailed),
            title_warnings: text(Message::Warnings),
            button_quit: text(Message::Quit),
            button_repair: text(Message::Repair),
            button_continue: text(Message::Continue),
            button_close: text(Message::Close),
            filter_hint: text(Message::FilterHint),
            clear_filter: text(Message::ClearFilter),
            menu_file: text(Message::MenuFile),
            menu_view: text(Message::MenuView),
            menu_language: text(Message::MenuLanguage),
            button_apply: text(Message::Apply),
            button_cancel: text(Message::Cancel),
            button_discard: text(Message::Discard),
            content_class: text(Message::ContentClass),
            content_add: text(Message::ContentAdd),
            content_remove: text(Message::ContentRemove),
            content_move_up: text(Message::ContentMoveUp),
            content_move_down: text(Message::ContentMoveDown),
            content_enter: text(Message::ContentEnter),
            content_leave: text(Message::ContentLeave),
            menu_bar_default: text(Message::MenuBarDefault),
            menu_bar_default_tip: text(Message::MenuBarDefaultTip),
            chooser_choose: text(Message::ChooserChoose),
            chooser_cancel: text(Message::ChooserCancel),
            chooser_open: text(Message::ChooserOpen),
            form_select_object: text(Message::SelectObject),
            creator_create: text(Message::CreatorCreate),
            image_import: text(Message::ImageImport),
            image_edit: text(Message::ImageEdit),
            image_none: text(Message::ImageNone),
            image_tab_folder: text(Message::ImageTabFolder),
            image_tab_library: text(Message::ImageTabLibrary),
            image_theme: text(Message::ImageTheme),
            image_all_themes: text(Message::ImageAllThemes),
            image_color: text(Message::ImageColor),
            image_color_invalid: text(Message::ImageColorInvalid),
            image_background: text(Message::ImageBackground),
            image_background_none: text(Message::ImageBackgroundNone),
            image_background_square: text(Message::ImageBackgroundSquare),
            image_background_disc: text(Message::ImageBackgroundDisc),
            image_no_icon: text(Message::ImageNoIcon),
            image_credits: text(Message::ImageCredits),
            title_sync_labels: text(Message::SyncLabels),
            sync_apply: text(Message::SyncApply),
            sync_up_to_date: text(Message::SyncUpToDate),
            title_unapplied_changes: text(Message::UnappliedChanges),
            text_unapplied_changes: text(Message::UnappliedChangesText),
            title_content_changed: text(Message::ContentChanged),
            text_content_changed: text(Message::ContentChangedText),
            calendar: text(Message::Calendar),
            previous_month: text(Message::PreviousMonth),
            next_month: text(Message::NextMonth),
            calendar_month: text(Message::CalendarMonth),
            calendar_year: text(Message::CalendarYear),
            no_value: text(Message::NoValue),
            value_true: text(Message::ValueTrue),
            value_false: text(Message::ValueFalse),
            operator_among: text(Message::OperatorAmong),
            tree_expand: text(Message::TreeExpand),
            tree_collapse: text(Message::TreeCollapse),
            follow_selection: text(Message::FollowSelection),
            button_save: text(Message::Save),
            button_dont_save: text(Message::DontSave),
            title_save_failed: text(Message::SaveFailed),
            title_unsaved_changes: text(Message::UnsavedChanges),
            text_unsaved_changes: text(Message::UnsavedChangesText),
            title_delete: text(Message::DeleteTitle),
            button_delete: text(Message::DeleteButton),
            button_delete_clear: text(Message::DeleteClearButton),
            button_delete_keep: text(Message::DeleteKeepButton),
            title_validation: text(Message::ValidationTitle),
            title_save_source_first: text(Message::SaveSourceFirst),
            title_source_open_failed: text(Message::SourceOpenFailed),
            filter_json: text(Message::JsonFiles),
            filter_svg: text(Message::SvgFiles),
            arrange: ArrangeTexts::new(catalog, language),
            view_config: ViewConfigTexts::new(catalog, language),
            preview_stale: text(Message::PreviewStale),
            title_save_model: text(Message::SaveModel),
            text_save_model: text(Message::SaveModelText),
            button_save_both: text(Message::SaveBoth),
            button_save_model_only: text(Message::SaveModelOnly),
            title_save_data: text(Message::SaveData),
            text_save_data: text(Message::SaveDataText),
            title_invalid_configuration: text(Message::InvalidConfiguration),
            text_invalid_configuration: text(Message::InvalidConfigurationText),
            button_save_anyway: text(Message::SaveAnyway),
            text_model_to_fix: text(Message::ModelToFix),
            text_form_first: text(Message::FormFirst),
        }
    }
}

/// What the user interface asks of the application.
#[derive(Debug, Clone, PartialEq)]
pub enum Intent {
    /// An intent of the table of the view `view`, applied to that table only.
    Table { view: String, intent: TableIntent },
    /// An intent of the form of the view `view`, applied to that form only.
    Form { view: String, intent: FormIntent },
    /// An intent of the tree of the view `view`, applied to that tree only.
    Tree { view: String, intent: TreeIntent },
    /// Opens the list of the warnings.
    ShowWarnings,
    /// Opens the list of the validation problems.
    ShowValidation,
    /// Opens the reasons why the preview does not follow the models, in the window of the intent.
    ShowPreview,
    /// The answer « Enregistrer le modèle et les données » of a dialog of either window.
    SaveModelAndData,
    /// The answer « Le modèle seul » of the dialog of the window of design.
    SaveModelOnly,
    /// Closes the dialog shown.
    CloseDialog,
    /// Closes the window, and ends the program, without question nor writing: the button of the
    /// dialog of an opening that failed, and Ne pas enregistrer of that of the unsaved changes.
    Quit,
    /// Writes the sources modified since they were read or last written: the action `SaveAll`
    /// (« Fichier > Enregistrer », Ctrl+S in the default menu bar).
    Save,
    /// The answer Ouvrir en mode design of the dialog of an opening that failed.
    Repair,
    /// The answer Enregistrer quand même of the dialog of a configuration in error.
    SaveAnyway,
    /// The user asks to close the window (its close button, the action `Quit`): closed at
    /// once without unsaved changes, else after the dialog of the unsaved changes.
    RequestClose,
    /// The answer Enregistrer of the dialog of the unsaved changes: save, then close if all the
    /// writings succeeded. Ne pas enregistrer is [`Intent::Quit`], and Annuler
    /// [`Intent::CloseDialog`].
    SaveAndClose,
    /// The window has a new size, in points, while neither maximized, nor in full screen,
    /// nor minimized.
    WindowResized { width: f32, height: f32 },
    /// The window of design has a new size, in points, and a new position, when the system
    /// gives it (never under Wayland).
    DesignWindowChanged {
        width: f32,
        height: f32,
        position: Option<(f32, f32)>,
    },
    /// The user moved a separator of the split `split`: the shares of its children, in order,
    /// as the interface has them (they need not add up to 1).
    SplitResized { split: String, shares: Vec<f32> },
    /// The user chose a tab of the tab stack `stack`: that of its child `tab`.
    ShowTab { stack: String, tab: String },
    /// The user chose a language: a code of `languages`.
    SetLanguage(String),
    /// Runs the action `action` (its identifier) of the widget of the view `view`: a button of
    /// the toolbar, an entry of the context menu, a shortcut. Nothing over a dialog, nor if the
    /// action does not apply.
    Action { view: String, action: String },
    /// An answer of the dialog of a deletion that deletes: Supprimer, or, when references
    /// designate the deleted objects, Supprimer et vider les références or Supprimer et garder les
    /// identifiants. Annuler is [`Intent::CloseDialog`].
    ConfirmDelete(LinkFate),
    /// Runs the action of the window `action` (its identifier): an action on the source it
    /// names, from an entry or a shortcut. Nothing over a dialog, nor if it does not apply.
    WindowAction { action: String },
    /// The answer Enregistrer of the dialog « Enregistrer les modifications ? »: the source is
    /// saved, then the operation that waited is done. Annuler is [`Intent::CloseDialog`].
    SaveSourceFirst,
    /// The answer Ne pas enregistrer of that dialog: the operation is done without writing.
    DiscardSourceChanges,
    /// The answer of the dialog of the system to the file request `id`: the path chosen, or
    /// `None` if it was cancelled.
    FileChosen { id: u64, path: Option<PathBuf> },
    /// A click on the button `…` of the field of `feature` of `owner`, in the form of the view
    /// `view`: opens the choice dialog of the chooser that its description cites.
    OpenChooser {
        view: String,
        owner: Owner,
        feature: Feature,
    },
    /// An intent of the choice dialog open.
    Chooser(ChooserIntent),
    /// An intent of the dialog of images open.
    ImageChooser(ImageChooserIntent),
    /// The file of the request `id` (see [`AppState::open_request`]) could not be opened.
    OpenFailed { id: u64, error: ImageError },
    /// A click on the button `+` of the field of `feature` of `owner`, in the form of the view
    /// `view`: opens the creation dialog of the creator that its description cites.
    OpenCreator {
        view: String,
        owner: Owner,
        feature: Feature,
    },
    /// An intent of the creation dialog open, but for its fields, which emit intents of a form.
    Creator(CreatorIntent),
    /// The action `SyncLabels`: opens the dialog of the synchronization of the labels.
    SyncLabels,
    /// Writes the default menu bar in the configuration edited.
    WriteMenuBar,
    /// An intent of this dialog.
    LabelSync(LabelSyncIntent),
    /// The action `ToggleDesign`: enters the design mode, or leaves it.
    ToggleDesign,
    /// The close button of the window of design: leaves the design mode, after the dialog of
    /// the unsaved changes of the models if they have some.
    CloseDesign,
    /// A window of Ortelia has the focus again: the images that another program changed are read
    /// again, for both windows.
    RefreshImages,
    /// A gesture on the layout of the main window, in design mode.
    Arrange(ArrangeIntent),
    /// A gesture on the band or the configuration of the view, in design mode.
    ViewConfig {
        view: String,
        intent: ViewConfigIntent,
    },
    /// The user released a separator of the split, after having moved it: the last
    /// `SplitResized` gave its shares, which the design mode writes in `app.json`.
    SplitReleased { split: String },
    /// An intent of the window of design, for the application of design: the interface wraps in
    /// it every intent of that window.
    Design(Box<Intent>),
}

/// What a deletion makes of the non-containment references that designate the deleted objects.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinkFate {
    /// Emptied, or removed from their lists, in the transaction of the deletion; those of a
    /// read-only source become unresolved instead.
    Clear,
    /// Left unresolved, with the identifiers of their targets.
    Keep,
}

impl Intent {
    /// An intent of the table of the view `view`.
    pub fn table(view: &str, intent: TableIntent) -> Intent {
        Intent::Table {
            view: view.to_owned(),
            intent,
        }
    }

    /// An intent of the form of the view `view`.
    pub fn form(view: &str, intent: FormIntent) -> Intent {
        Intent::Form {
            view: view.to_owned(),
            intent,
        }
    }

    /// An intent of the band or of the configuration of the view `view`.
    pub fn view_config(view: &str, intent: ViewConfigIntent) -> Intent {
        Intent::ViewConfig {
            view: view.to_owned(),
            intent,
        }
    }

    /// An intent of the tree of the view `view`.
    pub fn tree(view: &str, intent: TreeIntent) -> Intent {
        Intent::Tree {
            view: view.to_owned(),
            intent,
        }
    }
}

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
    /// Nothing to draw.
    Empty,
}

/// A modal dialog: a title, lines, and its buttons. It borrows its texts from the state, like
/// [`TableRef`]: nothing is copied at each frame.
#[derive(Debug, Clone, PartialEq)]
pub struct DialogViewModel<'a> {
    pub title: &'a str,
    /// Twenty at most; a hundred for the validation problems.
    pub lines: &'a [String],
    /// The number of the other lines, as a text: `… et 5 autres`.
    pub more: Option<String>,
    /// After the lines, in a dialog that writes: the configuration would prevent the opening.
    pub warning: Option<&'a str>,
    /// From left to right; one at least.
    pub buttons: Vec<DialogButton<'a>>,
}

/// A button of a dialog: its text, and the intent of a click.
#[derive(Debug, Clone, PartialEq)]
pub struct DialogButton<'a> {
    pub text: &'a str,
    pub intent: Intent,
}

impl<'a> DialogButton<'a> {
    fn new(text: &'a str, intent: Intent) -> DialogButton<'a> {
        DialogButton { text, intent }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DialogKind {
    OpenFailed,
    SourcesFailed,
    Warnings,
    /// The writing of a source failed: the errors of the last Save.
    SaveFailed,
    /// The window was asked to close with unsaved changes.
    UnsavedChanges,
    /// The configuration edited is about to be written, and would prevent the application from
    /// opening. Only if no other dialog asks: the others that write say it too.
    InvalidConfiguration,
    /// An action asks to delete objects: the deletion waits for the answer.
    ConfirmDelete,
    /// The deletion of a view of the window, in design mode, waits for the answer.
    RemoveView,
    /// The list of the validation problems of the document.
    Validation,
    /// An operation that replaces the branch of a modified source asks first whether to save it.
    SaveSourceFirst {
        source: usize,
        op: SourceOp,
    },
    /// A file that Ouvrir or Recharger could not read.
    SourceOpenFailed,
    /// The draft of a content was given up: its content changed elsewhere.
    ContentChanged,
    /// Why the preview does not follow the models, in design mode.
    Preview,
    /// The model is about to be written, and the files of the data would not follow it: in the
    /// window of design.
    SaveDataWithModel,
    /// The data are about to be written, and follow a model not saved.
    SaveModelWithData,
    /// The same, but the models must be corrected first.
    ModelToFix,
    /// The same, but a form has changes to apply or to give up first.
    FormFirst,
}

/// The state of the application shown by the user interface.
#[derive(Debug)]
pub struct AppState {
    window: WindowViewModel,
    /// `None` if the opening failed.
    app: Option<OpenedApp>,
    dialog: Option<DialogKind>,
    /// The error of the opening, `None` if the application is opened.
    open_error: Option<OpenError>,
    /// The lines of `open_error` in the language of the texts, for its dialog; rendered by
    /// `refresh_texts`.
    open_lines: Vec<String>,
    /// The catalogs of the texts of Ortelia.
    catalog: Catalog,
    /// The language of the texts of Ortelia: that of the current language, or, without
    /// application, that of the saved language or of the system.
    text_language: TextLanguage,
    /// The texts below are rendered in `text_language` by `refresh_texts`, at the opening and
    /// at each change of language; the dialog borrows them.
    texts: UiTexts,
    /// The errors of the sources that failed, one per line.
    source_errors: Vec<String>,
    /// The errors of the last Save, and their lines in the language of the texts.
    save_errors: Vec<SaveError>,
    save_lines: Vec<String>,
    /// The warnings: configuration, missing labels.
    warnings: Vec<String>,
    /// The text of the status bar: the number of warnings; `None` without warning.
    status_bar: Option<String>,
    /// The number of validation errors, as the status bar shows it; `None` without error.
    validation_count: Option<String>,
    /// The lines of the dialog of the validation errors while it is open: the first problems,
    /// rendered at its opening, then at each change of language or of revision.
    validation_lines: Vec<String>,
    quit_requested: bool,
    /// The last size of the window given by the interface, as received: not kept within
    /// bounds, so that the interface, which compares it to the real size, sends it only once.
    reported_size: Option<(f32, f32)>,
    /// The session state file, for an application opened with its session state.
    session_file: Option<PathBuf>,
    /// The deletion that waits for the answer of its dialog, and the text of the dialog, in the
    /// language of the texts.
    pending_deletion: Option<actions::PendingDeletion>,
    /// The view whose deletion waits for the answer of its dialog, in design mode.
    pending_removal: Option<String>,
    deletion_lines: Vec<String>,
    /// The lines of the dialogs of the sources (`SaveSourceFirst`, `SourceOpenFailed`), in
    /// the language of the texts.
    dialog_lines: Vec<String>,
    /// The file that Ouvrir or Recharger could not read, for its dialog.
    open_failure: Option<sources::OpenFailure>,
    /// The file request that waits for its answer, and what waits with it.
    waiting: Option<(FileRequest, sources::Pending)>,
    /// The folder of the last image imported, where the next file request for an image starts.
    import_folder: Option<PathBuf>,
    /// The settings of the library of icons, kept from one dialog of images to the next.
    library: image_chooser::LibrarySettings,
    /// The application of design, while the design mode is on.
    design: Option<Box<design::DesignSession>>,
    /// `true` for the application of design itself.
    is_design: bool,
    /// The preferred languages of the system, given at the opening: those of the application
    /// of design when it does not offer the current language.
    system_languages: Vec<String>,
    /// The size and position of the window of design given last, or restored from the session
    /// state; `None` before.
    design_window: Option<design::DesignWindow>,
    /// The preview of the models edited, from the design mode until the application follows the
    /// model of the file again.
    preview: Option<Box<preview::Preview>>,
    /// Why the application does not follow the models, for both windows, and the lines of its
    /// dialog in the language of the texts.
    stale: Option<Arc<preview::Stale>>,
    stale_lines: Vec<String>,
    /// The number of values absent from the preview, as the status bar shows it.
    lost_text: Option<String>,
    /// The writing that waits for the answer of the dialog `SaveModelWithData`.
    pending_save: Option<preview::SaveStep>,
    /// The declarations that the application followed at the end of the last design mode;
    /// `None` for those of its opening.
    followed_files: Option<preview::ModelFiles>,
    /// `true` if the application could not follow the model of the file at that end: a warning
    /// says it.
    left_behind: bool,
    /// See [`AppState::generation`] and [`AppState::window_resize`].
    generation: u64,
    window_resize: Option<WindowResize>,
    /// See [`AppState::icons_generation`].
    icons_generation: u64,
    /// The application that does not open, if the window of design can show its files; then,
    /// while they are corrected there, until the application is shown.
    repair: Option<Box<design::Repair>>,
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
struct OpenedApp {
    context: AppContext,
    /// The splits and views of the window, with the tables.
    layout: WindowLayout,
    /// What the views were just after their construction, before any setting of the user: what
    /// `app.json` declares, to know what a new configuration changes.
    declared: SessionFile,
    /// The icons that the views were built with: the context may get others before the views are
    /// built again.
    icons: Arc<[LoadedIcon]>,
    /// The images of the files that the objects designate.
    images: ImageFiles,
    /// The routes of the events between the widgets of the views.
    broker: Broker,
    /// The current language, one of `languages`.
    language: String,
    /// The language wanted, and whether the user chose it, in the menu or in a former session:
    /// the current one, or another that the configuration edited in design mode no longer has,
    /// taken again if it comes back.
    wanted: Initial,
    /// The keys of the labels missing in the current language, in the order found. Kept as
    /// keys: their warnings are rendered in the language of the texts.
    missing_labels: Vec<String>,
    /// The title of the window in the current language, without the asterisk.
    title: String,
    /// For each source, in the order of `sources`, `true` while it has unsaved changes. Once
    /// modified, a source stays so until it is written, read again or emptied: a change brought
    /// back to its value still counts.
    modified: Vec<bool>,
    /// The revision of the document at which `modified` was last computed: the journal is read
    /// again only for a new revision, and only for the sources not modified yet.
    checked_at: u64,
    /// The creation of the files of the sources to create was tried: those that still have none
    /// wait for Enregistrer.
    creation_tried: bool,
    /// `true` while the application follows a model not saved: no source is read (module
    /// `preview`).
    reads_blocked: bool,
    /// The objects that hold the branch of a modified source, marked by the tree.
    modified_holders: Vec<ObjectId>,
    /// The actions of `app.json`, by their index in `CheckedApp::actions`, then those of the
    /// default menu bar, with their texts.
    actions: Vec<actions::Action>,
    /// The entries of the menu bar: declared, or the default ones.
    menu_bar: Vec<ortelia_config::CheckedMenuEntry>,
    /// The texts of the labels of the declared menus in the current language, by key.
    menu_labels: HashMap<String, String>,
    /// The validation problems of the document, at its current revision.
    validation: ValidationState,
    /// The document of the problems, if a view shows it: built from `validation`, again at each
    /// revision validated and at each change of language.
    problems: Option<problems::ProblemsDocument>,
    /// The children by class, the labels and the icons of the tree of each chooser, by the index
    /// of the chooser.
    chooser_trees: Vec<chooser::ChooserTree>,
    /// The choosers of the paths, by class.
    path_choosers: chooser::PathChoosers,
    /// The choice dialog open, if any.
    chooser: Option<chooser::ChooserState>,
    /// The dialog of images open, if any: alone too.
    image_chooser: Option<image_chooser::ImageChooserState>,
    /// The creators, by their index in `CheckedApp::creators`: their titles, and their lists.
    creators: Vec<form::CreatorEntry>,
    /// The creation dialog open, if any: never with a choice dialog.
    creator: Option<creator::CreatorState>,
    /// The dialog of the synchronization of the labels, if it is open: alone too.
    label_sync: Option<label_sync::LabelSyncState>,
    /// Whether the action `ToggleDesign` applies: the root model has a file to edit, or this is
    /// the application of design, where it leaves the design mode.
    can_toggle_design: bool,
}

impl OpenedApp {
    /// The views of the application of `context`, in the language `initial`: at its opening,
    /// and when the preview rebuilds it.
    fn new(context: AppContext, initial: Initial, catalog: &Catalog) -> OpenedApp {
        let app = context.app();
        let model = context.document().model();
        let text_language = TextLanguage::of(&initial.language);
        let mut lookup = LabelLookup::new(&app.labels, model, &initial.language);
        let problem_labels = problems::labels(catalog, text_language, &initial.language);
        let layout = WindowLayout::build(app, model, &mut lookup, &problem_labels);
        let declared = declared_state(app, model, &layout);
        let title = window_title(app, &mut lookup);
        let (actions, menu_bar) = actions::Action::all(app, &mut lookup);
        let menu_labels = menu::menu_labels(app, &mut lookup);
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
        let shows_problems = app
            .window
            .table_views()
            .iter()
            .any(|view| view.document == TableDocument::Problems);
        let problems = shows_problems.then(|| {
            problems::ProblemsDocument::new().rebuild(&problems::Sources {
                app,
                store: context.document().store(),
                validation: &validation,
                language: &initial.language,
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
            label_sync: None,
            can_toggle_design,
        }
    }
}

impl OpenedApp {
    /// Reads again the files of images that changed on the disk, and the folder of the dialog of
    /// images open.
    fn refresh_images(&mut self) {
        if let Some(state) = &mut self.image_chooser {
            state.refresh(&self.context);
        }
        self.images.refresh();
    }

    /// The images of its objects.
    fn images(&self) -> Images<'_> {
        Images::new(&self.images, &self.context)
    }

    /// `true` if a form has changes to apply.
    fn form_modified(&self) -> bool {
        let store = self.context.document().store();
        self.layout.forms().any(|form| form.read(store).modified())
    }
}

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
        let saved_language = saved.as_ref().and_then(|s| s.language.as_deref());
        // The locations of the sources, read in place of their `file`.
        let locations: Vec<SourceLocation> = saved
            .iter()
            .flat_map(|s| &s.sources)
            .map(|s| SourceLocation {
                source: s.id.clone(),
                file: s.file.clone(),
            })
            .collect();
        let mut state = AppState::open_in(path, saved_language, system, &locations);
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

    /// Opens the application at `path` in the language of `saved`, else of `system`, its
    /// sources read from `locations` when given there.
    fn open_in(
        path: &Path,
        saved: Option<&str>,
        system: &[String],
        locations: &[SourceLocation],
    ) -> AppState {
        match AppContext::open_with(path, locations) {
            Ok(context) => {
                let initial = language::initial(&context.app().languages, saved, system);
                AppState::opened(context, initial)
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
        self.design_window = saved.design.and_then(design::DesignWindow::restored);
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

    /// Restores the tables, the following of the trees and the shares of the splits of `saved`:
    /// the numbers of the tables and of the splits restored.
    fn restore_views(&mut self, saved: &SessionFile) -> (usize, usize) {
        let mut restored = 0;
        let mut restored_containers = 0;
        if let Some(OpenedApp {
            context, layout, ..
        }) = &mut self.app
        {
            // Two fields borrowed apart: the model read, the tables changed.
            let model = context.document().model();
            for view in layout.views_mut() {
                // The following of the selection of a tree that still has the button; the first
                // entry of the identifier counts, as for the tables.
                let saved_tree = saved.trees.iter().find(|t| t.view == view.id());
                if let ViewContent::Tree(tree) = &mut view.content
                    && let Some(saved_tree) = saved_tree
                {
                    tree.restore_follow(saved_tree.follow_selection);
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

    /// The session state of the application: the size of the window, kept within bounds, the
    /// layout of each table, the shares of each split, and the locations of the sources that
    /// differ from their `file`. `None` if no application is open.
    pub fn session(&self) -> Option<SessionFile> {
        let app = self.app.as_ref()?;
        let model = app.context.document().model();
        Some(SessionFile {
            // The choice of the user only: a language of the system is not saved, so that the
            // application keeps following the system.
            language: (app.wanted.chosen).then(|| app.wanted.language.clone()),
            sources: source_sessions(chosen_locations(&app.context)),
            design: self.design_window.map(design::DesignWindow::session),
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
            session::save(file, &self.with_saved_declarations(state));
        }
    }

    /// The last size of the window given by [`Intent::WindowResized`], as received, or else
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
    fn opened(context: AppContext, initial: Initial) -> AppState {
        let catalog = Catalog::new();
        let text_language = TextLanguage::of(&initial.language);
        let app = OpenedApp::new(context, initial, &catalog);
        let window = &app.context.app().window;
        let window = WindowViewModel {
            title: app.title.clone(),
            width: declared_size(window).0,
            height: declared_size(window).1,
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
            library: image_chooser::LibrarySettings::default(),
            design: None,
            is_design: false,
            system_languages: Vec::new(),
            design_window: None,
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

    /// Renders in `text_language` the texts of Ortelia, the lines of the warnings and of the
    /// errors of the sources, and the status bar: the only place where they are computed, at
    /// the opening and at each change of language.
    fn refresh_texts(&mut self) {
        let language = self.text_language;
        self.texts = UiTexts::new(&self.catalog, language);
        if let Some(app) = &mut self.app {
            actions::Action::retext(&mut app.actions, &self.catalog, language);
        }
        self.deletion_lines = self.deletion_text();
        self.dialog_lines = self.dialog_text();
        self.render_validation();
        self.render_stale();
        self.render_lost();
        // Only the catalog is borrowed by the closure: the other fields stay free.
        let catalog = &self.catalog;
        let text = |message: Message<'_>| catalog.text(language, &message);
        let user = |message: &UserMessage| catalog.user_text(language, message);
        let mut warnings = Vec::new();
        let mut source_errors = Vec::new();
        self.open_lines = self
            .open_error
            .iter()
            .flat_map(OpenError::user_messages)
            .map(|message| user(&message))
            .collect();
        self.save_lines = self
            .save_errors
            .iter()
            .map(|error| user(&error.user_message()))
            .collect();
        if let Some(app) = &self.app {
            let context = &app.context;
            warnings.extend(
                context
                    .warnings()
                    .iter()
                    .map(|w| user(&w.what.user_message())),
            );
            warnings.extend(context.missing_files().iter().map(|missing| {
                text(Message::SourceFileMissing {
                    file: &missing.file.display().to_string(),
                    source: &missing.source,
                })
            }));
            warnings.extend(self.left_behind.then(|| text(Message::PreviewLeftBehind)));
            warnings.extend(app.missing_labels.iter().map(|key| {
                text(Message::MissingLabel {
                    key,
                    lang: &app.language,
                })
            }));
            for source in context.sources() {
                // A source fails only reading a file, which it keeps as its location.
                if let (SourceStatus::Failed(error), Some(file)) =
                    (&source.status, &source.location)
                {
                    source_errors.extend(sources::error_lines(
                        catalog, language, &source.id, error, file,
                    ));
                }
            }
        }
        self.status_bar = (!warnings.is_empty()).then(|| {
            text(Message::WarningCount {
                count: warnings.len(),
            })
        });
        self.warnings = warnings;
        self.source_errors = source_errors;
    }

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

    /// The icons of the application, in the order of `icons`: an [`IconId`] of an
    /// [`ObjectIcon`] is an index here. Empty when the application did not open. The interface
    /// registers their bytes once per [`AppState::icons_generation`].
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
        // All the tables first, then the events: a table that receives one has its list up to
        // date. (The loop holds every view mutably: nothing could be delivered within it.)
        let mut events = Vec::new();
        for view in layout.views_mut() {
            if let Some(event) = view.prepare(document, problems) {
                events.push((view.id().to_owned(), event));
            }
        }
        for (source, event) in events {
            broker::publish(layout, broker, document.store(), &source, &event);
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

    /// `true` while a dialog is shown over the window: one opened by the application, or that of
    /// a form that waits. The intents of the window (Save, the warnings) do nothing then.
    fn dialog_shown(&self) -> bool {
        self.dialog.is_some()
            || self.waiting_form().is_some()
            || self.waiting.is_some()
            || self.own_dialog_open()
    }

    /// `true` while a dialog with its own state is open, that of a choice, of images, of a creation or of
    /// the synchronization of the labels: the rest of the window receives nothing.
    fn own_dialog_open(&self) -> bool {
        (self.app.as_ref()).is_some_and(|app| {
            app.chooser.is_some()
                || app.image_chooser.is_some()
                || app.creator.is_some()
                || app.label_sync.is_some()
        })
    }

    /// What the window shows.
    pub fn content(&self) -> MainContent<'_> {
        match self.app.as_ref().and_then(|app| app.layout.root.as_ref()) {
            Some(layout) => MainContent::Layout(layout),
            None => MainContent::Nothing,
        }
    }

    /// The titles of the tabs of the tab stack `stack`, in order; empty if there is none.
    pub fn tab_titles(&self, stack: &str) -> Vec<String> {
        let titles = |app: &OpenedApp| {
            let stack = app.layout.root.as_ref()?.tab_stack(stack)?;
            Some(stack.titles(app.context.document().store()))
        };
        self.app.as_ref().and_then(titles).unwrap_or_default()
    }

    /// The widget of the view `id`; `None` without application, or if the window has no such
    /// view.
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
                ViewRef::Form(
                    form.read(app.context.document().store())
                        .read_only(read_only)
                        .creators(&app.creators)
                        .images(app.images())
                        .menus(self.node_builder(false))
                        .texts(&self.catalog, self.text_language)
                        .validation(&app.validation, &app.context.app().labels, &app.language),
                )
            }
            ViewContent::Tree(tree) => ViewRef::Tree(
                tree.read(app.context.document())
                    .validation(&app.validation)
                    .modified(&app.modified_holders)
                    .images(app.images()),
            ),
            ViewContent::Empty => ViewRef::Empty,
        })
    }

    /// Delivers `event` on the channel `channel`, as if a widget outside the window had sent
    /// it: for the tests, which send events no widget produces (the object `Annuaire`).
    #[cfg(test)]
    pub(crate) fn publish_on(&mut self, channel: &str, event: &broker::Event) {
        let app = self.app.as_mut().expect("an application");
        let channel = app.broker.channel(channel).expect("a channel").clone();
        broker::deliver(
            &mut app.layout,
            app.context.document().store(),
            &channel,
            None,
            event,
        );
    }

    /// The dialog shown over the window, if any: a dialog opened by the application first, then
    /// that of a form that waits.
    pub fn dialog(&self) -> Option<DialogViewModel<'_>> {
        let texts = &self.texts;
        let Some(kind) = &self.dialog else {
            let view = self.waiting_form()?;
            let resolve = |resolution| Intent::form(view, FormIntent::Resolve(resolution));
            return Some(DialogViewModel {
                title: &texts.title_unapplied_changes,
                // A slice of one line, without copy.
                lines: std::slice::from_ref(&texts.text_unapplied_changes),
                more: None,
                warning: None,
                buttons: vec![
                    DialogButton::new(&texts.button_apply, resolve(Resolution::Apply)),
                    DialogButton::new(&texts.button_discard, resolve(Resolution::Discard)),
                ],
            });
        };
        let (title, lines, buttons): (_, &[String], _) = match kind {
            DialogKind::OpenFailed => (&texts.title_open_failed, &self.open_lines, {
                let repair = (self.can_repair())
                    .then(|| DialogButton::new(&texts.button_repair, Intent::Repair));
                let quit = DialogButton::new(&texts.button_quit, Intent::Quit);
                repair.into_iter().chain([quit]).collect()
            }),
            DialogKind::SourcesFailed => (
                &texts.title_sources_failed,
                &self.source_errors,
                vec![DialogButton::new(
                    &texts.button_continue,
                    Intent::CloseDialog,
                )],
            ),
            DialogKind::Warnings => (
                &texts.title_warnings,
                &self.warnings,
                vec![DialogButton::new(&texts.button_close, Intent::CloseDialog)],
            ),
            DialogKind::Validation => (
                &texts.title_validation,
                &self.validation_lines,
                vec![DialogButton::new(&texts.button_close, Intent::CloseDialog)],
            ),
            DialogKind::ContentChanged => (
                &texts.title_content_changed,
                std::slice::from_ref(&texts.text_content_changed),
                vec![DialogButton::new(&texts.button_close, Intent::CloseDialog)],
            ),
            DialogKind::Preview => (
                &texts.preview_stale,
                &self.stale_lines,
                vec![DialogButton::new(&texts.button_close, Intent::CloseDialog)],
            ),
            DialogKind::SaveDataWithModel => (
                &texts.title_save_model,
                std::slice::from_ref(&texts.text_save_model),
                vec![
                    DialogButton::new(&texts.button_save_both, Intent::SaveModelAndData),
                    DialogButton::new(&texts.button_save_model_only, Intent::SaveModelOnly),
                    DialogButton::new(&texts.button_cancel, Intent::CloseDialog),
                ],
            ),
            DialogKind::SaveModelWithData => (
                &texts.title_save_data,
                std::slice::from_ref(&texts.text_save_data),
                vec![
                    DialogButton::new(&texts.button_save_both, Intent::SaveModelAndData),
                    DialogButton::new(&texts.button_cancel, Intent::CloseDialog),
                ],
            ),
            DialogKind::ModelToFix => (
                &texts.title_save_data,
                std::slice::from_ref(&texts.text_model_to_fix),
                vec![DialogButton::new(&texts.button_close, Intent::CloseDialog)],
            ),
            DialogKind::FormFirst => (
                &texts.title_save_data,
                std::slice::from_ref(&texts.text_form_first),
                vec![DialogButton::new(&texts.button_close, Intent::CloseDialog)],
            ),
            DialogKind::SaveFailed => (
                &texts.title_save_failed,
                &self.save_lines,
                vec![DialogButton::new(&texts.button_close, Intent::CloseDialog)],
            ),
            DialogKind::UnsavedChanges => (
                &texts.title_unsaved_changes,
                std::slice::from_ref(&texts.text_unsaved_changes),
                vec![
                    DialogButton::new(&texts.button_save, Intent::SaveAndClose),
                    DialogButton::new(&texts.button_dont_save, Intent::Quit),
                    DialogButton::new(&texts.button_cancel, Intent::CloseDialog),
                ],
            ),
            DialogKind::InvalidConfiguration => (
                &texts.title_invalid_configuration,
                std::slice::from_ref(&texts.text_invalid_configuration),
                vec![
                    DialogButton::new(&texts.button_save_anyway, Intent::SaveAnyway),
                    DialogButton::new(&texts.button_cancel, Intent::CloseDialog),
                ],
            ),
            DialogKind::SaveSourceFirst { .. } => (
                &texts.title_save_source_first,
                &self.dialog_lines,
                vec![
                    DialogButton::new(&texts.button_save, Intent::SaveSourceFirst),
                    DialogButton::new(&texts.button_dont_save, Intent::DiscardSourceChanges),
                    DialogButton::new(&texts.button_cancel, Intent::CloseDialog),
                ],
            ),
            DialogKind::SourceOpenFailed => (
                &texts.title_source_open_failed,
                &self.dialog_lines,
                vec![DialogButton::new(&texts.button_close, Intent::CloseDialog)],
            ),
            DialogKind::RemoveView => (&texts.title_delete, &self.dialog_lines, {
                let view = self.pending_removal.clone().unwrap_or_default();
                let remove = Intent::Arrange(ArrangeIntent::RemoveView { view });
                vec![
                    DialogButton::new(&texts.button_delete, remove),
                    DialogButton::new(&texts.button_cancel, Intent::CloseDialog),
                ]
            }),
            DialogKind::ConfirmDelete => (&texts.title_delete, &self.deletion_lines, {
                let clearable = self
                    .pending_deletion
                    .as_ref()
                    .is_some_and(actions::PendingDeletion::clearable);
                let mut buttons = if clearable {
                    vec![
                        DialogButton::new(
                            &texts.button_delete_clear,
                            Intent::ConfirmDelete(LinkFate::Clear),
                        ),
                        DialogButton::new(
                            &texts.button_delete_keep,
                            Intent::ConfirmDelete(LinkFate::Keep),
                        ),
                    ]
                } else {
                    // No reference that can be emptied (none, or only read-only ones):
                    // the single answer that deletes keeps them unresolved.
                    vec![DialogButton::new(
                        &texts.button_delete,
                        Intent::ConfirmDelete(LinkFate::Keep),
                    )]
                };
                buttons.push(DialogButton::new(&texts.button_cancel, Intent::CloseDialog));
                buttons
            }),
        };
        // The lines of the validation problems are rendered for the first ones only.
        let (max, total) = match kind {
            DialogKind::Validation => (
                MAX_VALIDATION_LINES,
                self.app
                    .as_ref()
                    .map_or(0, |app| app.validation.problems().len()),
            ),
            _ => (MAX_DIALOG_LINES, lines.len()),
        };
        // The dialogs that write also say that the configuration would prevent the opening.
        let refused = match kind {
            DialogKind::UnsavedChanges
            | DialogKind::SaveSourceFirst { .. }
            | DialogKind::SaveDataWithModel => self.configuration_refused(),
            DialogKind::SaveModelWithData => {
                self.design().is_some_and(AppState::configuration_refused)
            }
            _ => false,
        };
        let others = total.saturating_sub(max);
        Some(DialogViewModel {
            title,
            lines: &lines[..lines.len().min(max)],
            more: (others > 0).then(|| {
                self.catalog
                    .text(self.text_language, &Message::MoreLines { count: others })
            }),
            warning: refused.then_some(texts.text_invalid_configuration.as_str()),
            buttons,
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

    /// Validates the document again if its revision changed, and renders again what shows its
    /// problems: at most once per intent and per revision.
    fn refresh_validation(&mut self) {
        let Some(app) = &mut self.app else {
            return;
        };
        if app.validation.refresh(&app.context, &app.images) {
            self.render_validation();
        }
        self.refresh_problems();
    }

    /// Rebuilds the document of the problems, if a view shows it and if it is not that of the
    /// revision validated in the current language. Each table of the problems keeps the problems
    /// it had selected that still exist, found again by their keys, and sends nothing.
    fn refresh_problems(&mut self) {
        let Some(OpenedApp {
            context,
            layout,
            validation,
            problems: Some(current),
            language,
            ..
        }) = &mut self.app
        else {
            return;
        };
        if !current.is_stale(validation.validations, language) {
            return;
        }
        let rebuilt = current.rebuild(&problems::Sources {
            app: context.app(),
            store: context.document().store(),
            validation,
            language,
            catalog: &self.catalog,
            text_language: self.text_language,
        });
        // The image of an object of the previous document: the object of the new one that has
        // its key.
        let image = |obj| {
            current
                .key(obj)
                .and_then(|key| rebuilt.object_of(key, validation))
        };
        for view in layout.views_mut() {
            if let ViewContent::Table(table) = &mut view.content
                && table.document() == TableDocument::Problems
            {
                table.remap(&image);
                // Prepared at once, so that the table never reads the new document with the
                // indexes of the previous one. Its event is thrown away: a rebuild sends nothing.
                let _ = table.prepare(rebuilt.document());
            }
        }
        *current = rebuilt;
    }

    /// Renders in the language of the texts the numbers of validation problems, and the lines
    /// of their dialog if it is open.
    fn render_validation(&mut self) {
        let counts = self
            .app
            .as_ref()
            .map_or_else(Default::default, |app| app.validation.counts());
        self.validation_count = validation::count_text(&self.catalog, self.text_language, counts);
        self.validation_lines = self.validation_text();
    }

    /// The lines of the dialog of the validation problems, if it is open: one per problem, the
    /// first ones, each with the mark of its severity, the label of its object (that of its
    /// class if it is empty), the label of its property if it has one, and its message.
    fn validation_text(&self) -> Vec<String> {
        let (Some(DialogKind::Validation), Some(app)) = (self.dialog, self.app.as_ref()) else {
            return Vec::new();
        };
        let store = app.context.document().store();
        let model = store.model();
        let checked = app.context.app();
        // Quiet: rendered again at each revision while the dialog is open.
        let mut lookup = LabelLookup::quiet(&checked.labels, model, &app.language);
        let problems = app.validation.problems();
        let shown = &problems[..problems.len().min(MAX_VALIDATION_LINES)];
        let mut classes: Vec<_> = shown.iter().map(|p| store.class_of(p.object)).collect();
        classes.sort();
        classes.dedup();
        let labels =
            object_label::ObjectLabels::new(checked, model, SetId::DEFAULT, classes, &mut lookup);
        let (catalog, language) = (&self.catalog, self.text_language);
        shown
            .iter()
            .map(|problem| {
                let object = labels.text(store, problem.object);
                validation::dialog_line(catalog, language, &mut lookup, store, &object, problem)
            })
            .collect()
    }

    /// Applies an intent of the user interface, then computes again whether the application is
    /// modified: only an intent changes the document.
    pub fn dispatch(&mut self, intent: Intent) {
        self.dispatch_one(intent);
        self.after_intent();
    }

    /// What follows each intent, whatever it changed.
    pub(crate) fn after_intent(&mut self) {
        self.settle_design_closing();
        // An import changed, added or removed by the intent loads or unloads its models, in a
        // transaction of its own; at the cost of a signature otherwise.
        self.name_model_to_create();
        if let Some(app) = &mut self.app {
            app.context.refresh_model_imports();
        }
        // The validation first: the forms type the fields of the conditions by the analysis
        // of the revision.
        self.refresh_validation();
        self.refresh_forms();
        self.refresh_modified();
        self.refresh_preview();
        self.refresh_view_configs();
    }

    /// In the window of design, the model whose file does not exist yet takes the name that the
    /// configuration gives it, unless another file has it.
    fn name_model_to_create(&mut self) {
        let Some(app) = self.app.as_mut().filter(|_| self.is_design) else {
            return;
        };
        let mut sources = app.context.sources().iter();
        let Some(index) = sources.position(|s| s.id == DESIGN_MODEL_SOURCE && s.to_create) else {
            return;
        };
        if let Some(file) = configuration::cited_model(&app.context)
            && !(app.context.sources().iter())
                .any(|s| (s.location.as_deref()).is_some_and(|other| same_name(other, &file)))
            && !file.exists()
        {
            app.context.rename_file_to_create(index, file);
        }
    }

    /// Computes again which cells each form view shows, if its object, its working copy or the
    /// document changed since: after each intent and at the beginning of each frame.
    fn refresh_forms(&mut self) {
        let Some(OpenedApp {
            context,
            layout,
            validation,
            creators,
            creator,
            chooser_trees,
            ..
        }) = &mut self.app
        else {
            return;
        };
        creator::refresh_entries(creators, context);
        let document = context.document();
        let typing = form::TypingContext {
            validation,
            app: context.app(),
            choosers: chooser_trees,
            texts: form::TypingTexts {
                booleans: [&self.texts.value_true, &self.texts.value_false],
                among: &self.texts.operator_among,
            },
        };
        let mut reset = false;
        for view in layout.views_mut() {
            if let ViewContent::Form(form) = &mut view.content {
                form.refresh_if_stale(document, &typing);
                reset |= form.take_content_reset();
            }
        }
        if let Some(state) = creator {
            state.form.refresh_if_stale(document, &typing);
            // Its list changed elsewhere, or a name it gave: the object begun is given up.
            if state.form.take_content_reset() {
                *creator = None;
            } else {
                state.form.validate_created(document.store());
            }
        }
        // Another dialog open keeps its place: the form shows the document again anyway.
        if reset && self.dialog.is_none() {
            self.dialog = Some(DialogKind::ContentChanged);
        }
    }

    fn dispatch_one(&mut self, intent: Intent) {
        // The fields of the creation dialog open are the only ones that can be typed in.
        if let Intent::Form { intent, .. } = &intent
            && self.type_in_creator(intent)
        {
            return;
        }
        // While one of these dialogs is open, the rest of the window receives nothing.
        if self.own_dialog_open()
            && matches!(
                intent,
                Intent::Form { .. } | Intent::Table { .. } | Intent::Tree { .. }
            )
        {
            return;
        }
        match intent {
            Intent::OpenChooser {
                view,
                owner,
                feature,
            } => self.open_chooser(view, owner, feature),
            Intent::OpenCreator {
                view,
                owner,
                feature,
            } => self.open_creator(view, owner, feature),
            Intent::Creator(intent) => self.apply_creator(intent),
            Intent::SyncLabels => self.open_label_sync(),
            Intent::WriteMenuBar => self.write_menu_bar(),
            Intent::LabelSync(intent) => self.apply_label_sync(intent),
            Intent::Form { view, intent } => {
                let Some(OpenedApp {
                    context,
                    layout,
                    validation,
                    chooser_trees,
                    path_choosers,
                    ..
                }) = &mut self.app
                else {
                    return;
                };
                // Two fields borrowed apart: the layout changed, and the document, changed by
                // Apply.
                if let Some(node) = layout.view_mut(&view)
                    && let ViewContent::Form(form) = &mut node.content
                {
                    let read_only = shows_read_only(context, form);
                    // The paths through the object renamed are found before it is.
                    let renaming = form.renaming(&intent, context.document().store());
                    let followed = renaming.map_or(Followed::default(), |renaming| {
                        let follower = renames::Follower {
                            app: context.app(),
                            store: context.document().store(),
                            trees: chooser_trees,
                            choosers: path_choosers,
                            validation,
                            renaming: &renaming,
                        };
                        form.follow_in_copy(&follower);
                        let paths = renames::followed_paths(context, &follower);
                        Followed::new(context, &renaming, paths)
                    });
                    form.apply(intent, read_only, context.document_mut(), &followed);
                }
            }
            Intent::Table { view, intent } => {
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
                // `if let` chained with `&&` (Rust 2024): each step goes on only if the
                // previous one matched. The borrow of the table ends with the block, before the
                // event is delivered to the other views.
                let event = if let Some(node) = layout.view_mut(&view)
                    && let ViewContent::Table(table) = &mut node.content
                {
                    let event = table.apply(intent);
                    match (table.document(), problems.as_ref()) {
                        (TableDocument::App, _) => event,
                        // The problems selected are replaced by their faulty objects: an object
                        // of the document of the problems never reaches the broker.
                        (TableDocument::Problems, Some(problems)) => {
                            event.map(|event| Event::select(problems.targets(&event.objects)))
                        }
                        (TableDocument::Problems, None) => None,
                    }
                } else {
                    None
                };
                // Delivered now, before any other intent.
                if let Some(event) = event {
                    broker::publish(layout, broker, context.document().store(), &view, &event);
                }
            }
            Intent::Tree { view, intent } => {
                let Some(OpenedApp {
                    context,
                    layout,
                    broker,
                    ..
                }) = &mut self.app
                else {
                    return;
                };
                let store = context.document().store();
                // As for a table: the borrow of the tree ends before the event is delivered.
                let event = if let Some(node) = layout.view_mut(&view)
                    && let ViewContent::Tree(tree) = &mut node.content
                {
                    tree.apply(intent, store)
                } else {
                    None
                };
                if let Some(event) = event {
                    broker::publish(layout, broker, store, &view, &event);
                }
            }
            Intent::SplitResized { split, shares } => {
                if let Some(split) = self.app.as_mut().and_then(|a| a.layout.split_mut(&split)) {
                    // Ignored if the shares are not one per child, each finite and positive.
                    split.set_parts(&shares);
                }
            }
            Intent::ShowTab { stack, tab } => {
                if let Some(app) = &mut self.app
                    && let Some(stack) = app.layout.tab_stack_mut(&stack)
                {
                    stack.choose(&tab, app.context.document().store());
                }
            }
            Intent::SplitReleased { split } => self.split_released(&split),
            Intent::Arrange(intent) => self.arrange(intent),
            Intent::ViewConfig { view, intent } => self.configure_view(&view, intent),
            Intent::ShowWarnings => {
                if !self.dialog_shown() && self.status_bar.is_some() {
                    self.dialog = Some(DialogKind::Warnings);
                }
            }
            Intent::ShowValidation => {
                if !self.dialog_shown() && self.validation_count.is_some() {
                    self.dialog = Some(DialogKind::Validation);
                    self.validation_lines = self.validation_text();
                }
            }
            Intent::ShowPreview => {
                if !self.dialog_shown() && self.stale.is_some() {
                    self.dialog = Some(DialogKind::Preview);
                }
            }
            Intent::SaveModelAndData => self.save_model_then_data(),
            // Of the window of design: see `dispatch_design`.
            Intent::SaveModelOnly => {}
            Intent::CloseDialog => {
                // The dialog of an opening that failed only closes with the window; that of the
                // unapplied changes is not stored, and closes by one of its answers only.
                if self.dialog != Some(DialogKind::OpenFailed) {
                    self.dialog = None;
                    self.pending_deletion = None;
                    self.pending_removal = None;
                    self.deletion_lines.clear();
                    self.validation_lines.clear();
                    self.dialog_lines.clear();
                    self.open_failure = None;
                    self.pending_save = None;
                }
            }
            Intent::SetLanguage(language) => {
                self.set_language(&language);
                self.design_follows_language(&language);
            }
            Intent::Action { view, action } => self.run_action(&view, &action),
            Intent::ConfirmDelete(fate) => self.confirm_deletion(fate),
            Intent::WindowAction { action } => self.run_window_action(&action),
            Intent::SaveSourceFirst => self.save_source_first(),
            Intent::DiscardSourceChanges => self.discard_source_changes(),
            Intent::FileChosen { id, path } => self.file_chosen(id, path),
            Intent::Chooser(intent) => self.apply_chooser(intent),
            Intent::ImageChooser(intent) => self.apply_image_chooser(intent),
            Intent::OpenFailed { id, error } => self.open_failed(id, error),
            Intent::Quit => self.quit_requested = true,
            Intent::Save => {
                // Not over a dialog: the interface draws none of its entries then.
                if self.dialog_shown() {
                    return;
                }
                let writes = self.app.as_ref().is_some_and(OpenedApp::has_to_write);
                if writes && self.configuration_refused() {
                    self.dialog = Some(DialogKind::InvalidConfiguration);
                } else {
                    self.save_all(false);
                }
            }
            Intent::SaveAnyway => {
                if self.dialog == Some(DialogKind::InvalidConfiguration) {
                    self.dialog = None;
                    self.save_all(false);
                }
            }
            Intent::SaveAndClose => {
                if self.dialog == Some(DialogKind::UnsavedChanges) {
                    self.dialog = None;
                    self.install_trial();
                    self.save_all(true);
                }
            }
            Intent::RequestClose => self.request_close(),
            Intent::ToggleDesign => self.toggle_design(),
            Intent::Repair => self.begin_repair(),
            Intent::CloseDesign => self.dispatch_design(Intent::CloseDesign),
            Intent::RefreshImages => self.refresh_images(),
            Intent::Design(intent) => self.dispatch_design(*intent),
            Intent::WindowResized { width, height } => {
                if width.is_finite() && height.is_finite() {
                    self.reported_size = Some((width, height));
                }
            }
            Intent::DesignWindowChanged {
                width,
                height,
                position,
            } => self.design_window_changed(width, height, position),
        }
    }

    /// The user asks to close the window (its close button, the action `Quit`): the application
    /// of design asks first, by its dialog, if its models have unsaved changes; then the
    /// application closes, at once without unsaved changes, else after the dialog of the unsaved
    /// changes.
    fn request_close(&mut self) {
        if self.close_design_first() {
            return;
        }
        // A file request that waits is given up, with what waited for it.
        self.abandon_file_request();
        if self.data_modified_at_close() {
            // Over any other dialog but that of an opening that failed, which has no
            // application, hence no change.
            self.dialog = Some(DialogKind::UnsavedChanges);
        } else {
            self.quit_requested = true;
        }
    }

    /// `true` in the window of design if the application would not open with the configuration
    /// edited: whatever source is written, the model may be at fault.
    fn configuration_refused(&self) -> bool {
        (self.app.as_ref()).is_some_and(|app| app.validation.configuration_refused())
    }

    /// `true` while the application has changes that its files do not hold yet: the branch of a
    /// loaded source changed since it was read or last written. The unapplied copy of a form
    /// does not count: it is not in the document.
    pub fn is_modified(&self) -> bool {
        self.app.as_ref().is_some_and(OpenedApp::is_modified)
    }

    /// Computes again which sources are modified, among those that are not yet, if the document
    /// changed since the last time; then the title and the marks of the tree. At most once per
    /// intent and per revision: the cost is that of the transactions since the last writing of
    /// each source not modified.
    fn refresh_modified(&mut self) {
        let Some(app) = &mut self.app else {
            return;
        };
        let revision = app.context.document().revision();
        if app.checked_at == revision {
            return;
        }
        let checked = std::mem::replace(&mut app.checked_at, revision);
        let mut changed = false;
        for index in 0..app.modified.len() {
            if !app.modified[index] && app.context.is_source_modified_since(index, checked) {
                app.modified[index] = true;
                changed = true;
            }
        }
        // The holder of a list may have been replaced, though no source changed state.
        let holders = sources::modified_holders(&app.context, &app.modified);
        if changed || holders != app.modified_holders {
            app.modified_holders = holders;
            self.refresh_title();
        }
    }

    /// A source changed state, written, read again or emptied: the title and the marks of the
    /// tree follow.
    fn modification_changed(&mut self) {
        if let Some(app) = &mut self.app {
            app.modified_holders = sources::modified_holders(&app.context, &app.modified);
        }
        self.refresh_title();
    }

    /// The title of the window: that of the application, preceded by `*` while it is modified.
    fn refresh_title(&mut self) {
        if let Some(app) = &self.app {
            self.window.title = if app.is_modified() {
                format!("*{}", app.title)
            } else {
                app.title.clone()
            };
        }
    }

    /// Opens the choice dialog of the field of `feature` of `owner` in the form of `view`, if
    /// its button is active and no dialog is shown: the source unfolded, the current value of
    /// the field unfolded and selected; or the dialog of images, that of its value selected.
    fn open_chooser(&mut self, view: String, owner: Owner, feature: Feature) {
        if self.dialog_shown() {
            return;
        }
        let Some(opened) = &mut self.app else {
            return;
        };
        let Some(field) = owned_form(opened, &view, owner).and_then(|f| f.chooser_field(feature))
        else {
            return;
        };
        let opener = chooser::Opener {
            view,
            owner,
            feature,
        };
        let field = match field {
            chooser::OpenField::Tree(field) => field,
            chooser::OpenField::Image { chooser, current } => {
                opened.image_chooser = image_chooser::ImageChooserState::open(
                    &opened.context,
                    chooser,
                    opener,
                    &current,
                    self.library,
                    self.text_language,
                );
                return;
            }
        };
        let walker = chooser::Walker::new(
            opened.context.app(),
            opened.context.document().store(),
            &opened.chooser_trees,
            field.chooser,
            &opened.validation,
        );
        let state = chooser::ChooserState::open(&walker, opener, field);
        opened.chooser = Some(state);
    }

    /// Applies an intent of the choice dialog open: « Choisir » closes it, then writes its
    /// answer in its field by the intents of that field, as if they came from the interface.
    fn apply_chooser(&mut self, intent: ChooserIntent) {
        let Some(opened) = &mut self.app else {
            return;
        };
        let Some(state) = &mut opened.chooser else {
            return;
        };
        let walker = chooser::Walker::new(
            opened.context.app(),
            opened.context.document().store(),
            &opened.chooser_trees,
            state.chooser,
            &opened.validation,
        );
        let answer = match state.apply(intent, &walker) {
            chooser::Outcome::Open => return,
            chooser::Outcome::Cancelled => {
                opened.chooser = None;
                return;
            }
            chooser::Outcome::Chosen(answer) => answer,
        };
        let opener = opened.chooser.take().expect("a dialog open").opener;
        self.answer_field(&opener, answer);
    }

    /// Writes the answer of a dialog in the field that opened it, by the intents of that field,
    /// as if they came from the interface.
    fn answer_field(&mut self, opener: &chooser::Opener, answer: chooser::Answer) {
        let intents = (self.app.as_ref())
            .and_then(|opened| owned_form(opened, &opener.view, opener.owner))
            .map(|form| form.answer_intents(opener.feature, answer))
            .unwrap_or_default();
        for intent in intents {
            self.dispatch_one(intent);
        }
    }

    /// Opens the creation dialog of the field of `feature` of `owner` in the form of `view`, if
    /// its button is active and no dialog is shown.
    fn open_creator(&mut self, view: String, owner: Owner, feature: Feature) {
        if self.dialog_shown() {
            return;
        }
        let Some(opened) = &mut self.app else {
            return;
        };
        let found = owned_form(opened, &view, owner).and_then(|form| form.creator_field(feature));
        let Some((creator, parent)) = found else {
            return;
        };
        let app = opened.context.app();
        let document = opened.context.document();
        let model = document.model();
        // Quiet: the missing labels were reported at the opening.
        let mut lookup = LabelLookup::quiet(&app.labels, model, &opened.language);
        let mut form = form::FormView::of_creator(app, app.creator(creator), model, &mut lookup);
        if !form.begin(document.store(), parent, document.revision()) {
            return;
        }
        let opener = chooser::Opener {
            view,
            owner,
            feature,
        };
        opened.creator = Some(creator::CreatorState::new(creator, opener, form));
    }

    /// Applies `intent` to the fields of the creation dialog, if it is open: they are the only
    /// ones that can be typed in.
    fn type_in_creator(&mut self, intent: &FormIntent) -> bool {
        let Some(opened) = &mut self.app else {
            return false;
        };
        let Some(state) = &mut opened.creator else {
            return false;
        };
        if intent.is_of_creation() {
            state.touch(intent);
            let document = opened.context.document_mut();
            (state.form).apply(intent.clone(), false, document, &Followed::default());
        }
        true
    }

    /// Applies an intent of the creation dialog open: « Créer » adds the object to the document
    /// and closes the dialog, then chooses the object in the field by the intents of that field,
    /// as if they came from the interface (design D290).
    fn apply_creator(&mut self, intent: CreatorIntent) {
        let Some(opened) = &mut self.app else {
            return;
        };
        let Some(state) = &mut opened.creator else {
            return;
        };
        if intent == CreatorIntent::Cancel {
            opened.creator = None;
            return;
        }
        let store = opened.context.document().store();
        // A text still being typed counts: Enter in its field, then the button.
        state.form.finish(store);
        state.form.validate_created(store);
        if !state.form.can_create() {
            return;
        }
        let state = opened.creator.take().expect("a dialog open");
        if let Some((parent, draft)) = state.form.into_created() {
            self.add_and_choose(&state.opener, parent, draft);
        }
    }

    /// Adds the object of `draft` at the end of its list of `parent`, in a transaction of its
    /// own, then chooses it in the field that opened a dialog.
    fn add_and_choose(&mut self, opener: &chooser::Opener, parent: ObjectId, draft: Draft) {
        let Some(opened) = &mut self.app else {
            return;
        };
        let mut edit = opened.context.document_mut().edit();
        let created = edit.append_draft(parent, draft);
        // The end of the transaction, which links the references of the object.
        drop(edit);
        let object = match created.as_deref() {
            Ok([object, ..]) => *object,
            Ok([]) => return,
            Err(error) => {
                tracing::warn!(%error, "an object was not created");
                return;
            }
        };
        let store = opened.context.document().store();
        let answer = match opener.feature {
            Feature::Reference(_) => chooser::Answer::Object(object),
            Feature::Attribute(_) => match store.identifier_of(object) {
                Some(name) => chooser::Answer::Path(name.to_owned()),
                None => return,
            },
        };
        self.answer_field(opener, answer);
    }

    /// Applies an intent of the dialog of images open, but while a file is asked: « Choisir »
    /// closes it, then chooses the image in its field; an image that no object designates is
    /// declared first, for a field that shows a reference (design D305, D306).
    fn apply_image_chooser(&mut self, intent: ImageChooserIntent) {
        if self.waiting.is_some() {
            return;
        }
        let Some(opened) = &mut self.app else {
            return;
        };
        let Some(state) = &mut opened.image_chooser else {
            return;
        };
        let outcome = state.apply(
            intent,
            &opened.context,
            &opened.images,
            &mut self.library,
            self.text_language,
        );
        let chosen = match outcome {
            image_chooser::Outcome::Open => return,
            image_chooser::Outcome::Cancelled => {
                opened.image_chooser = None;
                return;
            }
            image_chooser::Outcome::Import => {
                self.request_image();
                return;
            }
            image_chooser::Outcome::Chosen(chosen) => chosen,
        };
        let state = opened.image_chooser.take().expect("a dialog open");
        let opener = state.opener;
        let answer = match (opener.feature, chosen.object) {
            (Feature::Attribute(_), _) => chooser::Answer::Path(chosen.file),
            (Feature::Reference(_), Some(object)) => chooser::Answer::Object(object),
            (Feature::Reference(_), None) => {
                let store = opened.context.document().store();
                let checked = opened.context.app().image_chooser(state.chooser);
                let declared = image_chooser::declaration(store, checked, &chosen.file);
                if let Some((parent, draft)) = declared {
                    self.add_and_choose(&opener, parent, draft);
                }
                return;
            }
        };
        self.answer_field(&opener, answer);
    }

    /// The answer of the interface to the request `id` of [`AppState::open_request`], of this
    /// application or of that of design; ignored once the dialog is closed.
    fn open_failed(&mut self, id: u64, error: ImageError) {
        let dialog = (self.app.as_mut()).and_then(|app| app.image_chooser.as_mut());
        if dialog.is_some_and(|dialog| dialog.open_failed(id, &error)) {
            return;
        }
        if let Some(session) = &mut self.design {
            session.state.open_failed(id, error);
        }
    }

    /// The dialog of images open, as the interface reads it; `None` without one, or under a
    /// dialog of the application (see [`AppState::chooser`]).
    pub fn image_chooser(&self) -> Option<ImageChooserRef<'_>> {
        if self.dialog.is_some() {
            return None;
        }
        let app = self.app.as_ref()?;
        let state = app.image_chooser.as_ref()?;
        let title = owned_form(app, &state.opener.view, state.opener.owner)?
            .field_label(state.opener.feature)?;
        Some(ImageChooserRef {
            state,
            files: &app.images,
            library: app.context.app().image_chooser(state.chooser).library,
            title,
            texts: &self.texts,
            catalog: &self.catalog,
            language: self.text_language,
        })
    }

    /// The file to open in another program, asked by the dialog of images open: the interface
    /// opens it once per request, and tells only a failure ([`Intent::OpenFailed`]).
    pub fn open_request(&self) -> Option<&OpenRequest> {
        (self.app.as_ref()?.image_chooser.as_ref()?).open_request()
    }

    /// The creation dialog open, as the interface reads it; `None` without one, or under a
    /// dialog of the application (see [`AppState::chooser`]).
    pub fn creator(&self) -> Option<CreatorRef<'_>> {
        if self.dialog.is_some() {
            return None;
        }
        let app = self.app.as_ref()?;
        let state = app.creator.as_ref()?;
        let form = (state.form.read(app.context.document().store()))
            .texts(&self.catalog, self.text_language)
            .images(app.images())
            .validation(&app.validation, &app.context.app().labels, &app.language);
        Some(CreatorRef {
            state,
            form,
            title: &app.creators[state.creator.index()].title,
            texts: &self.texts,
        })
    }

    /// The choice dialog open, as the interface reads it, its title the label of its field in
    /// the current language; `None` without one. A dialog of the application (that of the
    /// unsaved changes, at a close) is drawn instead: the choice dialog comes back after it.
    pub fn chooser(&self) -> Option<ChooserRef<'_>> {
        if self.dialog.is_some() {
            return None;
        }
        let app = self.app.as_ref()?;
        let state = app.chooser.as_ref()?;
        let title = owned_form(app, &state.opener.view, state.opener.owner)?
            .field_label(state.opener.feature)?;
        Some(state.read(
            title,
            &app.chooser_trees[state.chooser.index()],
            app.images(),
            &self.texts,
        ))
    }

    /// Makes `language` the current language, if `languages` has it: it becomes the choice of
    /// the user, saved in the session state. If it is already the current one, nothing is
    /// computed; otherwise everything that depends on the language is computed again, by the
    /// same functions as at the opening, and the state of the views stays.
    fn set_language(&mut self, language: &str) {
        let Some(opened) = &mut self.app else {
            return;
        };
        let app = opened.context.app();
        if !app.languages.iter().any(|l| l == language) {
            return;
        }
        // The current language, chosen in the menu, becomes the choice of the user, saved even
        // if the system changes language; nothing else changes.
        opened.wanted = Initial {
            language: language.to_owned(),
            chosen: true,
        };
        if opened.language == language {
            return;
        }
        opened.language = language.to_owned();
        let model = opened.context.document().model();
        let mut lookup = LabelLookup::new(&app.labels, model, language);
        let text_language = TextLanguage::of(language);
        let problem_labels = problems::labels(&self.catalog, text_language, language);
        opened.layout.relabel(
            app,
            model,
            opened.context.document().store(),
            &mut lookup,
            &problem_labels,
        );
        opened.title = window_title(app, &mut lookup);
        actions::Action::relabel(&mut opened.actions, app, &opened.menu_bar, &mut lookup);
        opened.menu_labels = menu::menu_labels(app, &mut lookup);
        chooser::ChooserTree::relabel(&mut opened.chooser_trees, app, model, &mut lookup);
        opened.creators = creator::entries(app, model, &mut lookup);
        if let Some(state) = &mut opened.creator {
            let store = opened.context.document().store();
            state.form.relabel(app, model, store, &mut lookup);
        }
        if let Some(state) = &mut opened.image_chooser {
            state.relabel(text_language);
        }
        check_constraint_messages(model, &mut lookup);
        check_source_labels(app, &mut lookup);
        // The missing labels of the new language replace those of the previous one.
        opened.missing_labels = lookup.missing().to_vec();
        self.text_language = text_language;
        self.refresh_texts();
        self.refresh_title();
        // The texts of the problems in the new language.
        self.refresh_problems();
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

/// The locations of the sources that differ from the files they declare, absolute.
fn chosen_locations(context: &AppContext) -> Vec<SourceLocation> {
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
fn source_sessions(locations: Vec<SourceLocation>) -> Vec<SourceSession> {
    let session = |location: SourceLocation| SourceSession {
        id: location.source,
        file: location.file,
    };
    locations.into_iter().map(session).collect()
}

/// The size that `app.json` declares for the window, or the default one.
fn declared_size(window: &ortelia_config::CheckedWindow) -> (f32, f32) {
    (
        window.width.map_or(DEFAULT_SIZE.0, |w| w as f32),
        window.height.map_or(DEFAULT_SIZE.1, |h| h as f32),
    )
}

/// The state that `app` declares: that of its views `layout`, just built.
fn declared_state(
    app: &ortelia_config::CheckedApp,
    model: &Model,
    layout: &WindowLayout,
) -> SessionFile {
    layout_state(layout, model, declared_size(&app.window))
}

/// The part of the session state that `app.json` declares too: the size of the window, kept
/// within bounds, the layout of each table, the shares of each split, the following of each tree;
/// and the current tab of each tab stack, which is not declared: the first one when the
/// application opens.
fn layout_state(layout: &WindowLayout, model: &Model, (width, height): (f32, f32)) -> SessionFile {
    let views = layout.views();
    SessionFile {
        format_version: session::FORMAT_VERSION.to_owned(),
        language: None,
        window: Some(WindowSession {
            width: Some(bounded_window_size(width)),
            height: Some(bounded_window_size(height)),
        }),
        views: (views.iter())
            .filter_map(|view| match &view.content {
                ViewContent::Table(table) => Some(ViewSession {
                    id: view.id().to_owned(),
                    table: Some(table.session(layout::table_model(table.document(), model))),
                }),
                // A form keeps nothing in the session state, nor a tree: the identifiers of
                // its objects last only for the session.
                ViewContent::Form(_) | ViewContent::Tree(_) | ViewContent::Empty => None,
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
        trees: (views.iter())
            .filter_map(|view| match &view.content {
                ViewContent::Tree(tree) => Some(TreeSession {
                    view: view.id().to_owned(),
                    follow_selection: tree.follow()?,
                }),
                _ => None,
            })
            .collect(),
        design: None,
    }
}

/// A size of the window, kept within the bounds of `window` in `app.json`.
fn bounded_window_size(size: f32) -> f32 {
    size.clamp(MIN_WINDOW_SIZE as f32, MAX_WINDOW_SIZE as f32)
}

/// Looks up the label of the message of each constraint of the model, so that a missing one
/// is reported when the application opens or changes language, and not at the first problem.
fn check_constraint_messages(model: &Model, lookup: &mut LabelLookup<'_>) {
    for key in model.constraints().iter().filter_map(|c| c.message()) {
        lookup.key(key);
    }
}

/// Looks up the label of each source that declares one, so that a missing one is reported when
/// the application opens or changes language, and not at the first dialog that names it.
fn check_source_labels(app: &ortelia_config::CheckedApp, lookup: &mut LabelLookup<'_>) {
    for key in app.sources.iter().filter_map(|s| s.label.as_deref()) {
        lookup.key(key);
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

#[cfg(test)]
mod action_editor_tests;
#[cfg(test)]
mod analysis_tests;
#[cfg(test)]
mod column_icon_tests;
#[cfg(test)]
mod condition_tests;
#[cfg(test)]
mod config_paths_tests;
#[cfg(test)]
mod content_tests;
#[cfg(test)]
mod creator_tests;
#[cfg(test)]
mod design_config_tests;
#[cfg(test)]
mod empty_tests;
#[cfg(test)]
mod error_message_tests;
#[cfg(test)]
mod feature_tests;
#[cfg(test)]
mod icon_editor_tests;
#[cfg(test)]
mod image_chooser_tests;
#[cfg(test)]
mod image_tests;
#[cfg(test)]
mod imported_models_tests;
#[cfg(test)]
mod label_editor_tests;
#[cfg(test)]
mod language_tests;
#[cfg(test)]
mod links_tests;
#[cfg(test)]
mod menu_editor_tests;
#[cfg(test)]
mod model_editor_tests;
#[cfg(test)]
mod presentation_editor_tests;
#[cfg(test)]
mod row_per_tests;
#[cfg(test)]
mod saving_tests;
#[cfg(test)]
mod session_tests;
#[cfg(test)]
mod shown_columns_tests;
#[cfg(test)]
mod shown_texts_tests;
#[cfg(test)]
mod table_columns_tests;
#[cfg(test)]
mod table_detail_tests;
#[cfg(test)]
mod test_support;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod validation_tests;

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

/// The form of the view `view`, which reads the fields of `owner`: those of the object shown,
/// or of a row of a content; `None` if the view is not a form.
fn owned_form<'a>(opened: &'a OpenedApp, view: &str, owner: Owner) -> Option<FormRef<'a>> {
    let ViewContent::Form(form) = &opened.layout.view(view)?.content else {
        return None;
    };
    let read_only = shows_read_only(&opened.context, form);
    Some(
        form.read(opened.context.document().store())
            .read_only(read_only)
            .creators(&opened.creators)
            .images(opened.images())
            .owned(owner),
    )
}
