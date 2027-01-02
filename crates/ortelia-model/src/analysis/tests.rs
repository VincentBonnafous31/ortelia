//! Tests of the analysis (specification `model-analysis`) on documents of the metamodel built
//! object by object. The models of `test-data`, read as data, are tested by ortelia-service,
//! and the scenarios of the editor by ortelia-presentation.

use super::*;
use crate::document::Document;
use crate::metamodel::ModelError;
use crate::store::Position;
use crate::test_support::{Meta, directory_model};
use crate::validation::{Feature, validate_with};

/// A child of `parent` in its reference `reference`, of class `class`.
fn child(meta: &mut Meta, parent: ObjectId, reference: (&str, &str), class: &str) -> ObjectId {
    let (reference, class) = (
        meta.n.reference(reference.0, reference.1),
        meta.n.class(class),
    );
    meta.document
        .edit()
        .create_child(parent, reference, Position::End, class)
        .expect("child")
}

/// Sets the attribute `class.name` of `obj`.
fn set(meta: &mut Meta, obj: ObjectId, attr: (&str, &str), value: Value<'_>) {
    let attr = meta.n.attr(attr.0, attr.1);
    meta.document.edit().set(obj, attr, value).expect("set");
}

/// An attribute of `class`, named `name`, of type `type`.
fn attribute(meta: &mut Meta, class: ObjectId, name: &str, r#type: ObjectId) -> ObjectId {
    let attr = meta.attribute(class, None, None, Some(r#type));
    set(meta, attr, ("Feature", "name"), Value::Str(name));
    attr
}

/// A document with a class `Personne` and an enum `Etat` (literal `A`), and the attributes of
/// `Personne` named `names`, of type `Etat`.
fn person(names: &[&str]) -> (Meta, ObjectId, ObjectId, Vec<ObjectId>) {
    let mut meta = Meta::new();
    let state = meta.in_package("enums", "Enum", "Etat");
    meta.literal(state, Some("A"));
    let person = meta.class("Personne");
    let attributes = names
        .iter()
        .map(|name| attribute(&mut meta, person, name, state))
        .collect();
    (meta, person, state, attributes)
}

/// The problems of the compilation of `obj`, by the names of their features.
fn problems_of(meta: &Meta, obj: ObjectId) -> Vec<(Option<String>, ModelError)> {
    let analysis = analyze(meta.store());
    let model = meta.store().model();
    analysis
        .problems
        .get(&obj)
        .into_iter()
        .flatten()
        .map(|problem| {
            let name = problem.feature.map(|feature| match feature {
                Feature::Attribute(attr) => model.attribute(attr).name().to_owned(),
                Feature::Reference(reference) => model.reference(reference).name().to_owned(),
            });
            let ProblemKind::Compile(error) = &problem.kind else {
                panic!("{problem:?}");
            };
            assert_eq!(problem.severity, Severity::Error);
            (name, error.clone())
        })
        .collect()
}

/// The names of the features of `problems`.
fn keys(problems: &[(Option<String>, ModelError)]) -> Vec<Option<&str>> {
    problems.iter().map(|(key, _)| key.as_deref()).collect()
}

/// A document of the metamodel is a model: its root.
#[test]
fn model_recognised_by_its_class() {
    let meta = Meta::new();
    assert_eq!(models_of(meta.store()), [meta.document.root()]);
    let analysis = analyze(meta.store());
    assert!(analysis.model.is_some());
    assert_eq!(analysis.problem_count(), 0);
}

/// Scenario "Annuaire sans modèle": nothing is walked nor compiled.
#[test]
fn directory_without_model() {
    let model = directory_model();
    let root = model.class_id("Racine").expect("Racine");
    let document = Document::new(model, root).expect("document");
    assert!(models_of(document.store()).is_empty());
    assert!(analyze(document.store()).model.is_none());
}

/// Scenario "Classe homonyme d'une application".
#[test]
fn homonym_class_of_an_application() {
    let text = r#"{ "formatVersion": "0.14", "packages": [ { "name": "donnees", "classes": [
        { "name": "Model" } ] } ] }"#;
    let model = Arc::new(Model::compile(&[ModelFile::parse(text).expect("parse")]).expect("model"));
    let root = model.class_id("Model").expect("Model");
    let document = Document::new(model, root).expect("document");
    assert!(models_of(document.store()).is_empty());
}

