//! Loading of a model from its root file, following the imports of each file
//! ([`ModelFile::imports`]): every file reached is read once, then all of them are compiled
//! together, the files imported before those that import them.
//!
//! The walk is here, the reading of the files is not: [`Model::load_from`] takes a reader, a
//! closure that the caller provides (`ortelia-service` reads the disk; the tests give texts), like
//! a `java.util.function.BiFunction` passed as a parameter. A name of a model built into Ortelia
//! (`ortelia:metamodel`) never reaches the reader.

use std::borrow::Cow;
use std::collections::HashMap;

use super::builtin::{self, BuiltinModel};
use super::file::ModelFile;
use super::{
    FileInfo, MODEL_FORMAT_VERSION, Model, ModelError, ModelLoadError, ModelLoadErrorKind, compile,
    declares_reserved_package,
};
use crate::json_error::{JsonError, declared_format_version};

/// A file given by the reader of [`Model::load_from`].
#[derive(Debug, Clone)]
pub struct ReadFile {
    /// What identifies the file: two imports that give the same key designate the same file,
    /// read and compiled once (the canonical path, for a file on the disk).
    pub key: String,
    /// The name of the file in the messages (usually its path, as the user knows it).
    pub name: String,
    pub text: String,
}

/// Why the reader of [`Model::load_from`] gives no file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReadError {
    /// No file has this name.
    NotFound,
    /// The file cannot be read: the kind of the error of the system, and its text.
    Unreadable {
        kind: std::io::ErrorKind,
        message: String,
    },
}

/// The reader of [`Model::load_from`]: the name of the file that imports (`None` for the root)
/// and the import as it is written give the file. The name, not the key: an import relative to
/// it is then named as the user knows it (the key of a file on the disk, its canonical path,
/// starts with `\\?\` under Windows).
pub type Reader<'r> = dyn FnMut(Option<&str>, &str) -> Result<ReadFile, ReadError> + 'r;

/// A file reached by the imports, read and parsed once.
#[derive(Debug, Clone)]
pub struct GraphFile {
    /// What identifies the file (see [`ReadFile::key`]; the reserved name of a built-in model).
    pub key: String,
    /// The name of the file in the messages.
    pub name: String,
    /// The import that loaded the file, as it is written (`rh.model.json`,
    /// `ortelia:metamodel`): the first one that reached it.
    pub written: String,
    /// The text of the file, as read; that of a built-in model is not copied.
    pub text: Cow<'static, str>,
    /// `true` for a model built into Ortelia, imported by its reserved name.
    pub builtin: bool,
    pub file: ModelFile,
    /// What each import of the file gives, in the order of [`ModelFile::imports`].
    pub imports: Vec<ImportOutcome>,
}

impl GraphFile {
    /// The indices, in the files of the graph, of the files that this one imports directly,
    /// without repetition.
    fn imported(&self) -> Vec<usize> {
        let mut indices = Vec::new();
        for outcome in &self.imports {
            if let ImportOutcome::File(index) = outcome
                && !indices.contains(index)
            {
                indices.push(*index);
            }
        }
        indices
    }
}

/// What an import gives.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImportOutcome {
    /// The file of this index in [`ImportGraph::files`].
    File(usize),
    /// The error of its loading: the file cannot be read, has another version, is badly
    /// formed, closes a cycle, or the reserved name is unknown.
    Failed(ModelLoadErrorKind),
    /// An import without model (only in the imports of a start of [`ImportGraph::walk`]).
    Missing,
}

impl From<Result<usize, ModelLoadErrorKind>> for ImportOutcome {
    /// What a visit of an import gives: the index of its file, or the error of its loading.
    fn from(visited: Result<usize, ModelLoadErrorKind>) -> ImportOutcome {
        match visited {
            Ok(index) => ImportOutcome::File(index),
            Err(kind) => ImportOutcome::Failed(kind),
        }
    }
}

/// The files that the imports reach, from file to file, each read once: the walk of
/// [`Model::load_from`], without the compilation.
#[derive(Debug, Default)]
pub struct ImportGraph {
    /// The files, the imports of a file before it (post-order).
    pub files: Vec<GraphFile>,
    /// What each import of the start gives, in its order.
    pub start: Vec<ImportOutcome>,
    /// Every error of loading, each located in the file that imports (or the one being read).
    pub errors: Vec<ModelLoadError>,
}

/// Where the walk is with a file, by its key.
enum State {
    /// Being visited: its imports are being loaded. Met again, it closes a cycle.
    Visiting,
    /// Visited: its index in the list of the files loaded, or the error of its loading.
    Done(Result<usize, ModelLoadErrorKind>),
}

