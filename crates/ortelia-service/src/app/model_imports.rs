//! The sources of the imported models (`ModelImports`): the models that the model of a source
//! read from a file imports, from file to file, each loaded once in a branch of the document,
//! one object `Model` per file, and the correspondence of each object `Import` to the model it
//! designates (design D190 to D192 of the imported models).
//!
//! [`AppContext::refresh_model_imports`] computes the set of files again only when the
//! signature of the source followed changes: the texts of its imports, or its location. A
//! transaction that touches no import costs that signature, and reads nothing.

use std::path::{Path, PathBuf};

use ortelia_config::CheckedModelImports;
use ortelia_model::analysis::ImportLinks;
use ortelia_model::document::Target;
use ortelia_model::fragment::Shape;
use ortelia_model::metamodel::builtin::BuiltinModel;
use ortelia_model::metamodel::{
    ImportGraph, ImportOutcome, ModelLoadErrorKind, ReadError, ReadFile,
};
use ortelia_model::store::{ObjectId, Store};
use ortelia_model::value::Value;
use tracing::{info, warn};

use super::{AppContext, branch_heads, model_file_key, read_error, read_model_file};
use crate::json::read_json_slice;

/// A source of the imported models, and the models it loaded.
#[derive(Debug)]
pub struct ModelImportsState {
    pub id: String,
    /// The branch it fills: a list of models.
    pub target: Target,
    /// The models loaded, one per file, in the order of the branch.
    pub entries: Vec<ImportedEntry>,
    /// Where each import of the model followed and of the models loaded leads.
    pub links: ImportLinks,
    /// The imports and the location of the source followed at the last computation; `None`
    /// before the first.
    signature: Option<Signature>,
    /// The revision of the document after the last computation: the imports can only have
    /// changed with it, or with the location.
    revision: Option<u64>,
}

/// A model loaded by a source of the imported models.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportedEntry {
    /// What identifies its file: its canonical path, or a reserved name.
    pub key: String,
    /// Its object `Model` in the branch.
    pub model: ObjectId,
}

/// What the set of files depends on: the location of the source followed, and the imports of
/// its models, each object with its text (`None` without one).
#[derive(Debug, Clone, PartialEq, Eq)]
struct Signature {
    location: Option<PathBuf>,
    imports: Vec<(ObjectId, Option<String>)>,
}

impl ModelImportsState {
    pub(super) fn new(checked: &CheckedModelImports, target: Target) -> ModelImportsState {
        ModelImportsState {
            id: checked.id.clone(),
            target,
            entries: Vec::new(),
            links: ImportLinks::default(),
            signature: None,
            revision: None,
        }
    }
}

impl AppContext {
    /// The sources of the imported models, in the order of `app.json`.
    pub fn model_imports(&self) -> &[ModelImportsState] {
        &self.model_imports
    }

    /// The links of the imports of all the sources of the imported models, joined, for the
    /// analysis; `None` in an application without one.
    pub fn import_links(&self) -> Option<&ImportLinks> {
        self.import_links.as_ref()
    }

    /// The name of the file of the model `obj`, if it is a model loaded by a source of the
    /// imported models (design D195).
    pub fn imported_entry_name(&self, obj: ObjectId) -> Option<&str> {
        let links = self.import_links.as_ref()?;
        links.names.get(&obj).map(String::as_str)
    }

    /// Computes again the models of each source of the imported models whose source followed
    /// changed its imports or its location; `true` if one of them was computed again. The files
    /// that enter the set are read and appended to the branch, those that leave it are deleted,
    /// in one transaction; the others are kept as they are.
    pub fn refresh_model_imports(&mut self) -> bool {
        let mut refreshed = false;
        for index in 0..self.model_imports.len() {
            refreshed |= self.refresh_one(index);
        }
        if refreshed {
            let mut joined = ImportLinks::default();
            for state in &self.model_imports {
                joined.extend(&state.links);
            }
            self.import_links = Some(joined);
        }
        refreshed
    }

