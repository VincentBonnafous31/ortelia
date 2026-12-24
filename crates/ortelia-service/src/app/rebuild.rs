//! The application rebuilt with another model or another configuration, while the design mode
//! edits them (design D211 of the preview, D248 and D249 of the preview of the configuration).
//!
//! A configuration that changes neither the class of the root nor the sources is put in place
//! ([`AppContext::reconfigure`]): the document stays. Otherwise the data are converted in memory
//! ([`AppContext::rebuild`]), and the state of each source is kept. Nothing is read again from
//! the files of the application, except the sources that the configuration adds or changes, and
//! the models that a source of the imported models follows.

use std::cell::OnceCell;
use std::collections::HashSet;
use std::hash::{DefaultHasher, Hasher};
use std::io::{self, Write};
use std::sync::Arc;

use ortelia_config::{AppFile, CheckedApp, CheckedSource, ConfigError, TargetPath};
use ortelia_model::convert::{Converted, ObjectMap, convert, start_again};
use ortelia_model::document::{Document, Target};
use ortelia_model::elements::ElementMap;
use ortelia_model::metamodel::Model;
use ortelia_model::store::ObjectId;
use tracing::info;

use super::{
    AppContext, ModelImportsState, SourceLocation, SourceState, SourceStatus, branch_heads,
    create_skeleton, holder_is_alive, load_source,
};
use crate::icons::LoadedIcon;
use crate::json::write_json;

/// A configuration that an application can follow: its `app.json`, and the icons read from the
/// files it names, in its order. Both shared: a copy costs two counters.
#[derive(Debug, Clone, PartialEq)]
pub struct Configuration {
    pub file: Arc<AppFile>,
    pub icons: Arc<[LoadedIcon]>,
}

/// Why an application could not be rebuilt.
#[derive(Debug)]
pub enum RebuildError {
    /// The configuration does not fit the model.
    Config(Vec<ConfigError>),
    /// These sources, by their identifiers, would be read again or removed, but the user has
    /// changes in them that their files do not have.
    ModifiedSources(Vec<String>),
}

/// An application rebuilt by [`AppContext::rebuild`].
#[derive(Debug)]
pub struct Rebuilt {
    pub context: AppContext,
    /// The object of the new document that stands for each object of the old one.
    pub objects: ObjectMap,
    /// How many values, objects and links the new model does not accept.
    pub lost: usize,
    /// Sources were read or removed: the data are no longer only those of the former document.
    pub sources_changed: bool,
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
    /// The configuration that the application follows.
    pub fn configuration(&self) -> Configuration {
        Configuration {
            file: Arc::clone(&self.file),
            icons: Arc::clone(&self.icons),
        }
    }

    /// Follows `configuration` with the same model and the same document, if it changes neither
    /// the class of the root nor what the sources read; their identifiers and their labels may
    /// change. `false` if it does: only [`AppContext::rebuild`] can follow it. Nothing changes
    /// then, nor after an error.
    pub fn reconfigure(&mut self, configuration: &Configuration) -> Result<bool, Vec<ConfigError>> {
        let app = configuration.file.check(&self.model)?;
        let same_sources = app.sources.len() == self.app.sources.len()
            && (app.sources.iter().zip(&self.app.sources))
                .all(|(new, old)| reads_the_same(new, old) && new.target == old.target);
        let same_imports = app.model_imports.len() == self.app.model_imports.len()
            && (app.model_imports.iter().zip(&self.app.model_imports))
                .all(|(new, old)| new.of == old.of && new.target == old.target);
        if app.root != self.app.root || !same_sources || !same_imports {
            return Ok(false);
        }
        for (state, checked) in self.sources.iter_mut().zip(&app.sources) {
            for missing in &mut self.missing_files {
                if missing.source == state.id {
                    missing.source.clone_from(&checked.id);
                }
            }
            state.id.clone_from(&checked.id);
        }
        for (state, checked) in self.model_imports.iter_mut().zip(&app.model_imports) {
            state.id.clone_from(&checked.id);
        }
        self.app = app;
        self.file = Arc::clone(&configuration.file);
        self.icons = Arc::clone(&configuration.icons);
        info!(app = %self.app.id, "application follows the edited configuration");
        Ok(true)
    }

