//! The models built into Ortelia: the metamodel, which describes the model files, the model of
//! the configuration, which describes `app.json`, and the model of the document of the problems.
//! A model file imports one of the first two by its reserved name, `ortelia:metamodel` or
//! `ortelia:app`, without a file on the disk. The model of the problems, `ortelia:problems`, is never cited: it is the model of a document of its own, apart
//! from the application's, compiled once ([`problems_model`]).
//!
//! The text is included in the executable when it is compiled (`include_str!`), like a resource
//! of a Java jar read by `getResourceAsStream`; Cargo compiles the crate again when the file
//! changes. The files are in `builtin/` of this crate.

use std::sync::{Arc, LazyLock};

use super::{Model, ModelFile};

/// The text of the metamodel.
const METAMODEL: &str = include_str!("../../builtin/metamodel.model.json");

/// The text of the model of the configuration.
const APP: &str = include_str!("../../builtin/app.model.json");

/// The text of the model of the document of the problems.
const PROBLEMS: &str = include_str!("../../builtin/problems.model.json");

/// The prefix of the reserved names of the models built into Ortelia, in an import or `model.file`.
pub const PREFIX: &str = "ortelia:";

/// The name of the package of the built-in models, which no other model file of an application
/// may declare.
pub const RESERVED_PACKAGE: &str = "ortelia";

/// A model built into Ortelia.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuiltinModel {
    /// The metamodel, whose package `ortelia` no other model file may declare.
    Metamodel,
    /// The model of the configuration: what an `app.json` holds, in the package `ortelia.app`.
    /// It imports the metamodel, for the conditions and for the elements of the model that
    /// `app.json` names.
    App,
    /// The model of the document of the problems: a root `Problems` and its list of `Problem`.
    /// Never cited by an application: see [`problems_model`].
    Problems,
}

impl BuiltinModel {
    /// Every built-in model a model file may import.
    pub const ALL: [BuiltinModel; 2] = [BuiltinModel::Metamodel, BuiltinModel::App];

    /// The built-in model of reserved name `name` (`ortelia:metamodel`) that an application may
    /// cite, if there is one.
    pub fn by_name(name: &str) -> Option<BuiltinModel> {
        BuiltinModel::ALL
            .into_iter()
            .find(|model| model.name() == name)
    }

    /// The reserved name, prefix included.
    pub fn name(self) -> &'static str {
        match self {
            BuiltinModel::Metamodel => "ortelia:metamodel",
            BuiltinModel::App => "ortelia:app",
            BuiltinModel::Problems => "ortelia:problems",
        }
    }

    /// The text of the model file.
    pub fn text(self) -> &'static str {
        match self {
            BuiltinModel::Metamodel => METAMODEL,
            BuiltinModel::App => APP,
            BuiltinModel::Problems => PROBLEMS,
        }
    }

    /// The model file, read at its first use, then shared: the analysis of an edited model
    /// compiles the metamodel it imports at each revision, without reading it again.
    pub(crate) fn file(self) -> &'static ModelFile {
        static METAMODEL_FILE: LazyLock<ModelFile> =
            LazyLock::new(|| read(BuiltinModel::Metamodel));
        static APP_FILE: LazyLock<ModelFile> = LazyLock::new(|| read(BuiltinModel::App));
        static PROBLEMS_FILE: LazyLock<ModelFile> = LazyLock::new(|| read(BuiltinModel::Problems));
        fn read(model: BuiltinModel) -> ModelFile {
            ModelFile::parse(model.text()).expect("a built-in model is a valid file")
        }
        match self {
            BuiltinModel::Metamodel => &METAMODEL_FILE,
            BuiltinModel::App => &APP_FILE,
            BuiltinModel::Problems => &PROBLEMS_FILE,
        }
    }

    /// The built-in models it imports: a built-in model imports nothing else.
    pub(crate) fn imports(self) -> impl Iterator<Item = BuiltinModel> {
        let imports = self.file().imports.iter();
        imports.filter_map(|import| BuiltinModel::by_name(&import.model))
    }
}

/// The compiled model of the document of the problems, `ortelia:problems`: compiled at its first
/// use, then shared. Like a `static` local variable of C++ initialised at its first pass, or the
/// lazy "holder" idiom of Java.
pub fn problems_model() -> &'static Arc<Model> {
    static MODEL: LazyLock<Arc<Model>> =
        LazyLock::new(|| Arc::new(Model::load_builtin(BuiltinModel::Problems)));
    &MODEL
}
