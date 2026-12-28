//! A model from a JSON Schema (specification `json-schema-model`): the classes, their
//! inheritance, the enums, the data types and the bounds that the schema declares, instead of
//! what a file happens to show.
//!
//! The schema is held whole, then read from its root in three steps: [`classes`] finds the class
//! of each object described and the types of its properties, with the help of [`resolve`], which
//! follows the references; [`settle`] puts the classes in a hierarchy; [`package`] names them.
//!
//! The model reads every file that respects the schema: a rule that it cannot express exactly is
//! left out and listed ([`super::LostRule`]), never replaced by a stricter one. Nothing but the
//! schema is read: neither another file, nor an address.

mod classes;
mod json;
mod package;
mod pattern;
mod resolve;
mod settle;
#[cfg(test)]
mod tests;

use super::{ImportError, ImportedModel, identifier_from};
use crate::json::error_kind;
use classes::Classes;
use json::Json;
pub(in crate::model_import) use json::is_schema;
use resolve::Schema;

/// The model that the schema `text` describes; `stem` names the list of a schema that describes
/// one.
pub(super) fn import(text: &[u8], stem: &str) -> Result<ImportedModel, ImportError> {
    let root: Json =
        serde_json::from_slice(text).map_err(|error| ImportError::read(error_kind(&error)))?;
    let mut classes = Classes::new(Schema::new(&root));
    let root = classes.read(&root, &identifier_from(stem))?;
    let used = classes.settle(root.class);
    Ok(package::imported(&classes, root, &used))
}
