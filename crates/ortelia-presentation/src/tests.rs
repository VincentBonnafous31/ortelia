//! Tests that go through the whole application, as the interface does: an application opened, its
//! intents, what it shows. The tests of one module are beside it (`<module>/tests.rs`).

mod action_editor;
mod analysis;
pub(crate) mod column_icon;
mod condition;
pub(crate) mod config_paths;
pub(crate) mod content;
pub(crate) mod creator;
pub(crate) mod design_config;
mod empty;
mod error_message;
mod feature;
mod field_file;
pub(crate) mod icon_editor;
mod image;
pub(crate) mod image_chooser;
mod imported_models;
pub(crate) mod label_editor;
mod language;
pub(crate) mod links;
mod menu_editor;
pub(crate) mod model_editor;
pub(crate) mod presentation_editor;
mod row_per;
pub(crate) mod saving;
mod session;
mod shown_columns;
mod shown_texts;
mod table_columns;
mod table_detail;
mod validation;
