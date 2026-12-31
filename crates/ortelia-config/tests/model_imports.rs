//! Sources of the imported models (`ModelImports`): reading and checking against the model
//! (`app-config`).

use ortelia_config::{AppFile, CheckedApp, ConfigError, SourceDef};
use ortelia_model::metamodel::Model;
use serde_json::{Value, json};

/// A workspace that holds an edited model, the models it imports and base types: it imports
/// the metamodel built into Ortelia, whose classes `Model` and `BaseType` it uses.
const WORKSPACE: &str = r#"{
  "formatVersion": "0.13",
  "imports": [ { "model": "ortelia:metamodel" } ],
  "packages": [ { "name": "ws", "classes": [
    { "name": "Workspace", "references": [
      { "name": "model", "type": "Model", "lowerBound": 1 },
      { "name": "imported", "type": "ImportedModels", "lowerBound": 1 },
      { "name": "baseTypes", "type": "BaseTypes", "lowerBound": 1 } ] },
    { "name": "ImportedModels", "references": [
      { "name": "models", "type": "Model", "upperBound": -1 } ] },
    { "name": "BaseTypes", "references": [
      { "name": "types", "type": "BaseType", "upperBound": -1 } ] }
  ] } ]
}"#;

fn workspace_model() -> Model {
    Model::load_texts("ws.model.json", &[("ws.model.json", WORKSPACE)]).expect("model")
}

/// An application of the workspace whose sources are `sources`, and whose window is an empty
/// view.
fn app(sources: Value) -> Value {
    json!({
        "formatVersion": "0.71",
        "id": "ws",
        "name": "WS",
        "presentations": {}, "icons": {}, "styles": {}, "actions": {},
        "model": { "file": "ws.model.json", "root": "Workspace" },
        "sources": sources,
        "labels": { "languages": [{ "code": "fr" }] },
        "window": { "content": { "_type_": "View", "id": "v", "widget": { "_type_": "Empty" } } }
    })
}

/// The source of the edited model, of the base types, and of the imported models of `of` in
/// `target`.
fn sources(of: &str, target: &str) -> Value {
    json!([
        { "_type_": "File", "id": "modele", "format": "json", "target": "/model" },
        { "_type_": "File", "id": "types", "format": "json", "target": "/baseTypes/types",
          "readOnly": true },
        { "_type_": "ModelImports", "id": "importes", "of": of, "target": target }
    ])
}

fn check(app: &Value) -> Result<CheckedApp, Vec<ConfigError>> {
    AppFile::parse(&app.to_string())
        .expect("parse")
        .check(&workspace_model())
}

/// The single error of the check of `app`, whose message cites each of `cited`.
fn single_error(app: &Value, cited: &[&str]) -> ConfigError {
    let mut errors = check(app).expect_err("errors");
    assert_eq!(errors.len(), 1, "{errors:?}");
    let error = errors.remove(0);
    let message = error.to_string();
    for text in cited {
        assert!(message.contains(&format!("`{text}`")), "{message}");
    }
    error
}

/// Scenario "Source des modèles importés vérifiée › Source de l'éditeur", on the workspace:
/// the source follows the source of the model, apart from the sources read from a file.
#[test]
fn source_of_the_imported_models() {
    let checked = check(&app(sources("modele", "/imported/models"))).expect("check");
    assert_eq!(checked.sources.len(), 2);
    assert_eq!(checked.model_imports.len(), 1);
    let imports = &checked.model_imports[0];
    assert_eq!(imports.id, "importes");
    assert_eq!(checked.sources[imports.of].id, "modele");
    assert!(imports.target.shape.many);
}

/// Scenario "Fichier d'une source des modèles importés": `file` is not a key of this kind.
#[test]
fn file_of_a_source_of_the_imported_models() {
    let mut app = app(sources("modele", "/imported/models"));
    app["sources"][2]["file"] = json!("a.model.json");
    let error = AppFile::parse(&app.to_string()).expect_err("refused");
    assert!(error.to_string().contains("`file`"), "{error}");
}

