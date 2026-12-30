//! The dialog « Créer le modèle » (specification `model-from-file`): the action `ImportModel`, on
//! the model selected in the tree of design, asks for a JSON file, data or a JSON Schema, the
//! service makes a model from it, and this dialog shows what would be created, with the names of
//! the package and of the root class to choose.
//!
//! « Créer » adds the package to the model edited, with its labels. If the application is not
//! linked to any data yet, the same transaction declares the root class, and a file of data as a
//! source: its content is then shown at once. The document only changes, as in any gesture of the window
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
    FileKind, ImportedModel, import_json, is_identifier, package_fragment, package_name, root_name,
};

use crate::form::next_number;
use crate::label_sync::LabelTree;
use crate::layout::ViewContent;
use crate::presentation_sync::PresentationTree;
use crate::sources::{OpenFailure, written_path};
use crate::state::OpenedApp;
use crate::texts::{Catalog, ImportText, Message, TextLanguage};
use crate::view_config::{NewSource, is_cited, reference};
use crate::{AppState, Intent, broker, configuration};

/// The dialog open.
#[derive(Debug)]
pub(crate) struct ModelImportState {
    /// The number of this opening, never given before.
    opening: u64,
    /// The object `Model` that receives the package.
    model: ObjectId,
    file: PathBuf,
    imported: ImportedModel,
    /// The names typed.
    package: String,
    root_class: String,
    /// The names of the packages of the models edited, which the new one cannot take.
    packages: Vec<String>,
    link: DataLink,
}