    /// The application with the model `model` and the configuration `configuration`, its data
    /// converted in memory; `map` gives the elements of its current model in `model`. The
    /// document of the new context starts at `revision`.
    ///
    /// A source that reads the same file into the same branch as one of this context keeps its
    /// objects and its state; the others are read, as at the opening, and the objects of the
    /// sources that are gone too. With another class of the root, every source is read. A source
    /// read is read from its file in `locations`, where the user had it, if there is one that
    /// exists; else from the one it declares. That file may not exist for the sources named in
    /// `may_create`: such a source starts empty, its file to create.
    ///
    /// This context does not change: after an error (the configuration names what the model no
    /// longer has…), it stays the last valid state; after a success, it can be converted again,
    /// with the values that the new model does not accept.
    pub fn rebuild(
        &self,
        configuration: &Configuration,
        locations: &[SourceLocation],
        may_create: &[String],
        model: &Arc<Model>,
        map: &ElementMap,
        revision: u64,
    ) -> Result<Rebuilt, RebuildError> {
        let app = (configuration.file.check(model)).map_err(RebuildError::Config)?;
        let same_root = match (self.app.root, app.root) {
            (Some(old), Some(new)) => map.class(old) == Some(new),
            (None, None) => true,
            _ => false,
        };
        // For each new source, the index of the one of this context that it continues.
        let continued = same_root.then(|| self.continued_sources(&app, map));
        // Without its source, a branch that is the whole document leaves nothing to convert.
        let root_gone = |continued: &Vec<Option<usize>>| {
            (self.sources.iter().enumerate()).any(|(index, source)| {
                source.target == Target::Root && !continued.contains(&Some(index))
            })
        };
        let continued = continued.filter(|continued| !root_gone(continued));
        let converted = continued.is_some();
        let continued = continued.unwrap_or_else(|| vec![None; app.sources.len()]);
        let gone: Vec<usize> = (0..self.sources.len())
            .filter(|index| !continued.contains(&Some(*index)))
            .collect();
        let modified: Vec<String> = (gone.iter())
            .filter(|&&index| self.is_source_edited_since(index, 0))
            .map(|&index| self.sources[index].id.clone())
            .collect();
        if !modified.is_empty() {
            return Err(RebuildError::ModifiedSources(modified));
        }

        let Converted {
            mut document,
            objects,
            lost,
        } = if converted {
            convert(&self.document, model, app.root, map, revision)
        } else {
            start_again(&self.document, model, app.root, revision)
        };
        // As at the opening: the references are resolved once everything is there.
        document.set_resolve_on_edit(false);
        // A branch whose holder the user deleted stays without holder: the others get the
        // intermediate objects that the conversion may have left out.
        let deleted = |target: Target| {
            (!holder_is_alive(self.document.store(), target)).then(|| objects.dead())
        };
        // The branches of the sources that are gone, emptied before the others are filled: a new
        // source may fill the same one.
        let mut removed: Vec<ObjectId> = Vec::new();
        // Those of the imported models too: they are read again, maybe into another branch.
        let emptied: Vec<Target> = (gone.iter().map(|&index| self.sources[index].target))
            .chain(self.model_imports.iter().map(|state| state.target))
            .collect();
        for &target in &emptied {
            let heads = branch_heads(self.document.store(), target);
            removed.extend(heads.into_iter().filter_map(|head| objects.get(head)));
        }
        if !removed.is_empty() {
            (document.edit().delete_many(&removed)).expect("not the root");
        }
        let source_holders =
            (continued.iter()).map(|old| old.and_then(|old| deleted(self.sources[old].target)));
        // The sources of the imported models are computed again: the same one by its branch.
        let import_holders = app.model_imports.iter().map(|new| {
            let mut olds = self.app.model_imports.iter();
            let same = olds.position(|old| self.same_branch(&old.target, &new.target, map));
            deleted(self.model_imports[same.filter(|_| converted)?].target)
        });
        let mut targets = create_skeleton(
            &mut document,
            (app.sources.iter().map(|source| &source.target))
                .chain(app.model_imports.iter().map(|source| &source.target))
                .zip(source_holders.chain(import_holders)),
        );
        remove_empty_holders(&mut document, &emptied, &objects, &targets);
        let import_targets = targets.split_off(app.sources.len());
        let model_imports = (app.model_imports.iter().zip(import_targets))
            .map(|(checked, target)| ModelImportsState::new(checked, target))
            .collect();
        let sources = (app.sources.iter().zip(targets).zip(&continued))
            .map(|((source, target), continued)| match continued {
                Some(old) => SourceState {
                    id: source.id.clone(),
                    target,
                    ..self.sources[*old].clone()
                },
                None => {
                    let default = source.file.as_ref().map(|file| self.folder.join(file));
                    let given = (locations.iter())
                        .find(|given| given.source == source.id && given.file.exists());
                    let file = given.map(|given| given.file.clone());
                    let file = file.or_else(|| default.clone());
                    let to_create = file.clone().filter(|file| {
                        !source.read_only && may_create.contains(&source.id) && !file.exists()
                    });
                    if to_create.is_some() {
                        let mut state =
                            load_source(&mut document, model, source, target, None, default, false);
                        state.location = to_create;
                        state.to_create = true;
                        return state;
                    }
                    load_source(&mut document, model, source, target, file, default, false)
                }
            })
            .collect();
        // The files that the opening missed, for the sources that are still there.
        let missing_files = (self.missing_files.iter())
            .filter_map(|missing| {
                let old = self.sources.iter().position(|s| s.id == missing.source)?;
                let new = continued.iter().position(|&c| c == Some(old))?;
                Some(SourceLocation {
                    source: app.sources[new].id.clone(),
                    file: missing.file.clone(),
                })
            })
            .collect();
        let mut context = AppContext {
            file: Arc::clone(&configuration.file),
            app_file: self.app_file.clone(),
            app,
            icons: Arc::clone(&configuration.icons),
            document,
            model: Arc::clone(model),
            folder: self.folder.clone(),
            new: self.new,
            model_reads: Arc::clone(&self.model_reads),
            sources,
            model_imports,
            import_links: None,
            missing_files,
        };
        // Their state names the objects of each import.
        context.refresh_model_imports();
        context.document.set_resolve_on_edit(true);
        let unresolved = context.document.resolve_links();
        for (index, continued) in continued.iter().enumerate() {
            match *continued {
                Some(old_index) => context.continue_source(index, self, old_index),
                None => context.record_link_names(index),
            }
        }
        let read = continued.iter().filter(|old| old.is_none()).count();
        // Counted, never cited.
        info!(
            app = %context.app.id,
            lost,
            unresolved,
            read,
            removed = gone.len(),
            "application rebuilt with the edited model"
        );
        Ok(Rebuilt {
            context,
            objects,
            lost,
            sources_changed: read > 0 || !gone.is_empty(),
        })
    }