/// A depth-first walk of the imports, the imports of a file loaded before it (post-order).
struct Walk<'r, 'a> {
    read: &'a mut Reader<'r>,
    states: HashMap<String, State>,
    /// The files being visited, from the root down: the keys and the names.
    stack: Vec<(String, String)>,
    loaded: Vec<GraphFile>,
    errors: Vec<ModelLoadError>,
}

impl<'r, 'a> Walk<'r, 'a> {
    fn new(read: &'a mut Reader<'r>) -> Walk<'r, 'a> {
        Walk {
            read,
            states: HashMap::new(),
            stack: Vec::new(),
            loaded: Vec::new(),
            errors: Vec::new(),
        }
    }

    /// Records the error `kind`, located in `file`, and gives it back for the outcome of the
    /// import.
    fn fail(&mut self, file: Option<&str>, kind: ModelLoadErrorKind) -> ModelLoadErrorKind {
        self.errors.push(ModelLoadError {
            file: file.map(str::to_owned),
            kind: kind.clone(),
        });
        kind
    }

    /// Loads the file that `importer` (its key and name; `None` for the root) imports as
    /// `import`, and the files it imports: its index in the files loaded, or the error of its
    /// loading (recorded once, where it happens; met again, a file that failed gives the same
    /// error without recording it again).
    fn visit(
        &mut self,
        importer: Option<(&str, &str)>,
        import: &str,
    ) -> Result<usize, ModelLoadErrorKind> {
        let importer_name = importer.map(|(_, name)| name);
        let (key, name, text, builtin) = if import.starts_with(builtin::PREFIX) {
            let Some(model) = BuiltinModel::by_name(import) else {
                let kind = ModelLoadErrorKind::UnknownBuiltin {
                    name: import.to_owned(),
                };
                return Err(self.fail(importer_name, kind));
            };
            let name = model.name().to_owned();
            (name.clone(), name, Cow::Borrowed(model.text()), true)
        } else {
            match (self.read)(importer.map(|(_, name)| name), import) {
                Ok(file) => (file.key, file.name, Cow::Owned(file.text), false),
                Err(error) => {
                    let import = import.to_owned();
                    let kind = match error {
                        ReadError::NotFound => ModelLoadErrorKind::ImportNotFound { import },
                        ReadError::Unreadable { kind, message } => {
                            ModelLoadErrorKind::ImportUnreadable {
                                import,
                                kind,
                                message,
                            }
                        }
                    };
                    return Err(self.fail(importer_name, kind));
                }
            }
        };
        match self.states.get(&key) {
            Some(State::Done(outcome)) => return outcome.clone(),
            Some(State::Visiting) => {
                // The files of the stack from the one imported again, then that one again.
                let start = (self.stack.iter())
                    .position(|(visiting, _)| *visiting == key)
                    .expect("a file being visited is on the stack");
                let mut files: Vec<String> =
                    self.stack[start..].iter().map(|(_, n)| n.clone()).collect();
                files.push(name);
                return Err(self.fail(importer_name, ModelLoadErrorKind::ImportCycle { files }));
            }
            None => {}
        }
        let file = match self.parse(&name, &text, builtin) {
            Ok(file) => file,
            Err(kind) => {
                self.states.insert(key, State::Done(Err(kind.clone())));
                return Err(kind);
            }
        };
        self.states.insert(key.clone(), State::Visiting);
        self.stack.push((key.clone(), name.clone()));
        let imports = (file.imports.iter())
            .map(|imported| self.visit(Some((&key, &name)), &imported.model).into())
            .collect();
        self.stack.pop();
        let index = self.loaded.len();
        self.loaded.push(GraphFile {
            key: key.clone(),
            name,
            written: import.to_owned(),
            text,
            builtin,
            file,
            imports,
        });
        self.states.insert(key, State::Done(Ok(index)));
        Ok(index)
    }

    /// Reads the text of the file `name`: its version first (a file of another format is
    /// refused for its version), then the whole file. A file of an application may not declare
    /// the package reserved to the metamodel.
    fn parse(
        &mut self,
        name: &str,
        text: &str,
        builtin: bool,
    ) -> Result<ModelFile, ModelLoadErrorKind> {
        if let Some(found) = declared_format_version(text)
            && found != MODEL_FORMAT_VERSION
        {
            return Err(self.fail(Some(name), ModelLoadErrorKind::Version { found }));
        }
        let file = match ModelFile::parse(text) {
            Ok(file) => file,
            Err(error) => {
                let kind = ModelLoadErrorKind::Syntax(JsonError::from_serde(&error));
                return Err(self.fail(Some(name), kind));
            }
        };
        if !builtin && declares_reserved_package(&file.packages) {
            // Recorded, but the file is kept: its other errors are found too.
            self.fail(
                Some(name),
                ModelLoadErrorKind::Compile(ModelError::ReservedPackage {
                    name: builtin::RESERVED_PACKAGE.to_owned(),
                }),
            );
        }
        Ok(file)
    }
}

