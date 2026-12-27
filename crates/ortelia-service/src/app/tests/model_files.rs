//! Tests of the model files read as data of the metamodel (specification `metamodel`,
//! requirement "Fichiers de modèle lus comme des données", and `object-references`): each example
//! model file is opened as the source of target `/model` of an application whose model is the
//! metamodel with the classes of the editor, beside the base types in read-only mode, written as
//! the saving writes a source, and read back.

use std::fs;

use ortelia_model::analysis;
use ortelia_model::metamodel::{Model, ModelFile};
use ortelia_model::store::{LinkRef, Position};
use ortelia_model::validation::{Feature, Problem, ProblemKind, validate};

use super::*;

/// An application whose model is the metamodel with the classes of the editor, whose first
/// source, of target `/model`, is the text `data` (`model.json`), whose second one, in
/// read-only mode, the base types of the editor, and whose third one the models it imports.
fn model_app_with(data: &str) -> TempDir {
    let app = r#"{ "formatVersion": "0.43", "id": "models", "name": "Models", "presentations": {}, "icons": {}, "actions": {}, "labels": { "languages": [{ "code": "en" }] },
        "model": { "file": "editor.model.json", "root": "Workspace" },
        "sources": [
            { "_type_": "File", "id": "model", "format": "json", "file": "model.json", "target": "/model" },
            { "_type_": "File", "id": "base", "format": "json", "file": "base-types.json",
              "target": "/baseTypes/types", "readOnly": true },
            { "_type_": "ModelImports", "id": "imports", "of": "model",
              "target": "/imported/models" } ],
        "window": { "content": { "_type_": "View", "id": "v", "widget": { "_type_": "Empty" } } } }"#;
    folder(&[
        ("app.json", app),
        (
            "editor.model.json",
            &crate::test_apps::design_text("editor.model.json"),
        ),
        (
            "base-types.json",
            &crate::test_apps::design_text("base-types.json"),
        ),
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
    assert_eq!(text(store, root, "formatVersion"), "0.9");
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
        "../crates/ortelia-model/builtin/metamodel.model.json",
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

/// The two implementations of the rule of names agree (design D3): on the three examples read
/// as data, the full name of each object `Class` in the store is the one the compiled model
/// gives to its class.
#[test]
fn full_names_of_the_store_and_of_the_compilation_agree() {
    let _lock = lock();
    for example_file in [
        "annuaire/annuaire.model.json",
        "reseau-meteo/reseau.model.json",
        "../crates/ortelia-model/builtin/metamodel.model.json",
    ] {
        let dir = model_app(example_file);
        let context = open_cleanly(&dir);
        let store = context.document().store();
        let found = analysis::analyze(store);
        let compiled = found.model.as_ref().expect("model");
        let class_class = store.model().class_id("Class").expect("Class");
        let mut count = 0;
        for obj in store.descendants(context.document().root()) {
            if store.class_of(obj) != class_class {
                continue;
            }
            let class = found.class_of_object(obj).expect("compiled class");
            assert_eq!(
                store.full_name(obj),
                Some(compiled.full_name(class)),
                "{example_file}"
            );
            count += 1;
        }
        assert_eq!(count, compiled.classes().len(), "{example_file}");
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
        "../crates/ortelia-model/builtin/metamodel.model.json",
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

/// Scenario "Fichiers des exemples inchangés" (`qualified-names`): the model files of the
/// examples, read as data then written, hold the same keys and values, names included (their
/// layout is not that of Ortelia); the data of the directory, in the form of Ortelia, is
/// written back byte for byte.
#[test]
fn example_files_unchanged() {
    let _lock = lock();
    for example_file in [
        "annuaire/annuaire.model.json",
        "reseau-meteo/reseau.model.json",
        "../crates/ortelia-model/builtin/metamodel.model.json",
    ] {
        let dir = model_app(example_file);
        let rewritten = dir.path().join("rewritten.json");
        open_cleanly(&dir)
            .write_source(0, &rewritten)
            .unwrap_or_else(|e| panic!("{example_file}: {e}"));
        let written = fs::read_to_string(&rewritten).expect("read");
        let json = |text: &str| serde_json::from_str::<serde_json::Value>(text).expect("JSON");
        assert_eq!(
            json(&written),
            json(&example(example_file)),
            "{example_file}"
        );
        // Scenario "Écriture des modèles inchangée" (`metamodel`): no `_type_` for a class or a
        // literal, although `ModelElement` has subclasses, and `name` is their first key.
        if example_file == "annuaire/annuaire.model.json" {
            assert!(!written.contains("_type_"), "{written}");
            let packed: String = written.split_whitespace().collect();
            for (list, count) in [("classes", 1), ("enums", 1), ("literals", 1)] {
                let start = format!(r#""{list}":[{{"name":"#);
                assert_eq!(packed.matches(&start).count(), count, "{list}: {packed}");
            }
            for name in ["Annuaire", "Personne", "MARIE", "VEUF"] {
                assert!(packed.contains(&format!(r#",{{"name":"{name}""#)), "{name}");
            }
        }
    }
    let dir = directory_app(Some(&example("annuaire/personnes.json")));
    let rewritten = dir.path().join("rewritten.json");
    open(&dir).write_source(0, &rewritten).expect("write");
    let written = fs::read_to_string(&rewritten).expect("read");
    assert_eq!(written, example("annuaire/personnes.json"));
}

/// Scenario "Cible qui reçoit un homonyme" (`object-references`): a package `rh` with a class
/// `Personne` added to the model, the reference `personnes` of `Annuaire` is written
/// `annuaire.Personne`, and the file compiles.
#[test]
fn a_target_that_receives_a_homonym() {
    let _lock = lock();
    let dir = model_app("annuaire/annuaire.model.json");
    let mut context = open_cleanly(&dir);
    let store = context.document().store();
    let model = store.model().clone();
    let id = |name: &str| model.class_id(name).expect(name);
    let reference = |class: &str, name: &str| model.class(id(class)).reference(name).expect(name);
    let name = |class: &str| model.class(id(class)).attribute("name").expect("name");
    let root = child(store, context.document().root(), "model");
    {
        let mut edit = context.document_mut().edit();
        let rh = edit
            .create_child(
                root,
                reference("Model", "packages"),
                Position::End,
                id("Package"),
            )
            .expect("package");
        edit.set(rh, name("Package"), Value::Str("rh"))
            .expect("name");
        let personne = edit
            .create_child(
                rh,
                reference("Package", "classes"),
                Position::End,
                id("Class"),
            )
            .expect("class");
        edit.set(personne, name("Class"), Value::Str("Personne"))
            .expect("name");
    }
    // The reference stays linked to its target: no problem.
    assert!(validate(context.document().store()).is_empty());
    let rewritten = dir.path().join("rewritten.json");
    context.write_source(0, &rewritten).expect("write");
    let text = fs::read_to_string(&rewritten).expect("read");
    assert!(text.contains(r#""type": "annuaire.Personne""#), "{text}");
    // The other references keep their simple names.
    assert!(text.contains(r#""type": "Annuaire""#), "{text}");
    Model::compile(&[model_file(&text)]).unwrap_or_else(|e| panic!("{e:?}"));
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
    let dir = model_app("../crates/ortelia-model/builtin/metamodel.model.json");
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

/// Scenarios "Nom complet exact" (`object-references`), "Nom complet exact prioritaire"
/// (`qualified-names`) and "Type de donnée nommé comme un type de base" (`validation`).
#[test]
fn exact_full_name() {
    let _lock = lock();
    let data = example("annuaire/annuaire.model.json").replacen(
        r#""dataTypes": ["#,
        r#""dataTypes": [ { "name": "String", "baseType": "String" },"#,
        1,
    );
    let dir = model_app_with(&data);
    let context = open_cleanly(&dir);
    let nom = attribute_of(&context, "Personne", "nom");
    let store = context.document().store();
    let string = named(
        store,
        child(store, context.document().root(), "baseTypes"),
        "BaseType",
        "String",
    );
    assert_eq!(link(store, nom, "type"), Some(LinkRef::Object(string)));
    assert_eq!(store.full_name(string).as_deref(), Some("String"));
    let data_type = named(store, context.document().root(), "DataType", "String");
    assert_eq!(
        store.full_name(data_type).as_deref(),
        Some("annuaire.String")
    );
}

/// Scenarios "Classe dans un package" and "Contenant sans identifiant" (`qualified-names`).
#[test]
fn full_names_of_the_objects() {
    let _lock = lock();
    let dir = model_app("annuaire/annuaire.model.json");
    let context = open_cleanly(&dir);
    let store = context.document().store();
    let personne = named(store, context.document().root(), "Class", "Personne");
    assert_eq!(
        store.full_name(personne).as_deref(),
        Some("annuaire.Personne")
    );
    let nom = attribute_of(&context, "Personne", "nom");
    assert_eq!(
        store.full_name(nom).as_deref(),
        Some("annuaire.Personne.nom")
    );
    let string = named(store, context.document().root(), "BaseType", "String");
    assert_eq!(store.full_name(string).as_deref(), Some("String"));
}

/// The model of the directory with a second package `rh` that declares a class `Personne`.
fn with_rh_personne() -> String {
    example("annuaire/annuaire.model.json").replacen(
        r#""packages": ["#,
        r#""packages": [ { "name": "rh", "classes": [ { "name": "Personne" } ] },"#,
        1,
    )
}

/// Scenario "Identifiant ambigu".
#[test]
fn ambiguous_identifier() {
    let _lock = lock();
    let dir = model_app_with(&with_rh_personne());
    let context = open(&dir);
    let store = context.document().store();
    let annuaire = named(store, context.document().root(), "Class", "Annuaire");
    let personnes = child(store, annuaire, "references");
    assert_eq!(
        link(store, personnes, "type"),
        Some(LinkRef::Unresolved("Personne"))
    );
    // Two classes of a same name in two packages are no duplicate; the reference is reported
    // as ambiguous, with the full names of the two classes (scenario "Nom ambigu",
    // `validation`).
    let r#type = store
        .model()
        .class(store.class_of(personnes))
        .reference("type")
        .expect("type");
    assert_eq!(
        validate(store),
        [Problem {
            object: personnes,
            feature: Some(Feature::Reference(r#type)),
            severity: ortelia_model::validation::Severity::Error,
            position: 0,
            kind: ProblemKind::AmbiguousReference {
                target: "Class".into(),
                identifier: "Personne".into(),
                candidates: vec!["annuaire.Personne".into(), "rh.Personne".into()],
            }
        }]
    );
    // A qualified name resolves.
    let qualified =
        with_rh_personne().replacen(r#""type": "Personne""#, r#""type": "annuaire.Personne""#, 1);
    let dir = model_app_with(&qualified);
    let context = open_cleanly(&dir);
    let store = context.document().store();
    let root = context.document().root();
    let annuaire = named(store, root, "Class", "Annuaire");
    let personnes = child(store, annuaire, "references");
    let target = store
        .descendants(root)
        .into_iter()
        .find(|&obj| store.full_name(obj).as_deref() == Some("annuaire.Personne"))
        .expect("annuaire.Personne");
    assert_eq!(
        link(store, personnes, "type"),
        Some(LinkRef::Object(target))
    );
}

/// Scenarios "Deux types de donnée de même nom dans un package" and "Littéraux de même nom dans
/// deux énumérés" (`validation`, "Identifiant en double").
#[test]
fn duplicates_by_full_name() {
    let _lock = lock();
    let data = example("annuaire/annuaire.model.json").replacen(
        r#""dataTypes": ["#,
        r#""dataTypes": [ { "name": "Code", "baseType": "String" },
                          { "name": "Code", "baseType": "String" },"#,
        1,
    );
    let dir = model_app_with(&data);
    let context = open(&dir);
    let store = context.document().store();
    let duplicates: Vec<_> = validate(store)
        .into_iter()
        .filter(|p| p.kind == ProblemKind::DuplicateIdentifier)
        .collect();
    assert_eq!(duplicates.len(), 2);
    let codes: Vec<_> = duplicates.iter().map(|p| p.object).collect();
    assert!(
        codes
            .iter()
            .all(|&obj| store.full_name(obj).as_deref() == Some("annuaire.Code"))
    );
    // A literal `AUTRE` in two enums: no problem.
    let literals = example("annuaire/annuaire.model.json").replacen(
        r#""enums": ["#,
        r#""enums": [ { "name": "A", "literals": [ { "name": "AUTRE" } ] },
                      { "name": "B", "literals": [ { "name": "AUTRE" } ] },"#,
        1,
    );
    open_cleanly(&model_app_with(&literals));
}

/// Scenario "Super-classe écrite" (`data-saving`): `"superClass": "Feature"` after the key
/// `name`, and before the key `attributes`.
#[test]
fn super_class_written() {
    let _lock = lock();
    let dir = model_app("../crates/ortelia-model/builtin/metamodel.model.json");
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
