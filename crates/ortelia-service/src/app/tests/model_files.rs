//! Tests of the model files read as data of the metamodel (specification `metamodel`,
//! requirement "Fichiers de modèle lus comme des données", and `object-references`): each example
//! model file is opened as the source of target `/model` of an application whose model is the
//! metamodel with the classes of the editor, beside the base types in read-only mode, written as
//! the saving writes a source, and read back.

use std::fs;

use ortelia_model::analysis;
use ortelia_model::metamodel::{Model, ModelFile};
use ortelia_model::store::LinkRef;
use ortelia_model::validation::{Feature, Problem, ProblemKind, validate};

use super::*;

/// An application whose model is the metamodel with the classes of the editor, whose first
/// source, of target `/model`, is the text `data` (`model.json`), and whose second one, in
/// read-only mode, the base types of the editor.
fn model_app_with(data: &str) -> TempDir {
    let app = r#"{ "formatVersion": "0.23", "id": "models", "name": "Models", "languages": ["en"],
        "model": { "files": ["ortelia:metamodel", "editor.model.json"], "root": "Workspace" },
        "sources": [
            { "_type_": "File", "id": "model", "format": "json", "file": "model.json", "target": "/model" },
            { "_type_": "File", "id": "base", "format": "json", "file": "base-types.json",
              "target": "/baseTypes/types", "readOnly": true } ],
        "window": { "content": { "_type_": "View", "id": "v", "widget": { "_type_": "Empty" } } } }"#;
    folder(&[
        ("app.json", app),
        (
            "editor.model.json",
            &example("model-editor/editor.model.json"),
        ),
        ("base-types.json", &example("model-editor/base-types.json")),
        ("model.json", data),
    ])
}

/// [`model_app_with`] a copy of the model file `model` of `examples/`.
fn model_app(model: &str) -> TempDir {
    model_app_with(&example(model))
}

/// Opens the application of `dir`, and checks that its source was read, that the configuration
/// gave no warning and that the validation finds no problem: every name cited is resolved, and
/// every name follows the pattern `Identifier`.
fn open_cleanly(dir: &TempDir) -> AppContext {
    let context = open(dir);
    assert!(context.warnings().is_empty(), "{:?}", context.warnings());
    if let SourceStatus::Failed(error) = &context.sources()[0].status {
        panic!("{error}");
    }
    let problems = validate(context.document().store());
    assert!(problems.is_empty(), "{problems:?}");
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
    let root = child(store, context.document().root(), "model");
    assert_eq!(class_name(store, root), "Model");
    assert_eq!(text(store, root, "formatVersion"), "0.7");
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
    // The reference `personnes` of `Annuaire` designates the class `Personne`.
    let personnes = child(store, classes[1], "references");
    assert_eq!(
        link(store, personnes, "type"),
        Some(LinkRef::Object(classes[2]))
    );
}

/// The conversion of the analysis keeps to the format: each of the three examples, read as
/// data then converted, gives the model file read directly; and none has an error of
/// compilation (scenarios "Modèles des exemples sans erreur de compilation" and "Métamodèle
/// édité comme des données"). The model of the editor is the only model recognised.
#[test]
fn examples_converted_back_to_model_files() {
    let _lock = lock();
    for example_file in [
        "annuaire/annuaire.model.json",
        "reseau-meteo/reseau.model.json",
        "model-editor/metamodel.model.json",
    ] {
        let dir = model_app(example_file);
        let context = open_cleanly(&dir);
        let store = context.document().store();
        let model = child(store, context.document().root(), "model");
        assert_eq!(analysis::models_of(store), [model], "{example_file}");
        assert_eq!(
            analysis::to_model_file(store, model),
            model_file(&example(example_file)),
            "{example_file}"
        );
        let found = analysis::analyze(store);
        assert!(found.model.is_some(), "{example_file}");
        assert_eq!(
            found.problem_count(),
            0,
            "{example_file}: {:?}",
            found.problems
        );
    }
}

/// Scenario "Annuaire sans modèle": no model of Ortelia in its document.
#[test]
fn directory_holds_no_model() {
    let _lock = lock();
    let context = open(&directory_app(Some(&example("annuaire/personnes.json"))));
    let store = context.document().store();
    assert!(analysis::models_of(store).is_empty());
    assert!(analysis::analyze(store).model.is_none());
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
        Model::compile(&[rewritten_file]).unwrap_or_else(|e| panic!("{example_file}: {e:?}"));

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

/// The single link of the reference `reference` of `obj`.
fn link<'s>(store: &'s Store, obj: ObjectId, reference: &str) -> Option<LinkRef<'s>> {
    let class = store.model().class(store.class_of(obj));
    store.link(obj, class.reference(reference).expect(reference))
}

/// The object of class `class` named `name` in the subtree of `obj`.
fn named(store: &Store, obj: ObjectId, class: &str, name: &str) -> ObjectId {
    store
        .descendants(obj)
        .into_iter()
        .find(|&o| class_name(store, o) == class && store.identifier_of(o) == Some(name))
        .unwrap_or_else(|| panic!("no {class} {name}"))
}