/// Scenario "Propriété déclarée deux fois": the second attribute, on its name.
#[test]
fn feature_declared_twice() {
    let (meta, _, _, attributes) = person(&["nom", "nom"]);
    assert!(problems_of(&meta, attributes[0]).is_empty());
    let problems = problems_of(&meta, attributes[1]);
    assert_eq!(keys(&problems), [Some("name")]);
    assert!(matches!(problems[0].1, ModelError::DuplicateFeature { .. }));
}

/// Scenarios "Attribut multivalué", "Borne supérieure nulle" and "Valeur par défaut illisible".
#[test]
fn bounds_and_default_value() {
    let (mut meta, _, _, attributes) = person(&["notes", "etat"]);
    let upper = ("Feature", "upperBound");
    set(&mut meta, attributes[0], upper, Value::Int(-1));
    let unique = ("Attribute", "unique");
    set(&mut meta, attributes[0], unique, Value::Bool(true));
    assert!(problems_of(&meta, attributes[0]).is_empty());
    let analysis = analyze(meta.store());
    let model = analysis.model.as_ref().expect("model");
    let person = model.class(model.class_id("Personne").expect("Personne"));
    let notes = model.attribute(person.attribute("notes").expect("notes"));
    assert!(notes.is_many() && notes.is_unique());

    set(&mut meta, attributes[0], upper, Value::Int(0));
    set(
        &mut meta,
        attributes[1],
        ("Attribute", "defaultValue"),
        Value::Str("deux"),
    );
    assert_eq!(
        keys(&problems_of(&meta, attributes[0])),
        [Some("upperBound")]
    );
    assert_eq!(
        keys(&problems_of(&meta, attributes[1])),
        [Some("defaultValue")]
    );
}

/// Scenario "Chemin d'une condition qui ne désigne plus rien": on the condition, nested in a
/// `Not`, and not on the constraint.
#[test]
fn path_of_a_condition() {
    let (mut meta, person, _, _) = person(&["nom"]);
    let constraint = child(&mut meta, person, ("Class", "constraints"), "Constraint");
    set(
        &mut meta,
        constraint,
        ("Constraint", "name"),
        Value::Str("c"),
    );
    let not = child(&mut meta, constraint, ("Constraint", "condition"), "Not");
    let is_set = child(&mut meta, not, ("Not", "condition"), "IsSet");
    set(&mut meta, is_set, ("IsSet", "path"), Value::Str("inconnu"));
    assert!(problems_of(&meta, constraint).is_empty());
    assert_eq!(keys(&problems_of(&meta, is_set)), [Some("path")]);
    // Complete again: no error.
    set(&mut meta, is_set, ("IsSet", "path"), Value::Str("nom"));
    assert_eq!(analyze(meta.store()).problem_count(), 0);
}

/// Scenario "Attribut créé sans nom ni type": left out, without error.
#[test]
fn incomplete_attribute_left_out() {
    let (mut meta, person, _, _) = person(&["nom"]);
    meta.attribute(person, None, None, None);
    let analysis = analyze(meta.store());
    assert_eq!(analysis.problem_count(), 0);
    let model = analysis.model.expect("model");
    let class = model.class(model.class_id("Personne").expect("Personne"));
    let names: Vec<&str> = class.attributes().iter().map(|a| a.name()).collect();
    assert_eq!(names, ["nom"]);
    // An incomplete condition leaves its constraint out.
    let constraint = child(&mut meta, person, ("Class", "constraints"), "Constraint");
    set(
        &mut meta,
        constraint,
        ("Constraint", "name"),
        Value::Str("c"),
    );
    child(&mut meta, constraint, ("Constraint", "condition"), "IsSet");
    let analysis = analyze(meta.store());
    assert_eq!(analysis.problem_count(), 0);
    assert!(analysis.model.expect("model").constraints().is_empty());
}