/// The keys of a source of the imported models, read.
#[test]
fn keys_of_a_source_of_the_imported_models() {
    let mut app = app(sources("modele", "/imported/models"));
    app["sources"][2]["label"] = json!("source-importes");
    let file = AppFile::parse(&app.to_string()).expect("parse");
    let SourceDef::ModelImports(def) = &file.sources[2] else {
        panic!("a source of the imported models")
    };
    assert_eq!(
        (def.id.as_str(), def.of.as_str(), def.target.as_str()),
        ("importes", "modele", "/imported/models")
    );
    assert_eq!(def.label.as_deref(), Some("source-importes"));
}

/// Scenario "Source suivie inconnue".
#[test]
fn unknown_source_followed() {
    let error = single_error(
        &app(sources("modeles", "/imported/models")),
        &["importes", "modeles"],
    );
    assert!(
        matches!(error, ConfigError::ModelImportsOf { .. }),
        "{error:?}"
    );
}

/// Scenario "Source suivie qui ne lit pas un modèle".
#[test]
fn source_followed_that_reads_no_model() {
    let error = single_error(
        &app(sources("types", "/imported/models")),
        &["importes", "types"],
    );
    assert!(
        matches!(error, ConfigError::ModelImportsOf { .. }),
        "{error:?}"
    );
}

/// Scenario "Cible simple": the target holds one object, not a list of models; a list of other
/// objects is refused too.
#[test]
fn target_that_is_not_a_list_of_models() {
    let mut app = app(sources("modele", "/imported/models"));
    // Without the source of the model, `/model` is free.
    app["sources"][0]["target"] = json!("/imported/models");
    app["sources"][2]["target"] = json!("/model");
    app["sources"][2]["of"] = json!("modele");
    let errors = check(&app).expect_err("errors");
    assert!(
        errors.iter().any(|error| matches!(
            error,
            ConfigError::ModelImportsTarget { source, target } if source == "importes" && target == "/model"
        )),
        "{errors:?}"
    );
}

/// A branch of the imported models conflicts with a branch of a file, as two files do.
#[test]
fn branch_of_the_imported_models_in_conflict() {
    // `/baseTypes/types` holds base types: its target is refused too.
    let errors = check(&app(sources("modele", "/baseTypes/types"))).expect_err("errors");
    assert!(
        errors.iter().any(|error| matches!(
            error,
            ConfigError::SourceConflict { first, second } if first == "types" && second == "importes"
        )),
        "{errors:?}"
    );
}

/// Scenario "Source des modèles importés" of "Source d'une action vérifiée": an action on a
/// source cannot name a source of the imported models.
#[test]
fn action_on_the_source_of_the_imported_models() {
    let mut app = app(sources("modele", "/imported/models"));
    app["actions"]["items"] = json!([
        { "_type_": "ReloadSource", "id": "recharger-modele", "source": "importes" }
    ]);
    let error = single_error(&app, &["recharger-modele", "importes"]);
    assert!(
        matches!(error, ConfigError::ActionSourceNotFile { .. }),
        "{error:?}"
    );
}

/// An action on a source names a file source by its index among the file sources, after a
/// source of the imported models.
#[test]
fn action_source_index_among_the_files() {
    let mut app = app(json!([
        { "_type_": "ModelImports", "id": "importes", "of": "modele",
          "target": "/imported/models" },
        { "_type_": "File", "id": "modele", "format": "json", "target": "/model" }
    ]));
    app["actions"]["items"] = json!([
        { "_type_": "ReloadSource", "id": "recharger-modele", "source": "modele" }
    ]);
    let checked = check(&app).expect("check");
    assert_eq!(checked.model_imports[0].of, 0);
    let ortelia_config::CheckedActionKind::Source { source, .. } = &checked.actions[0].kind else {
        panic!("{:?}", checked.actions[0].kind)
    };
    assert_eq!(*source, Some(0));
}
