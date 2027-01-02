//! Tests of the validation (specification `validation`, at the level of the store).

use std::sync::Arc;

use super::*;
use crate::builder::{Builder, DataPath};
use crate::document::{Document, Edit, Target};
use crate::fragment::Shape;
use crate::metamodel::{Model, ModelFile};
use crate::store::Position;
use crate::test_support::{Meta, Names, directory_model, station_document, texts};
use crate::value::Values;

/// A model with facets, identifiers and references: a `Root` contains `types` (abstract `Type`,
/// of identifier `name`, with the subclasses `DataType` and `BaseType`), `items` (identifier
/// `code`, a required `type`, a list of types it `uses`, a `note` and a `code`… of data types
/// with facets) and `enums` (whose literals have a `name` that no reference designates).
fn test_model() -> Arc<Model> {
    let text = r#"{ "formatVersion": "0.14", "packages": [ { "name": "p",
        "dataTypes": [
            { "name": "Note", "baseType": "Int", "min": 0, "max": 20 },
            { "name": "Mesure", "baseType": "Float", "min": -1.5 },
            { "name": "Code", "baseType": "String", "minLength": 2, "maxLength": 4 },
            { "name": "CodeCourt", "baseType": "String", "minLength": 2, "maxLength": 3 },
            { "name": "Identifier", "baseType": "String", "pattern": "^[A-Za-z_][A-Za-z0-9_]*$" } ],
        "classes": [
            { "name": "Root", "references": [
                { "name": "types", "type": "Type", "upperBound": -1 },
                { "name": "items", "type": "Item", "upperBound": -1 },
                { "name": "enums", "type": "Enum", "upperBound": -1 } ] },
            { "name": "Type", "abstract": true, "attributes": [
                { "name": "name", "type": "Identifier", "lowerBound": 1, "identifier": true } ] },
            { "name": "DataType", "superClass": "Type" },
            { "name": "BaseType", "superClass": "Type" },
            { "name": "Item", "attributes": [
                { "name": "code", "type": "Code", "identifier": true },
                { "name": "court", "type": "CodeCourt" },
                { "name": "note", "type": "Note" },
                { "name": "mesure", "type": "Mesure" } ],
              "references": [
                { "name": "type", "type": "Type", "lowerBound": 1, "containment": false },
                { "name": "uses", "type": "Type", "upperBound": -1, "containment": false },
                { "name": "parts", "type": "Part", "lowerBound": 2, "upperBound": -1 } ] },
            { "name": "Part" },
            { "name": "Enum", "attributes": [
                { "name": "name", "type": "String", "lowerBound": 1 } ],
              "references": [ { "name": "literals", "type": "Literal", "upperBound": -1 } ] },
            { "name": "Literal", "attributes": [
                { "name": "name", "type": "String", "identifier": true } ] } ] } ] }"#;
    Arc::new(Model::compile(&[ModelFile::parse(text).expect("parse")]).expect("compile"))
}

/// One item of [`document`]: its code, the identifier of its `type` (none if empty), the
/// identifiers it uses, and its number of parts.
struct Item<'a> {
    code: &'a str,
    r#type: Option<&'a str>,
    uses: &'a [&'a str],
    parts: usize,
}

