//! Tests of the reading of a JSON Schema (specification `json-schema-model`).

use std::sync::Arc;

use ortelia_model::document::{Document, Target};
use ortelia_model::metamodel::Model;
use ortelia_model::metamodel::file::{AttributeDef, DataTypeDef, LiteralDef, ReferenceDef};
use ortelia_model::validation::validate;

use super::super::tests::{
    class, class_names, compile, dropped, literals, properties, read_again, read_with, test_file,
};
use super::super::{
    Doubt, DropReason, FileKind, ImportError, ImportedModel, LostRule, MAX_SCHEMA_SIZE,
    import_json, import_text,
};
use super::json::is_schema;
use crate::app::tests::{SharedBuffer, lock};

mod random;

fn import(json: &str) -> ImportedModel {
    assert!(is_schema(json.as_bytes()));
    let imported = import_text(json.as_bytes(), "fichier");
    let imported = imported.expect("a model");
    assert_eq!(imported.kind, FileKind::Schema);
    compile(&imported);
    imported
}

/// The schema of an object with these properties and these definitions.
fn schema(properties: &str, definitions: &str) -> String {
    format!(
        r#"{{ "$schema": "http://json-schema.org/draft-07/schema#", "type": "object",
              "properties": {{ {properties} }}, "definitions": {{ {definitions} }} }}"#
    )
}

fn import_properties(properties: &str) -> ImportedModel {
    import(&schema(properties, ""))
}

/// The title of an element, by its path in the package.
fn title(imported: &ImportedModel, element: &str, root_class: &str) -> Option<String> {
    let mut titles = imported.titles("p", root_class);
    titles.remove(&format!("p.{element}"))
}

/// Checks that the model reads a file, without problem.
fn reads(imported: &ImportedModel, json: &str) {
    reads_with(&compile(imported), imported, json);
}

/// [`reads`] with the model already compiled.
fn reads_with(model: &Arc<Model>, imported: &ImportedModel, json: &str) {
    let fragment = read_with(model.clone(), imported, json.as_bytes());
    let root = imported.root_class.as_deref().unwrap_or("Racine");
    let root = model.class_id(root).expect("the root");
    let mut document = Document::new(model.clone(), root).expect("a root");
    document
        .edit()
        .replace(Target::Root, fragment)
        .expect("the file");
    let problems = validate(document.store());
    assert!(problems.is_empty(), "{json}: {problems:#?}");
}

fn attribute<'m>(imported: &'m ImportedModel, owner: &str, name: &str) -> &'m AttributeDef {
    let mut attributes = class(imported, owner).attributes.iter();
    attributes.find(|def| def.name == name).expect("attribute")
}

fn reference<'m>(imported: &'m ImportedModel, owner: &str, name: &str) -> &'m ReferenceDef {
    let mut references = class(imported, owner).references.iter();
    references.find(|def| def.name == name).expect("reference")
}

fn data_type<'m>(imported: &'m ImportedModel, name: &str) -> &'m DataTypeDef {
    let mut types = imported.draft().data_types.iter();
    types.find(|def| def.name == name).expect("data type")
}

fn enum_literals<'m>(imported: &'m ImportedModel, name: &str) -> &'m [LiteralDef] {
    let mut enums = imported.draft().enums.iter();
    &enums.find(|def| def.name == name).expect("enum").literals
}

fn rules(imported: &ImportedModel) -> Vec<(&str, &str)> {
    let rules = imported.rules.iter();
    rules
        .map(|LostRule { path, rule }| (path.as_str(), *rule))
        .collect()
}

fn to_check(imported: &ImportedModel) -> Vec<&str> {
    let unsure = imported.unsure.iter();
    assert!(
        unsure
            .clone()
            .all(|unsure| unsure.doubt == Doubt::Alternatives)
    );
    unsure.map(|unsure| unsure.path.as_str()).collect()
}

/// Nothing is left out, nor to check.
fn assert_whole(imported: &ImportedModel) {
    assert_eq!(imported.dropped, []);
    assert_eq!(imported.rules, []);
    assert_eq!(imported.unsure, []);
}

/// Scenarios "Schéma déclaré", "Schéma sans `$schema`" and "Données qui citent leur schéma".
#[test]
fn schemas_recognised() {
    for json in [
        r#"{ "$schema": "http://json-schema.org/draft-04/schema#" }"#,
        r#"{ "$schema": "https://json-schema.org/draft/2020-12/schema" }"#,
        r#"{ "type": "object", "properties": { "nom": { "type": "string" } } }"#,
    ] {
        assert!(is_schema(json.as_bytes()), "{json}");
    }
    for json in [
        r#"{ "$schema": "./reseau.schema.json", "stations": [] }"#,
        r#"{ "$schema": 7, "type": "object", "properties": {} }"#,
        r#"{ "type": "object", "properties": [] }"#,
        r#"{ "type": "Station", "properties": { "nom": "Aigoual" } }"#,
        r#"{ "properties": {} }"#,
        r#"[{ "$schema": "http://json-schema.org/draft-07/schema#" }]"#,
        "{",
    ] {
        assert!(!is_schema(json.as_bytes()), "{json}");
    }
    let json = r#"{ "type": "object", "properties": { "nom": { "type": "string" } } }"#;
    let imported = import(json);
    assert_eq!(properties(&imported, ""), ["nom: String"]);
    // A file too big to be a schema.
    let dir = tempfile::tempdir().expect("a folder");
    let path = dir.path().join("x.json");
    let mut text = vec![b' '; MAX_SCHEMA_SIZE as usize + 1];
    text.extend(json.bytes());
    std::fs::write(&path, text).expect("written");
    let imported = import_json(&path).expect("a model");
    assert_eq!(imported.kind, FileKind::Data);
}

/// Scenario "Schéma des modèles".
#[test]
fn schema_of_the_models() {
    let _lock = lock();
    let path = test_file("../schemas/model.schema.json");
    let imported = import_json(&path).expect("a model");
    assert_eq!(imported.dropped, []);
    assert_eq!(imported.unsure, []);
    assert_eq!(super::super::root_name(&imported, &path), "Model");
    assert!(!class(&imported, "").is_abstract);
    assert!(class_names(&imported).contains(&"ClassDef"));
    for file in [
        "annuaire/annuaire.model.json",
        "reseau-meteo/reseau.model.json",
    ] {
        let json = std::fs::read_to_string(test_file(file)).expect("a model file");
        reads(&imported, &json);
    }
}

/// Scenario "Schéma de la configuration".
#[test]
fn schema_of_the_configuration() {
    let _lock = lock();
    let imported = import_json(&test_file("../schemas/app.schema.json")).expect("a model");
    compile(&imported);
    assert_eq!(imported.dropped, []);
    assert_eq!(imported.unsure, []);
    let attributes = (imported.draft().classes.iter()).flat_map(|class| &class.attributes);
    let receive: Vec<_> = attributes.filter(|def| def.name == "receive").collect();
    assert!(!receive.is_empty());
    for def in receive {
        assert_eq!((&*def.type_name, def.upper_bound), ("String", -1));
    }
}

