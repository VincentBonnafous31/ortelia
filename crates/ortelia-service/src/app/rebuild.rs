//! The application rebuilt with another model, while the design mode edits it: `app.json`
//! checked again, the data converted in memory, and the state of each source kept (design D211
//! of the preview). Nothing is read again from the files of the application, except the models
//! that a source of the imported models follows.

use std::cell::OnceCell;
use std::hash::{DefaultHasher, Hasher};
use std::io::{self, Write};
use std::sync::Arc;

use ortelia_config::ConfigError;
use ortelia_model::convert::{Converted, ObjectMap, convert};
use ortelia_model::document::Target;
use ortelia_model::elements::ElementMap;
use ortelia_model::metamodel::Model;
use ortelia_model::store::ObjectId;
use tracing::info;

use super::{
    AppContext, ModelImportsState, SourceState, SourceStatus, branch_heads, create_skeleton,
    holder_is_alive,
};
use crate::json::write_json;

/// An application rebuilt by [`AppContext::rebuild`].
#[derive(Debug)]
pub struct Rebuilt {
    pub context: AppContext,
    /// The object of the new document that stands for each object of the old one.
    pub objects: ObjectMap,
    /// How many values, objects and links the new model does not accept.
    pub lost: usize,
}

/// What the conversions of the data did to a source since its file was last read or written:
/// the journal of the document, new after each conversion, does not tell it.
#[derive(Debug, Clone, Default)]
pub struct SourceHistory {
    /// The user had modified its branch before a conversion.
    pub(super) edited: bool,
    /// The conversions changed what would be written: the file no longer has the form of the
    /// model.
    pub(super) rewritten: bool,
    /// What the file holds, as a hash of the form Ortelia writes: computed by the first
    /// conversion, as long as the user has not modified the branch. Kept by the context converted
    /// too, from which the next conversions start. Going back to the model of the file gives it
    /// again.
    file_form: OnceCell<u64>,
}

impl AppContext {
    /// The application with the model `model`, its data converted in memory; `map` gives the
    /// elements of its current model in `model`. The document of the new context starts at
    /// `revision`.
    ///
    /// This context does not change: after an error (`app.json` names what the model no longer
    /// has…), it stays the last valid state; after a success, it can be converted again, with
    /// the values that the new model does not accept.
    pub fn rebuild(
        &self,
        model: &Arc<Model>,
        map: &ElementMap,
        revision: u64,
    ) -> Result<Rebuilt, Vec<ConfigError>> {
        let app = self.file.check(model)?;
        let Converted {
            mut document,
            objects,
            lost,
        } = convert(&self.document, model, app.root, map, revision);
        // As at the opening: the references are resolved once everything is there.
        document.set_resolve_on_edit(false);
        // A branch whose holder the user deleted stays without holder: the others get the
        // intermediate objects that the conversion may have left out.
        let deleted = |target: Target| {
            (!holder_is_alive(self.document.store(), target)).then(|| objects.dead())
        };
        let targets = create_skeleton(
            &mut document,
            (app.sources.iter().map(|source| &source.target))
                .zip(self.sources.iter().map(|source| deleted(source.target)))
                .chain(
                    (app.model_imports.iter().map(|source| &source.target))
                        .zip(self.model_imports.iter().map(|state| deleted(state.target))),
                ),
        );
        let (targets, import_targets) = targets.split_at(app.sources.len());
        let model_imports = (app.model_imports.iter().zip(import_targets))
            .map(|(checked, &target)| ModelImportsState::new(checked, target))
            .collect();
        let sources = (self.sources.iter().zip(targets))
            .map(|(source, &target)| SourceState {
                target,
                ..source.clone()
            })
            .collect();
        let mut context = AppContext {
            file: Arc::clone(&self.file),
            app_file: self.app_file.clone(),
            app,
            icons: Arc::clone(&self.icons),
            document,
            model: Arc::clone(model),
            folder: self.folder.clone(),
            model_file: self.model_file.clone(),
            model_reads: Arc::clone(&self.model_reads),
            sources,
            model_imports,
            import_links: None,
            missing_files: self.missing_files.clone(),
        };
        // The imported models are read again: their state names the objects of each import.
        let imported: Vec<ObjectId> = (context.model_imports.iter())
            .flat_map(|state| branch_heads(context.document.store(), state.target))
            .collect();
        if !imported.is_empty() {
            (context.document.edit().delete_many(&imported))
                .expect("an imported model is not the root");
        }
        context.refresh_model_imports();
        context.document.set_resolve_on_edit(true);
        let unresolved = context.document.resolve_links();
        for index in 0..context.sources.len() {
            context.continue_source(index, self);
        }
        // Counted, never cited.
        info!(app = %context.app.id, lost, unresolved, "application rebuilt with the edited model");
        Ok(Rebuilt {
            context,
            objects,
            lost,
        })
    }

    /// Sets the state of the source of index `index`, converted from `old`: modified if it was
    /// by the user, or if it would not be written as its file is.
    fn continue_source(&mut self, index: usize, old: &AppContext) {
        let SourceStatus::Loaded { history, .. } = &old.sources[index].status else {
            return;
        };
        let history = if self.sources[index].read_only {
            SourceHistory::default()
        } else {
            let edited = old.is_source_edited_since(index, 0);
            if edited {
                SourceHistory {
                    edited,
                    // What its file holds is not known any more: rewritten once, it stays so.
                    rewritten: history.rewritten
                        || old.written_form(index) != self.written_form(index),
                    file_form: OnceCell::new(),
                }
            } else {
                let file_form = *(history.file_form).get_or_init(|| old.written_form(index));
                SourceHistory {
                    edited,
                    rewritten: file_form != self.written_form(index),
                    file_form: OnceCell::from(file_form),
                }
            }
        };
        let revision = self.document.revision();
        let alive = holder_is_alive(self.document.store(), self.sources[index].target);
        self.sources[index].status = SourceStatus::loaded(revision, alive);
        if let SourceStatus::Loaded { history: new, .. } = &mut self.sources[index].status {
            *new = history;
        }
        self.record_link_names(index);
    }

    /// `true` if the conversions of the data changed what the source of index `index` would
    /// write: its file does not have the form of the current model.
    ///
    /// # Panics
    ///
    /// If `index` is not that of a source.
    pub fn is_source_rewritten(&self, index: usize) -> bool {
        matches!(&self.sources[index].status, SourceStatus::Loaded { history, .. }
            if history.rewritten)
    }

    /// The model of the application.
    pub fn model(&self) -> &Arc<Model> {
        &self.model
    }

    /// A hash of what [`AppContext::save`] would write for the source of index `index`.
    fn written_form(&self, index: usize) -> u64 {
        let mut writer = io::BufWriter::new(HashWriter(DefaultHasher::new()));
        let heads = branch_heads(self.document.store(), self.sources[index].target);
        let shape = self.app.sources[index].target.shape;
        // A branch that cannot be written (a single reference without object) has the form of
        // what was written before the failure.
        let _ = write_json(&mut writer, self.document.store(), shape, &heads);
        let _ = writer.flush();
        writer.get_ref().0.finish()
    }
}

/// A file that only keeps the hash of what is written to it.
struct HashWriter(DefaultHasher);

impl Write for HashWriter {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.write(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