/// The problems of the compilation come after those of the validation of their object, except
/// those of a feature a problem of the validation is about.
#[test]
fn validation_prevails() {
    let (mut meta, _, _, attributes) = person(&["nom", "nom"]);
    // `bornes` is broken: a problem of the validation on `lowerBound` and `upperBound`.
    set(
        &mut meta,
        attributes[1],
        ("Feature", "lowerBound"),
        Value::Int(5),
    );
    let analysis = analyze(meta.store());
    let problems = validate_with(meta.store(), &analysis.problems);
    let kinds: Vec<&ProblemKind> = problems
        .iter()
        .filter(|problem| problem.object == attributes[1])
        .map(|problem| &problem.kind)
        .collect();
    assert!(
        matches!(
            kinds[..],
            [
                ProblemKind::Constraint { .. },
                ProblemKind::Compile(ModelError::DuplicateFeature { .. })
            ]
        ),
        "{kinds:?}"
    );
    // Two classes of the same name: the identifier in double prevails over the class declared
    // twice, on the same feature.
    let mut meta = Meta::new();
    let first = meta.class("Personne");
    let second = meta.class("Personne");
    let analysis = analyze(meta.store());
    assert_eq!(keys(&problems_of(&meta, second)), [Some("name")]);
    let problems = validate_with(meta.store(), &analysis.problems);
    for class in [first, second] {
        let kinds: Vec<&ProblemKind> = problems
            .iter()
            .filter(|problem| problem.object == class)
            .map(|problem| &problem.kind)
            .collect();
        assert_eq!(kinds, [&ProblemKind::DuplicateIdentifier]);
    }
}

/// A bound beyond the range of an `i32`: reported on its key, the feature kept.
#[test]
fn bound_out_of_range() {
    let (mut meta, _, _, attributes) = person(&["etat", "autre"]);
    set(
        &mut meta,
        attributes[0],
        ("Feature", "upperBound"),
        Value::Int(3_000_000_000),
    );
    set(
        &mut meta,
        attributes[1],
        ("Feature", "lowerBound"),
        Value::Int(3_000_000_000),
    );
    for (attribute, key) in [(attributes[0], "upperBound"), (attributes[1], "lowerBound")] {
        let problems = problems_of(&meta, attribute);
        assert_eq!(keys(&problems), [Some(key)]);
        assert!(matches!(problems[0].1, ModelError::InvalidBounds { .. }));
    }
}

/// An import of the root model of `meta`, of model `model` (none: an import created empty).
fn import(meta: &mut Meta, model: Option<&str>) -> ObjectId {
    let root = meta.document.root();
    let import = child(meta, root, ("Model", "imports"), "Import");
    if let Some(model) = model {
        set(meta, import, ("Import", "model"), Value::Str(model));
    }
    import
}

/// Scenario "Modèle de l'éditeur analysé avec le métamodèle importé", in the model: the
/// built-in model imported is compiled first, recognised as built-in, and the classes of the
/// document keep their objects.
#[test]
fn builtin_model_imported() {
    let mut meta = Meta::new();
    let person = meta.class("Personne");
    import(&mut meta, Some("ortelia:metamodel"));
    // Imported twice: compiled once.
    import(&mut meta, Some("ortelia:metamodel"));
    let analysis = analyze(meta.store());
    assert_eq!(analysis.problem_count(), 0, "{:?}", analysis.problems);
    let model = analysis.model.as_ref().expect("model");
    let model_class = model
        .metamodel_class("Model")
        .expect("Model of the metamodel");
    let models = (model.classes().iter())
        .filter(|class| class.name() == "Model")
        .count();
    assert_eq!(models, 1);
    let class = analysis.class_of_object(person).expect("class of Personne");
    assert_eq!(model.class(class).name(), "Personne");
    assert_ne!(class, model_class);
}

/// The model of the configuration imported alone: the metamodel it imports is compiled with it,
/// once.
#[test]
fn configuration_model_imported() {
    let mut meta = Meta::new();
    let person = meta.class("Personne");
    import(&mut meta, Some("ortelia:app"));
    let check = |meta: &Meta| {
        let analysis = analyze(meta.store());
        assert_eq!(analysis.problem_count(), 0, "{:?}", analysis.problems);
        let model = analysis.model.as_ref().expect("model");
        for name in ["Application", "Model"] {
            let named = model.classes().iter().filter(|c| c.name() == name);
            assert_eq!(named.count(), 1, "{name}");
        }
        let class = analysis.class_of_object(person).expect("class of Personne");
        assert_eq!(model.class(class).name(), "Personne");
    };
    check(&meta);
    import(&mut meta, Some("ortelia:metamodel"));
    check(&meta);
}

/// Scenario "Import d'un modèle intégré inconnu".
#[test]
fn unknown_builtin_model_imported() {
    let mut meta = Meta::new();
    let unknown = import(&mut meta, Some("ortelia:inconnu"));
    assert_eq!(
        problems_of(&meta, unknown),
        [(
            Some("model".to_owned()),
            ModelError::UnknownBuiltin {
                name: "ortelia:inconnu".into()
            }
        )]
    );
}

