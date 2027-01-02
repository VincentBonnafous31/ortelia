//! What the interface asks: every gesture of the user becomes an [`Intent`].

use std::path::PathBuf;

use ortelia_model::validation::Feature;
use ortelia_service::images::ImageError;

use crate::chart::ChartIntent;
use crate::chooser::ChooserIntent;
use crate::creator::CreatorIntent;
use crate::form::{FormIntent, Owner};
use crate::image_chooser::ImageChooserIntent;
use crate::layout_editor::ArrangeIntent;
use crate::model_import::ModelImportIntent;
use crate::sync::{SyncIntent, SyncSubject};
use crate::table::TableIntent;
use crate::tree::TreeIntent;
use crate::view_config::ViewConfigIntent;
use crate::windows::WindowGeometry;

/// What the user interface asks of the application.
#[derive(Debug, Clone, PartialEq)]
pub enum Intent {
    /// An intent of the table of the view `view`, applied to that table only.
    Table { view: String, intent: TableIntent },
    /// An intent of the form of the view `view`, applied to that form only.
    Form { view: String, intent: FormIntent },
    /// An intent of the tree of the view `view`, applied to that tree only.
    Tree { view: String, intent: TreeIntent },
    /// An intent of the chart of the view `view`, applied to that chart only.
    Chart { view: String, intent: ChartIntent },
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
    /// The window of design has a new size, and a new position when the system gives it (never
    /// under Wayland).
    DesignWindowChanged(WindowGeometry),
    /// The same for the window `window` of `windows`.
    SecondaryWindowChanged {
        window: String,
        geometry: WindowGeometry,
    },
    /// Opens the window `window` of `windows`, or brings it to the front.
    OpenWindow { window: String },
    /// The close button of the window `window` of `windows`: nothing while a dialog is shown.
    CloseWindow { window: String },
    /// The user moved a separator of the split `split`: the shares of its children, in order,
    /// as the interface has them (they need not add up to 1).
    SplitResized { split: String, shares: Vec<f32> },
    /// The user chose a tab of the tab stack `stack`: that of its child `tab`.
    ShowTab { stack: String, tab: String },
    /// The user chose a language: a code of `languages`.
    SetLanguage(String),
    /// The user chose the unit `unit` to show the values of the quantity `quantity`, both by
    /// their names; `None`: that of the model.
    SetUnit {
        quantity: String,
        unit: Option<String>,
    },
    /// Runs the action `action` (its identifier) of the widget of the view `view`: a button of
    /// the toolbar, an entry of the context menu, a shortcut. Nothing over a dialog, nor if the
    /// action does not apply.
    Action { view: String, action: String },
    /// An answer of the dialog of a deletion that deletes: Supprimer, or, when references
    /// designate the deleted objects, Supprimer et vider les références or Supprimer et garder les
    /// identifiants. Annuler is [`Intent::CloseDialog`].
    ConfirmDelete(LinkFate),
    /// Runs the action of the window `action` (its identifier): an action on the source it names,
    /// or the opening of a window, from an entry or a shortcut. Nothing over a dialog, nor if it
    /// does not apply.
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
    /// The file of the request `id` (see
    /// [`AppState::open_request`](crate::AppState::open_request)) could not be opened.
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
    /// The action `SyncLabels` or `SyncPresentations`: opens the dialog of this synchronization.
    OpenSync(SyncSubject),
    /// Writes the default menu bar in the configuration edited.
    WriteMenuBar,
    /// An intent of the dialog of a synchronization.
    Sync(SyncIntent),
    /// An intent of the dialog « Créer le modèle », which the action `ImportModel` opens.
    ModelImport(ModelImportIntent),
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

    /// An intent of the chart of the view `view`.
    pub fn chart(view: &str, intent: ChartIntent) -> Intent {
        Intent::Chart {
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
