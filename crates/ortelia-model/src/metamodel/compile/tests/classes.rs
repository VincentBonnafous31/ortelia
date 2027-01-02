//! The classes: inheritance, names, bounds of their features.

use super::*;

const EQUIPMENTS: &str = r#"{ "name": "p", "classes": [
        { "name": "Equipement", "abstract": true, "attributes": [
            { "name": "numero_serie", "type": "String" }, { "name": "modele", "type": "String" } ] },
        { "name": "Thermometre", "superClass": "Capteur", "attributes": [
            { "name": "plage_min", "type": "Float" } ] },
        { "name": "Capteur", "superClass": "Equipement", "abstract": true,
          "attributes": [ { "name": "frequence_s", "type": "Int" } ],
          "references": [ { "name": "mesures", "type": "Mesure", "upperBound": -1 } ] },
        { "name": "Camera", "superClass": "Equipement", "attributes": [
            { "name": "resolution", "type": "String" } ] },
        { "name": "Mesure", "attributes": [ { "name": "instant", "type": "DateTime" } ] },
        { "name": "Releve", "superClass": "Mesure" } ] }"#;

/// Scenario "Héritage sur trois niveaux" (the subclass is declared before its super class).
#[test]
fn inheritance_over_three_levels() {
    let model = compile_one(EQUIPMENTS).expect("compile");
    let thermometer = model.class(model.class_id("Thermometre").expect("Thermometre"));
    assert_eq!(
        names(thermometer),
        ["numero_serie", "modele", "frequence_s", "plage_min"]
    );
    let mesures = thermometer.reference("mesures").expect("mesures");
    assert_eq!(mesures.owner(), model.class_id("Capteur").expect("Capteur"));
    let ancestors: Vec<&str> = thermometer
        .ancestors()
        .map(|c| model.class(c).name())
        .collect();
    assert_eq!(ancestors, ["Capteur", "Equipement"]);
}

#[test]
fn subclass_test_and_subclass_presence() {
    let model = compile_one(EQUIPMENTS).expect("compile");
    let id = |name| model.class_id(name).expect(name);
    assert!(model.is_subclass_of(id("Thermometre"), id("Equipement")));
    assert!(model.is_subclass_of(id("Thermometre"), id("Thermometre")));
    assert!(!model.is_subclass_of(id("Camera"), id("Capteur")));
    assert!(!model.is_subclass_of(id("Equipement"), id("Capteur")));
    assert!(!model.is_subclass_of(id("Releve"), id("Equipement")));
    assert!(model.class(id("Equipement")).has_subclasses());
    assert!(!model.class(id("Camera")).has_subclasses());
}

/// Scenario "Super-classe introuvable".
#[test]
fn unknown_super_class() {
    let error = compile_one(
        r#"{ "name": "p", "classes": [ { "name": "Camera", "superClass": "Equipment" } ] }"#,
    )
    .expect_err("unknown super class");
    assert!(error.to_string().contains("Equipment"), "{error}");
}

/// Scenario "Cycle d'héritage".
#[test]
fn inheritance_cycle() {
    let error = compile_one(
        r#"{ "name": "p", "classes": [ { "name": "A", "superClass": "B" },
                                            { "name": "B", "superClass": "A" } ] }"#,
    )
    .expect_err("cycle");
    assert_eq!(
        error,
        ModelError::InheritanceCycle {
            classes: vec!["A".into(), "B".into(), "A".into()]
        }
    );
    assert_eq!(error.to_string(), "inheritance cycle: A -> B -> A");
}

/// Scenario "Attribut hérité dans deux sous-classes".
#[test]
fn inherited_attribute_has_the_same_id_in_two_subclasses() {
    let model = compile_one(EQUIPMENTS).expect("compile");
    let id = |name| model.class(model.class_id(name).expect(name));
    assert_eq!(
        id("Thermometre").attribute("numero_serie"),
        id("Camera").attribute("numero_serie")
    );
}

/// Scenarios "Attribut hérité trouvé depuis la sous-classe" and "Nom inconnu".
#[test]
fn name_lookup() {
    let model = compile_one(EQUIPMENTS).expect("compile");
    let releve = model.class(model.class_id("Releve").expect("Releve"));
    let mesure = model.class(model.class_id("Mesure").expect("Mesure"));
    assert_eq!(releve.attribute("instant"), mesure.attribute("instant"));
    assert!(releve.attribute("instant").is_some());
    assert_eq!(releve.attribute("temperature"), None);
    assert_eq!(model.class_id("Temperature"), None);
}

