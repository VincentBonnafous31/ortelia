//! The models built into Ortelia: today the metamodel, which describes the model files. An
//! application cites it in `model.files` by its reserved name, `ortelia:metamodel`, without a
//! file next to `app.json`.
//!
//! The text is included in the executable when it is compiled (`include_str!`), like a resource
//! of a Java jar read by `getResourceAsStream`; Cargo compiles the crate again when the file
//! changes. The file stays in `examples/model-editor/`, where the scenarios of the editor open
//! it as data.

use super::NamedModelFile;

/// The text of the metamodel.
const METAMODEL: &str = include_str!("../../../../examples/model-editor/metamodel.model.json");

/// The prefix of the reserved names of `model.files`.
pub const PREFIX: &str = "ortelia:";

/// The name of the package of the metamodel, which no other model file of an application may
/// declare.
pub const RESERVED_PACKAGE: &str = "ortelia";

/// A model built into Ortelia.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuiltinModel {
    /// The metamodel, whose package `ortelia` no other model file may declare.
    Metamodel,
}

impl BuiltinModel {
    /// Every built-in model.
    pub const ALL: [BuiltinModel; 1] = [BuiltinModel::Metamodel];

    /// The built-in model of reserved name `name` (`ortelia:metamodel`), if there is one.
    pub fn by_name(name: &str) -> Option<BuiltinModel> {
        BuiltinModel::ALL
            .into_iter()
            .find(|model| model.name() == name)
    }

    /// The reserved name, prefix included.
    pub fn name(self) -> &'static str {
        match self {
            BuiltinModel::Metamodel => "ortelia:metamodel",
        }
    }

    /// The text of the model file.
    pub fn text(self) -> &'static str {
        match self {
            BuiltinModel::Metamodel => METAMODEL,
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