/// A document of [`test_model`], read as one fragment for the root then resolved, as an
/// application opens: the types (class and name) and the items.
fn document(types: &[(&str, &str)], items: &[Item<'_>]) -> (Document, Names) {
    let model = test_model();
    let n = Names::new(&model);
    let mut document = Document::new(model.clone(), n.class("Root")).expect("document");
    let mut builder = Builder::new(
        model.clone(),
        Shape::root(n.class("Root")),
        DataPath::default(),
    );
    assert!(builder.begin_head(n.class("Root")));
    builder.begin_reference(n.reference("Root", "types"));
    for (class, name) in types {
        assert!(builder.begin_object(n.class(class)));
        builder.set_text(n.attr("Type", "name"), name);
        builder.end_object();
    }
    builder.end_reference();
    builder.begin_reference(n.reference("Root", "items"));
    for item in items {
        assert!(builder.begin_object(n.class("Item")));
        builder.set_text(n.attr("Item", "code"), item.code);
        if let Some(r#type) = item.r#type {
            builder.add_link(n.reference("Item", "type"), r#type);
        }
        for used in item.uses {
            builder.add_link(n.reference("Item", "uses"), used);
        }
        builder.begin_reference(n.reference("Item", "parts"));
        for _ in 0..item.parts {
            assert!(builder.begin_object(n.class("Part")));
            builder.end_object();
        }
        builder.end_reference();
        builder.end_object();
    }
    builder.end_reference();
    builder.end_object();
    let fragment = builder.finish().expect("no load error").fragment;
    document
        .edit()
        .replace(Target::Root, fragment)
        .expect("replace");
    document.resolve_links();
    (document, n)
}

/// An item that breaks no rule.
fn valid(code: &str) -> Item<'_> {
    Item {
        code,
        r#type: Some("Int"),
        uses: &[],
        parts: 2,
    }
}

fn items_of(document: &Document, n: &Names) -> Vec<ObjectId> {
    let store = document.store();
    store
        .children(document.root(), n.reference("Root", "items"))
        .to_vec()
}

fn edit_item(
    document: &mut Document,
    n: &Names,
    index: usize,
    change: impl FnOnce(&mut Edit<'_>, ObjectId),
) {
    let item = items_of(document, n)[index];
    let mut edit = document.edit();
    change(&mut edit, item);
}

/// The genre, object and feature of each problem, to compare them.
fn summary(problems: &[Problem]) -> Vec<(ObjectId, Feature, ProblemKind)> {
    problems
        .iter()
        .map(|p| {
            (
                p.object,
                p.feature.expect("a rule on a feature"),
                p.kind.clone(),
            )
        })
        .collect()
}

/// A valid document gives no problem.
#[test]
fn valid_document() {
    let (document, _) = document(&[("BaseType", "Int")], &[valid("AB"), valid("CD")]);
    assert_eq!(validate(document.store()), []);
}

/// A directory with `count` persons named `P0`, `P1`…, the persons of `unnamed` without name.
fn directory(count: usize, unnamed: &[usize]) -> (Document, Names, Vec<ObjectId>) {
    let model = directory_model();
    let n = Names::new(&model);
    let mut document = Document::new(model, n.class("Racine")).expect("document");
    let root = document.root();
    let mut persons = Vec::new();
    {
        let mut edit = document.edit();
        let annuaire = edit
            .create_child(
                root,
                n.reference("Racine", "annuaire"),
                Position::End,
                n.class("Annuaire"),
            )
            .expect("annuaire");
        for i in 0..count {
            let person = edit
                .create_child(
                    annuaire,
                    n.reference("Annuaire", "personnes"),
                    Position::End,
                    n.class("Personne"),
                )
                .expect("person");
            if !unnamed.contains(&i) {
                let name = format!("P{i}");
                edit.set(person, n.attr("Personne", "nom"), Value::Str(&name))
                    .expect("nom");
            }
            persons.push(person);
        }
    }
    (document, n, persons)
}

/// Scenario "Personne sans nom".
#[test]
fn person_without_name() {
    let (document, n, persons) = directory(10, &[1]);
    let problems = validate(document.store());
    assert_eq!(problems.len(), 1);
    assert_eq!(problems[0].severity, Severity::Error);
    assert_eq!(
        summary(&problems),
        [(
            persons[1],
            Feature::Attribute(n.attr("Personne", "nom")),
            ProblemKind::Required { lower_bound: 1 }
        )]
    );
    assert!(!problems[0].is_global());
}

/// Scenario "Ordre du document": the problem of the first person comes before that of the
/// third, whatever the order of the changes.
#[test]
fn document_order() {
    let (mut document, n, persons) = directory(5, &[]);
    let nom = n.attr("Personne", "nom");
    for index in [2, 0] {
        document
            .edit()
            .set(persons[index], nom, Value::Unset)
            .expect("unset");
    }
    let objects: Vec<ObjectId> = validate(document.store())
        .iter()
        .map(|p| p.object)
        .collect();
    assert_eq!(objects, [persons[0], persons[2]]);
}

/// Scenario "Référence obligatoire vide", containment or not, and a list below its lower
/// bound: the unresolved element counts as one.
#[test]
fn required_references() {
    let (document, n) = document(
        &[("BaseType", "Int")],
        &[
            Item {
                code: "AB",
                r#type: None,
                uses: &[],
                parts: 1,
            },
            Item {
                code: "CD",
                r#type: Some("Inconnu"),
                uses: &[],
                parts: 2,
            },
        ],
    );
    let items = items_of(&document, &n);
    let problems = validate(document.store());
    let parts = n.reference("Item", "parts");
    assert_eq!(
        summary(&problems),
        [
            (
                items[0],
                Feature::Reference(n.reference("Item", "type")),
                ProblemKind::Required { lower_bound: 1 }
            ),
            (
                items[0],
                Feature::Reference(parts),
                ProblemKind::Required { lower_bound: 2 }
            ),
            (
                items[1],
                Feature::Reference(n.reference("Item", "type")),
                ProblemKind::Unresolved {
                    target: "Type".into(),
                    identifier: "Inconnu".into()
                }
            ),
        ]
    );
}

/// Scenario "Bornes et longueurs", "Facettes héritées" and "Valeur absente".
#[test]
fn facets() {
    let (mut document, n) = document(&[("BaseType", "Int")], &[valid("AB")]);
    let (note, code, court, mesure) = (
        n.attr("Item", "note"),
        n.attr("Item", "code"),
        n.attr("Item", "court"),
        n.attr("Item", "mesure"),
    );
    // Nothing set: the absent values are not checked.
    assert_eq!(validate(document.store()), []);
    edit_item(&mut document, &n, 0, |edit, item| {
        edit.set(item, note, Value::Int(21)).expect("note");
        edit.set(item, code, Value::Str("A")).expect("code");
        edit.set(item, court, Value::Str("A")).expect("court");
        edit.set(item, mesure, Value::Float(-2.0)).expect("mesure");
    });
    let item = items_of(&document, &n)[0];
    let problems = validate(document.store());
    assert_eq!(
        summary(&problems),
        [
            (
                item,
                Feature::Attribute(code),
                ProblemKind::MinLength { min: 2 }
            ),
            // Inherited from `Code`.
            (
                item,
                Feature::Attribute(court),
                ProblemKind::MinLength { min: 2 }
            ),
            (
                item,
                Feature::Attribute(note),
                ProblemKind::Max { max: 20.0 }
            ),
            (
                item,
                Feature::Attribute(mesure),
                ProblemKind::Min { min: -1.5 }
            ),
        ]
    );
    // Lengths in characters: `ÉÉÉÉ` has four, not eight bytes.
    edit_item(&mut document, &n, 0, |edit, item| {
        edit.set(item, note, Value::Int(20)).expect("note");
        edit.set(item, code, Value::Str("ÉÉÉÉ")).expect("code");
        edit.set(item, court, Value::Str("ABCD")).expect("court");
        edit.set(item, mesure, Value::Unset).expect("mesure");
    });
    assert_eq!(
        summary(&validate(document.store())),
        [(
            item,
            Feature::Attribute(court),
            ProblemKind::MaxLength { max: 3 }
        )]
    );
}

/// A name that does not match the pattern `Identifier`.
#[test]
fn pattern() {
    let (document, n) = document(&[("BaseType", "2Int")], &[]);
    let r#type = document
        .store()
        .children(document.root(), n.reference("Root", "types"))[0];
    let problems = validate(document.store());
    assert_eq!(
        summary(&problems),
        [(
            r#type,
            Feature::Attribute(n.attr("Type", "name")),
            ProblemKind::Pattern {
                pattern: "^[A-Za-z_][A-Za-z0-9_]*$".into()
            }
        )]
    );
    assert!(problems[0].to_string().contains("^[A-Za-z_]"));
}

/// Two types of the same full name (`String`, without identified container): both carry the
/// identifier, each gets one problem; the reference that names it stays unresolved, ambiguous.
#[test]
fn duplicate_identifier() {
    let (document, n) = document(
        &[
            ("BaseType", "String"),
            ("DataType", "String"),
            ("BaseType", "Int"),
        ],
        &[Item {
            code: "AB",
            r#type: Some("String"),
            uses: &[],
            parts: 2,
        }],
    );
    let store = document.store();
    let types = store.children(document.root(), n.reference("Root", "types"));
    let name = Feature::Attribute(n.attr("Type", "name"));
    let problems = validate(store);
    let summary = summary(&problems);
    assert_eq!(
        summary[..2],
        [
            (types[0], name, ProblemKind::DuplicateIdentifier),
            (types[1], name, ProblemKind::DuplicateIdentifier),
        ]
    );
    assert!(matches!(
        &summary[2].2,
        ProblemKind::AmbiguousReference { candidates, .. } if candidates == &["String", "String"]
    ));
    assert_eq!(summary.len(), 3);
    assert!(problems[0].is_global());
}

/// Scenario "Identifiant qui contient le séparateur" (`qualified-names`): a type that a
/// reference may designate is named `J.Dupont`; an item, whose class no reference designates,
/// may carry a dot.
#[test]
fn identifier_with_the_separator() {
    let (document, n) = document(
        &[("DataType", "J.Dupont"), ("BaseType", "Int")],
        &[Item {
            code: "A.B",
            r#type: Some("Int"),
            uses: &[],
            parts: 2,
        }],
    );
    let store = document.store();
    let types = store.children(document.root(), n.reference("Root", "types"));
    let name = Feature::Attribute(n.attr("Type", "name"));
    let separator = |problems: &[Problem]| -> Vec<(ObjectId, Feature, bool)> {
        problems
            .iter()
            .filter(|p| p.kind == ProblemKind::IdentifierSeparator)
            .map(|p| (p.object, p.feature.expect("feature"), p.is_global()))
            .collect()
    };
    assert_eq!(separator(&validate(store)), [(types[0], name, false)]);
    // The same for the working copy of the form.
    assert_eq!(
        separator(&validate_object(store, types[0], &Edits::default())),
        [(types[0], name, false)]
    );
}

/// Scenario "Littéraux de même nom dans deux énumérés": no reference designates a literal.
#[test]
fn literals_of_the_same_name() {
    let (mut document, n) = document(&[], &[]);
    let root = document.root();
    let mut edit = document.edit();
    for name in ["Situation", "Statut"] {
        let r#enum = edit
            .create_child(
                root,
                n.reference("Root", "enums"),
                Position::End,
                n.class("Enum"),
            )
            .expect("enum");
        edit.set(r#enum, n.attr("Enum", "name"), Value::Str(name))
            .expect("name");
        let literal = edit
            .create_child(
                r#enum,
                n.reference("Enum", "literals"),
                Position::End,
                n.class("Literal"),
            )
            .expect("literal");
        edit.set(literal, n.attr("Literal", "name"), Value::Str("AUTRE"))
            .expect("name");
    }
    drop(edit);
    assert_eq!(validate(document.store()), []);
}

/// Scenario "Identifiant introuvable": the position in a list, and the message, which cites the
/// identifier and the target class while the log does not.
#[test]
fn unresolved_reference() {
    let (document, n) = document(
        &[("BaseType", "Int")],
        &[Item {
            code: "AB",
            r#type: Some("Int"),
            uses: &["Int", "Personnes"],
            parts: 2,
        }],
    );
    let item = items_of(&document, &n)[0];
    let problems = validate(document.store());
    assert_eq!(problems.len(), 1);
    let problem = &problems[0];
    assert_eq!(
        (problem.object, problem.feature, problem.position),
        (
            item,
            Some(Feature::Reference(n.reference("Item", "uses"))),
            1
        )
    );
    let message = problem.user_message();
    assert_eq!(message.id, "validation-unresolved");
    assert_eq!(
        message.arg("identifier"),
        Some(&crate::message::MessageArg::Text("Personnes".into()))
    );
    assert_eq!(
        message.arg("target"),
        Some(&crate::message::MessageArg::Text("Type".into()))
    );
    let log = problem.to_string();
    assert!(!log.contains("Personnes") && log.contains("Type"), "{log}");
}

/// Scenario "Nom vidé sans appliquer" at the level of the store: the working copy is validated,
/// the document not; and the other way round for a name corrected but not applied.
#[test]
fn working_copy() {
    let (document, n, persons) = directory(3, &[2]);
    let nom = n.attr("Personne", "nom");
    let store = document.store();
    let emptied = [(nom, OwnedValue::Unset)];
    let edits = Edits {
        values: &emptied,
        links: &[],
    };
    assert_eq!(
        summary(&validate_object(store, persons[0], &edits)),
        [(
            persons[0],
            Feature::Attribute(nom),
            ProblemKind::Required { lower_bound: 1 }
        )]
    );
    assert_eq!(validate_object(store, persons[0], &Edits::default()), []);
    let named = [(nom, OwnedValue::Str("Durand".into()))];
    let edits = Edits {
        values: &named,
        links: &[],
    };
    assert_eq!(validate_object(store, persons[2], &edits), []);
    assert_eq!(validate(store).len(), 1);
}

/// The working copy of the links: a target chosen fills a required reference, an emptied one
/// leaves it empty; the global problems are not given by `validate_object`.
#[test]
fn working_copy_of_the_links() {
    let (document, n) = document(
        &[("BaseType", "Int"), ("BaseType", "2X")],
        &[Item {
            code: "AB",
            r#type: None,
            uses: &["Inconnu"],
            parts: 2,
        }],
    );
    let store = document.store();
    let item = items_of(&document, &n)[0];
    let r#type = n.reference("Item", "type");
    let int = store.children(document.root(), n.reference("Root", "types"))[0];
    let required = (
        item,
        Feature::Reference(r#type),
        ProblemKind::Required { lower_bound: 1 },
    );
    assert_eq!(
        summary(&validate_object(store, item, &Edits::default())),
        std::slice::from_ref(&required)
    );
    let chosen = [(r#type, Some(int))];
    let edits = Edits {
        values: &[],
        links: &chosen,
    };
    assert_eq!(validate_object(store, item, &edits), []);
    let emptied = [(r#type, None)];
    let edits = Edits {
        values: &[],
        links: &emptied,
    };
    assert_eq!(summary(&validate_object(store, item, &edits)), [required]);
}

// ---------------------------------------------------------------------------------------------
// Constraints

/// The problems of constraints of the document: object, name, features and severity.
fn constraints_of(problems: &[Problem]) -> Vec<(ObjectId, &str, Vec<Feature>, Severity)> {
    problems
        .iter()
        .filter_map(|p| match &p.kind {
            ProblemKind::Constraint { name, .. } => {
                assert_eq!(
                    p.feature, None,
                    "the features of a constraint are in its kind"
                );
                Some((p.object, name.as_str(), p.features().to_vec(), p.severity))
            }
            _ => None,
        })
        .collect()
}

impl Meta {
    fn validate(&self) -> Vec<Problem> {
        validate(self.store())
    }

    fn feature(&self, class: &str, name: &str) -> Feature {
        let feature = self.n.model.class(self.n.class(class)).feature(name);
        feature.expect(name)
    }
}

/// Scenarios "Contrainte d'une classe abstraite", "Borne inférieure trop grande" and
/// "Contrainte respectée".
#[test]
fn constraint_of_an_abstract_class() {
    let mut meta = Meta::new();
    let class = meta.class("Annuaire");
    let attribute = meta.attribute(class, Some(3), Some(2), None);
    let reference = meta.reference(class, Some(3), Some(2), Some(class));
    let respected = meta.reference(class, Some(0), Some(-1), Some(class));
    let bounds_features = vec![
        meta.feature("Feature", "lowerBound"),
        meta.feature("Feature", "upperBound"),
    ];
    let problems = meta.validate();
    let bounds: Vec<_> = constraints_of(&problems)
        .into_iter()
        .filter(|p| p.1 == "bornes")
        .collect();
    assert_eq!(
        bounds,
        [
            (
                attribute,
                "bornes",
                bounds_features.clone(),
                Severity::Error
            ),
            (
                reference,
                "bornes",
                bounds_features.clone(),
                Severity::Error
            ),
        ]
    );
    assert!(bounds.iter().all(|p| p.0 != respected));
    let problem = problems
        .iter()
        .find(|p| p.object == reference && matches!(p.kind, ProblemKind::Constraint { .. }))
        .expect("bornes");
    assert_eq!(
        problem.kind,
        ProblemKind::Constraint {
            name: "bornes".into(),
            message: Some("contrainte-bornes".into()),
            global: false,
            features: bounds_features.into(),
        }
    );
    // Scenario "Contrainte sur deux propriétés": one problem, on both features.
    assert!(problem.is_about(meta.feature("Feature", "upperBound")));
    assert!(!problem.is_global());
}

/// Scenarios "Bornes absentes", "Borne inférieure au-delà de la borne supérieure par défaut" and
/// "Borne supérieure illimitée".
#[test]
fn bounds_of_the_metamodel() {
    let mut meta = Meta::new();
    let class = meta.class("Annuaire");
    let absent = meta.attribute(class, None, None, None);
    let beyond_default = meta.attribute(class, Some(2), None, None);
    let unlimited = meta.attribute(class, Some(5), Some(-1), None);
    let at_default = meta.attribute(class, Some(1), None, None);
    let failing: Vec<ObjectId> = constraints_of(&meta.validate())
        .into_iter()
        .filter(|p| p.1.starts_with("borne"))
        .map(|p| p.0)
        .collect();
    assert_eq!(failing, [beyond_default]);
    for obj in [absent, unlimited, at_default] {
        assert!(!failing.contains(&obj));
    }
}

/// Scenario "Contrainte sans propriété": a constraint `WARNING` whose condition reads no
/// property of the object (an `InstanceOf` without a path).
#[test]
fn constraint_without_feature() {
    let text = r#"{ "formatVersion": "0.14", "packages": [ { "name": "p", "classes": [
        { "name": "Racine", "references": [
            { "name": "personnes", "type": "Personne", "upperBound": -1 } ] },
        { "name": "Personne",
          "attributes": [ { "name": "nom", "type": "String" }, { "name": "prenom", "type": "String" } ],
          "constraints": [ { "name": "prenomConseille", "severity": "WARNING",
            "condition": { "_type_": "Not",
                           "condition": { "_type_": "InstanceOf", "class": "Personne" } } } ] } ] } ] }"#;
    let model =
        Arc::new(Model::compile(&[ModelFile::parse(text).expect("parse")]).expect("compile"));
    let n = Names::new(&model);
    let mut document = Document::new(model.clone(), n.class("Racine")).expect("document");
    let root = document.root();
    let mut edit = document.edit();
    let dupont = edit
        .create_child(
            root,
            n.reference("Racine", "personnes"),
            Position::End,
            n.class("Personne"),
        )
        .expect("Dupont");
    edit.set(dupont, n.attr("Personne", "nom"), Value::Str("Dupont"))
        .expect("nom");
    drop(edit);
    let problems = validate(document.store());
    assert_eq!(
        constraints_of(&problems),
        [(dupont, "prenomConseille", vec![], Severity::Warning)]
    );
    assert_eq!(
        problems[0].kind,
        ProblemKind::Constraint {
            name: "prenomConseille".into(),
            message: None,
            global: false,
            features: Vec::new().into(),
        }
    );
    assert_eq!(problems[0].user_message().id, "validation-constraint");
}

/// Scenario "Règle intégrée avant une contrainte".
#[test]
fn built_in_rule_before_a_constraint() {
    let mut meta = Meta::new();
    let class = meta.class("2A");
    meta.set_super(class, Some(class));
    let problems: Vec<(Vec<Feature>, bool)> = meta
        .validate()
        .iter()
        .filter(|p| p.object == class)
        .map(|p| {
            let constraint = matches!(p.kind, ProblemKind::Constraint { .. });
            (p.features().to_vec(), constraint)
        })
        .collect();
    assert_eq!(
        problems,
        [
            (vec![meta.feature("Class", "name")], false),
            (vec![meta.feature("Class", "superClass")], true),
        ]
    );
}

/// Scenarios "Classe super-classe d'elle-même" and "Cycle indirect".
#[test]
fn inheritance_cycles() {
    let mut meta = Meta::new();
    let (a, b, c) = (meta.class("A"), meta.class("B"), meta.class("C"));
    meta.set_super(a, Some(b));
    meta.set_super(b, Some(a));
    meta.set_super(c, Some(a));
    let itself = meta.class("D");
    meta.set_super(itself, Some(itself));
    let super_class = vec![meta.feature("Class", "superClass")];
    assert_eq!(
        constraints_of(&meta.validate()),
        [
            (a, "cycleHeritage", super_class.clone(), Severity::Error),
            (b, "cycleHeritage", super_class.clone(), Severity::Error),
            (itself, "cycleHeritage", super_class, Severity::Error),
        ]
    );
}

/// Scenario "Packages voisins de même nom".
#[test]
fn neighbour_packages_of_the_same_name() {
    let mut meta = Meta::new();
    let packages = meta.n.reference("Package", "packages");
    let (package_class, name) = (meta.n.class("Package"), meta.n.attr("Package", "name"));
    let parent = meta.package;
    let mut edit = meta.document.edit();
    let mut sub = |text: &str| {
        let obj = edit
            .create_child(parent, packages, Position::End, package_class)
            .expect("package");
        edit.set(obj, name, Value::Str(text)).expect("name");
        obj
    };
    let (first, second, other) = (sub("x"), sub("x"), sub("y"));
    drop(edit);
    let problems = meta.validate();
    let found = constraints_of(&problems);
    let package_name = vec![meta.feature("Package", "name")];
    assert_eq!(
        found,
        [
            (
                first,
                "packageUnique",
                package_name.clone(),
                Severity::Error
            ),
            (second, "packageUnique", package_name, Severity::Error),
        ]
    );
    assert!(found.iter().all(|p| p.0 != other));
    let unique = problems
        .iter()
        .find(|p| p.object == first)
        .expect("packageUnique");
    assert!(unique.is_global(), "a Unique reads the neighbours");
}

/// Scenario "Identifiant facultatif".
#[test]
fn optional_identifier() {
    let mut meta = Meta::new();
    let class = meta.class("Personne");
    let optional = meta.attribute(class, None, None, None);
    let required = meta.attribute(class, Some(1), None, None);
    let identifier = meta.n.attr("Attribute", "identifier");
    let mut edit = meta.document.edit();
    for obj in [optional, required] {
        edit.set(obj, identifier, Value::Bool(true))
            .expect("identifier");
    }
    drop(edit);
    assert_eq!(
        constraints_of(&meta.validate()),
        [(
            optional,
            "identifiantObligatoire",
            vec![
                meta.feature("Feature", "lowerBound"),
                meta.feature("Attribute", "identifier")
            ],
            Severity::Warning
        )]
    );
}

/// Scenarios "Valeurs distinctes sans liste" and "Attribut à une valeur" (`metamodel`).
#[test]
fn distinct_values_without_list() {
    let mut meta = Meta::new();
    let class = meta.class("Personne");
    let bounds = [None, Some(1), Some(2), Some(-1)];
    let attributes = bounds.map(|upper| meta.attribute(class, None, upper, None));
    assert!(constraints_of(&meta.validate()).is_empty());
    let unique = meta.n.attr("Attribute", "unique");
    let mut edit = meta.document.edit();
    for obj in attributes {
        edit.set(obj, unique, Value::Bool(true)).expect("unique");
    }
    drop(edit);
    let problems = meta.validate();
    let found: Vec<_> = (constraints_of(&problems).iter())
        .map(|problem| (problem.0, problem.1, problem.3))
        .collect();
    let expected = |obj| (obj, "valeursDistinctesSansListe", Severity::Warning);
    assert_eq!(found, [expected(attributes[0]), expected(attributes[1])]);
}

/// Scenarios "Borne saisie sans appliquer", "Nom en double saisi sans appliquer" and
/// "Super-classe choisie sans appliquer": the working copy is validated for the constraints
/// that read the object alone.
#[test]
fn constraints_of_a_working_copy() {
    let mut meta = Meta::new();
    let personne = meta.class("Personne");
    meta.class("Annuaire");
    let reference = meta.reference(personne, Some(0), Some(-1), Some(personne));
    assert!(constraints_of(&meta.validate()).is_empty());

    let (lower, upper) = (
        meta.n.attr("Feature", "lowerBound"),
        meta.n.attr("Feature", "upperBound"),
    );
    let values = [(lower, OwnedValue::Int(3)), (upper, OwnedValue::Int(2))];
    let edits = Edits {
        values: &values,
        ..Edits::default()
    };
    let problems = validate_object(meta.store(), reference, &edits);
    assert_eq!(
        constraints_of(&problems),
        [(
            reference,
            "bornes",
            vec![
                meta.feature("Feature", "lowerBound"),
                meta.feature("Feature", "upperBound")
            ],
            Severity::Error
        )]
    );

    // A sub-package renamed after its neighbour in the copy: `packageUnique` reads the
    // neighbours, the document tells it.
    let packages = meta.n.reference("Package", "packages");
    let (package_class, name) = (meta.n.class("Package"), meta.n.attr("Package", "name"));
    let parent = meta.package;
    let mut edit = meta.document.edit();
    let mut sub = |text: &str| {
        let obj = edit
            .create_child(parent, packages, Position::End, package_class)
            .expect("package");
        edit.set(obj, name, Value::Str(text)).expect("name");
        obj
    };
    let (_, renamed) = (sub("x"), sub("y"));
    drop(edit);
    let values = [(name, OwnedValue::Str("x".into()))];
    let edits = Edits {
        values: &values,
        ..Edits::default()
    };
    assert!(constraints_of(&validate_object(meta.store(), renamed, &edits)).is_empty());

    let links = [(meta.n.reference("Class", "superClass"), Some(personne))];
    let edits = Edits {
        links: &links,
        ..Edits::default()
    };
    assert_eq!(
        constraints_of(&validate_object(meta.store(), personne, &edits)),
        [(
            personne,
            "cycleHeritage",
            vec![meta.feature("Class", "superClass")],
            Severity::Error
        )]
    );
    assert!(constraints_of(&meta.validate()).is_empty());
}

/// Scenario "Deux types de donnée de même nom": the duplicate identifier alone, no constraint
/// that says it again.
#[test]
fn two_data_types_of_the_same_name() {
    let mut meta = Meta::new();
    let first = meta.in_package("dataTypes", "DataType", "Code");
    let second = meta.in_package("dataTypes", "DataType", "Code");
    // The base type is required, and not the subject here: the metamodel alone has no base type
    // to designate, and its problem is left out.
    let base_type = Feature::Reference(meta.n.reference("DataType", "baseType"));
    let problems = meta.validate();
    let found: Vec<(ObjectId, &ProblemKind)> = problems
        .iter()
        .filter(|p| p.object == first || p.object == second)
        .filter(|p| p.feature != Some(base_type))
        .map(|p| (p.object, &p.kind))
        .collect();
    assert_eq!(
        found,
        [
            (first, &ProblemKind::DuplicateIdentifier),
            (second, &ProblemKind::DuplicateIdentifier),
        ]
    );
}

/// Scenarios "Valeur absente" and "Valeur exigée": a period without an end respects
/// `fin > debut`, unless the constraint asks for the end.
#[test]
fn constraint_without_value() {
    let after = r#"{ "_type_": "CompareAttributes", "path": "fin", "op": "GT", "other": "debut" }"#;
    let required = format!(
        r#"{{ "_type_": "And", "conditions": [ {{ "_type_": "IsSet", "path": "fin" }}, {after} ] }}"#
    );
    for (condition, expected) in [(after, vec![1]), (&required[..], vec![1, 2])] {
        let text = format!(
            r#"{{ "formatVersion": "0.14", "packages": [ {{ "name": "p", "classes": [
            {{ "name": "Racine", "references": [
                {{ "name": "zones", "type": "Zone", "upperBound": -1 }} ] }},
            {{ "name": "Zone",
              "attributes": [ {{ "name": "debut", "type": "Int" }}, {{ "name": "fin", "type": "Int" }} ],
              "constraints": [ {{ "name": "periode", "condition": {condition} }} ] }} ] }} ] }}"#
        );
        let model =
            Arc::new(Model::compile(&[ModelFile::parse(&text).expect("parse")]).expect("compile"));
        let n = Names::new(&model);
        let mut document = Document::new(model.clone(), n.class("Racine")).expect("document");
        let root = document.root();
        let zones = n.reference("Racine", "zones");
        let mut edit = document.edit();
        for (start, end) in [(1, Some(2)), (2, Some(1)), (1, None)] {
            let zone = edit
                .create_child(root, zones, Position::End, n.class("Zone"))
                .expect("zone");
            edit.set(zone, n.attr("Zone", "debut"), Value::Int(start))
                .expect("debut");
            if let Some(end) = end {
                edit.set(zone, n.attr("Zone", "fin"), Value::Int(end))
                    .expect("fin");
            }
        }
        drop(edit);
        let store = document.store();
        let zones = store.children(root, zones);
        let expected: Vec<ObjectId> = expected
            .into_iter()
            .map(|index: usize| zones[index])
            .collect();
        let broken: Vec<ObjectId> = validate(store).iter().map(|p| p.object).collect();
        assert_eq!(broken, expected);
        // The same in the working copy of a form.
        for &zone in zones {
            let problems = validate_object(store, zone, &Edits::default());
            assert_eq!(problems.len(), usize::from(expected.contains(&zone)));
        }
    }
}

