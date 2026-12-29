//! Layer 0: the metamodel (packages, classes, attributes, references, enums, data types),
//! the dynamic object storage, the modification API and revisions.
//!
//! Depends on no other Ortelia crate.

pub mod analysis;
pub mod builder;
pub mod condition;
pub mod convert;
pub mod document;
pub mod draft;
pub mod elements;
pub mod fragment;
pub mod json_error;
pub mod message;
pub mod metamodel;
pub mod naming;
pub mod store;
pub mod strings;
pub mod validation;
pub mod value;

#[cfg(test)]
mod test_support;

#[cfg(test)]
mod tests;
