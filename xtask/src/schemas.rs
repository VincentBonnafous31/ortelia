//! `cargo xtask gen-schemas [--check]`: the JSON Schemas of the configuration files written by
//! hand (`app.json`, `*.model.json`), generated from the types that read them, so that they
//! always describe what Ortelia accepts.
//!
//! schemars derives a schema from the serde definitions (`deny_unknown_fields` gives
//! `additionalProperties: false`, and the renames and defaults are taken into account). Draft 7,
//! the version that text editors recognize best. The schemas are written as indented JSON with a
//! final line break: the same code always gives the same bytes.

use std::io;
use std::path::{Path, PathBuf};

use ortelia_config::AppFile;
use ortelia_model::metamodel::ModelFile;
use schemars::JsonSchema;
use schemars::generate::SchemaSettings;

/// The schemas, relative to the root of the repository, with their text.
pub fn generate() -> Vec<(&'static str, String)> {
    vec![
        ("schemas/app.schema.json", schema_text::<AppFile>()),
        ("schemas/model.schema.json", schema_text::<ModelFile>()),
    ]
}

fn schema_text<T: JsonSchema>() -> String {
    let schema = SchemaSettings::draft07()
        .into_generator()
        .into_root_schema_for::<T>();
    let mut text = serde_json::to_string_pretty(&schema).expect("a schema is plain JSON");
    text.push('\n');
    text
}

/// The root of the repository: the parent of the `xtask` folder.
pub fn repository_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask is in the repository")
        .to_owned()
}

/// Writes the schemas under `root`, and returns their paths.
pub fn write(root: &Path) -> io::Result<Vec<&'static str>> {
    let schemas = generate();
    std::fs::create_dir_all(root.join("schemas"))?;
    for (path, text) in &schemas {
        std::fs::write(root.join(path), text)?;
    }
    Ok(schemas.into_iter().map(|(path, _)| path).collect())
}

/// The schemas under `root` that are missing or differ from what the code generates.
pub fn stale(root: &Path) -> Vec<&'static str> {
    generate()
        .into_iter()
        .filter(|(path, text)| std::fs::read_to_string(root.join(path)).ok().as_ref() != Some(text))
        .map(|(path, _)| path)
        .collect()
}

#[cfg(test)]
mod tests;