    /// For each source of `app`, the index of the source of this context that it continues: the
    /// one that reads the same thing into the same branch, by `map`; that of the same identifier
    /// first, since a source may only have been renamed.
    fn continued_sources(&self, app: &CheckedApp, map: &ElementMap) -> Vec<Option<usize>> {
        let same = |new: &CheckedSource, old: &CheckedSource| {
            reads_the_same(new, old) && self.same_branch(&old.target, &new.target, map)
        };
        let mut continued: Vec<Option<usize>> = (app.sources.iter())
            .map(|new| {
                let mut olds = self.app.sources.iter();
                olds.position(|old| old.id == new.id && same(new, old))
            })
            .collect();
        for (index, new) in app.sources.iter().enumerate() {
            if continued[index].is_none() {
                continued[index] = (0..self.app.sources.len()).find(|old| {
                    !continued.contains(&Some(*old)) && same(new, &self.app.sources[*old])
                });
            }
        }
        continued
    }

    /// `true` if the branch `old` of this context, by `map`, is the branch `new`.
    fn same_branch(&self, old: &TargetPath, new: &TargetPath, map: &ElementMap) -> bool {
        let (old_refs, refs) = (&old.refs, &new.refs);
        // The class whose reference each step follows: the root, then the target of the last.
        let mut class = self.app.root;
        old_refs.len() == refs.len()
            && old_refs.iter().zip(refs).all(|(&old, &new)| {
                let mapped = class.and_then(|class| map.reference(class, old));
                class = Some(self.model.reference(old).target());
                mapped == Some(new)
            })
    }

    /// Sets the state of the source of index `index`, converted from that of index `old_index`
    /// of `old`: modified if it was by the user, or if it would not be written as its file is.
    fn continue_source(&mut self, index: usize, old: &AppContext, old_index: usize) {
        let SourceStatus::Loaded { history, .. } = &old.sources[old_index].status else {
            return;
        };
        let history = if self.sources[index].read_only {
            SourceHistory::default()
        } else {
            let edited = old.is_source_edited_since(old_index, 0);
            if edited {
                SourceHistory {
                    edited,
                    // What its file holds is not known any more: rewritten once, it stays so.
                    rewritten: history.rewritten
                        || old.written_form(old_index) != self.written_form(index),
                    file_form: OnceCell::new(),
                }
            } else {
                let file_form = *(history.file_form).get_or_init(|| old.written_form(old_index));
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
        // A file to create has no form yet.
        !self.sources[index].to_create
            && matches!(&self.sources[index].status, SourceStatus::Loaded { history, .. }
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

/// Deletes from `document` the objects that only held the branches `emptied` of the
/// former document: without child, and out of the way to every branch of `targets`. The opening
/// would not create them.
fn remove_empty_holders(
    document: &mut Document,
    emptied: &[Target],
    objects: &ObjectMap,
    targets: &[Target],
) {
    let holder = |target: &Target| match *target {
        Target::Root => None,
        Target::Reference { parent, .. } => Some(parent),
    };
    let mut needed = HashSet::new();
    for target in targets {
        let mut next = holder(target).filter(|&obj| document.store().is_alive(obj));
        while let Some(obj) = next {
            needed.insert(obj);
            next = document.store().container(obj).map(|(parent, _)| parent);
        }
    }
    for target in emptied {
        let mut next = holder(target).and_then(|obj| objects.get(obj));
        while let Some(obj) = next {
            let store = document.store();
            if !store.is_alive(obj)
                || needed.contains(&obj)
                || store.root() == Some(obj)
                || store.descendants(obj).len() > 1
            {
                break;
            }
            next = store.container(obj).map(|(parent, _)| parent);
            (document.edit().delete(obj)).expect("not the root");
        }
    }
}

/// `true` if two sources read the same file the same way, whatever their branches: their
/// identifiers and labels do not count.
fn reads_the_same(a: &CheckedSource, b: &CheckedSource) -> bool {
    (&a.file, a.format, a.read_only) == (&b.file, b.format, b.read_only)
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