/// Scenario "Classe en double".
#[test]
fn duplicate_class() {
    let geo =
        package(r#"{ "name": "geo", "classes": [ { "name": "Point" }, { "name": "Point" } ] }"#);
    let error = single(Model::compile(&[geo])).expect_err("duplicate");
    assert_eq!(
        error,
        ModelError::DuplicateClass {
            name: "geo.Point".into()
        }
    );
    assert!(error.to_string().contains("Point"));
}

/// Two packages `geo` and `dessin`, each with a class `Point`, and a class `Figure` whose
/// reference `point` has for type `point_type`.
fn two_points(point_type: &str) -> Vec<ModelFile> {
    let geo = package(r#"{ "name": "geo", "classes": [ { "name": "Point" } ] }"#);
    let dessin = package(&format!(
        r#"{{ "name": "dessin", "classes": [ {{ "name": "Point" }},
                {{ "name": "Figure", "references": [
                    {{ "name": "point", "type": "{point_type}" }} ] }} ] }}"#
    ));
    vec![geo, dessin]
}

/// Scenario "Classes de même nom dans deux packages".
#[test]
fn classes_of_a_same_name_in_two_packages() {
    for (written, package) in [("geo.Point", 0), ("dessin.Point", 1)] {
        let model = Model::compile(&two_points(written)).expect("compile");
        let figure = model.class(model.class_id("Figure").expect("Figure"));
        let point = model.reference(figure.reference("point").expect("point"));
        assert_eq!(point.target(), ClassId(package), "{written}");
        assert_eq!(model.full_name(point.target()), written);
        // A homonym: the written name of each class is qualified.
        assert_eq!(model.class_name(point.target()), written);
    }
    let model = Model::compile(&two_points("geo.Point")).expect("compile");
    assert_eq!(model.class_name(ClassId(2)), "Figure");
    assert_eq!(model.find_class("dessin.Figure"), Ok(ClassId(2)));
    assert_eq!(
        model.find_class("Point"),
        Err(NameError::Ambiguous(vec![
            "dessin.Point".into(),
            "geo.Point".into()
        ]))
    );
    assert_eq!(model.find_class("Inconnue"), Err(NameError::Unknown));
    assert_eq!(model.class_id("Point"), None);
}

/// Scenario "Nom ambigu" (`metamodel`), and "Deux classes de même nom" (`qualified-names`).
#[test]
fn an_ambiguous_name_is_an_error_on_its_key() {
    let compiled = compile(&two_points("Point"), &[]);
    let expected = ModelError::AmbiguousName {
        name: "Point".into(),
        candidates: vec!["dessin.Point".into(), "geo.Point".into()],
    };
    assert_eq!(errors_of(&compiled), [&expected]);
    assert_eq!(compiled.errors[0].key, Some("type"));
    assert!(matches!(
        compiled.errors[0].site,
        Site::Feature {
            list: FeatureList::References,
            index: 0,
            ..
        }
    ));
    let message = expected.to_string();
    for part in ["`Point`", "`dessin.Point`", "`geo.Point`"] {
        assert!(message.contains(part), "{message}");
    }

    // A super class, then the type of an attribute and the base type of a data type.
    let super_class = package(
        r#"{ "name": "p", "packages": [
                { "name": "a", "classes": [ { "name": "X" } ],
                  "enums": [ { "name": "E", "literals": [ { "name": "L" } ] } ],
                  "dataTypes": [ { "name": "Texte", "baseType": "String" } ] },
                { "name": "b", "classes": [ { "name": "X" } ],
                  "enums": [ { "name": "E", "literals": [ { "name": "L" } ] } ],
                  "dataTypes": [ { "name": "Texte", "baseType": "String" } ] } ],
              "classes": [ { "name": "Y", "superClass": "X",
                  "attributes": [ { "name": "e", "type": "E" }, { "name": "t", "type": "b.Texte" } ] } ],
              "dataTypes": [ { "name": "Code", "baseType": "Texte" } ] }"#,
    );
    let compiled = compile(&[super_class], &[]);
    let found: Vec<(Option<&str>, &ModelError)> = compiled
        .errors
        .iter()
        .map(|error| (error.key, &error.error))
        .collect();
    let ambiguous = |name: &str, candidates: [&str; 2]| ModelError::AmbiguousName {
        name: name.into(),
        candidates: candidates.map(String::from).to_vec(),
    };
    assert_eq!(
        found,
        [
            (
                Some("baseType"),
                &ambiguous("Texte", ["p.a.Texte", "p.b.Texte"])
            ),
            (Some("superClass"), &ambiguous("X", ["p.a.X", "p.b.X"])),
            (Some("type"), &ambiguous("E", ["p.a.E", "p.b.E"])),
        ]
    );
    // The qualified type resolves.
    let model = &compiled.model;
    let y = model.class(model.class_id("Y").expect("Y"));
    assert_eq!(names(y), ["t"]);
    assert_eq!(
        model.find_enum("E"),
        Err(NameError::Ambiguous(vec!["p.a.E".into(), "p.b.E".into()]))
    );
    let b_e = model.find_enum("b.E").expect("b.E");
    assert_eq!(model.enum_full_name(b_e), "p.b.E");
    assert_eq!(model.enum_name(b_e), "b.E");
}

