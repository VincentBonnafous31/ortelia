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
mod tests {
    use super::*;

    /// A model file that imports `imports` and declares, in the package `package`, the classes
    /// `classes`, each `(name, super class)`.
    fn file(imports: &[&str], package: &str, classes: &[(&str, Option<&str>)]) -> String {
        let imports: Vec<String> = (imports.iter())
            .map(|import| format!(r#"{{ "model": "{import}" }}"#))
            .collect();
        let classes: Vec<String> = (classes.iter())
            .map(|(name, super_class)| match super_class {
                Some(parent) => format!(r#"{{ "name": "{name}", "superClass": "{parent}" }}"#),
                None => format!(r#"{{ "name": "{name}" }}"#),
            })
            .collect();
        format!(
            r#"{{ "formatVersion": "0.10", "imports": [ {} ],
                "packages": [ {{ "name": "{package}", "classes": [ {} ] }} ] }}"#,
            imports.join(", "),
            classes.join(", ")
        )
    }

    /// The names of the classes of `model`, in the order of the compilation.
    fn classes(model: &Model) -> Vec<&str> {
        model.classes().iter().map(|class| class.name()).collect()
    }

    /// The single error of a loading that fails.
    fn one(result: Result<Model, Vec<ModelLoadError>>) -> ModelLoadError {
        let mut errors = result.expect_err("an error");
        assert_eq!(errors.len(), 1, "{errors:?}");
        errors.remove(0)
    }

    /// Walks the imports `imports` of a start of key and name `start`, among the texts
    /// `files` named by their imports.
    fn graph(start: Option<&str>, imports: &[Option<&str>], files: &[(&str, &str)]) -> ImportGraph {
        let mut read = |_: Option<&str>, import: &str| {
            (files.iter())
                .find(|(name, _)| *name == import)
                .map(|(name, text)| ReadFile {
                    key: (*name).to_owned(),
                    name: (*name).to_owned(),
                    text: (*text).to_owned(),
                })
                .ok_or(ReadError::NotFound)
        };
        ImportGraph::walk(start.map(|name| (name, name)), imports, &mut read)
    }

    /// The names of the files of `graph`.
    fn names(graph: &ImportGraph) -> Vec<&str> {
        graph.files.iter().map(|file| file.name.as_str()).collect()
    }

    /// Scenarios "Imports de proche en proche" and "Fichier importé deux fois" of the source of
    /// the imported models: each file once, the imports of a file before it.
    #[test]
    fn graph_from_file_to_file() {
        let a = file(&["commun"], "a", &[("A", None)]);
        let b = file(&["commun"], "b", &[("B", None)]);
        let commun = file(&[], "commun", &[("C", None)]);
        let files = [("a", a.as_str()), ("b", &b), ("commun", &commun)];
        let graph = graph(Some("edite"), &[Some("a"), Some("b")], &files);
        assert_eq!(names(&graph), ["commun", "a", "b"]);
        assert_eq!(
            graph.start,
            [ImportOutcome::File(1), ImportOutcome::File(2)]
        );
        assert_eq!(graph.files[1].imports, [ImportOutcome::File(0)]);
        assert_eq!(graph.files[2].imports, [ImportOutcome::File(0)]);
        assert!(graph.errors.is_empty());
    }

    /// A built-in model by its reserved name, and an import without model.
    #[test]
    fn graph_with_a_builtin_model_and_an_import_without_model() {
        let graph = graph(None, &[Some("ortelia:metamodel"), None], &[]);
        assert_eq!(names(&graph), ["ortelia:metamodel"]);
        assert!(graph.files[0].builtin);
        assert_eq!(
            graph.start,
            [ImportOutcome::File(0), ImportOutcome::Missing]
        );
    }

    /// Scenarios "Modèle suivi importé par un de ses imports" and "Cycle par le modèle suivi":
    /// the start is never loaded; the import that comes back to it closes a cycle.
    #[test]
    fn graph_back_to_the_start() {
        let a = file(&["edite"], "a", &[("A", None)]);
        // The start is a file the reader finds: the cycle is found by its key, before reading it.
        let edite = file(&["a"], "edite", &[]);
        let graph = graph(Some("edite"), &[Some("a")], &[("a", &a), ("edite", &edite)]);
        assert_eq!(names(&graph), ["a"]);
        assert_eq!(graph.start, [ImportOutcome::File(0)]);
        assert!(matches!(
            &graph.files[0].imports[..],
            [ImportOutcome::Failed(ModelLoadErrorKind::ImportCycle { files })] if files == &["edite", "a", "edite"]
        ));
    }

    /// Scenario "Import introuvable", a file of another version and an unknown reserved name:
    /// each import gives its error, met again without recording it twice.
    #[test]
    fn graph_errors_of_the_imports() {
        let old = r#"{ "formatVersion": "0.9", "packages": [] }"#;
        let imports = [
            Some("absent"),
            Some("ancien"),
            Some("ancien"),
            Some("ortelia:inconnu"),
        ];
        let graph = graph(Some("edite"), &imports, &[("ancien", old)]);
        assert!(graph.files.is_empty());
        let absent = ModelLoadErrorKind::ImportNotFound {
            import: "absent".into(),
        };
        let version = ModelLoadErrorKind::Version {
            found: "0.9".into(),
        };
        let unknown = ModelLoadErrorKind::UnknownBuiltin {
            name: "ortelia:inconnu".into(),
        };
        assert_eq!(
            graph.start,
            [
                ImportOutcome::Failed(absent),
                ImportOutcome::Failed(version.clone()),
                ImportOutcome::Failed(version),
                ImportOutcome::Failed(unknown),
            ]
        );
        assert_eq!(graph.errors.len(), 3, "{:?}", graph.errors);
    }

    /// Scenario "Modèle réparti par un import".
    #[test]
    fn model_split_by_an_import() {
        let base = r#"{ "formatVersion": "0.10", "packages": [ { "name": "base", "classes": [
            { "name": "Base", "attributes": [ { "name": "code", "type": "String" } ] } ] } ] }"#;
        let app = file(&["base.model.json"], "app", &[("Station", Some("Base"))]);
        let model = Model::load_texts(
            "app.model.json",
            &[("app.model.json", &app), ("base.model.json", base)],
        )
        .expect("model");
        assert_eq!(classes(&model), ["Base", "Station"]);
        let station = model.class(model.class_id("Station").expect("Station"));
        assert!(station.attribute("code").is_some());
    }

    /// Scenario "Import de proche en proche".
    #[test]
    fn imports_from_file_to_file() {
        let a = file(&["b"], "a", &[("A", None)]);
        let b = file(&["c"], "b", &[("B", None)]);
        let c = file(&[], "c", &[("C", None)]);
        let model = Model::load_texts("a", &[("a", &a), ("b", &b), ("c", &c)]).expect("model");
        assert_eq!(classes(&model), ["C", "B", "A"]);
    }

    /// Scenarios "Import en losange", "Métamodèle importé deux fois", and an import repeated
    /// in a file: each file is compiled once.
    #[test]
    fn file_loaded_once() {
        let a = file(&["b", "c", "b"], "a", &[("A", None)]);
        let b = file(&["base"], "b", &[("B", Some("Base"))]);
        let c = file(&["base"], "c", &[("C", Some("Base"))]);
        let base = file(&[], "base", &[("Base", None)]);
        let files = [("a", a.as_str()), ("b", &b), ("c", &c), ("base", &base)];
        let model = Model::load_texts("a", &files).expect("model");
        assert_eq!(classes(&model), ["Base", "B", "C", "A"]);

        let twice = file(
            &["ortelia:metamodel", "ortelia:metamodel"],
            "p",
            &[("Chose", None)],
        );
        let model = Model::load_texts("m", &[("m", &twice)]).expect("model");
        assert!(model.metamodel_class("Model").is_some());
        assert_eq!(
            classes(&model)
                .iter()
                .filter(|name| **name == "Model")
                .count(),
            1
        );
    }

    /// The same file reached by two keys is loaded once: the reader gives its identity.
    #[test]
    fn identity_by_the_key() {
        let a = file(
            &["base.model.json", "./base.model.json"],
            "a",
            &[("A", None)],
        );
        let base = file(&[], "base", &[("Base", None)]);
        let mut reads = 0;
        let model = Model::load_from("a", &mut |_, import| {
            reads += 1;
            let text = if import == "a" {
                a.clone()
            } else {
                base.clone()
            };
            Ok(ReadFile {
                key: import.trim_start_matches("./").to_owned(),
                name: import.to_owned(),
                text,
            })
        })
        .expect("model");
        assert_eq!(classes(&model), ["Base", "A"]);
        assert_eq!(reads, 3);
    }

    /// Scenarios "Fichier importé absent" and "Nom réservé inconnu importé", and a root that
    /// designates nothing.
    #[test]
    fn import_not_found() {
        let app = file(&["absent.model.json"], "app", &[]);
        let error = one(Model::load_texts(
            "app.model.json",
            &[("app.model.json", &app)],
        ));
        assert_eq!(
            error,
            ModelLoadError {
                file: Some("app.model.json".into()),
                kind: ModelLoadErrorKind::ImportNotFound {
                    import: "absent.model.json".into()
                }
            }
        );
        let message = error.to_string();
        assert!(
            message.contains("app.model.json") && message.contains("absent.model.json"),
            "{message}"
        );

        let app = file(&["ortelia:inconnu"], "app", &[]);
        let error = one(Model::load_texts(
            "app.model.json",
            &[("app.model.json", &app)],
        ));
        assert_eq!(error.file.as_deref(), Some("app.model.json"));
        assert_eq!(
            error.kind,
            ModelLoadErrorKind::UnknownBuiltin {
                name: "ortelia:inconnu".into()
            }
        );

        let error = one(Model::load_texts("absent.model.json", &[]));
        assert_eq!(error.file, None);
        assert!(error.to_string().contains("absent.model.json"), "{error}");
    }

    /// A file that the reader cannot read: the message of the system.
    #[test]
    fn import_unreadable() {
        let app = file(&["secret.model.json"], "app", &[]);
        let error = one(Model::load_from("app", &mut |_, import| {
            if import == "app" {
                Ok(ReadFile {
                    key: "app".into(),
                    name: "app".into(),
                    text: app.clone(),
                })
            } else {
                Err(ReadError::Unreadable {
                    kind: std::io::ErrorKind::PermissionDenied,
                    message: "Permission denied".into(),
                })
            }
        }));
        assert_eq!(
            error.kind,
            ModelLoadErrorKind::ImportUnreadable {
                import: "secret.model.json".into(),
                kind: std::io::ErrorKind::PermissionDenied,
                message: "Permission denied".into()
            }
        );
    }

    /// Scenarios "Deux fichiers qui s'importent" and "Fichier qui s'importe lui-même".
    #[test]
    fn cycle_of_imports() {
        let a = file(&["b.model.json"], "a", &[]);
        let b = file(&["a.model.json"], "b", &[]);
        let error = one(Model::load_texts(
            "a.model.json",
            &[("a.model.json", &a), ("b.model.json", &b)],
        ));
        assert_eq!(error.file.as_deref(), Some("b.model.json"));
        assert_eq!(
            error.kind,
            ModelLoadErrorKind::ImportCycle {
                files: vec![
                    "a.model.json".into(),
                    "b.model.json".into(),
                    "a.model.json".into()
                ]
            }
        );
        assert!(
            error
                .to_string()
                .contains("a.model.json -> b.model.json -> a.model.json"),
            "{error}"
        );

        let a = file(&["a.model.json"], "a", &[]);
        let error = one(Model::load_texts("a.model.json", &[("a.model.json", &a)]));
        assert_eq!(
            error.kind,
            ModelLoadErrorKind::ImportCycle {
                files: vec!["a.model.json".into(), "a.model.json".into()]
            }
        );
    }

    /// Scenarios "Version d'un fichier importé" and "Deux fichiers importés illisibles": the
    /// imports of a file that cannot be read are not followed.
    #[test]
    fn errors_of_reading_of_imported_files() {
        let app = file(&["base.model.json"], "app", &[]);
        let base = file(&[], "base", &[]).replace("\"0.10\"", "\"0.9\"");
        let error = one(Model::load_texts(
            "app.model.json",
            &[("app.model.json", &app), ("base.model.json", &base)],
        ));
        assert_eq!(error.file.as_deref(), Some("base.model.json"));
        assert_eq!(
            error.kind,
            ModelLoadErrorKind::Version {
                found: "0.9".into()
            }
        );

        let app = file(&["b.model.json", "c.model.json"], "app", &[]);
        let b = "{ \"formatVersion\": \"0.10\", \"imports\": [ { \"model\": \"absent\" } ],\n \"packages\": [ { \"name\": \"b\", \"classes\": [ { \"name\": \"X\"";
        let c = r#"{ "formatVersion": "0.10", "packages": [ { "name": "c", "classes": [
            { "name": "Z", "atributes": [] } ] } ] }"#;
        let files = [
            ("app.model.json", app.as_str()),
            ("b.model.json", b),
            ("c.model.json", c),
        ];
        let errors = Model::load_texts("app.model.json", &files).expect_err("unreadable");
        assert_eq!(errors.len(), 2, "{errors:?}");
        assert_eq!(errors[0].file.as_deref(), Some("b.model.json"));
        assert!(
            matches!(
                errors[0].kind,
                ModelLoadErrorKind::Syntax(JsonError { line: 2, .. })
            ),
            "{errors:?}"
        );
        assert_eq!(errors[1].file.as_deref(), Some("c.model.json"));
        assert!(errors[1].to_string().contains("atributes"), "{}", errors[1]);
    }

    /// Scenario "Package `ortelia` déclaré par une application", in an imported file.
    #[test]
    fn reserved_package_in_an_imported_file() {
        let app = file(&["b"], "app", &[]);
        let b = file(&[], "ortelia", &[]);
        let error = one(Model::load_texts("app", &[("app", &app), ("b", &b)]));
        assert_eq!(error.file.as_deref(), Some("b"));
        assert_eq!(
            error.kind,
            ModelLoadErrorKind::Compile(ModelError::ReservedPackage {
                name: "ortelia".into()
            })
        );
    }

    /// A model file that imports `imports` and declares, in the package `package`, the class
    /// `class` with a single reference `r` of type `target`.
    fn referring(imports: &[&str], package: &str, class: &str, target: &str) -> String {
        file(imports, package, &[(class, None)]).replace(
            &format!(r#"{{ "name": "{class}" }}"#),
            &format!(
                r#"{{ "name": "{class}", "references": [ {{ "name": "r", "type": "{target}" }} ] }}"#
            ),
        )
    }

    /// The class targeted by the reference `r` of the class `class`.
    fn target_of(model: &Model, class: &str) -> String {
        let class = model.class(model.find_class(class).expect("class"));
        let reference = model.reference(class.reference("r").expect("r"));
        model.full_name(reference.target())
    }

    /// Scenario "Homonyme d'un modèle non importé".
    #[test]
    fn homonym_of_a_model_not_imported() {
        let app = file(&["rh.model.json", "annuaire.model.json"], "app", &[]);
        let rh = referring(&[], "rh", "Personne", "Personne");
        let annuaire = file(&[], "annuaire", &[("Personne", None)]);
        let files = [
            ("app.model.json", app.as_str()),
            ("rh.model.json", &rh),
            ("annuaire.model.json", &annuaire),
        ];
        let model = Model::load_texts("app.model.json", &files).expect("model");
        assert_eq!(target_of(&model, "rh.Personne"), "rh.Personne");
    }

    /// Scenario "Homonymes tous deux importés".
    #[test]
    fn homonyms_both_imported() {
        let app = referring(
            &["rh.model.json", "annuaire.model.json"],
            "app",
            "Service",
            "Personne",
        );
        let rh = file(&[], "rh", &[("Personne", None)]);
        let annuaire = file(&[], "annuaire", &[("Personne", None)]);
        let files = [
            ("app.model.json", app.as_str()),
            ("rh.model.json", &rh),
            ("annuaire.model.json", &annuaire),
        ];
        let error = one(Model::load_texts("app.model.json", &files));
        assert_eq!(error.file.as_deref(), Some("app.model.json"));
        assert_eq!(
            error.kind,
            ModelLoadErrorKind::Compile(ModelError::AmbiguousName {
                name: "Personne".into(),
                candidates: vec!["annuaire.Personne".into(), "rh.Personne".into()]
            })
        );
    }

    /// Scenario "Import d'un import non transitif".
    #[test]
    fn import_of_an_import_is_not_transitive() {
        let a = file(&["b.model.json"], "a", &[("Carre", Some("Forme"))]);
        let b = file(&["c.model.json"], "b", &[]);
        let c = file(&[], "c", &[("Forme", None)]);
        let files = [
            ("a.model.json", a.as_str()),
            ("b.model.json", &b),
            ("c.model.json", &c),
        ];
        let error = one(Model::load_texts("a.model.json", &files));
        assert_eq!(error.file.as_deref(), Some("a.model.json"));
        assert_eq!(
            error.kind,
            ModelLoadErrorKind::Compile(ModelError::NotImported {
                name: "Forme".into(),
                file: "c.model.json".into()
            })
        );
        let message = error.to_string();
        assert!(
            message.contains("Forme") && message.contains("c.model.json"),
            "{message}"
        );
        // The type of an attribute, too.
        let a = r#"{ "formatVersion": "0.10", "imports": [ { "model": "b.model.json" } ],
            "packages": [ { "name": "a", "classes": [ { "name": "A",
                "attributes": [ { "name": "x", "type": "Code" } ] } ] } ] }"#;
        let c = r#"{ "formatVersion": "0.10", "packages": [ { "name": "c",
            "dataTypes": [ { "name": "Code", "baseType": "String" } ] } ] }"#;
        let files = [
            ("a.model.json", a),
            ("b.model.json", &b),
            ("c.model.json", c),
        ];
        let error = one(Model::load_texts("a.model.json", &files));
        assert_eq!(
            error.kind,
            ModelLoadErrorKind::Compile(ModelError::NotImported {
                name: "Code".into(),
                file: "c.model.json".into()
            })
        );
    }

    /// Scenario "Même classe dans deux modèles indépendants".
    #[test]
    fn same_class_in_two_independent_models() {
        let app = file(&["a.model.json", "b.model.json"], "app", &[]);
        let a = file(&[], "commun", &[("Point", None)]);
        let b = file(&[], "commun", &[("Point", None)]);
        let files = [
            ("app.model.json", app.as_str()),
            ("a.model.json", &a),
            ("b.model.json", &b),
        ];
        let error = one(Model::load_texts("app.model.json", &files));
        assert_eq!(
            error.kind,
            ModelLoadErrorKind::Compile(ModelError::DuplicateClass {
                name: "commun.Point".into()
            })
        );
    }

    /// Scenario "Classe d'une condition hors du périmètre": the class of an `InstanceOf` of a
    /// constraint is looked up in the scope of the file of the constraint.
    #[test]
    fn class_of_a_condition_out_of_the_scope() {
        let app = file(&["b.model.json", "c.model.json"], "app", &[]);
        let b = r#"{ "formatVersion": "0.10", "packages": [ { "name": "b", "classes": [
            { "name": "Figure", "constraints": [ { "name": "rond",
                "condition": { "_type_": "InstanceOf", "class": "Cercle" } } ] } ] } ] }"#;
        let c = file(&[], "c", &[("Cercle", None)]);
        let files = [
            ("app.model.json", app.as_str()),
            ("b.model.json", b),
            ("c.model.json", &c),
        ];
        let error = one(Model::load_texts("app.model.json", &files));
        assert_eq!(error.file.as_deref(), Some("b.model.json"));
        let ModelLoadErrorKind::Compile(ModelError::Constraint { error, .. }) = &error.kind else {
            panic!("{error}");
        };
        assert_eq!(
            error.kind,
            crate::condition::ConditionErrorKind::NotImported {
                class: "Cercle".into(),
                file: "c.model.json".into()
            }
        );
        // Imported, the class is found.
        let b = b.replace(
            r#""formatVersion": "0.10","#,
            r#""formatVersion": "0.10", "imports": [ { "model": "c.model.json" } ],"#,
        );
        let files = [
            ("app.model.json", app.as_str()),
            ("b.model.json", &b),
            ("c.model.json", &c),
        ];
        Model::load_texts("app.model.json", &files).expect("model");
    }
}