/// The attribute `name` of the class `class` of the model of `context`.
fn attribute_of(context: &AppContext, class: &str, name: &str) -> ObjectId {
    let store = context.document().store();
    let class = named(store, context.document().root(), "Class", class);
    *children(store, class, "attributes")
        .iter()
        .find(|&&a| text(store, a, "name") == name)
        .unwrap_or_else(|| panic!("no attribute {name}"))
}

/// Scenario "Super-classe d'une classe", on the metamodel read as data.
#[test]
fn super_class_of_a_class() {
    let _lock = lock();
    let dir = model_app("model-editor/metamodel.model.json");
    let context = open_cleanly(&dir);
    let store = context.document().store();
    let root = context.document().root();
    let attribute = named(store, root, "Class", "Attribute");
    let feature = named(store, root, "Class", "Feature");
    assert_eq!(
        link(store, attribute, "superClass"),
        Some(LinkRef::Object(feature))
    );
    assert_eq!(
        class_name(store, store.container(feature).expect("container").0),
        "Package"
    );
}

/// Scenario "Sous-arbre sans les objets désignés".
#[test]
fn subtree_without_the_designated_objects() {
    let _lock = lock();
    let dir = model_app("annuaire/annuaire.model.json");
    let context = open_cleanly(&dir);
    let store = context.document().store();
    let annuaire = named(store, context.document().root(), "Class", "Annuaire");
    let classes: Vec<&str> = store
        .descendants(annuaire)
        .into_iter()
        .map(|o| class_name(store, o))
        .collect();
    assert_eq!(classes, ["Class", "Reference"]);
}

/// Scenarios "Cible dans une autre source", "Cible d'une sous-classe" and "Ouverture sans
/// modification".
#[test]
fn targets_in_another_source_and_of_a_subclass() {
    let _lock = lock();
    let dir = model_app("annuaire/annuaire.model.json");
    let context = open_cleanly(&dir);
    let store = context.document().store();
    let root = context.document().root();
    let string = named(store, child(store, root, "baseTypes"), "BaseType", "String");
    let nom = attribute_of(&context, "Personne", "nom");
    assert_eq!(link(store, nom, "type"), Some(LinkRef::Object(string)));
    let notes = attribute_of(&context, "Personne", "notes");
    let texte_long = named(store, root, "DataType", "TexteLong");
    assert_eq!(
        link(store, notes, "type"),
        Some(LinkRef::Object(texte_long))
    );
    assert!(context.modified_sources().is_empty());
}

/// Scenario "Identifiant introuvable".
#[test]
fn identifier_not_found() {
    let _lock = lock();
    let data = example("annuaire/annuaire.model.json").replacen(
        r#""type": "Personne""#,
        r#""type": "Personnes""#,
        1,
    );
    let dir = model_app_with(&data);
    let context = open(&dir);
    let store = context.document().store();
    let annuaire = named(store, context.document().root(), "Class", "Annuaire");
    let personnes = child(store, annuaire, "references");
    assert_eq!(
        link(store, personnes, "type"),
        Some(LinkRef::Unresolved("Personnes"))
    );
    // The validation reports it, on the reference and its feature `type`, citing the
    // identifier and the target class.
    let problems = validate(store);
    let r#type = store
        .model()
        .class(store.class_of(personnes))
        .reference("type");
    assert_eq!(
        problems,
        [Problem {
            object: personnes,
            feature: Some(Feature::Reference(r#type.expect("type"))),
            severity: ortelia_model::validation::Severity::Error,
            position: 0,
            kind: ProblemKind::Unresolved {
                target: "Class".into(),
                identifier: "Personnes".into()
            }
        }]
    );
}

/// Scenario "Identifiant ambigu".
#[test]
fn ambiguous_identifier() {
    let _lock = lock();
    let data = example("annuaire/annuaire.model.json").replacen(
        r#""dataTypes": ["#,
        r#""dataTypes": [ { "name": "String", "baseType": "String" },"#,
        1,
    );
    let dir = model_app_with(&data);
    let context = open(&dir);
    let nom = attribute_of(&context, "Personne", "nom");
    let store = context.document().store();
    assert_eq!(
        link(store, nom, "type"),
        Some(LinkRef::Unresolved("String"))
    );
    // The two types named `String` carry the same identifier.
    let duplicates = validate(store)
        .iter()
        .filter(|p| p.kind == ProblemKind::DuplicateIdentifier)
        .count();
    assert_eq!(duplicates, 2);
}

/// Scenario "Super-classe écrite" (`data-saving`): `"superClass": "Feature"` after the key
/// `name`, and before the key `attributes`.
#[test]
fn super_class_written() {
    let _lock = lock();
    let dir = model_app("model-editor/metamodel.model.json");
    let rewritten = dir.path().join("rewritten.json");
    open_cleanly(&dir)
        .write_source(0, &rewritten)
        .expect("write");
    let text = fs::read_to_string(&rewritten).expect("read");
    let start = text.find(r#""name": "Attribute""#).expect("Attribute");
    let class = &text[start..];
    let super_class = class
        .find(r#""superClass": "Feature""#)
        .expect("superClass");
    let attributes = class.find(r#""attributes""#).expect("attributes");
    assert!(super_class < attributes, "{}", &class[..attributes + 20]);
}