/// Scenario "Type de donnée nommé comme un type de base".
#[test]
fn a_data_type_named_like_a_base_type() {
    let annuaire = package(
        r#"{ "name": "annuaire",
                "dataTypes": [ { "name": "String", "baseType": "String", "maxLength": 3 } ],
                "classes": [ { "name": "Personne", "attributes": [
                    { "name": "nom", "type": "String" },
                    { "name": "code", "type": "annuaire.String" } ] } ] }"#,
    );
    let model = Model::compile(&[annuaire]).expect("compile");
    let person = model.class(model.class_id("Personne").expect("Personne"));
    let nom = model.attribute(person.attribute("nom").expect("nom"));
    assert_eq!(
        (nom.attr_type(), nom.facets().is_none()),
        (AttrType::String, true)
    );
    let code = model.attribute(person.attribute("code").expect("code"));
    assert_eq!(code.facets().and_then(|f| f.max_length()), Some(3));
}

/// Scenario "Packages imbriqués" (`qualified-names`).
#[test]
fn nested_packages_make_the_full_name() {
    let rh = package(
        r#"{ "name": "rh", "packages": [ { "name": "paie", "classes": [
                { "name": "Bulletin" } ] } ],
              "classes": [ { "name": "Salarie", "references": [
                { "name": "bulletins", "type": "paie.Bulletin", "upperBound": -1 } ] } ] }"#,
    );
    let model = Model::compile(&[rh]).expect("compile");
    let bulletin = model.find_class("rh.paie.Bulletin").expect("Bulletin");
    assert_eq!(model.full_name(bulletin), "rh.paie.Bulletin");
    assert_eq!(model.class_name(bulletin), "Bulletin");
    assert_eq!(model.find_class("paie.Bulletin"), Ok(bulletin));
}

/// Scenario "Attribut qui redéclare un attribut hérité".
#[test]
fn redeclared_inherited_attribute() {
    let json = EQUIPMENTS.replace(
        r#"{ "name": "plage_min", "type": "Float" }"#,
        r#"{ "name": "plage_min", "type": "Float" }, { "name": "modele", "type": "String" }"#,
    );
    let error = compile_one(&json).expect_err("redeclared");
    assert_eq!(
        error,
        ModelError::DuplicateFeature {
            name: "modele".into(),
            class: "Thermometre".into(),
            declared_in: "Equipement".into()
        }
    );
    let message = error.to_string();
    assert!(message.contains("modele") && message.contains("Thermometre"));
    assert!(message.contains("Equipement"));
}

#[test]
fn reference_with_the_name_of_an_attribute() {
    let error = compile_one(
        r#"{ "name": "p", "classes": [ { "name": "A",
                "attributes": [ { "name": "x", "type": "Int" } ],
                "references": [ { "name": "x", "type": "A" } ] } ] }"#,
    )
    .expect_err("duplicate");
    assert!(
        matches!(error, ModelError::DuplicateFeature { .. }),
        "{error}"
    );
}

/// The class `Station`, whose only attribute is `attribute`.
fn station(attribute: &str) -> Result<Model, ModelError> {
    compile_one(&format!(
        r#"{{ "name": "p", "classes": [ {{ "name": "Station", "attributes": [ {attribute} ] }} ] }}"#
    ))
}