/// Scenario "Import d'un fichier non suivi": nothing is read, no problem.
#[test]
fn import_of_a_file_not_followed() {
    let mut meta = Meta::new();
    meta.class("Personne");
    let file = import(&mut meta, Some("rh.model.json"));
    let analysis = analyze(meta.store());
    assert_eq!(analysis.problem_count(), 0, "{:?}", analysis.problems);
    assert!(problems_of(&meta, file).is_empty());
}

/// Scenario "Import créé": an import without model is left out, without compilation error;
/// the validation reports the value missing.
#[test]
fn import_without_model_left_out() {
    let mut meta = Meta::new();
    let empty = import(&mut meta, None);
    let analysis = analyze(meta.store());
    assert_eq!(analysis.problem_count(), 0, "{:?}", analysis.problems);
    let file = to_model_file(meta.store(), meta.document.root());
    assert!(file.imports.is_empty());
    let problems = validate_with(meta.store(), &analysis.problems);
    assert!(
        problems.iter().any(|problem| problem.object == empty
            && matches!(problem.kind, ProblemKind::Required { .. })),
        "{problems:?}"
    );
}

/// The elements of the model compiled, with the objects that declare them: the features of the
/// class that declares them, the classes and the enums of a nested package after the others.
#[test]
fn elements_declared_by_their_objects() {
    let (mut meta, person, state, attributes) = person(&["etat", "ancien"]);
    let literal = meta.literal(state, Some("B"));
    let package = meta.package;
    let nested = child(&mut meta, package, ("Package", "packages"), "Package");
    set(&mut meta, nested, ("Package", "name"), Value::Str("q"));
    let worker = child(&mut meta, nested, ("Package", "classes"), "Class");
    set(&mut meta, worker, ("Class", "name"), Value::Str("Employe"));
    meta.set_super(worker, Some(person));
    let own = attribute(&mut meta, worker, "contrat", state);

    let analysis = analyze(meta.store());
    let whole = analysis.whole().expect("no error");
    let (model, elements) = (&whole.model, &whole.elements);
    let class = |name| model.class_id(name).expect("class");
    assert_eq!(
        elements.get(Element::Class(class("Personne"))),
        Some(person)
    );
    assert_eq!(elements.get(Element::Class(class("Employe"))), Some(worker));
    let attr = |owner, name| {
        let id = model.class(class(owner)).attribute(name).expect("attr");
        elements.get(Element::Attribute(id)).expect("an object")
    };
    assert_eq!(attr("Personne", "etat"), attributes[0]);
    assert_eq!(attr("Employe", "ancien"), attributes[1], "inherited");
    assert_eq!(attr("Employe", "contrat"), own);
    let id = model.enum_id("Etat").expect("enum");
    assert_eq!(elements.get(Element::Enum(id)), Some(state));
    assert_eq!(elements.get(Element::Literal(id, 1)), Some(literal));
    assert_eq!(whole.files.len(), 1);

    // The declarations tell two states apart, and only them.
    let files = whole.files.clone();
    set(&mut meta, own, ("Feature", "name"), Value::Str("bail"));
    assert_ne!(analyze(meta.store()).whole().expect("whole").files, files);
    set(&mut meta, own, ("Feature", "name"), Value::Str("contrat"));
    assert_eq!(analyze(meta.store()).whole().expect("whole").files, files);
}

/// An error leaves something out of the model: it is not whole.
#[test]
fn model_with_an_error_not_whole() {
    let (meta, ..) = person(&["nom", "nom"]);
    assert!(analyze(meta.store()).whole().is_none());
}

/// An error of the unit read on a container is on the key at fault of its declaration; without
/// path, the declaration is left out.
#[test]
fn unit_read_on_a_container() {
    let mut meta = Meta::new();
    let text = meta.in_package("dataTypes", "DataType", "Texte");
    let sensor = meta.class("Capteur");
    let value = attribute(&mut meta, sensor, "valeur", text);
    let from = child(&mut meta, value, ("Attribute", "unitFrom"), "UnitFrom");
    let of = meta.n.reference("UnitFrom", "of");
    meta.document
        .edit()
        .set_link(from, of, Some(sensor))
        .expect("link");
    assert!(problems_of(&meta, from).is_empty());
    set(&mut meta, from, ("UnitFrom", "path"), Value::Str("unite"));
    let problems = problems_of(&meta, from);
    assert_eq!(keys(&problems), [Some("path")]);
    assert!(matches!(
        problems[0].1,
        ModelError::UnitFromAttribute { .. }
    ));
}
