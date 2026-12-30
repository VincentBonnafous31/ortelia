//! Tests that go through the whole application, as the interface does: an application opened, its
//! intents, what it shows. The tests of one module are beside it (`<module>/tests.rs`).

mod action_editor;
mod analysis;
mod colors;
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
pub(crate) mod list_sizes;
mod menu_editor;
pub(crate) mod model_editor;
mod open_rows;
pub(crate) mod presentation_editor;
mod row_form;
mod row_per;
mod row_styles;
pub(crate) mod saving;
mod section_columns;
mod session;
mod shown_texts;
mod style_editor;
mod table_columns;
mod text_tables;
mod validation;