/// The problems on `attr` of an object of class `class` of [`lists_model`] whose values of `attr`
/// are `list`.
fn problems_of_list(class: &str, attr: &str, list: &[OwnedValue]) -> Vec<ProblemKind> {
    let (mut document, n, obj) = station_document(class);
    let attr = n.attr(class, attr);
    (document.edit())
        .set(obj, attr, Value::List(Values::owned(list)))
        .expect("list");
    let problems: Vec<Problem> = validate(document.store())
        .into_iter()
        .filter(|problem| problem.is_about(Feature::Attribute(attr)))
        .collect();
    assert!(
        problems
            .iter()
            .all(|p| p.object == obj && p.severity == Severity::Error)
    );
    assert_eq!(
        (validate_object(document.store(), obj, &Edits::default()).into_iter())
            .filter(|problem| problem.is_about(Feature::Attribute(attr)))
            .collect::<Vec<_>>(),
        problems
    );
    problems.into_iter().map(|problem| problem.kind).collect()
}

/// Scenarios "Liste trop longue", "Valeur en double", "Doublon permis", "Liste trop courte" and
/// "Facette de chaque valeur".
#[test]
fn list_of_values() {
    assert_eq!(
        problems_of_list("Station", "mots", &texts(&["cote", "vent", "port"])),
        [ProblemKind::TooManyValues { upper_bound: 2 }]
    );
    assert_eq!(
        problems_of_list("Station", "mots", &texts(&["cote", "cote"])),
        [ProblemKind::RepeatedValue]
    );
    assert_eq!(
        problems_of_list("Station", "mots", &texts(&["cote", "vent"])),
        []
    );
    let float = OwnedValue::Float;
    assert_eq!(
        problems_of_list("Station", "seuils", &[float(1.2), float(1.2)]),
        []
    );
    for (count, expected) in [
        (0, vec![ProblemKind::Required { lower_bound: 3 }]),
        (2, vec![ProblemKind::Required { lower_bound: 3 }]),
        (3, vec![]),
    ] {
        let list = vec![float(0.0); count];
        assert_eq!(
            problems_of_list("Zone", "sommets", &list),
            expected,
            "{count}"
        );
    }
    // Each facet once, in the order of the values that break them.
    assert_eq!(
        problems_of_list("Station", "notes", &[12, 21, 25, -1].map(OwnedValue::Int)),
        [
            ProblemKind::Max { max: 20.0 },
            ProblemKind::Min { min: 0.0 }
        ]
    );
}