impl ImportGraph {
    /// Walks the imports `imports` of a start that is not read (a model of a document): each
    /// `None` is an import without model. `start`, its key and name if it has a file, closes a
    /// cycle when a file imports it again, and is given to `read` as the file that imports;
    /// without it, `read` receives `None` for the imports of the start.
    pub fn walk(
        start: Option<(&str, &str)>,
        imports: &[Option<&str>],
        read: &mut Reader<'_>,
    ) -> ImportGraph {
        let mut walk = Walk::new(read);
        if let Some((key, name)) = start {
            walk.states.insert(key.to_owned(), State::Visiting);
            walk.stack.push((key.to_owned(), name.to_owned()));
        }
        let start_outcomes = (imports.iter())
            .map(|import| match import {
                None => ImportOutcome::Missing,
                Some(import) => walk.visit(start, import).into(),
            })
            .collect();
        ImportGraph {
            files: walk.loaded,
            start: start_outcomes,
            errors: walk.errors,
        }
    }
}

impl Model {
    /// Loads the model whose root file is `root`: a name that `read` gives a file for (a path
    /// relative to the folder of `app.json`), or the reserved name of a model built into
    /// Ortelia (`ortelia:metamodel`). Every file that the imports reach, from file to file, is
    /// read once; the errors of reading of all of them, if any, and nothing is compiled; else
    /// every error of the compilation. An error names the file in cause: the file being read,
    /// the one whose import fails, or the one that declares the element in cause.
    pub fn load_from(root: &str, read: &mut Reader<'_>) -> Result<Model, Vec<ModelLoadError>> {
        let mut walk = Walk::new(read);
        // The root failing is recorded as an error of the walk, like an import.
        let _ = walk.visit(None, root);
        if !walk.errors.is_empty() {
            return Err(walk.errors);
        }
        let mut files = Vec::with_capacity(walk.loaded.len());
        let mut info = Vec::with_capacity(walk.loaded.len());
        for (index, loaded) in walk.loaded.into_iter().enumerate() {
            // A file sees its own names and those of the files it imports directly.
            let mut scope = vec![index];
            scope.extend(loaded.imported());
            files.push(loaded.file);
            info.push(FileInfo {
                builtin: (loaded.builtin)
                    .then(|| BuiltinModel::by_name(&loaded.name))
                    .flatten(),
                name: loaded.name,
                scope: Some(scope),
            });
        }
        let compiled = compile(&files, &info);
        let errors: Vec<ModelLoadError> = compiled
            .errors
            .into_iter()
            .map(|error| ModelLoadError {
                file: error.site.file().map(|index| info[index].name.clone()),
                kind: ModelLoadErrorKind::Compile(error.error),
            })
            .collect();
        if errors.is_empty() {
            Ok(compiled.model)
        } else {
            Err(errors)
        }
    }

    /// Loads the model whose root file is `root` from texts named by their imports, for the
    /// tests: `files` gives each file by the name its imports write (and that the errors
    /// give), without folders.
    pub fn load_texts(root: &str, files: &[(&str, &str)]) -> Result<Model, Vec<ModelLoadError>> {
        Model::load_from(root, &mut |_, import| {
            files
                .iter()
                .find(|(name, _)| *name == import)
                .map(|(name, text)| ReadFile {
                    key: (*name).to_owned(),
                    name: (*name).to_owned(),
                    text: (*text).to_owned(),
                })
                .ok_or(ReadError::NotFound)
        })
    }

    /// Compiles a model built into Ortelia alone, without import: the model of the document of
    /// the problems, which no application may import.
    pub(crate) fn load_builtin(model: BuiltinModel) -> Model {
        let file = model.file().clone();
        let info = FileInfo {
            name: model.name().to_owned(),
            builtin: None,
            scope: None,
        };
        let compiled = compile(&[file], &[info]);
        assert!(
            compiled.errors.is_empty(),
            "a built-in model compiles: {:?}",
            compiled.errors
        );
        compiled.model
    }
}

#[cfg(test)]
mod tests;