/// Scenarios "Liste de textes", "Bornes d'une liste de valeurs", "Valeurs distinctes déclarées",
/// "Par défaut" and "Attribut à une valeur".
#[test]
fn attribute_with_several_values() {
    let model = station(r#"{ "name": "tags", "type": "String", "upperBound": -1 }"#).expect("list");
    let tags = &model.classes()[0].attributes()[0];
    assert!(tags.is_many() && !tags.is_required() && !tags.is_unique());
    assert_eq!((tags.lower_bound(), tags.upper_bound()), (0, None));
    assert_eq!(tags.attr_type(), AttrType::String);

    let model = station(
        r#"{ "name": "tags", "type": "String", "lowerBound": 2, "upperBound": 5, "unique": true }"#,
    )
    .expect("bounded list");
    let tags = &model.classes()[0].attributes()[0];
    assert!(tags.is_many() && tags.is_required() && tags.is_unique());
    assert_eq!((tags.lower_bound(), tags.upper_bound()), (2, Some(5)));

    // `unique` has no effect on a single value: a constraint warns of it, the compilation does not.
    let model = station(r#"{ "name": "nom", "type": "String", "unique": true }"#).expect("single");
    let nom = &model.classes()[0].attributes()[0];
    assert!(!nom.is_many());
    assert_eq!((nom.lower_bound(), nom.upper_bound()), (0, Some(1)));
}

/// Scenarios "Identifiant à plusieurs valeurs", "Valeur par défaut d'une liste", "Attribut de
/// borne inférieure 2" and "Attribut de borne supérieure nulle".
#[test]
fn attribute_with_faulty_bounds_or_list() {
    for (attribute, cited) in [
        (
            r#"{ "name": "codes", "type": "String", "upperBound": -1, "identifier": true }"#,
            ["Station", "codes", "identifier"],
        ),
        (
            r#"{ "name": "tags", "type": "String", "upperBound": -1, "defaultValue": "cote" }"#,
            ["Station", "tags", "default value"],
        ),
        (
            r#"{ "name": "nom", "type": "String", "lowerBound": 2 }"#,
            ["Station", "nom", "lowerBound 2"],
        ),
        (
            r#"{ "name": "nom", "type": "String", "upperBound": 0 }"#,
            ["Station", "nom", "upperBound 0"],
        ),
    ] {
        let message = station(attribute).expect_err(attribute).to_string();
        assert!(cited.iter().all(|part| message.contains(part)), "{message}");
    }
}

/// The test model of the weather network (task 1.4).
#[test]
fn weather_network_model() {
    let model = Model::compile(&[test_file("reseau-meteo/reseau.model.json")]).expect("compile");
    let class = |name| model.class(model.class_id(name).expect(name));
    let ancestors: Vec<&str> = class("Thermometre")
        .ancestors()
        .map(|c| model.class(c).name())
        .collect();
    assert_eq!(ancestors, ["Capteur", "Equipement"]);
    assert_eq!(
        class("Thermometre").attribute("numero_serie"),
        class("Camera").attribute("numero_serie")
    );
    // `Code` is a data type derived from String.
    assert_eq!(
        class("Station").attributes()[0].attr_type(),
        AttrType::String
    );
    // `annotations` is declared in `Mesure`, so `Lacune` has it too.
    assert!(class("Lacune").reference("annotations").is_some());
    let emprise = model.reference(class("ZoneAlerte").reference("emprise").expect("emprise"));
    assert!(!emprise.is_many());
    assert!(model.class(emprise.target()).is_abstract());
}

/// Scenario "Attribut obligatoire", and required attributes inherited by a subclass.
#[test]
fn required_attributes() {
    let model = compile_one(
        r#"{ "name": "p", "classes": [
                { "name": "Personne", "attributes": [
                    { "name": "nom", "type": "String", "lowerBound": 1 },
                    { "name": "prenom", "type": "String" } ] },
                { "name": "Salarie", "superClass": "Personne", "attributes": [
                    { "name": "matricule", "type": "String", "lowerBound": 1 },
                    { "name": "poste", "type": "String", "lowerBound": 0 } ] } ] }"#,
    )
    .expect("compile");
    let person = model.class(model.class_id("Personne").expect("Personne"));
    let nom = person.attribute("nom").expect("nom");
    assert!(model.attribute(nom).is_required());
    assert!(
        !model
            .attribute(person.attribute("prenom").expect("prenom"))
            .is_required()
    );
    assert_eq!(person.required_attributes(), [nom]);
    let employee = model.class(model.class_id("Salarie").expect("Salarie"));
    let matricule = employee.attribute("matricule").expect("matricule");
    assert_eq!(employee.required_attributes(), [nom, matricule]);
}

/// Compiles a class `A` with one reference `r` of the given bounds.
fn reference_bounds(lower: i32, upper: i32) -> Result<Model, ModelError> {
    compile_one(&format!(
        r#"{{ "name": "p", "classes": [ {{ "name": "A", "references": [
                {{ "name": "r", "type": "A", "lowerBound": {lower}, "upperBound": {upper} }} ] }} ] }}"#
    ))
}

