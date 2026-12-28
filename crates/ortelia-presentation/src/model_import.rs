//! The dialog « Créer le modèle » (specification `model-from-file`): the action `ImportModel` of
//! the window of design asks for a JSON file, the service deduces a model from it, and this
//! dialog shows what would be created, with the names of the package and of the root class to
//! choose.
//!
//! « Créer » adds the package to the model edited, with its labels. If the application is not
//! linked to any data yet, the same transaction declares the root class and the file as a source:
//! its content is then shown at once. The document only changes, as in any gesture of the window
//! of design: nothing is written before Enregistrer.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use ortelia_model::analysis::models_of;
use ortelia_model::document::Edit;
use ortelia_model::fragment::Fragment;
use ortelia_model::metamodel::{BuiltinModel, RefId};
use ortelia_model::store::{ObjectId, Store, StoreError};
use ortelia_service::app::AppContext;
use ortelia_service::builtin::DESIGN_APP_SOURCE;
use ortelia_service::model_import::{
    ImportedModel, import_json, is_identifier, package_fragment, package_name, root_name,
};

use crate::form::next_number;
use crate::label_sync::LabelTree;
use crate::layout::ViewContent;
use crate::sources::OpenFailure;
use crate::state::OpenedApp;
use crate::texts::{Catalog, ImportText, Message, TextLanguage};
use crate::view_config::{NewSource, is_cited, reference, written_path};
use crate::{AppState, Intent, broker, configuration};

/// The dialog open.
#[derive(Debug)]
pub(crate) struct ModelImportState {
    /// The number of this opening, never given before.
    opening: u64,
    file: PathBuf,
    imported: ImportedModel,
    /// The names typed.
    package: String,
    root_class: String,
    /// The names of the packages of the models edited, which the new one cannot take.
    packages: Vec<String>,
    link: DataLink,
}

/// Whether the creation also links the application to the file.
#[derive(Debug, Clone, PartialEq, Eq)]
enum DataLink {
    /// The root class and the source are declared, in the object `model` of the configuration.
    Declared {
        application: ObjectId,
        section: ObjectId,
    },
    /// The configuration names no model.
    NoModel,
    /// The configuration has a root class or a source already.
    Kept,
    /// The model does not have the whole file: it could not read it.
    Incomplete,
    /// The application reads or writes the file already: its configuration, its model...
    OwnFile,
    /// `_type_` gives a name that a class of the models edited has: it would be ambiguous.
    SameClass(String),
}

/// An interaction with the dialog.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModelImportIntent {
    /// The name of the package typed.
    Package(String),
    /// The name of the root class typed.
    RootClass(String),
    /// « Créer ».
    Create,
    /// « Annuler », or Escape.
    Cancel,
}

/// The list of packages of a model, in the metamodel.
fn packages_of_model(store: &Store) -> Option<RefId> {
    let model = store.model();
    let class = model.builtin_class(BuiltinModel::Metamodel, "Model")?;
    model.class(class).reference("packages")
}

/// The model edited, and its list of packages, if one can be added.
fn package_list(context: &AppContext) -> Option<(ObjectId, RefId)> {
    let store = context.document().store();
    // Only the application of design has a configuration among its objects.
    configuration::application(store)?;
    let packages = packages_of_model(store)?;
    // The imported models are read-only.
    let model =
        (models_of(store).into_iter()).find(|&model| context.can_create_in(model, packages))?;
    Some((model, packages))
}

/// `true` if the action `ImportModel` applies: in the window of design, without a form whose
/// changes wait (the selection of the new package would give them up).
pub(crate) fn applies(app: &OpenedApp) -> bool {
    package_list(&app.context).is_some() && !app.form_modified()
}

/// The configuration edited and its object `model`, if it names a file and no root class yet, and
/// if the configuration has no source.
fn section_to_link(store: &Store) -> Result<(ObjectId, ObjectId), DataLink> {
    let application = configuration::application(store).ok_or(DataLink::NoModel)?;
    let children = |name| store.children(application, reference(store, application, name));
    let &section = children("model").first().ok_or(DataLink::NoModel)?;
    let has_root = store
        .link(section, reference(store, section, "root"))
        .is_some();
    if has_root || !children("sources").is_empty() {
        return Err(DataLink::Kept);
    }
    Ok((application, section))
}

/// The names of the packages at the top of the models of the document, imported ones included.
fn package_names(store: &Store) -> Vec<String> {
    let Some(packages) = packages_of_model(store) else {
        return Vec::new();
    };
    (models_of(store).into_iter())
        .flat_map(|model| store.children(model, packages))
        .filter_map(|&package| Some(store.identifier_of(package)?.to_owned()))
        .collect()
}

