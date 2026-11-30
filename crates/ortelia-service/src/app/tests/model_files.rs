//! Tests of the model files read as data of the metamodel (specification `metamodel`,
//! requirement "Fichiers de modèle lus comme des données"): each example model file is opened as
//! the source of target `/` of an application whose model is the metamodel, written as the saving
//! writes a source, and read back.

use std::fs;

use ortelia_model::metamodel::{Model, ModelFile};

use super::*;

/// An application whose model is the metamodel, and whose single source, of target `/`, is a
/// copy of the model file `model` of `examples/` (`model.json`).
fn model_app(model: &str) -> TempDir {
    let app = r#"{ "formatVersion": "0.11", "id": "models", "name": "Models", "languages": ["en"],
        "model": { "files": ["metamodel.model.json"], "root": "Model" },
        "sources": [ { "id": "model", "format": "json", "file": "model.json", "target": "/" } ],
        "window": { "content": { "_type_": "View", "id": "v", "widget": { "_type_": "Empty" } } } }"#;
    let metamodel = example("model-editor/metamodel.model.json");
    let data = example(model);
    folder(&[
        ("app.json", app),
        ("metamodel.model.json", &metamodel),
        ("model.json", &data),
    ])
}

/// Opens the application of `dir`, and checks that its source was read without diagnostic and
/// that the configuration gave no warning.
fn open_cleanly(dir: &TempDir) -> AppContext {
    let context = open(dir);
    assert!(context.warnings().is_empty(), "{:?}", context.warnings());
    match &context.sources()[0].status {
        SourceStatus::Loaded {
            diagnostic_count, ..
        } => assert_eq!(*diagnostic_count, 0, "{:?}", context.sources()[0].status),
        SourceStatus::Failed(error) => panic!("{error}"),
    }
    context
}

fn model_file(text: &str) -> ModelFile {
    ModelFile::parse(text).unwrap_or_else(|e| panic!("{e}"))
}

/// Scenario "Modèle de l'annuaire en données".
#[test]
fn directory_model_as_data() {
    let _lock = lock();
    let dir = model_app("annuaire/annuaire.model.json");
    let context = open_cleanly(&dir);
    let store = context.document().store();
    let root = context.document().root();
    assert_eq!(class_name(store, root), "Model");
    assert_eq!(text(store, root, "formatVersion"), "0.2");
    let package = child(store, root, "packages");
    assert_eq!(text(store, package, "name"), "annuaire");
    let classes = children(store, package, "classes");
    let names: Vec<String> = classes.iter().map(|&c| text(store, c, "name")).collect();
    assert_eq!(names, ["Racine", "Annuaire", "Personne"]);
    assert!(classes.iter().all(|&c| class_name(store, c) == "Class"));
    let situation = child(store, package, "enums");
    assert_eq!(class_name(store, situation), "Enum");
    assert_eq!(text(store, situation, "name"), "SituationFamiliale");
    let literals = children(store, situation, "literals");
    let names: Vec<String> = literals.iter().map(|&l| text(store, l, "name")).collect();
    assert_eq!(names, ["CELIBATAIRE", "MARIE", "PACSE", "DIVORCE", "VEUF"]);
    assert!(
        literals
            .iter()
            .all(|&l| class_name(store, l) == "EnumLiteral")
    );
}

/// Scenarios "Aller-retour des trois exemples" and "Écriture stable".
#[test]
fn round_trip_of_the_three_examples() {
    let _lock = lock();
    for example_file in [
        "annuaire/annuaire.model.json",
        "reseau-meteo/reseau.model.json",
        "model-editor/metamodel.model.json",
    ] {
        let dir = model_app(example_file);
        let original = fs::read_to_string(dir.path().join("model.json")).expect("read");
        let rewritten = dir.path().join("rewritten.json");
        open_cleanly(&dir)
            .write_source(0, &rewritten)
            .unwrap_or_else(|e| panic!("{example_file}: {e}"));
        let first = fs::read_to_string(&rewritten).expect("read");

        // The same objects, classes and values, in the same order: the file read back is the
        // original, key for key. The compilation is deterministic, so the models compiled from
        // the two files are the same too.
        let rewritten_file = model_file(&first);
        assert_eq!(rewritten_file, model_file(&original), "{example_file}");
        Model::compile(&[rewritten_file]).unwrap_or_else(|e| panic!("{example_file}: {e}"));

        // The rewritten file read back, then written a second time: the same bytes.
        fs::write(dir.path().join("model.json"), &first).expect("write");
        let second = dir.path().join("second.json");
        open_cleanly(&dir)
            .write_source(0, &second)
            .unwrap_or_else(|e| panic!("{example_file}: {e}"));
        let second = fs::read_to_string(&second).expect("read");
        assert_eq!(second, first, "{example_file}");
    }
}
