//! A model made from a file, to begin the model of an application without writing its classes one
//! by one: deduced from data (specification `json-model-deduction`), or read in a JSON Schema
//! ([`schema`], specification `json-schema-model`).
//!
//! For data, two steps: [`read`] goes through the whole file as a stream and notes, class by
//! class, what each key holds; [`conclude`] then decides on the classes, their inheritance and
//! the types. The result is an [`ImportedModel`], which does not depend on the format of the
//! file: its package is a [`PackageDef`], what a model file holds. [`fragment`] turns it into
//! objects of the metamodel, for the document of the window of design.
//!
//! The model must read the data again, or those that respect the schema: a key that a model
//! cannot express is left out and listed ([`Dropped`]), never approximated.

mod conclude;
mod fragment;
mod read;
mod schema;
#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt;
use std::io::{self, Read as _};
use std::path::Path;

use ortelia_model::builder::{DataPath, LoadError, LoadErrorKind, LoadFailure};
use ortelia_model::message::{ToUserMessage, UserMessage};
use ortelia_model::metamodel::BASE_TYPES;
use ortelia_model::metamodel::file::{AttributeDef, PackageDef, ReferenceDef};

use crate::app::SourceError;
pub use fragment::package_fragment;

/// The most keys, classes or properties a file may show: far beyond a real model, and below the
/// limits of a compiled model. A file beyond uses its keys as data (a dictionary).
const MAX_ELEMENTS: usize = 10_000;

/// The size of the biggest schema: a schema is held whole, while data are read as a stream.
const MAX_SCHEMA_SIZE: u64 = 16 * 1024 * 1024;

/// What a file is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileKind {
    /// Objects: their model is deduced from what they show.
    Data,
    /// A JSON Schema, which describes the objects of other files.
    Schema,
}

/// What was deduced from a file.
#[derive(Debug, Clone, PartialEq)]
pub struct ImportedModel {
    /// The package without its name; its first class is the root, without name unless the file
    /// gives one.
    package: PackageDef,
    pub kind: FileKind,
    /// The name of the root class when the file gives it (`_type_` of its object): another name
    /// would not read the file.
    pub root_class: Option<String>,
    /// The name that a schema suggests for the root class.
    root_name: Option<String>,
    /// For a file that holds a list, the reference of the root that holds its objects.
    pub list: Option<String>,
    /// The names of classes that `_type_` gives: the file is read by these names.
    pub type_names: Vec<String>,
    /// The titles that a schema gives to its elements, by their path in the package: `Station`,
    /// `Station.altitude`, `Statut.en_cours`. That of the root begins by an empty name.
    titles: BTreeMap<String, String>,
    pub dropped: Vec<Dropped>,
    /// The rules of a schema that the model does not have.
    pub rules: Vec<LostRule>,
    pub unsure: Vec<Unsure>,
}

impl ImportedModel {
    /// The package deduced, with the names chosen.
    pub fn package(&self, name: &str, root_class: &str) -> PackageDef {
        let mut package = self.package.clone();
        package.name = name.to_owned();
        // A root without name can be designated too, by a schema.
        let choose = |name: &mut String| {
            if name.is_empty() {
                root_class.clone_into(name);
            }
        };
        for class in &mut package.classes {
            choose(&mut class.name);
            class.super_class.iter_mut().for_each(choose);
            let references = class.references.iter_mut();
            references.for_each(|reference| choose(&mut reference.type_name));
        }
        package
    }

    /// The titles that a schema gives to its classes, their properties and its literals, by the
    /// full name of each one, with the names chosen.
    pub fn titles(&self, package: &str, root_class: &str) -> HashMap<String, String> {
        let titles = self.titles.iter().map(|(path, title)| {
            let is_of_root = path.is_empty() || path.starts_with('.');
            let root = if is_of_root { root_class } else { "" };
            (format!("{package}.{root}{path}"), title.clone())
        });
        titles.collect()
    }

    /// The package without the names to choose, which are empty: its first class is the root.
    pub fn draft(&self) -> &PackageDef {
        &self.package
    }

    /// What a source on the file gives to the root: `/`, or `/personnes` for a list.
    pub fn source_target(&self) -> String {
        format!("/{}", self.list.as_deref().unwrap_or_default())
    }

    /// `true` if `name` is already that of another class than the root, of an enum, of a data
    /// type or of a base type.
    pub fn is_taken(&self, name: &str) -> bool {
        let classes = self.package.classes.iter().skip(1).map(|def| &def.name);
        let enums = self.package.enums.iter().map(|def| &def.name);
        let data_types = self.package.data_types.iter().map(|def| &def.name);
        let mut names = classes.chain(enums).chain(data_types);
        names.any(|known| known == name) || is_base_type(name)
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
    /// A list of lists.
    NestedLists,
    /// A list of simple values that holds `null`.
    NullElement,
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
    /// A schema says nothing of the value.
    Untyped,
    /// The keys are data: a schema describes their values, not their names.
    FreeKeys,
    /// A list where the type of an element depends on its place.
    PlaceTypes,
    /// A reference of a schema to another file, or to nothing.
    Reference,
}

impl DropReason {
    pub const ALL: [DropReason; 11] = [
        DropReason::NestedLists,
        DropReason::NullElement,
        DropReason::MixedKinds,
        DropReason::KeyName,
        DropReason::TypeName,
        DropReason::Repeated,
        DropReason::InheritanceCycle,
        DropReason::Untyped,
        DropReason::FreeKeys,
        DropReason::PlaceTypes,
        DropReason::Reference,
    ];
}

/// A rule of a schema that the model does not express, though it reads the files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LostRule {
    /// The keys from the root, as for [`Dropped`]; `/` for the root itself.
    pub path: String,
    /// The keyword of JSON Schema: `multipleOf`.
    pub rule: &'static str,
}

