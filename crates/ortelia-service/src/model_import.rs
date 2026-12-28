//! A model deduced from a data file, to begin the model of an application without writing its
//! classes one by one (specification `json-model-deduction`).
//!
//! Two steps: [`read`] goes through the whole file as a stream and notes, class by class, what
//! each key holds; [`conclude`] then decides on the classes, their inheritance and the types.
//! The result is an [`ImportedModel`], which does not depend on the format of the file: its
//! package is a [`PackageDef`], what a model file holds. [`fragment`] turns it into objects of
//! the metamodel, for the document of the window of design.
//!
//! The model deduced must read its file again: a key that a model cannot express is left out and
//! listed ([`Dropped`]), never approximated.

mod conclude;
mod fragment;
mod read;
#[cfg(test)]
mod tests;

use std::fmt;
use std::io;
use std::path::Path;

use ortelia_model::builder::{DataPath, LoadError, LoadErrorKind, LoadFailure};
use ortelia_model::message::{ToUserMessage, UserMessage};
use ortelia_model::metamodel::BASE_TYPES;
use ortelia_model::metamodel::file::PackageDef;

use crate::app::SourceError;
pub use fragment::package_fragment;

/// The most keys, classes or properties a file may show: far beyond a real model, and below the
/// limits of a compiled model. A file beyond uses its keys as data (a dictionary).
const MAX_ELEMENTS: usize = 10_000;

/// What was deduced from a file.
#[derive(Debug, Clone, PartialEq)]
pub struct ImportedModel {
    /// The package without its name; its first class is the root, without name unless the file
    /// gives one.
    package: PackageDef,
    /// The name of the root class when the file gives it (`_type_` of its object): another name
    /// would not read the file.
    pub root_class: Option<String>,
    /// For a file that holds a list, the reference of the root that holds its objects.
    pub list: Option<String>,
    /// The names of classes that `_type_` gives: the file is read by these names.
    pub type_names: Vec<String>,
    pub dropped: Vec<Dropped>,
    pub unsure: Vec<Unsure>,
}

impl ImportedModel {
    /// The package deduced, with the names chosen.
    pub fn package(&self, name: &str, root_class: &str) -> PackageDef {
        let mut package = self.package.clone();
        package.name = name.to_owned();
        // Nothing refers to the root by its name, except when the file gives this name.
        if self.root_class.is_none() {
            package.classes[0].name = root_class.to_owned();
        }
        package
    }

    /// The package without the names to choose: its first class is the root.
    pub fn draft(&self) -> &PackageDef {
        &self.package
    }

    /// What a source on the file gives to the root: `/`, or `/personnes` for a list.
    pub fn source_target(&self) -> String {
        format!("/{}", self.list.as_deref().unwrap_or_default())
    }

    /// `true` if `name` is already that of another class than the root, of an enum or of a base
    /// type.
    pub fn is_taken(&self, name: &str) -> bool {
        self.package
            .classes
            .iter()
            .skip(1)
            .any(|class| class.name == name)
            || self.package.enums.iter().any(|def| def.name == name)
            || is_base_type(name)
    }
}

/// A key of the file that the model does not have.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dropped {
    /// The keys from the root of the file, joined by `.`: `stations.tags`.
    pub path: String,
    pub reason: DropReason,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DropReason {
    /// A list of texts, numbers, lists...
    SimpleValues,
    /// Values of different kinds: a number here, a text there.
    MixedKinds,
    /// The key cannot be a name in a model.
    KeyName,
    /// A `_type_` that cannot be the name of a class.
    TypeName,
    /// The key is twice in the same object.
    Repeated,
    /// The classes named by `_type_` would inherit from each other.
    InheritanceCycle,
}

impl DropReason {
    pub const ALL: [DropReason; 6] = [
        DropReason::SimpleValues,
        DropReason::MixedKinds,
        DropReason::KeyName,
        DropReason::TypeName,
        DropReason::Repeated,
        DropReason::InheritanceCycle,
    ];
}

/// A key whose type the file does not tell.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unsure {
    pub path: String,
    /// `true` for a list always empty, `false` for a key that is always `null`.
    pub is_list: bool,
}

/// Why nothing could be deduced.
#[derive(Debug, Clone)]
pub enum ImportError {
    /// The file cannot be read, or is not JSON: the error a source would have.
    Read(SourceError),
    /// The file holds neither an object nor a list of objects.
    NoObject,
    /// More than [`MAX_ELEMENTS`] keys: they are data, not names.
    TooManyKeys,
}