/// Scenarios "Définition partagée", "Nom d'une définition" and "Définition inutilisée".
#[test]
fn definitions() {
    let imported = import(&schema(
        r##""station": { "type": "object", "properties": { "position": { "$ref": "#/definitions/point" } } },
            "zone": { "type": "object", "properties": { "centre": { "$ref": "#/definitions/point" } } }"##,
        r#""point": { "type": "object", "properties": { "x": { "type": "number" } } },
           "ancien": { "type": "object", "properties": { "y": { "type": "number" } } }"#,
    ));
    assert_eq!(class_names(&imported), ["Station", "Zone", "Point"]);
    assert_eq!(properties(&imported, "Station"), ["position: Point"]);
    assert_eq!(properties(&imported, "Zone"), ["centre: Point"]);
    assert_whole(&imported);
    reads(
        &imported,
        r#"{ "station": { "position": { "x": 1.5 } }, "zone": { "centre": {} } }"#,
    );
    let imported = import(&schema(
        r##""a": { "$ref": "#/definitions/niveau-alerte" }"##,
        r#""niveau-alerte": { "type": "object", "properties": { "x": { "type": "number" } } }"#,
    ));
    assert_eq!(properties(&imported, ""), ["a: NiveauAlerte"]);
}

/// Scenario "Même clé, contenus différents", and the same content twice.
#[test]
fn objects_described_in_place() {
    let object = |key: &str| format!(r#"{{ "type": "object", "properties": {{ {key} }} }}"#);
    let cost = object(
        r#""details": { "type": "object", "properties": { "cout": { "type": "integer" } } }"#,
    );
    let time = object(
        r#""details": { "type": "object", "properties": { "duree": { "type": "integer" } } }"#,
    );
    let imported = import_properties(&format!(
        r#""panne": {cost}, "visite": {time}, "achat": {cost}"#
    ));
    assert_eq!(
        class_names(&imported),
        ["Panne", "Visite", "Achat", "Details", "DetailsVisite"]
    );
    assert_eq!(properties(&imported, "Achat"), ["details: Details"]);
    assert_whole(&imported);
}

/// Scenario "Extension par `allOf`", and a reference beside other keywords.
#[test]
fn inheritance_by_all_of() {
    let person = r#""Personne": { "type": "object", "required": ["nom"],
        "properties": { "nom": { "type": "string" } } }"#;
    let extra = r#""properties": { "matricule": { "type": "integer" } }"#;
    let all_of = format!(
        r##""Employe": {{ "allOf": [{{ "$ref": "#/definitions/Personne" }}, {{ "type": "object", {extra} }}] }}"##
    );
    let place = r##""chef": { "$ref": "#/definitions/Employe" }"##;
    let imported = import(&schema(place, &format!("{person}, {all_of}")));
    let employee = class(&imported, "Employe");
    assert_eq!(employee.super_class.as_deref(), Some("Personne"));
    assert!(!employee.is_abstract);
    assert_eq!(properties(&imported, "Employe"), ["matricule: Int"]);
    assert!(class(&imported, "Personne").is_abstract);
    assert_whole(&imported);
    reads(
        &imported,
        r#"{ "chef": { "nom": "Durand", "matricule": 7 } }"#,
    );

    // Up to draft-07, what is beside a reference does not count.
    let beside = format!(r##""Employe": {{ "$ref": "#/definitions/Personne", {extra} }}"##);
    let old = schema(place, &format!("{person}, {beside}"));
    assert_eq!(class_names(&import(&old)), ["Personne"]);
    let new = old.replace(
        "http://json-schema.org/draft-07/schema#",
        "https://json-schema.org/draft/2020-12/schema",
    );
    let imported = import(&new);
    assert_eq!(properties(&imported, "Employe"), ["matricule: Int"]);
}

/// Scenario "Alternatives par `_type_`".
#[test]
fn inheritance_by_type() {
    let device = |name: &str, key: &str| {
        format!(
            r#"{{ "type": "object", "required": ["_type_", "numero_serie"], "properties": {{
                "_type_": {{ "const": "{name}" }}, "numero_serie": {{ "type": "string" }},
                "{key}": {{ "type": "integer" }} }} }}"#
        )
    };
    let imported = import_properties(&format!(
        r#""equipements": {{ "type": "array", "items": {{ "oneOf": [{}, {}] }} }}"#,
        device("Thermometre", "precision"),
        device("Camera", "definition")
    ));
    assert_eq!(
        class_names(&imported),
        ["Equipement", "Thermometre", "Camera"]
    );
    assert!(class(&imported, "Equipement").is_abstract);
    assert_eq!(
        properties(&imported, "Equipement"),
        ["numero_serie: String"]
    );
    assert_eq!(
        attribute(&imported, "Equipement", "numero_serie").lower_bound,
        1
    );
    assert_eq!(properties(&imported, "Camera"), ["definition: Int"]);
    assert_eq!(
        class(&imported, "Camera").super_class.as_deref(),
        Some("Equipement")
    );
    assert_eq!(imported.type_names, ["Thermometre", "Camera"]);
    assert_whole(&imported);
    reads(
        &imported,
        r#"{ "equipements": [{ "_type_": "Camera", "numero_serie": "C1", "definition": 12 }] }"#,
    );
}

/// Scenario "`_type_` facultatif": without it, the class of an object is not known.
#[test]
fn type_not_required() {
    let imported = import_properties(
        r#""appareil": { "oneOf": [
            { "type": "object", "required": ["_type_"], "properties": { "_type_": { "const": "Sonde" } } },
            { "type": "object", "properties": { "_type_": { "const": "Camera" } } }] }"#,
    );
    assert_eq!(class_names(&imported), ["Appareil", "Sonde", "Camera"]);
    let [unsure] = &imported.unsure[..] else {
        panic!("{:?}", imported.unsure);
    };
    assert_eq!(unsure.path, "appareil");
    assert_eq!(unsure.doubt, Doubt::OptionalType);
    reads(&imported, r#"{ "appareil": { "_type_": "Camera" } }"#);
}

