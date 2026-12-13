//! The models built into Ortelia: the metamodel, which describes the model files, and the model
//! of the document of the problems. An application cites the metamodel in `model.files` by its
//! reserved name, `ortelia:metamodel`, without a file next to `app.json`. The model of the
//! problems, `ortelia:problems`, is never cited: it is the model of a document of its own, apart
//! from the application's, compiled once ([`problems_model`]).
//!
//! The text is included in the executable when it is compiled (`include_str!`), like a resource
//! of a Java jar read by `getResourceAsStream`; Cargo compiles the crate again when the file
//! changes. The metamodel stays in `examples/model-editor/`, where the scenarios of the editor
//! open it as data; the model of the problems is in `builtin/` of this crate.

use std::sync::{Arc, LazyLock};

use super::{Model, NamedModelFile};

/// The text of the metamodel.
const METAMODEL: &str = include_str!("../../../../examples/model-editor/metamodel.model.json");

/// The text of the model of the document of the problems.
const PROBLEMS: &str = include_str!("../../builtin/problems.model.json");

/// The prefix of the reserved names of `model.files`.
pub const PREFIX: &str = "ortelia:";

/// The name of the package of the built-in models, which no other model file of an application
/// may declare.
pub const RESERVED_PACKAGE: &str = "ortelia";

/// A model built into Ortelia.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuiltinModel {
    /// The metamodel, whose package `ortelia` no other model file may declare.
    Metamodel,
    /// The model of the document of the problems: a root `Problems` and its list of `Problem`.
    /// Never cited by an application: see [`problems_model`].
    Problems,
}

impl BuiltinModel {
    /// Every built-in model an application may cite in `model.files`.
    pub const ALL: [BuiltinModel; 1] = [BuiltinModel::Metamodel];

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
            BuiltinModel::Problems => "ortelia:problems",
        }
    }

    /// The text of the model file.
    pub fn text(self) -> &'static str {
        match self {
            BuiltinModel::Metamodel => METAMODEL,
            BuiltinModel::Problems => PROBLEMS,
        }
    }

    /// The model file, named by its reserved name, for [`Model::load`](super::Model::load).
    pub fn file(self) -> NamedModelFile {
        NamedModelFile {
            name: self.name().to_owned(),
            text: self.text().to_owned(),
            builtin: Some(self),
        }
    }
}

/// The compiled model of the document of the problems, `ortelia:problems`: compiled at its first
/// use, then shared. Like a `static` local variable of C++ initialised at its first pass, or the
/// lazy "holder" idiom of Java.
pub fn problems_model() -> &'static Arc<Model> {
    static MODEL: LazyLock<Arc<Model>> = LazyLock::new(|| {
        Arc::new(
            Model::load(&[BuiltinModel::Problems.file()])
                .expect("the model of the problems is built into Ortelia and compiles"),
        )
    });
    &MODEL
}