impl ImportError {
    fn read(kind: LoadErrorKind) -> ImportError {
        ImportError::Read(SourceError::Data(LoadFailure {
            errors: vec![LoadError {
                path: DataPath::default(),
                kind,
                value: None,
            }],
            error_count: 1,
        }))
    }

    /// The messages for the user, one per line; `file` is the file chosen.
    pub fn user_messages(&self, file: &Path) -> Vec<UserMessage> {
        match self {
            // The whole file is at fault: no place in the data to give.
            ImportError::Read(SourceError::Data(failure)) => (failure.errors.iter())
                .map(|error| error.kind.user_message())
                .collect(),
            ImportError::Read(error) => error.user_messages(file),
            ImportError::NoObject => vec![UserMessage::new("import-no-object")],
            ImportError::TooManyKeys => {
                vec![UserMessage::new("import-too-many-keys").count("max", MAX_ELEMENTS)]
            }
        }
    }
}

impl fmt::Display for ImportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ImportError::Read(error) => write!(f, "{error}"),
            ImportError::NoObject => write!(f, "neither an object nor a list of objects"),
            ImportError::TooManyKeys => write!(f, "more than {MAX_ELEMENTS} different keys"),
        }
    }
}

impl std::error::Error for ImportError {}

/// Deduces a model from a JSON file, read as a stream.
pub fn import_json(file: &Path) -> Result<ImportedModel, ImportError> {
    let reader = std::fs::File::open(file).map_err(|error| {
        ImportError::Read(SourceError::Io {
            file: file.to_owned(),
            kind: error.kind(),
            message: error.to_string(),
        })
    })?;
    let imported = import_from(reader, &stem_of(file))?;
    tracing::info!(
        file = %file.display(),
        classes = imported.package.classes.len(),
        enums = imported.package.enums.len(),
        dropped = imported.dropped.len(),
        unsure = imported.unsure.len(),
        "model deduced from a file"
    );
    Ok(imported)
}

/// [`import_json`] from a stream; `stem` is the name of the file without its extension, which
/// names the list of a file that holds one.
fn import_from(reader: impl io::Read, stem: &str) -> Result<ImportedModel, ImportError> {
    let seen = read::read(reader, &identifier_from(stem))?;
    Ok(conclude::conclude(seen))
}

fn stem_of(file: &Path) -> String {
    file.file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// The name proposed for the package of a model deduced from `file`: `reseau_exemple`.
pub fn package_name(file: &Path) -> String {
    identifier_from(&stem_of(file)).to_ascii_lowercase()
}

/// The name proposed for the root class: that of the file, `ReseauExemple`, unless it names the
/// list that the file holds.
pub fn root_name(imported: &ImportedModel, file: &Path) -> String {
    match &imported.root_class {
        Some(name) => name.clone(),
        None if imported.list.is_some() => "Racine".to_owned(),
        None => class_name(&package_name(file), false),
    }
}

/// `true` if `name` can name an element of a model: the pattern of the data type `Identifier` of
/// the metamodel.
pub fn is_identifier(name: &str) -> bool {
    let mut bytes = name.bytes();
    bytes
        .next()
        .is_some_and(|first| first.is_ascii_alphabetic() || first == b'_')
        && bytes.all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
}

fn is_base_type(name: &str) -> bool {
    BASE_TYPES.iter().any(|(base, _)| *base == name)
}

/// An identifier made from any text: each run of other characters becomes `_`.
fn identifier_from(text: &str) -> String {
    let words: Vec<&str> = text
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|word| !word.is_empty())
        .collect();
    let name = words.join("_");
    if is_identifier(&name) {
        name
    } else {
        format!("_{name}")
    }
}

/// The name of the class (or of the enum) of a key: `point_haut` gives `PointHaut`, and the list
/// `zones` gives `Zone`.
fn class_name(key: &str, is_list: bool) -> String {
    let mut name = String::with_capacity(key.len());
    for word in key.split('_').filter(|word| !word.is_empty()) {
        // By character: a key that is no identifier, left out later, comes here too.
        let mut chars = word.chars();
        name.extend(chars.next().map(|first| first.to_ascii_uppercase()));
        name.push_str(chars.as_str());
    }
    if is_list && name.len() > 2 && name.ends_with('s') && !name.ends_with("ss") {
        name.pop();
    }
    if is_identifier(&name) {
        name
    } else {
        format!("_{name}")
    }
}