/// Scenario "Propriété précisée": a subclass describes an inherited property again, with its type
/// or not. The super class keeps it, with what the subclass adds.
#[test]
fn inherited_property_refined() {
    let person = r##""Personne": { "type": "object", "properties": { "nom": { "type": "string" },
          "adresse": { "$ref": "#/definitions/Adresse" },
          "enfants": { "type": "array", "items": { "type": "object", "properties": { "age": { "type": "integer" } } } } } },
        "Adresse": { "type": "object", "properties": { "cp": { "type": "string" } } }"##;
    let employee = r##""Employe": { "allOf": [{ "$ref": "#/definitions/Personne" }, { "type": "object", "properties": {
          "nom": { "maxLength": 10 },
          "adresse": { "allOf": [{ "$ref": "#/definitions/Adresse" }], "required": ["cp"],
            "properties": { "etage": { "type": "integer" }, "codes": { "type": "array", "items": { "type": "array" } } } },
          "enfants": { "type": "array", "items": { "type": "object", "properties": { "age": { "type": "integer" } } } } } }] }"##;
    let client = r##""Client": { "allOf": [{ "$ref": "#/definitions/Personne" }], "properties": { "n": { "type": "integer" } } }"##;
    let imported = import(&schema(
        r##""e": { "$ref": "#/definitions/Employe" }, "c": { "$ref": "#/definitions/Client" }"##,
        &format!("{person}, {employee}, {client}"),
    ));
    assert_eq!(
        properties(&imported, "Personne"),
        ["nom: String", "adresse: Adresse", "enfants: Enfant*"]
    );
    assert_eq!(properties(&imported, "Employe"), [""; 0]);
    assert_eq!(
        properties(&imported, "Adresse"),
        ["cp: String", "etage: Int"]
    );
    // What only the subclass has, and that no model holds, is still listed.
    assert_eq!(
        dropped(&imported),
        [("e.adresse.codes", DropReason::NestedLists)]
    );
    let lost = rules(&imported);
    assert!(lost.contains(&("e.nom", "allOf")), "{lost:?}");
    assert!(lost.contains(&("e.adresse", "allOf")), "{lost:?}");
    reads(
        &imported,
        r#"{ "c": { "adresse": { "cp": "34" }, "enfants": [{ "age": 3 }] },
             "e": { "nom": "a", "adresse": { "cp": "30", "etage": 2 }, "enfants": [{ "age": 4 }] } }"#,
    );
}