/// `true` if `file` is one of the files of the application edited.
fn is_own_file(context: &AppContext, file: &Path) -> bool {
    let mut sources = context.sources().iter();
    let app_file = sources.find(|source| source.id == DESIGN_APP_SOURCE);
    let app_file = app_file.and_then(|source| source.location.as_deref());
    is_cited(
        context,
        app_file.unwrap_or_else(|| context.app_file()),
        file,
    )
}

/// The first of `names` that a class of the models edited has, imported ones included.
fn class_taken(store: &Store, names: &[String]) -> Option<String> {
    let class = (store.model()).builtin_class(BuiltinModel::Metamodel, "Class")?;
    let taken: HashSet<&str> = (models_of(store).into_iter())
        .flat_map(|model| store.descendants(model))
        .filter(|&obj| store.class_of(obj) == class)
        .filter_map(|obj| store.identifier_of(obj))
        .collect();
    names
        .iter()
        .find(|name| taken.contains(name.as_str()))
        .cloned()
}

impl ModelImportState {
    fn new(context: &AppContext, file: PathBuf, imported: ImportedModel) -> ModelImportState {
        let store = context.document().store();
        let link = match section_to_link(store) {
            Err(reason) => reason,
            Ok(_) if !imported.dropped.is_empty() => DataLink::Incomplete,
            Ok(_) if is_own_file(context, &file) => DataLink::OwnFile,
            Ok((application, section)) => match class_taken(store, &imported.type_names) {
                Some(name) => DataLink::SameClass(name),
                None => DataLink::Declared {
                    application,
                    section,
                },
            },
        };
        ModelImportState {
            opening: next_number(),
            package: package_name(&file),
            root_class: root_name(&imported, &file),
            packages: package_names(store),
            link,
            file,
            imported,
        }
    }

    fn package_problem(&self) -> Option<ImportText<'static>> {
        name_problem(&self.package)
            .or_else(|| (self.packages.contains(&self.package)).then_some(ImportText::PackageTaken))
    }

    fn root_problem(&self) -> Option<ImportText<'static>> {
        name_problem(&self.root_class).or_else(|| {
            (self.imported.is_taken(&self.root_class)).then_some(ImportText::ClassTaken)
        })
    }

    fn can_create(&self) -> bool {
        self.package_problem().is_none() && self.root_problem().is_none()
    }
}

/// Why `name` cannot name an element of a model.
fn name_problem(name: &str) -> Option<ImportText<'static>> {
    if name.is_empty() {
        Some(ImportText::NameEmpty)
    } else if !is_identifier(name) {
        Some(ImportText::NameInvalid)
    } else {
        None
    }
}

/// Adds the package to the model, its labels, and the link to the file if there is one to make,
/// in one transaction. Gives the model and the new package.
fn create(context: &mut AppContext, state: &ModelImportState) -> Option<(ObjectId, ObjectId)> {
    let (model, packages) = package_list(context)?;
    let definition = (state.imported).package(&state.package, &state.root_class);
    let fragment = match package_fragment(&definition, context.model().clone()) {
        Ok(fragment) => fragment,
        Err(failure) => {
            // Cannot happen for the names checked; logged rather than a panic.
            tracing::error!(errors = failure.error_count, "package not built");
            return None;
        }
    };
    let source = matches!(state.link, DataLink::Declared { .. }).then(|| {
        let stem = state.file.file_stem().unwrap_or_default();
        NewSource {
            // Unique: the configuration has no other source.
            id: stem.to_string_lossy().into_owned(),
            file: written_path(&state.file, configuration::configuration_folder(context)),
            target: state.imported.source_target(),
        }
    });
    let labels = LabelTree::creatable(context);
    let mut edit = context.document_mut().edit();
    let package = add_package(&mut edit, model, packages, fragment)?;
    let result = labels
        .map_or(Ok(()), |labels| labels.create_under(&mut edit, package))
        .and_then(|()| match (&state.link, &source) {
            (
                &DataLink::Declared {
                    application,
                    section,
                },
                Some(source),
            ) => {
                link(&mut edit, package, section)?;
                source.write(&mut edit, application)
            }
            _ => Ok(()),
        });
    drop(edit);
    match result {
        Ok(()) => tracing::info!(
            classes = definition.classes.len(),
            enums = definition.enums.len(),
            linked = source.is_some(),
            "model created from a file"
        ),
        Err(error) => tracing::error!(%error, "model created from a file, but not completed"),
    }
    Some((model, package))
}