    fn refresh_one(&mut self, index: usize) -> bool {
        let checked = &self.app.model_imports[index];
        let followed = &self.sources[checked.of];
        let state = &self.model_imports[index];
        // Nothing changed since the last computation: not even the signature to build.
        if state.revision == Some(self.document.revision())
            && state.signature.as_ref().map(|s| &s.location) == Some(&followed.location)
        {
            return false;
        }
        let store = self.document.store();
        let signature = Signature {
            location: followed.location.clone(),
            imports: import_texts(store, &branch_heads(store, followed.target)),
        };
        if self.model_imports[index].signature.as_ref() == Some(&signature) {
            self.model_imports[index].revision = Some(self.document.revision());
            return false;
        }
        let graph = walk_imports(&self.folder, &signature);
        for error in &graph.errors {
            // The file and the error of a model file, which cites it, never a value of the data.
            warn!(source = %checked.id, "imported model failed: {error}");
        }

        let Target::Reference { parent, reference } = self.model_imports[index].target else {
            unreachable!("the branch of the imported models is a list, checked")
        };
        // The object of each file of the graph that has one: kept, or read now; the entries of
        // the files that left the graph are deleted.
        let mut models: Vec<Option<ObjectId>> = vec![None; graph.files.len()];
        let mut entries = Vec::new();
        let mut left = Vec::new();
        for entry in std::mem::take(&mut self.model_imports[index].entries) {
            match graph.files.iter().position(|file| file.key == entry.key) {
                Some(file) => {
                    models[file] = Some(entry.model);
                    entries.push(entry);
                }
                None => left.push(entry),
            }
        }
        // One model of the list of the branch.
        let shape = Shape {
            many: false,
            ..checked.target.shape
        };
        let base = checked.target.data_path(&self.model);
        let mut read = 0;
        {
            let mut edit = self.document.edit();
            for entry in &left {
                // An object of the branch, deleted only here: never refused.
                let _ = edit.delete(entry.model);
            }
            for (file_index, file) in graph.files.iter().enumerate() {
                if models[file_index].is_some() {
                    continue;
                }
                // A model file read as data of the metamodel: the format of the model files,
                // which the metamodel describes exactly. A file that does not read so has no
                // object, and its imports lead nowhere.
                let loaded = match read_json_slice(
                    file.text.as_bytes(),
                    self.model.clone(),
                    shape,
                    base.clone(),
                ) {
                    Ok(loaded) => loaded,
                    Err(failure) => {
                        warn!(
                            source = %checked.id,
                            file = %file.name,
                            errors = failure.error_count,
                            "imported model not read as data"
                        );
                        continue;
                    }
                };
                let objects = edit
                    .append(parent, reference, loaded.fragment)
                    .expect("a fragment of one model, built with the model of the document");
                let model = objects[0];
                models[file_index] = Some(model);
                entries.push(ImportedEntry {
                    key: file.key.clone(),
                    model,
                });
                read += 1;
            }
            // `edit` is dropped here: one transaction, if it changed anything.
        }

        let store = self.document.store();
        let mut links = ImportLinks::default();
        // The models followed: their imports are those of the links.
        links
            .covered
            .extend(branch_heads(store, self.sources[checked.of].target));
        links.covered.extend(models.iter().flatten());
        let mut record = |import: ObjectId, outcome: &ImportOutcome| match outcome {
            ImportOutcome::File(file) => {
                let target = match models[*file] {
                    Some(model) => Ok(model),
                    // Read, but not as data of the metamodel (logged above): never silent.
                    None => Err(ModelLoadErrorKind::ImportNotModelData {
                        import: graph.files[*file].written.clone(),
                    }),
                };
                links.targets.insert(import, target);
            }
            ImportOutcome::Failed(kind) => {
                links.targets.insert(import, Err(kind.clone()));
            }
            ImportOutcome::Missing => {}
        };
        for ((import, _), outcome) in signature.imports.iter().zip(&graph.start) {
            record(*import, outcome);
        }
        for (file, model) in graph.files.iter().zip(&models) {
            let Some(model) = *model else {
                continue;
            };
            // The objects `Import` of a model read in the order of its file.
            let objects = import_texts(store, &[model]);
            for ((import, _), outcome) in objects.iter().zip(&file.imports) {
                record(*import, outcome);
            }
            if file.builtin
                && let Some(builtin) = BuiltinModel::by_name(&file.name)
            {
                links.builtin.insert(model, builtin);
            }
            links.names.insert(model, file.written.clone());
        }
        info!(
            source = %checked.id,
            read,
            removed = left.len(),
            kept = entries.len() - read,
            failed = graph.errors.len(),
            "imported models loaded"
        );
        let state = &mut self.model_imports[index];
        state.entries = entries;
        state.links = links;
        state.signature = Some(signature);
        state.revision = Some(self.document.revision());
        true
    }
}

/// The objects `Import` of the models `models`, in order, each with its text (`None` without
/// one). Empty in a model without the metamodel built into Ortelia.
fn import_texts(store: &Store, models: &[ObjectId]) -> Vec<(ObjectId, Option<String>)> {
    let model = store.model();
    let mut imports = Vec::new();
    for &obj in models {
        let class = model.class(store.class_of(obj));
        let Some(reference) = class.reference("imports") else {
            continue;
        };
        for &import in store.children(obj, reference) {
            let import_class = model.class(store.class_of(import));
            let text =
                import_class
                    .attribute("model")
                    .and_then(|attr| match store.get(import, attr) {
                        Value::Str(text) => Some(text.to_owned()),
                        _ => None,
                    });
            imports.push((import, text));
        }
    }
    imports
}

/// Walks the imports of `signature` from the location of the source followed: an import of the
/// model followed is relative to its file; without a location, only a reserved name loads.
fn walk_imports(folder: &Path, signature: &Signature) -> ImportGraph {
    let start = signature.location.as_ref().map(|location| {
        let key =
            model_file_key(location).unwrap_or_else(|_| location.to_string_lossy().into_owned());
        (key, location.display().to_string())
    });
    let texts: Vec<Option<&str>> = (signature.imports.iter())
        .map(|(_, text)| text.as_deref())
        .collect();
    let mut read = |importer: Option<&str>, import: &str| -> Result<ReadFile, ReadError> {
        // The imports of a model followed without location: relative to nothing.
        let Some(importer) = importer else {
            return Err(ReadError::NotFound);
        };
        read_model_file(folder, Some(importer), import).map_err(|(_, error)| read_error(&error))
    };
    ImportGraph::walk(
        start
            .as_ref()
            .map(|(key, name)| (key.as_str(), name.as_str())),
        &texts,
        &mut read,
    )
}
