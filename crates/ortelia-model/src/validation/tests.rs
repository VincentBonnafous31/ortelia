//! Tests of the validation (specification `validation`, at the level of the store).

use std::sync::Arc;

use super::*;
use crate::builder::{Builder, DataPath};
use crate::document::{Document, Edit, Target};
use crate::fragment::Shape;
use crate::metamodel::{Model, ModelFile};
use crate::store::Position;
use crate::test_support::{Names, directory_model};

/// A model with facets, identifiers and references: a `Root` contains `types` (abstract `Type`,
/// of identifier `name`, with the subclasses `DataType` and `BaseType`), `items` (identifier
/// `code`, a required `type`, a list of types it `uses`, a `note` and a `code`… of data types
/// with facets) and `enums` (whose literals have a `name` that no reference designates).
fn test_model() -> Arc<Model> {
    let text = r#"{ "formatVersion": "0.3", "packages": [ { "name": "p",
        "dataTypes": [
            { "name": "Note", "baseType": "Int", "min": 0, "max": 20 },
            { "name": "Mesure", "baseType": "Float", "min": -1.5 },
            { "name": "Code", "baseType": "String", "minLength": 2, "maxLength": 4 },
            { "name": "CodeCourt", "baseType": "Code", "maxLength": 3 },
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
        .map(|p| (p.object, p.feature, p.kind.clone()))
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
    assert_eq!(problems[0].severity(), Severity::Error);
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

/// Scenario "Type de donnée nommé comme un type de base": both carry the identifier, each gets
/// one problem; the reference that names it stays unresolved.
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
    assert!(matches!(summary[2].2, ProblemKind::Unresolved { .. }));
    assert_eq!(summary.len(), 3);
    assert!(problems[0].is_global());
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
        (item, Feature::Reference(n.reference("Item", "uses")), 1)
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