/// The same alternatives written in several places, by themselves and in a class that two places
/// describe.
#[test]
fn unions_in_two_places() {
    let object = |name: &str, extra: &str| {
        format!(
            r#"{{ "type": "object", "required": ["_type_"], "properties": {{ "_type_": {{ "const": "{name}" }}{extra} }} }}"#
        )
    };
    let held = |others: &str| {
        let sensor = object("C", r#", "c": { "type": "integer" }"#);
        let one_of = format!(r#"{{ "oneOf": [{sensor}, {others}] }}"#);
        let a = object("A", &format!(r#", "cap": {one_of}"#));
        format!(r#"{{ "oneOf": [{a}, {}] }}"#, object("B", ""))
    };
    let (d, e) = (object("D", ""), object("E", ""));
    let imported = import_properties(&format!(r#""x": {}, "y": {}"#, held(&d), held(&d)));
    assert_eq!(properties(&imported, "A"), ["cap: Cap"]);
    assert_whole(&imported);
    let file = r#"{ "x": { "_type_": "A", "cap": { "_type_": "C", "c": 1 } }, "y": { "_type_": "A", "cap": { "_type_": "D" } } }"#;
    reads(&imported, file);
    // Each place then accepts what the other one does.
    let imported = import_properties(&format!(r#""x": {}, "y": {}"#, held(&d), held(&e)));
    assert_eq!(imported.dropped, []);
    assert_eq!(rules(&imported), [("x.cap", "oneOf")]);
    reads(&imported, file);
}

/// Many uses of the same enum, and many alternatives for the same object, are not many
/// properties.
#[test]
fn elements_counted_once() {
    let texts: Vec<String> = (0..249).map(|n| format!(r#""P{n}""#)).collect();
    let uses: Vec<String> = (0..60)
        .map(|n| format!(r##""p{n}": {{ "$ref": "#/definitions/Pays" }}"##))
        .collect();
    let options: Vec<String> = (0..50)
        .map(|n| {
            let keys: Vec<String> = (0..10)
                .map(|k| format!(r#""k{n}_{k}": {{ "type": "string" }}"#))
                .collect();
            format!(
                r#"{{ "type": "object", "properties": {{ "options": {{ "type": "object", "properties": {{ {} }} }} }} }}"#,
                keys.join(", ")
            )
        })
        .collect();
    let imported = import(&schema(
        &format!(
            r#"{}, "l": {{ "type": "array", "items": {{ "anyOf": [{}] }} }}"#,
            uses.join(", "),
            options.join(", ")
        ),
        &format!(r#""Pays": {{ "enum": [{}] }}"#, texts.join(", ")),
    ));
    assert_eq!(imported.draft().enums.len(), 1);
    assert_eq!(class(&imported, "Options").attributes.len(), 500);
}

/// A union whose alternatives extend a definition, which other classes extend too: the rules of
/// the union do not apply to them.
#[test]
fn union_above_shared_classes() {
    let imported = import(&schema(
        r##""appareil": { "required": ["lieu"], "properties": { "lieu": { "type": "string" } },
              "oneOf": [{ "$ref": "#/definitions/A" }, { "$ref": "#/definitions/B" }] },
            "autre": { "$ref": "#/definitions/C" }, "seul": { "$ref": "#/definitions/A" }"##,
        r##""Base": { "type": "object", "properties": { "_type_": { "type": "string" }, "n": { "type": "integer" } } },
           "A": { "allOf": [{ "$ref": "#/definitions/Base" }], "required": ["_type_"], "properties": { "_type_": { "const": "A" } } },
           "B": { "allOf": [{ "$ref": "#/definitions/Base" }], "required": ["_type_"], "properties": { "_type_": { "const": "B" } } },
           "C": { "allOf": [{ "$ref": "#/definitions/Base" }], "required": ["_type_"], "properties": { "_type_": { "const": "C" } } }"##,
    ));
    assert_eq!(class(&imported, "A").super_class.as_deref(), Some("Base"));
    assert_eq!(
        class(&imported, "Base").super_class.as_deref(),
        Some("Appareil")
    );
    assert!(class(&imported, "Base").is_abstract);
    assert_eq!(imported.dropped, []);
    // `appareil` accepts a `C`, and its `lieu` is not required of all.
    assert_eq!(
        rules(&imported),
        [
            ("appareil.lieu", "required"),
            ("appareil", "oneOf"),
            // Not written in a place whose objects are all of this class.
            ("autre._type_", "required"),
            ("seul._type_", "required"),
        ]
    );
    reads(
        &imported,
        r#"{ "appareil": { "_type_": "B", "lieu": "toit", "n": 1 }, "autre": { "_type_": "C" }, "seul": { "_type_": "A" } }"#,
    );
}

/// Definitions that name each other: a base that lists its subclasses, a class in itself.
#[test]
fn circular_definitions() {
    let node = |name: &str, extra: &str| {
        format!(
            r##""{name}": {{ "allOf": [{{ "$ref": "#/definitions/Noeud" }}], "required": ["_type_"],
                "properties": {{ "_type_": {{ "const": "{name}" }} {extra} }} }}"##
        )
    };
    let children =
        r##", "enfants": { "type": "array", "items": { "$ref": "#/definitions/Noeud" } }"##;
    let base = r##""Noeud": { "type": "object", "properties": { "nom": { "type": "string" } },
        "oneOf": [{ "$ref": "#/definitions/Feuille" }, { "$ref": "#/definitions/Groupe" }] }"##;
    let imported = import(&schema(
        r##""racine": { "$ref": "#/definitions/Noeud" }"##,
        &format!(
            "{base}, {}, {}",
            node("Feuille", ""),
            node("Groupe", children)
        ),
    ));
    assert_eq!(class_names(&imported), ["Noeud", "Feuille", "Groupe"]);
    assert_eq!(properties(&imported, "Noeud"), ["nom: String"]);
    assert_eq!(properties(&imported, "Groupe"), ["enfants: Noeud*"]);
    assert_whole(&imported);
    reads(
        &imported,
        r#"{ "racine": { "_type_": "Groupe", "enfants": [{ "_type_": "Feuille", "nom": "f" }] } }"#,
    );
    // Definitions that say nothing but each other.
    let imported = import(&schema(
        r##""a": { "$ref": "#/definitions/A" }, "b": { "type": "string" }"##,
        r##""A": { "$ref": "#/definitions/B" }, "B": { "allOf": [{ "$ref": "#/definitions/A" }] }"##,
    ));
    assert_eq!(dropped(&imported), [("a", DropReason::Untyped)]);
}

/// The kind of a base that lists its subclasses comes from them, whichever is met first.
#[test]
fn base_without_type() {
    let member = |name: &str| {
        format!(
            r##""{name}": {{ "allOf": [{{ "$ref": "#/definitions/Base" }},
                {{ "required": ["_type_"], "properties": {{ "_type_": {{ "const": "{name}" }} }} }}] }}"##
        )
    };
    let base = r##""Base": { "oneOf": [{ "$ref": "#/definitions/S1" }, { "$ref": "#/definitions/S2" }] }"##;
    let definitions = format!("{base}, {}, {}", member("S1"), member("S2"));
    for (first, second) in [("S1", "Base"), ("Base", "S1")] {
        let imported = import(&schema(
            &format!(
                r##""first": {{ "$ref": "#/definitions/{first}" }}, "second": {{ "$ref": "#/definitions/{second}" }}"##
            ),
            &definitions,
        ));
        assert_eq!(
            properties(&imported, ""),
            [format!("first: {first}"), format!("second: {second}")]
        );
        assert_eq!(class(&imported, "S1").super_class.as_deref(), Some("Base"));
        assert_eq!(imported.dropped, []);
    }
}

/// Scenarios "Deux branches" and "Branches sans type commun", then what a branch says besides its
/// properties.
#[test]
fn conditions() {
    let branches = |then: &str, other: &str| {
        format!(
            r#"{{ "$schema": "http://json-schema.org/draft-07/schema#", "type": "object",
                "properties": {{ "k": {{ "type": "string" }} }},
                "if": {{ "properties": {{ "k": {{ "const": "a" }} }} }}, "then": {then}, "else": {other} }}"#
        )
    };
    let holds = |value: &str| format!(r#"{{ "properties": {{ "v": {value} }} }}"#);
    let imported = import(&branches(
        &holds(r#"{ "type": "integer", "maximum": 5 }"#),
        &holds(r#"{ "type": "number" }"#),
    ));
    assert_eq!(properties(&imported, ""), ["k: String", "v: Float"]);
    assert_eq!(imported.dropped, []);
    assert_eq!(rules(&imported), [("/", "if")]);
    reads(&imported, r#"{ "k": "b", "v": 7.5 }"#);

    let text_or_integer = branches(
        &holds(r#"{ "type": "string" }"#),
        &holds(r#"{ "type": "integer" }"#),
    );
    assert_eq!(
        dropped(&import(&text_or_integer)),
        [("v", DropReason::MixedKinds)]
    );
    // An object described anyway, of which a branch says more: it keeps its class.
    let place = |object: &str| format!(r#"{{ "properties": {{ "lieu": {object} }} }}"#);
    let more = r#"{ "properties": { "etage": { "type": "integer" }, "rue": { "maxLength": 5 } }, "required": ["rue"] }"#;
    let json = branches(&place(more), "{}").replace(
        r#""k": { "type": "string" }"#,
        r##""k": { "type": "string" }, "lieu": { "$ref": "#/definitions/Adresse" }"##,
    );
    let address = r#"{ "definitions": { "Adresse": { "type": "object", "properties": { "rue": { "type": "string" } } } }, "#;
    let imported = import(&json.replacen('{', address, 1));
    assert_eq!(
        properties(&imported, "Adresse"),
        ["rue: String", "etage: Int"]
    );
    assert_eq!(imported.dropped, []);
    reads(
        &imported,
        r#"{ "k": "a", "lieu": { "rue": "x", "etage": 2 } }"#,
    );
    // A condition in a definition whose property is described elsewhere.
    let imported = import(&schema(
        r##""o": { "allOf": [{ "$ref": "#/definitions/A" }, { "$ref": "#/definitions/B" }], "properties": { "v": { "type": "string" } } }"##,
        r#""A": { "type": "object", "properties": { "a": { "type": "string" } } },
           "B": { "type": "object", "if": { "required": ["a"] }, "then": { "properties": { "v": { "type": "string", "maxLength": 2 } } } }"#,
    ));
    assert_eq!(properties(&imported, "O"), ["v: String"]);
    let imported = import(&branches(r#"{ "$ref": "https://x.org/y.json" }"#, "{}"));
    assert_eq!(dropped(&imported), [("/", DropReason::Reference)]);
    let free = r#"{ "additionalProperties": { "type": "string" } }"#;
    let imported = import(&branches("{}", free));
    assert_eq!(dropped(&imported), [("/", DropReason::FreeKeys)]);
}

/// Alternatives on a list that has items already.
#[test]
fn alternatives_of_a_list() {
    let item = |key: &str| {
        format!(
            r#""items": {{ "type": "object", "properties": {{ "{key}": {{ "type": "string" }} }} }}"#
        )
    };
    let list = |alternatives: &str| {
        let items = item("a");
        import_properties(&format!(
            r#""l": {{ "type": "array", {items}, "anyOf": [{alternatives}] }}, "n": {{ "type": "string" }}"#
        ))
    };
    let imported = list(&format!("{{ {} }}, {{ {} }}", item("b"), item("c")));
    assert_eq!(dropped(&imported), [("l", DropReason::MixedKinds)]);
    let imported = list(r#"{ "minItems": 2 }, { "maxItems": 0 }"#);
    assert_eq!(imported.dropped, []);
    assert_eq!(rules(&imported), [("l", "anyOf")]);
    assert_eq!(properties(&imported, ""), ["n: String", "l: L*"]);
}

/// Rules beside a list of texts: they refuse some of them, or are listed.
#[test]
fn rules_of_an_enum() {
    let imported = import_properties(
        r#""m": { "enum": ["a", "bb", "abc"], "minLength": 2, "pattern": "^b" },
           "etat": { "enum": ["ouvert", "clos"], "not": { "const": "clos" } },
           "n": { "enum": ["a", "b"], "anyOf": [{ "pattern": "a" }, { "minLength": 1 }] }"#,
    );
    let texts = |name: &str| -> Vec<&str> {
        let literals = enum_literals(&imported, name).iter();
        literals.map(|literal| literal.name.as_str()).collect()
    };
    assert_eq!(texts("M"), ["bb"]);
    assert_eq!(texts("Etat"), ["ouvert", "clos"]);
    assert_eq!(rules(&imported), [("etat", "not"), ("n", "anyOf")]);
}

/// What the alternatives say besides the keys that go together.
#[test]
fn free_keys_of_alternatives() {
    let imported = import(
        r#"{ "type": "object", "properties": { "nom": { "type": "string" } },
             "anyOf": [{ "additionalProperties": { "type": "string" } }, { "additionalProperties": { "type": "number" } }] }"#,
    );
    assert_eq!(dropped(&imported), [("/", DropReason::FreeKeys)]);
}

/// Scenario "Obligatoire, mais permise vide": Ortelia does not write what is empty.
#[test]
fn required_but_not_written() {
    let imported = import(&schema(
        r##""o": { "type": "object", "required": ["l", "n", "s"], "properties": {
              "l": { "type": "array", "items": { "$ref": "#/definitions/T" } },
              "n": { "type": ["string", "null"] }, "s": { "type": "string" },
              "t": { "$ref": "#/definitions/T" } } }"##,
        r#""T": { "type": "object", "required": ["_type_"], "properties": { "_type_": { "const": "T" } } }"#,
    ));
    assert_eq!(
        rules(&imported),
        [
            ("o.l", "required"),
            ("o.n", "required"),
            ("o.l._type_", "required")
        ]
    );
}

/// A type that JSON Schema does not have.
#[test]
fn unknown_type() {
    let imported = import_properties(
        r#""a": { "type": "any" }, "b": { "type": "String" }, "c": { "type": "string" }, "d": false"#,
    );
    let untyped = DropReason::Untyped;
    assert_eq!(dropped(&imported), [("a", untyped), ("b", untyped)]);
    assert_eq!(properties(&imported, ""), ["c: String"]);
}

/// Scenario "Deux façons de joindre", and objects under the same key of the alternatives.
#[test]
fn alternatives_without_type() {
    let imported = import_properties(
        r#""contact": { "oneOf": [
            { "type": "object", "required": ["nom", "email"], "properties": {
                "nom": { "type": "string" }, "email": { "type": "string" },
                "lieu": { "type": "object", "properties": { "ville": { "type": "string" } } } } },
            { "type": "object", "required": ["nom", "telephone"], "properties": {
                "nom": { "type": "string" }, "telephone": { "type": "string" },
                "lieu": { "type": "object", "properties": { "pays": { "type": "string" } } } } }] }"#,
    );
    let mut found = properties(&imported, "Contact");
    found.sort_unstable();
    assert_eq!(
        found,
        [
            "email: String",
            "lieu: Lieu",
            "nom: String",
            "telephone: String"
        ]
    );
    let lower = |name| attribute(&imported, "Contact", name).lower_bound;
    assert_eq!(
        [lower("nom"), lower("email"), lower("telephone")],
        [1, 0, 0]
    );
    assert_eq!(
        properties(&imported, "Lieu"),
        ["ville: String", "pays: String"]
    );
    assert_eq!(to_check(&imported), ["contact", "contact.lieu"]);
    assert_eq!(imported.dropped, []);
    reads(
        &imported,
        r#"{ "contact": { "nom": "Durand", "email": "d@x", "lieu": { "pays": "FR" } } }"#,
    );

    // A key described by one of them, and outside: the other one lets it free.
    let imported = import_properties(
        r#""contact": { "type": "object", "properties": { "a": { "type": "string" } }, "anyOf": [
            { "properties": { "a": { "maxLength": 2 }, "b": { "type": "string" } } },
            { "properties": { "c": { "type": "string" } } }] }"#,
    );
    reads(&imported, r#"{ "contact": { "a": "long", "c": "x" } }"#);

    // Alternatives that only tell which keys go together.
    let imported = import_properties(
        r#""contact": { "type": "object", "properties": { "a": { "type": "string" }, "b": { "type": "string" } },
            "anyOf": [{ "required": ["a"] }, { "required": ["b"] }] }"#,
    );
    assert_eq!(rules(&imported), [("contact", "anyOf")]);
    assert_eq!(to_check(&imported), [""; 0]);
}

/// Scenario "Texte avec un motif", "Borne exclusive", "Valeur nulle permise", and the base types.
#[test]
fn types_of_attributes() {
    let imported = import(
        r#"{ "type": "object", "required": ["remarque", "nom"], "properties": {
            "nom": { "type": "string" }, "n": { "type": "integer" }, "x": { "type": "number" },
            "actif": { "type": "boolean" }, "jour": { "type": "string", "format": "date" },
            "instant": { "type": "string", "format": "date-time" }, "lien": { "type": "string", "format": "uri" },
            "code": { "type": "string", "pattern": "^[A-Z]{3}$" },
            "nombre": { "type": "integer", "exclusiveMinimum": 0 },
            "ancien": { "type": "integer", "maximum": 10, "exclusiveMaximum": true },
            "titre": { "type": "string", "minLength": 1, "maxLength": 20 },
            "azimut": { "type": "number", "minimum": 0, "maximum": 360 },
            "vide": { "type": "string", "minLength": 0 },
            "remarque": { "type": ["string", "null"] },
            "option": { "oneOf": [{ "type": "integer" }, { "type": "null" }] } } }"#,
    );
    assert_eq!(
        properties(&imported, ""),
        [
            "nom: String",
            "n: Int",
            "x: Float",
            "actif: Boolean",
            "jour: Date",
            "instant: DateTime",
            "lien: String",
            "code: Code",
            "nombre: Nombre",
            "ancien: Ancien",
            "titre: Titre",
            "azimut: Azimut",
            "vide: String",
            "remarque: String",
            "option: Int"
        ]
    );
    let code = data_type(&imported, "Code");
    assert_eq!(
        (code.base_type.as_str(), code.pattern.as_deref()),
        ("String", Some("^[A-Z]{3}$"))
    );
    let number = data_type(&imported, "Nombre");
    assert_eq!(
        (number.base_type.as_str(), number.min, number.max),
        ("Int", Some(1.0), None)
    );
    assert_eq!(data_type(&imported, "Ancien").max, Some(9.0));
    let title = data_type(&imported, "Titre");
    assert_eq!((title.min_length, title.max_length), (Some(1), Some(20)));
    let azimuth = data_type(&imported, "Azimut");
    assert_eq!((azimuth.min, azimuth.max), (Some(0.0), Some(360.0)));
    assert_eq!(attribute(&imported, "", "nom").lower_bound, 1);
    assert_eq!(attribute(&imported, "", "remarque").lower_bound, 0);
    assert_eq!(imported.dropped, []);
    // An absent value is not written.
    assert_eq!(rules(&imported), [("remarque", "required")]);
    reads(
        &imported,
        r#"{ "nom": "", "remarque": null, "code": "ABC", "nombre": 1, "azimut": 360, "option": null }"#,
    );
}

/// Scenarios "Valeurs avec un tiret" and "Noms qui se rejoignent".
#[test]
fn enums() {
    let imported = import(&schema(
        r##""statut": { "enum": ["ouvert", "en-cours"], "default": "en-cours" },
            "signe": { "enum": ["a-b", "a_b", "+", "", null] },
            "niveau": { "$ref": "#/definitions/niveau-alerte" }, "seuil": { "$ref": "#/definitions/niveau-alerte" },
            "seul": { "const": "UN" }"##,
        r#""niveau-alerte": { "oneOf": [{ "const": "VERT", "title": "Vert" }, { "const": "ROUGE" }] }"#,
    ));
    assert_eq!(
        properties(&imported, ""),
        [
            "statut: Statut",
            "signe: Signe",
            "niveau: NiveauAlerte",
            "seuil: NiveauAlerte",
            "seul: Seul"
        ]
    );
    let named = |name: &str| -> Vec<(String, Option<String>)> {
        let literals = enum_literals(&imported, name).iter();
        literals
            .map(|l| (l.name.clone(), l.literal.clone()))
            .collect()
    };
    let text = |name: &str, text: &str| (name.to_owned(), Some(text.to_owned()));
    assert_eq!(
        named("Statut"),
        [("ouvert".to_owned(), None), text("en_cours", "en-cours")]
    );
    assert_eq!(
        attribute(&imported, "", "statut").default_value.as_deref(),
        Some("en_cours")
    );
    assert_eq!(
        named("Signe"),
        [
            text("a_b2", "a-b"),
            ("a_b".to_owned(), None),
            text("_", "+"),
            text("_2", "")
        ]
    );
    let mut enums = imported.draft().enums.iter();
    let level = enums
        .find(|def| def.name == "NiveauAlerte")
        .expect("the enum");
    assert_eq!(literals(level), ["VERT", "ROUGE"]);
    assert_whole(&imported);
    assert_eq!(
        title(&imported, "NiveauAlerte.VERT", "Racine").as_deref(),
        Some("Vert")
    );
    assert_eq!(
        title(&imported, "NiveauAlerte.ROUGE", "Racine").as_deref(),
        None
    );
    assert_eq!(
        title(&imported, "Statut.en_cours", "Racine").as_deref(),
        Some("en-cours")
    );
    for json in [
        r#"{ "statut": "en-cours", "signe": "a-b", "niveau": "ROUGE" }"#,
        r#"{ "statut": "ouvert", "signe": "", "seul": "UN" }"#,
    ] {
        reads(&imported, json);
    }
}

/// Scenarios "Propriété obligatoire", "Nombre d'éléments" and "Liste facultative avec un
/// minimum", and the default values.
#[test]
fn presence_and_number() {
    let list = r#""type": "array", "items": { "type": "object", "properties": { "x": { "type": "number" } } }"#;
    let imported = import(&format!(
        r#"{{ "type": "object", "required": ["nom", "sommets", "centre"], "properties": {{
            "nom": {{ "type": "string", "default": "sans nom" }}, "altitude": {{ "type": "integer", "default": 12 }},
            "pente": {{ "type": "number", "maximum": 1, "default": 3 }}, "note": {{ "type": "integer", "default": "x" }},
            "centre": {{ "type": "object", "properties": {{ "y": {{ "type": "number" }} }} }},
            "sommets": {{ {list}, "minItems": 3 }}, "photos": {{ {list}, "minItems": 1, "maxItems": 5 }},
            "unique": {{ {list}, "maxItems": 1 }} }} }}"#
    ));
    let bounds = |name| {
        let reference = reference(&imported, "", name);
        (reference.lower_bound, reference.upper_bound)
    };
    assert_eq!(bounds("sommets"), (3, -1));
    assert_eq!(bounds("photos"), (0, 5));
    assert_eq!(bounds("unique"), (0, -1));
    assert_eq!(bounds("centre"), (1, 1));
    let default = |name| attribute(&imported, "", name).default_value.as_deref();
    assert_eq!(default("nom"), Some("sans nom"));
    assert_eq!(default("altitude"), Some("12"));
    assert_eq!((default("pente"), default("note")), (None, None));
    assert_eq!(attribute(&imported, "", "nom").lower_bound, 1);
    assert_eq!(attribute(&imported, "", "altitude").lower_bound, 0);
    assert_eq!(
        rules(&imported),
        [("photos", "minItems"), ("unique", "maxItems")]
    );
    assert_eq!(imported.dropped, []);
}

/// Scenarios "Liste de textes" and "Règles des éléments", and the other types of values.
#[test]
fn lists_of_values() {
    let properties_of_station = r#"
        "tags": { "type": "array", "items": { "type": "string" }, "minItems": 1, "maxItems": 5,
                  "uniqueItems": true },
        "seuils": { "type": "array", "items": { "type": "number", "minimum": 0 }, "maxItems": 8 },
        "niveaux": { "type": "array", "items": { "enum": ["JAUNE", "ORANGE"] }, "default": [] },
        "revisions": { "type": "array", "items": { "type": "string", "format": "date" },
                       "uniqueItems": true }"#;
    let text = format!(
        r#"{{ "$schema": "http://json-schema.org/draft-07/schema#", "type": "object",
              "required": ["tags"], "properties": {{ {properties_of_station} }} }}"#
    );
    let imported = import(&text);
    assert_eq!((&*imported.dropped, &*imported.rules), (&[][..], &[][..]));
    let list = |name: &str| {
        let def = attribute(&imported, "", name);
        let bounds = (def.lower_bound, def.upper_bound);
        (def.type_name.as_str(), bounds, def.unique)
    };
    assert_eq!(list("tags"), ("String", (1, 5), true));
    assert_eq!(list("seuils"), ("Seuil", (0, 8), false));
    assert_eq!(list("niveaux"), ("Niveaux", (0, -1), false));
    assert_eq!(list("revisions"), ("Date", (0, -1), true));
    let threshold = data_type(&imported, "Seuil");
    assert_eq!((&*threshold.base_type, threshold.min), ("Float", Some(0.0)));
    reads(
        &imported,
        r#"{ "tags": ["cote", "vent"], "seuils": [0, 1.5], "niveaux": ["JAUNE", "JAUNE"],
             "revisions": ["2026-01-12"] }"#,
    );
}

/// The rules of a list of values that no model expresses: two texts can give the same instant.
#[test]
fn rules_of_a_list_of_values() {
    let imported = import_properties(
        r#""photos": { "type": "array", "items": { "type": "string" }, "minItems": 1 },
           "instants": { "type": "array", "items": { "type": "string", "format": "date-time" },
                         "uniqueItems": true },
           "pas": { "type": "array", "items": { "type": "number", "multipleOf": 0.5 }, "maxItems": 1 },
           "modes": { "type": "array", "items": { "type": "string" }, "default": ["auto"] }"#,
    );
    assert_eq!(imported.dropped, []);
    assert_eq!(
        rules(&imported),
        [
            ("photos", "minItems"),
            ("instants", "uniqueItems"),
            ("pas", "multipleOf"),
            ("pas", "maxItems"),
            ("modes", "default"),
        ]
    );
    assert!(!attribute(&imported, "", "instants").unique);
    assert_eq!(attribute(&imported, "", "modes").default_value, None);
    reads(
        &imported,
        r#"{ "instants": ["2026-01-12T10:00:00Z", "2026-01-12T11:00:00+01:00"], "pas": [0.3, 1] }"#,
    );
}

/// Scenario "Élément nul permis": the rules of a list left out are not cited.
#[test]
fn rules_of_a_list_left_out() {
    let imported = import_properties(
        r#""seuils": { "type": "array", "items": { "type": ["number", "null"], "multipleOf": 0.5 } }"#,
    );
    assert_eq!(dropped(&imported), [("seuils", DropReason::NullElement)]);
    assert_eq!(rules(&imported), []);
}

/// A class that extends another one, and refines a list of values or makes a single value of it.
#[test]
fn inherited_list_of_values() {
    let station = r##""Station": { "type": "object", "properties": {
        "tags": { "type": "array", "items": { "type": "string" } },
        "codes": { "type": "array", "items": { "type": "integer" } } } }"##;
    let buoy = r##""Bouee": { "allOf": [{ "$ref": "#/definitions/Station" }, { "type": "object", "properties": {
        "tags": { "type": "array", "items": { "type": "string" }, "uniqueItems": true },
        "codes": { "type": "integer" } } }] }"##;
    let imported = import(&schema(
        r##""s": { "$ref": "#/definitions/Station" }, "b": { "$ref": "#/definitions/Bouee" }"##,
        &format!("{station}, {buoy}"),
    ));
    assert_eq!(
        properties(&imported, "Station"),
        ["tags: String*", "codes: Int*"]
    );
    assert!(!attribute(&imported, "Station", "tags").unique);
    assert_eq!(properties(&imported, "Bouee"), [""; 0]);
    assert_eq!(dropped(&imported), [("b.codes", DropReason::MixedKinds)]);
    assert_eq!(rules(&imported), [("b.tags", "allOf")]);
}