fn assert_invalid_bounds(result: Result<Model, ModelError>, feature: &str, lower: i32, upper: i32) {
    let error = result.expect_err("invalid bounds");
    assert_eq!(
        error,
        ModelError::InvalidBounds {
            class: "A".into(),
            feature: feature.into(),
            lower,
            upper
        }
    );
    let message = error.to_string();
    assert!(
        message.contains(&format!("A.{feature}"))
            && message.contains(&format!("lowerBound {lower}"))
            && message.contains(&format!("upperBound {upper}")),
        "{message}"
    );
}

/// Scenarios "Borne inférieure négative", "Bornes inversées" and "Borne supérieure nulle".
#[test]
fn invalid_reference_bounds() {
    assert_invalid_bounds(reference_bounds(-1, 1), "r", -1, 1);
    assert_invalid_bounds(reference_bounds(3, 2), "r", 3, 2);
    assert_invalid_bounds(reference_bounds(0, 0), "r", 0, 0);
    assert_invalid_bounds(reference_bounds(0, -2), "r", 0, -2);
    for (lower, upper) in [(0, 1), (1, 1), (0, -1), (2, -1), (2, 5)] {
        assert!(reference_bounds(lower, upper).is_ok(), "{lower}..{upper}");
    }
}

/// Scenario "Attribut de borne inférieure 2", and a negative lower bound.
#[test]
fn invalid_attribute_bounds() {
    for lower in [2, -1] {
        let result = compile_one(&format!(
            r#"{{ "name": "p", "classes": [ {{ "name": "A", "attributes": [
                    {{ "name": "x", "type": "Int", "lowerBound": {lower} }} ] }} ] }}"#
        ));
        assert_invalid_bounds(result, "x", lower, 1);
    }
}

/// Scenario "Texte d'un littéral": the name designates it, the text is that of the data files.
#[test]
fn text_of_a_literal() {
    let model = compile_one(
        r#"{ "name": "p",
            "enums": [ { "name": "Etat", "literals": [
                { "name": "en_cours", "literal": "en-cours" }, { "name": "clos" } ] } ],
            "classes": [ { "name": "A", "attributes": [
                { "name": "etat", "type": "Etat", "defaultValue": "en_cours" } ] } ] }"#,
    )
    .expect("valid");
    let etat = model.find_enum("Etat").expect("Etat");
    let etat = model.enum_type(etat);
    assert_eq!(etat.literals(), ["en_cours", "clos"]);
    assert_eq!(
        [etat.text(0), etat.text(1)],
        [Some("en-cours"), Some("clos")]
    );
    assert_eq!(etat.literal_of_text("en-cours"), Some(0));
    assert_eq!(etat.literal_of_text("en_cours"), None);
    assert_eq!(etat.literal("en-cours"), None);
}

/// Scenario "Texte en double", the text declared by the one or by the other.
#[test]
fn duplicate_text_of_a_literal() {
    for literals in [
        r#"{ "name": "en_cours" }, { "name": "actif", "literal": "en_cours" }"#,
        r#"{ "name": "actif", "literal": "en_cours" }, { "name": "en_cours" }"#,
    ] {
        let error = compile_one(&format!(
            r#"{{ "name": "p", "enums": [ {{ "name": "Etat", "literals": [ {literals} ] }} ] }}"#
        ))
        .expect_err("duplicate text");
        let expected = ModelError::DuplicateLiteralText {
            enum_name: "Etat".into(),
            text: "en_cours".into(),
        };
        assert_eq!(error, expected);
        let message = error.to_string();
        assert!(
            message.contains("Etat") && message.contains("en_cours"),
            "{message}"
        );
    }
}

/// Scenario "Littéral en double".
#[test]
fn duplicate_literal() {
    let error = compile_one(
        r#"{ "name": "p", "enums": [ { "name": "Qualite", "literals": [
                { "name": "BONNE" }, { "name": "DOUTEUSE" }, { "name": "BONNE" } ] } ] }"#,
    )
    .expect_err("duplicate literal");
    assert_eq!(
        error,
        ModelError::DuplicateLiteral {
            enum_name: "Qualite".into(),
            literal: "BONNE".into()
        }
    );
    let message = error.to_string();
    assert!(
        message.contains("Qualite") && message.contains("BONNE"),
        "{message}"
    );
}

#[test]
fn unknown_reference_type() {
    let error = compile_one(
        r#"{ "name": "p", "classes": [ { "name": "A",
                "references": [ { "name": "items", "type": "Item", "upperBound": -1 } ] } ] }"#,
    )
    .expect_err("unknown type");
    assert!(error.to_string().contains("Item"));
}