fn add_package(
    edit: &mut Edit<'_>,
    model: ObjectId,
    packages: RefId,
    fragment: Fragment,
) -> Option<ObjectId> {
    match edit.append(model, packages, fragment) {
        Ok(added) => added.first().copied(),
        Err(error) => {
            tracing::error!(%error, "package not added");
            None
        }
    }
}

/// Declares the first class of `package` as the root of the application, in `section`.
fn link(edit: &mut Edit<'_>, package: ObjectId, section: ObjectId) -> Result<(), StoreError> {
    let store = edit.store();
    let classes = reference(store, package, "classes");
    let root_class = store.children(package, classes).first().copied();
    let root = reference(store, section, "root");
    edit.set_link(section, root, root_class)
}

impl AppState {
    /// The action [`Intent::ImportModel`]: asks for the file, unless a dialog is open or the
    /// action does not apply.
    pub(crate) fn import_model(&mut self) {
        if self.dialog_shown() || !self.app.as_ref().is_some_and(applies) {
            return;
        }
        self.request_model_file();
    }

    /// The file chosen: opens the dialog, or that of the failure.
    pub(crate) fn model_file_chosen(&mut self, file: PathBuf) {
        let Some(app) = self.app.as_mut().filter(|app| applies(app)) else {
            return;
        };
        match import_json(&file) {
            Ok(imported) => {
                app.model_import = Some(ModelImportState::new(&app.context, file, imported));
            }
            Err(error) => {
                tracing::warn!(file = %file.display(), %error, "no model deduced");
                self.show_open_failure(OpenFailure::Model { file, error });
            }
        }
    }

    pub(crate) fn apply_model_import(&mut self, intent: ModelImportIntent) {
        let Some(app) = &mut self.app else {
            return;
        };
        let Some(state) = &mut app.model_import else {
            return;
        };
        match intent {
            ModelImportIntent::Package(name) => state.package = name,
            // A name that the file gives does not change.
            ModelImportIntent::RootClass(name) => {
                if state.imported.root_class.is_none() {
                    state.root_class = name;
                }
            }
            ModelImportIntent::Create => {
                if state.can_create()
                    && let Some(state) = app.model_import.take()
                    && let Some((model, package)) = create(&mut app.context, &state)
                {
                    show_package(app, model, package);
                }
            }
            ModelImportIntent::Cancel => app.model_import = None,
        }
    }

    /// The dialog open, as the interface reads it; `None` without one, or under a dialog of the
    /// application (see [`AppState::chooser`]).
    pub fn model_import(&self) -> Option<ModelImportRef<'_>> {
        if self.dialog.is_some() {
            return None;
        }
        Some(ModelImportRef {
            state: self.app.as_ref()?.model_import.as_ref()?,
            catalog: &self.catalog,
            language: self.text_language,
            cancel_text: &self.texts.button_cancel,
        })
    }
}

/// Selects the new package in the trees, whose form then shows it.
fn show_package(app: &mut OpenedApp, model: ObjectId, package: ObjectId) {
    let store = app.context.document().store();
    let events: Vec<_> = (app.layout.views_mut().into_iter())
        .filter_map(|view| {
            let id = view.id().to_owned();
            let ViewContent::Tree(tree) = &mut view.content else {
                return None;
            };
            Some((id, tree.created(store, model, package)))
        })
        .collect();
    for (view, event) in events {
        broker::publish(&mut app.layout, &app.broker, store, &view, &event);
    }
}

/// The dialog, as the interface reads it.
#[derive(Clone, Copy)]
pub struct ModelImportRef<'a> {
    state: &'a ModelImportState,
    catalog: &'a Catalog,
    language: TextLanguage,
    cancel_text: &'a str,
}

/// A name to choose.
#[derive(Debug)]
pub struct ImportField<'a> {
    pub label: String,
    pub value: &'a str,
    /// `false` if the file gives the name.
    pub is_editable: bool,
    /// Why this name is refused.
    pub problem: Option<String>,
}

/// A line of what was found in the file. Its text is asked apart, for the lines in view only.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImportRow {
    Classes,
    Class(usize),
    Enums,
    Enum(usize),
    Dropped,
    DroppedKey(usize),
    Unsure,
    UnsureKey(usize),
}

impl ImportRow {
    /// `true` for the title of a part, `false` for a line under it.
    pub fn is_title(self) -> bool {
        matches!(
            self,
            ImportRow::Classes | ImportRow::Enums | ImportRow::Dropped | ImportRow::Unsure
        )
    }
}

impl<'a> ModelImportRef<'a> {
    fn text(&self, text: ImportText<'_>) -> String {
        self.catalog.text(self.language, &Message::Import(text))
    }