/// Alternatives that give lists, or a list and a single value.
#[test]
fn lists_of_alternatives() {
    let list = |items: &str| format!(r#"{{ "type": "array", "items": {{ "type": "{items}" }} }}"#);
    let object = |tags: &str, codes: &str| {
        format!(r#"{{ "properties": {{ "tags": {tags}, "codes": {codes} }} }}"#)
    };
    let (first, second) = (
        object(&list("integer"), &list("string")),
        object(&list("number"), r#"{ "type": "string" }"#),
    );
    let imported = import_properties(&format!(
        r#""s": {{ "type": "object", "oneOf": [{first}, {second}] }}"#
    ));
    assert_eq!(properties(&imported, "S"), ["tags: Float*"]);
    assert_eq!(dropped(&imported), [("s.codes", DropReason::MixedKinds)]);
}

/// Scenarios "Liste de textes", "Liste de listes", "Élément nul permis", "Clés libres" and
/// "Référence externe", and the other reasons.
#[test]
fn content_left_out() {
    let imported = import_properties(
        r##""tags": { "type": "array", "uniqueItems": true, "items": { "type": "string" } },
           "contour": { "type": "array", "items": { "type": "array", "items": { "type": "number" } } },
           "seuils": { "type": "array", "items": { "type": ["number", "null"] } },
           "melange": { "type": "array", "items": { "type": ["number", "string"] } },
           "ailleurs": { "type": "array", "items": { "$ref": "https://exemple.org/v2.json" } },
           "grille": { "type": "array", "items": { "type": "array", "items": { "type": "object" } } },
           "mesures": { "type": "object", "additionalProperties": { "type": "number" } },
           "options": { "type": "object" },
           "tout": {}, "libre": true, "elements": { "type": "array" },
           "valeur": { "type": ["string", "number"] },
           "position": { "$ref": "https://exemple.org/point.schema.json" },
           "perdu": { "$ref": "#/definitions/absent" },
           "score": { "oneOf": [{ "$ref": "https://exemple.org/v2.json" }, { "$ref": "https://exemple.org/v3.json" }] },
           "couple": { "type": "array", "items": [{ "type": "string" }, { "type": "number" }] },
           "mode-auto": { "type": "boolean" },
           "genre": { "type": "object", "properties": { "_type_": { "type": "string" }, "a": { "type": "string" } } },
           "interdit": false,
           "nom": { "type": "string" }"##,
    );
    let mut found = dropped(&imported);
    found.sort_unstable_by_key(|(path, _)| *path);
    assert_eq!(
        found,
        [
            ("ailleurs", DropReason::Reference),
            ("contour", DropReason::NestedLists),
            ("couple", DropReason::PlaceTypes),
            ("elements", DropReason::Untyped),
            ("genre._type_", DropReason::TypeName),
            ("grille", DropReason::NestedLists),
            ("libre", DropReason::Untyped),
            ("melange", DropReason::MixedKinds),
            ("mesures", DropReason::FreeKeys),
            ("mode-auto", DropReason::KeyName),
            ("options", DropReason::FreeKeys),
            ("perdu", DropReason::Reference),
            ("position", DropReason::Reference),
            ("score", DropReason::Reference),
            ("seuils", DropReason::NullElement),
            ("tout", DropReason::Untyped),
            ("valeur", DropReason::MixedKinds),
        ]
    );
    assert_eq!(
        properties(&imported, ""),
        ["tags: String*", "nom: String", "genre: Genre"]
    );
    // A key left out is listed once.
    assert_eq!(imported.rules, []);
}

/// Scenarios "Multiple" and "Motif illisible", and the other rules.
#[test]
fn rules_left_out() {
    let imported = import_properties(
        r#""pas": { "type": "number", "multipleOf": 0.5 }, "code": { "type": "string", "pattern": "(?=.*[0-9]).+" },
           "seuil": { "type": "number", "exclusiveMinimum": 0 }, "choix": { "type": "integer", "enum": [1, 2] },
           "nom": { "type": "string", "not": { "const": "x" } },
           "points": { "type": "array", "uniqueItems": true, "items": { "type": "object",
                "properties": { "x": { "type": "number" } }, "if": { "required": ["x"] }, "then": { "properties": { "y": { "type": "number" } } } } }"#,
    );
    assert_eq!(
        properties(&imported, ""),
        [
            "pas: Float",
            "code: String",
            "seuil: Float",
            "choix: Int",
            "nom: String",
            "points: Point*"
        ]
    );
    assert_eq!(properties(&imported, "Point"), ["x: Float", "y: Float"]);
    assert_eq!(
        rules(&imported),
        [
            ("pas", "multipleOf"),
            ("code", "pattern"),
            ("seuil", "exclusiveMinimum"),
            ("choix", "enum"),
            ("nom", "not"),
            ("points", "uniqueItems"),
            ("points", "if"),
        ]
    );
    assert_eq!(imported.dropped, []);
}

/// Scenario "Titre d'une propriété", and the titles of the other elements.
#[test]
fn titles() {
    let imported = import(&schema(
        r##""station": { "$ref": "#/definitions/Station", "title": "ignoré en draft-07" }, "nom": { "type": "string", "title": "Nom du réseau" }"##,
        r#""Station": { "type": "object", "title": "Station météo", "description": "Texte long",
            "properties": { "altitude": { "type": "integer", "title": "Altitude du capteur", "description": "En mètres" } } }"#,
    ));
    assert_eq!(
        title(&imported, "Station", "Reseau").as_deref(),
        Some("Station météo")
    );
    assert_eq!(
        title(&imported, "Station.altitude", "Reseau").as_deref(),
        Some("Altitude du capteur")
    );
    assert_eq!(
        title(&imported, "Reseau.nom", "Reseau").as_deref(),
        Some("Nom du réseau")
    );
    assert_eq!(title(&imported, "Reseau", "Reseau").as_deref(), None);
    // The title of a type is not that of the properties that have it.
    let imported = import(&schema(
        r##""fond": { "$ref": "#/definitions/Couleur" }, "trait": { "allOf": [{ "$ref": "#/definitions/Couleur" }], "title": "Trait" }"##,
        r#""Couleur": { "title": "Couleur", "enum": ["rouge", "vert"] }"#,
    ));
    assert_eq!(title(&imported, "Racine.fond", "Racine").as_deref(), None);
    assert_eq!(
        title(&imported, "Racine.trait", "Racine").as_deref(),
        Some("Trait")
    );
}

/// Scenario "Définition récursive", and the ways to designate a definition.
#[test]
fn references() {
    let imported = import(
        r##"{ "$schema": "https://json-schema.org/draft/2020-12/schema", "$id": "https://exemple.org/reseau.json",
            "type": "object", "properties": {
                "zone": { "$ref": "https://exemple.org/reseau.json#/$defs/Zone" },
                "lieu": { "$ref": "#/$defs/lieu~1d%C3%A9part" }, "sous_reseau": { "$ref": "#" } },
            "$defs": {
                "Zone": { "type": "object", "properties": {
                    "zones": { "type": "array", "items": { "$ref": "#/$defs/Zone" } }, "nom": { "type": "string" } } },
                "lieu/départ": { "type": "object", "properties": { "ville": { "type": "string" } } } } }"##,
    );
    assert_eq!(class_names(&imported), ["Zone", "LieuDPart"]);
    assert_eq!(
        properties(&imported, "Zone"),
        ["nom: String", "zones: Zone*"]
    );
    // The root designates itself, whatever the name chosen for it.
    let package = imported.package("essai", "Reseau");
    let own = package.classes[0]
        .references
        .iter()
        .find(|r| r.name == "sous_reseau");
    assert_eq!(own.expect("the reference").type_name, "Reseau");
    assert_whole(&imported);
    reads(
        &imported,
        r#"{ "zone": { "zones": [{ "nom": "a" }] }, "sous_reseau": { "lieu": { "ville": "Millau" } } }"#,
    );
}

/// Scenarios "Racine désignée" and "Schéma sans objet", and a schema of a list.
#[test]
fn root() {
    let imported = import(
        r##"{ "$schema": "http://json-schema.org/draft-07/schema#", "$ref": "#/definitions/Reseau",
            "definitions": { "Reseau": { "type": "object", "properties": { "nom": { "type": "string" } } } } }"##,
    );
    assert_eq!(properties(&imported, ""), ["nom: String"]);
    assert_eq!(imported.root_name.as_deref(), Some("Reseau"));

    let imported = import(
        r#"{ "$schema": "http://json-schema.org/draft-07/schema#", "type": "array", "minItems": 1,
            "items": { "type": "object", "properties": { "nom": { "type": "string" } } } }"#,
    );
    assert_eq!(imported.list.as_deref(), Some("fichier"));
    assert_eq!(properties(&imported, ""), ["fichier: Fichier*"]);
    assert_eq!(reference(&imported, "", "fichier").lower_bound, 1);
    reads_list(&imported, r#"[{ "nom": "Aigoual" }]"#);

    let start = r#""$schema": "http://json-schema.org/draft-07/schema#""#;
    for content in [
        r#""type": "string""#,
        r#""definitions": { "A": { "type": "object", "properties": { "a": {} } } }"#,
        r#""type": "array", "items": { "type": "string" }"#,
        r##""$ref": "#/definitions/absent""##,
    ] {
        let json = format!("{{ {start}, {content} }}");
        let result = import_text(json.as_bytes(), "x");
        assert!(
            matches!(result, Err(ImportError::NoObject(FileKind::Schema))),
            "{content}: {result:?}"
        );
    }
    let keys: Vec<String> = (0..10_001)
        .map(|n| format!(r#""k{n}": {{ "type": "string" }}"#))
        .collect();
    let json = schema(&keys.join(","), "");
    let result = import_text(json.as_bytes(), "x");
    assert!(matches!(
        result,
        Err(ImportError::TooManyKeys(FileKind::Schema))
    ));
}

fn reads_list(imported: &ImportedModel, json: &str) {
    assert_eq!(read_again(imported, json.as_bytes()).object_count(), 1);
}

/// Scenario "Journal".
#[test]
fn log_without_values() {
    let _lock = lock();
    let dir = tempfile::tempdir().expect("directory");
    let file = dir.path().join("reseau.schema.json");
    let json =
        r#""secret": { "type": "string", "title": "Clé secrète", "multipleOf": 2 }, "cache": {}"#;
    std::fs::write(&file, schema(json, "")).expect("write");
    let buffer = SharedBuffer::default();
    let writer = buffer.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(move || writer.clone())
        .with_ansi(false)
        .finish();
    let imported = tracing::subscriber::with_default(subscriber, || import_json(&file));
    let imported = imported.expect("a model");
    assert_eq!(super::super::root_name(&imported, &file), "Reseau");
    let log = String::from_utf8(buffer.0.lock().expect("log").clone()).expect("UTF-8");
    assert!(log.contains("classes=1") && log.contains("Schema"), "{log}");
    assert!(
        !log.contains("secret") && !log.contains("Clé") && !log.contains("cache"),
        "{log}"
    );
}