/// Whether the creation also links the application to the model.
#[derive(Debug, Clone, PartialEq, Eq)]
enum DataLink {
    /// The root class is declared in the object `model` of the configuration, and a source in
    /// its application if the file holds data.
    Declared {
        section: ObjectId,
        source_in: Option<ObjectId>,
    },
    /// The root class of a schema is abstract: that of an application is not.
    AbstractRoot,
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

/// `true` if a package can be added to `obj`: a model of the document, not an imported one,
/// which is read-only.
pub(crate) fn can_receive(context: &AppContext, obj: ObjectId) -> bool {
    let store = context.document().store();
    let class = (store.model()).builtin_class(BuiltinModel::Metamodel, "Model");
    store.is_alive(obj)
        && class == Some(store.class_of(obj))
        && packages_of_model(store).is_some_and(|packages| context.can_create_in(obj, packages))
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

/// What the creation of the model `imported` from `file` links to the application.
fn link_of(context: &AppContext, file: &Path, imported: &ImportedModel) -> DataLink {
    let store = context.document().store();
    let (application, section) = match section_to_link(store) {
        Ok(found) => found,
        Err(reason) => return reason,
    };
    if imported.draft().classes[0].is_abstract {
        return DataLink::AbstractRoot;
    }
    let source_in = match imported.kind {
        FileKind::Schema => None,
        FileKind::Data if !imported.dropped.is_empty() => return DataLink::Incomplete,
        FileKind::Data if is_own_file(context, file) => return DataLink::OwnFile,
        FileKind::Data => Some(application),
    };
    match class_taken(store, &imported.type_names) {
        Some(name) => DataLink::SameClass(name),
        None => DataLink::Declared { section, source_in },
    }
}

impl ModelImportState {
    fn new(
        context: &AppContext,
        model: ObjectId,
        file: PathBuf,
        imported: ImportedModel,
    ) -> ModelImportState {
        ModelImportState {
            opening: next_number(),
            model,
            package: package_name(&file),
            root_class: root_name(&imported, &file),
            packages: package_names(context.document().store()),
            link: link_of(context, &file, &imported),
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

/// Adds the package to the model, its labels, the presentations of its classes, and what links the application to it if there is
/// something to declare, in one transaction. Gives the new package.
fn create(context: &mut AppContext, state: &ModelImportState) -> Option<ObjectId> {
    let packages = packages_of_model(context.document().store())?;
    let definition = (state.imported).package(&state.package, &state.root_class);
    let fragment = match package_fragment(&definition, context.model().clone()) {
        Ok(fragment) => fragment,
        Err(failure) => {
            // Cannot happen for the names checked; logged rather than a panic.
            tracing::error!(errors = failure.error_count, "package not built");
            return None;
        }
    };
    let (section, source_in) = match state.link {
        DataLink::Declared { section, source_in } => (Some(section), source_in),
        _ => (None, None),
    };
    let source = source_in.map(|application| {
        let stem = state.file.file_stem().unwrap_or_default();
        let source = NewSource {
            // Unique: the configuration has no other source.
            id: stem.to_string_lossy().into_owned(),
            file: written_path(&state.file, configuration::configuration_folder(context)),
            target: state.imported.source_target(),
        };
        (application, source)
    });
    let labels = LabelTree::creatable(context);
    let presentations = PresentationTree::creatable(context);
    let titles = (state.imported).titles(&state.package, &state.root_class);
    let title = |full_name: &str| titles.get(full_name).cloned();
    let mut edit = context.document_mut().edit();
    let package = add_package(&mut edit, state.model, packages, fragment)?;
    let result = labels
        .map_or(Ok(()), |labels| {
            labels.create_under(&mut edit, package, title)
        })
        .and_then(|()| match presentations {
            Some(presentations) => presentations.create_under(&mut edit, package),
            None => Ok(()),
        })
        .and_then(|()| section.map_or(Ok(()), |section| link(&mut edit, package, section)))
        .and_then(|()| match &source {
            Some((application, source)) => source.write(&mut edit, *application),
            None => Ok(()),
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
    Some(package)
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
    /// The file chosen for `model`: opens the dialog, or that of the failure.
    pub(crate) fn model_file_chosen(&mut self, model: ObjectId, file: PathBuf) {
        // The model may be gone since the request: the document of the preview is read again.
        let Some(app) = (self.app.as_mut()).filter(|app| can_receive(&app.context, model)) else {
            return;
        };
        match import_json(&file) {
            Ok(imported) => {
                app.model_import = Some(ModelImportState::new(&app.context, model, file, imported));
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
                    && let Some(package) = create(&mut app.context, &state)
                {
                    show_package(app, package);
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
fn show_package(app: &mut OpenedApp, package: ObjectId) {
    let store = app.context.document().store();
    let events: Vec<_> = (app.layout.views_mut().into_iter())
        .filter_map(|view| {
            let id = view.id().to_owned();
            let ViewContent::Tree(tree) = &mut view.content else {
                return None;
            };
            Some((id, tree.created(store, package)))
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

/// A part of what was found in the file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ImportPart {
    Classes,
    Enums,
    DataTypes,
    /// The keys left out.
    Dropped,
    LostRules,
    /// The keys to check.
    Unsure,
}

impl ImportPart {
    /// In the order of the dialog.
    const ALL: [ImportPart; 6] = [
        ImportPart::Classes,
        ImportPart::Enums,
        ImportPart::DataTypes,
        ImportPart::Dropped,
        ImportPart::LostRules,
        ImportPart::Unsure,
    ];

    /// The number of its lines, without its title.
    fn count(self, imported: &ImportedModel) -> usize {
        let draft = imported.draft();
        match self {
            ImportPart::Classes => draft.classes.len(),
            ImportPart::Enums => draft.enums.len(),
            ImportPart::DataTypes => draft.data_types.len(),
            ImportPart::Dropped => imported.dropped.len(),
            ImportPart::LostRules => imported.rules.len(),
            ImportPart::Unsure => imported.unsure.len(),
        }
    }
}

/// A line of what was found in the file. Its text is asked apart, for the lines in view only.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImportRow {
    part: ImportPart,
    /// The place of the line in its part; `None` for the title of the part.
    line: Option<usize>,
}

impl ImportRow {
    /// `true` for the title of a part, `false` for a line under it.
    pub fn is_title(self) -> bool {
        self.line.is_none()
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

    /// The line that names the file, and tells what it is.
    pub fn file(&self) -> String {
        let file = file_name(&self.state.file);
        self.text(match self.state.imported.kind {
            FileKind::Data => ImportText::DataFile { file: &file },
            FileKind::Schema => ImportText::SchemaFile { file: &file },
        })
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

    /// What was found, each part under its title; a part without line is left out.
    pub fn rows(&self) -> Vec<ImportRow> {
        let rows = ImportPart::ALL.into_iter().flat_map(|part| {
            let count = part.count(&self.state.imported);
            let title = (count > 0).then_some(None);
            let lines = title.into_iter().chain((0..count).map(Some));
            lines.map(move |line| ImportRow { part, line })
        });
        rows.collect()
    }

    /// The text of a line of [`ModelImportRef::rows`].
    pub fn row_text(&self, row: ImportRow) -> String {
        let imported = &self.state.imported;
        let draft = imported.draft();
        let Some(index) = row.line else {
            let count = row.part.count(imported);
            return self.text(match row.part {
                ImportPart::Classes => ImportText::Classes { count },
                ImportPart::Enums => ImportText::Enums { count },
                ImportPart::DataTypes => ImportText::DataTypes { count },
                ImportPart::Dropped => ImportText::Dropped,
                ImportPart::LostRules => ImportText::LostRules,
                ImportPart::Unsure => ImportText::Unsure,
            });
        };
        match row.part {
            ImportPart::Classes => {
                let class = &draft.classes[index];
                // An empty name is that of the root, which is typed.
                let shown = |name: &'a String| {
                    if name.is_empty() {
                        &self.state.root_class
                    } else {
                        name
                    }
                };
                let name = shown(&class.name);
                let count = class.attributes.len() + class.references.len();
                self.text(match &class.super_class {
                    Some(parent) => ImportText::Subclass {
                        name,
                        parent: shown(parent),
                        count,
                    },
                    None => ImportText::Class { name, count },
                })
            }
            ImportPart::Enums => {
                let def = &draft.enums[index];
                let literals: Vec<&str> = def.literals.iter().map(|l| l.text()).collect();
                self.text(ImportText::Enum {
                    name: &def.name,
                    literals: &literals.join(", "),
                })
            }
            ImportPart::DataTypes => {
                let def = &draft.data_types[index];
                self.text(ImportText::DataType {
                    name: &def.name,
                    base: &def.base_type,
                })
            }
            ImportPart::LostRules => {
                let lost = &imported.rules[index];
                self.text(ImportText::LostRule {
                    key: &lost.path,
                    rule: lost.rule,
                })
            }
            ImportPart::Dropped => {
                let dropped = &imported.dropped[index];
                self.text(ImportText::DroppedKey {
                    key: &dropped.path,
                    reason: dropped.reason,
                })
            }
            ImportPart::Unsure => {
                let unsure = &imported.unsure[index];
                let key = &unsure.path;
                let doubt = unsure.doubt;
                self.text(ImportText::UnsureKey { key, doubt })
            }
        }
    }

    /// What the configuration will receive, or why it will not.
    pub fn link_text(&self) -> String {
        let file = file_name(&self.state.file);
        self.text(match &self.state.link {
            DataLink::Declared {
                source_in: Some(_), ..
            } => ImportText::LinkDeclared { file: &file },
            DataLink::Declared { .. } => ImportText::LinkRoot,
            DataLink::AbstractRoot => ImportText::LinkAbstractRoot,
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