/// A key to check: the file does not tell all of its type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unsure {
    pub path: String,
    pub doubt: Doubt,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Doubt {
    /// The key is always `null`.
    Null,
    /// The list is always empty.
    EmptyList,
    /// A schema gives alternatives that nothing tells apart in the files: one class has them all.
    Alternatives,
    /// The class of an object depends on `_type_`, which a schema does not require.
    OptionalType,
}

impl Doubt {
    pub const ALL: [Doubt; 4] = [
        Doubt::Null,
        Doubt::EmptyList,
        Doubt::Alternatives,
        Doubt::OptionalType,
    ];
}

/// Why nothing could be deduced.
#[derive(Debug, Clone)]
pub enum ImportError {
    /// The file cannot be read, or is not JSON: the error a source would have.
    Read(SourceError),
    /// The file holds neither an object nor a list of objects, or its schema describes neither.
    NoObject(FileKind),
    /// More than [`MAX_ELEMENTS`] keys: they are data, not names.
    TooManyKeys(FileKind),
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
            ImportError::NoObject(kind) => vec![UserMessage::new(match kind {
                FileKind::Data => "import-no-object",
                FileKind::Schema => "import-schema-no-object",
            })],
            ImportError::TooManyKeys(kind) => {
                let message = UserMessage::new(match kind {
                    FileKind::Data => "import-too-many-keys",
                    FileKind::Schema => "import-schema-too-big",
                });
                vec![message.count("max", MAX_ELEMENTS)]
            }
        }
    }
}

impl fmt::Display for ImportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ImportError::Read(error) => write!(f, "{error}"),
            ImportError::NoObject(_) => write!(f, "neither an object nor a list of objects"),
            ImportError::TooManyKeys(_) => write!(f, "more than {MAX_ELEMENTS} different keys"),
        }
    }
}

impl std::error::Error for ImportError {}

/// Makes a model from a JSON file: a JSON Schema, or data, read as a stream.
pub fn import_json(file: &Path) -> Result<ImportedModel, ImportError> {
    let failure = |error: io::Error| {
        ImportError::Read(SourceError::Io {
            file: file.to_owned(),
            kind: error.kind(),
            message: error.to_string(),
        })
    };
    let mut reader = std::fs::File::open(file).map_err(failure)?;
    let size = reader.metadata().map_err(failure)?.len();
    let stem = stem_of(file);
    let imported = if size > MAX_SCHEMA_SIZE {
        deduce(reader, &stem)?
    } else {
        let mut text = Vec::new();
        reader.read_to_end(&mut text).map_err(failure)?;
        import_text(&text, &stem)?
    };
    tracing::info!(
        file = %file.display(),
        kind = ?imported.kind,
        classes = imported.package.classes.len(),
        enums = imported.package.enums.len(),
        data_types = imported.package.data_types.len(),
        dropped = imported.dropped.len(),
        rules = imported.rules.len(),
        unsure = imported.unsure.len(),
        "model deduced from a file"
    );
    Ok(imported)
}

/// [`import_json`] from the text of a file that can be a schema; `stem` is the name of the file
/// without its extension, which names the list of a file that holds one.
fn import_text(text: &[u8], stem: &str) -> Result<ImportedModel, ImportError> {
    if schema::is_schema(text) {
        schema::import(text, stem)
    } else {
        deduce(text, stem)
    }
}

/// The model of the data of a file.
fn deduce(reader: impl io::Read, stem: &str) -> Result<ImportedModel, ImportError> {
    let seen = read::read(reader, &identifier_from(stem))?;
    Ok(conclude::conclude(seen))
}

/// The name of a file without its extension, nor the one before it of a schema:
/// `reseau.schema.json` gives `reseau`.
fn stem_of(file: &Path) -> String {
    let stem = file.file_stem().unwrap_or_default().to_string_lossy();
    match stem.strip_suffix(".schema") {
        Some(name) if !name.is_empty() => name.to_owned(),
        _ => stem.into_owned(),
    }
}

/// The name proposed for the package of a model deduced from `file`: `reseau_exemple`.
pub fn package_name(file: &Path) -> String {
    identifier_from(&stem_of(file)).to_ascii_lowercase()
}

/// The name proposed for the root class: that of its definition in a schema, or that of the file,
/// `ReseauExemple`, unless it names the list that the file holds.
pub fn root_name(imported: &ImportedModel, file: &Path) -> String {
    match imported.root_class.as_ref().or(imported.root_name.as_ref()) {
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

fn can_name_class(name: &str) -> bool {
    is_identifier(name) && !is_base_type(name)
}

/// The names of the base types, which no element can take.
fn base_type_names() -> HashSet<String> {
    BASE_TYPES.map(|(name, _)| name.to_owned()).into()
}

/// `name`, followed by a number from 2 if it is taken; the result is then taken.
fn free_name(name: String, taken: &mut HashSet<String>) -> String {
    let mut free = name.clone();
    let mut number = 2;
    while !taken.insert(free.clone()) {
        free = format!("{name}{number}");
        number += 1;
    }
    free
}

/// An optional attribute, `upper` being -1 for a list of any length.
fn attribute(name: String, type_name: String, upper: i32) -> AttributeDef {
    AttributeDef {
        name,
        type_name,
        lower_bound: 0,
        upper_bound: upper,
        unique: false,
        default_value: None,
        unit: None,
        unit_from: None,
        identifier: false,
    }
}

/// An optional containment reference, `upper` being -1 for a list.
fn containment(name: String, type_name: String, upper: i32) -> ReferenceDef {
    ReferenceDef {
        name,
        type_name,
        lower_bound: 0,
        upper_bound: upper,
        containment: true,
        ordered: true,
    }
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