    pub fn title(&self) -> String {
        self.text(ImportText::Title)
    }

    /// The number of this opening.
    pub fn opening(&self) -> u64 {
        self.state.opening
    }

    /// The line that names the file.
    pub fn file(&self) -> String {
        let file = file_name(&self.state.file);
        self.text(ImportText::File { file: &file })
    }

    pub fn package(&self) -> ImportField<'a> {
        ImportField {
            label: self.text(ImportText::Package),
            value: &self.state.package,
            is_editable: true,
            problem: self.state.package_problem().map(|text| self.text(text)),
        }
    }

    pub fn root_class(&self) -> ImportField<'a> {
        ImportField {
            label: self.text(ImportText::RootClass),
            value: &self.state.root_class,
            is_editable: self.state.imported.root_class.is_none(),
            problem: self.state.root_problem().map(|text| self.text(text)),
        }
    }

    /// What was found: the classes, the enums, the keys left out and those to check, each part
    /// under its title; a part without line is left out.
    pub fn rows(&self) -> Vec<ImportRow> {
        let imported = &self.state.imported;
        let draft = imported.draft();
        let part = |title, count, row: fn(usize) -> ImportRow| {
            let title = (count > 0).then_some(title);
            title.into_iter().chain((0..count).map(row))
        };
        part(ImportRow::Classes, draft.classes.len(), ImportRow::Class)
            .chain(part(ImportRow::Enums, draft.enums.len(), ImportRow::Enum))
            .chain(part(
                ImportRow::Dropped,
                imported.dropped.len(),
                ImportRow::DroppedKey,
            ))
            .chain(part(
                ImportRow::Unsure,
                imported.unsure.len(),
                ImportRow::UnsureKey,
            ))
            .collect()
    }

    /// The text of a line of [`ModelImportRef::rows`].
    pub fn row_text(&self, row: ImportRow) -> String {
        let imported = &self.state.imported;
        let draft = imported.draft();
        match row {
            ImportRow::Classes => self.text(ImportText::Classes {
                count: draft.classes.len(),
            }),
            ImportRow::Enums => self.text(ImportText::Enums {
                count: draft.enums.len(),
            }),
            ImportRow::Dropped => self.text(ImportText::Dropped),
            ImportRow::Unsure => self.text(ImportText::Unsure),
            ImportRow::Class(index) => {
                let class = &draft.classes[index];
                // The root, the first one, has the name typed.
                let name = if index == 0 {
                    &self.state.root_class
                } else {
                    &class.name
                };
                let count = class.attributes.len() + class.references.len();
                self.text(match &class.super_class {
                    Some(parent) => ImportText::Subclass {
                        name,
                        parent,
                        count,
                    },
                    None => ImportText::Class { name, count },
                })
            }
            ImportRow::Enum(index) => {
                let def = &draft.enums[index];
                let literals: Vec<&str> = def.literals.iter().map(|l| l.name.as_str()).collect();
                self.text(ImportText::Enum {
                    name: &def.name,
                    literals: &literals.join(", "),
                })
            }
            ImportRow::DroppedKey(index) => {
                let dropped = &imported.dropped[index];
                self.text(ImportText::DroppedKey {
                    key: &dropped.path,
                    reason: dropped.reason,
                })
            }
            ImportRow::UnsureKey(index) => {
                let unsure = &imported.unsure[index];
                let key = &unsure.path;
                self.text(if unsure.is_list {
                    ImportText::UnsureList { key }
                } else {
                    ImportText::UnsureValue { key }
                })
            }
        }
    }

    /// Whether the application will read the file, or why not.
    pub fn link_text(&self) -> String {
        let file = file_name(&self.state.file);
        self.text(match &self.state.link {
            DataLink::Declared { .. } => ImportText::LinkDeclared { file: &file },
            DataLink::NoModel => ImportText::LinkNoModel,
            DataLink::Kept => ImportText::LinkKept,
            DataLink::Incomplete => ImportText::LinkIncomplete,
            DataLink::OwnFile => ImportText::LinkOwnFile,
            DataLink::SameClass(name) => ImportText::LinkSameClass { name },
        })
    }

    /// `true` if « Créer » is active: both names are right.
    pub fn can_create(&self) -> bool {
        self.state.can_create()
    }

    pub fn create_text(&self) -> String {
        self.text(ImportText::Create)
    }

    pub fn cancel_text(&self) -> &'a str {
        self.cancel_text
    }

    /// The intent of `intent` of the dialog.
    pub fn intent(&self, intent: ModelImportIntent) -> Intent {
        Intent::ModelImport(intent)
    }
}

pub(crate) fn file_name(file: &Path) -> String {
    file.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}
