//! Tests of the module `labels`.

use super::*;
use ortelia_config::AppFile;
use ortelia_model::metamodel::ModelFile;

/// `Employe` inherits from `Personne`.
const MODEL: &str = r#"{ "formatVersion": "0.11", "packages": [ { "name": "p",
        "classes": [
          { "name": "Racine", "references": [
              { "name": "employes", "type": "Employe", "upperBound": -1 } ] },
          { "name": "Personne", "attributes": [
              { "name": "nom", "type": "String" }, { "name": "prenom", "type": "String" } ] },
          { "name": "Employe", "superClass": "Personne", "attributes": [
              { "name": "situation", "type": "Situation" } ] } ],
        "enums": [ { "name": "Situation", "literals": [ { "name": "MARIE" }, { "name": "VEUF" } ] } ] } ] }"#;

fn model() -> Model {
    Model::compile(&[ModelFile::parse(MODEL).expect("parse")]).expect("compile")
}

/// The labels of an `app.json`, each one given by its name, its language and its text: that
/// of the element `name` (`name/Class` for the subclass `Class`), or the text of key `name` for
/// a name that starts with `-`.
fn labels(model: &Model, labels: &[(&str, &str, &str)]) -> Labels {
    let labels: Vec<String> = (labels.iter())
        .map(|(name, lang, text)| {
            let kind = match (name.strip_prefix('-'), name.split_once('/')) {
                (Some(key), _) => format!(r#""_type_": "TextLabel", "key": "{key}""#),
                (None, Some((name, class))) => {
                    format!(r#""_type_": "ElementLabel", "element": "{name}", "class": "{class}""#)
                }
                (None, None) => format!(r#""_type_": "ElementLabel", "element": "{name}""#),
            };
            format!(r#"{{ {kind}, "texts": [ {{ "lang": "{lang}", "text": "{text}" }} ] }}"#)
        })
        .collect();
    let labels = labels.join(", ");
    let text = format!(
        r#"{{ "formatVersion": "0.66", "id": "a", "name": "A", "presentations": {{}}, "icons": {{}}, "styles": {{}}, "actions": {{}},
                 "labels": {{ "languages": [{{ "code": "fr" }}, {{ "code": "en" }}],
                     "items": [ {labels} ] }},
                 "model": {{ "file": "m.model.json", "root": "Racine" }},
                 "window": {{ "content": {{ "_type_": "View", "id": "v",
                     "widget": {{ "_type_": "Table", "data": "/employes" }} }} }} }}"#
    );
    AppFile::parse(&text)
        .expect("parse")
        .check(model)
        .expect("check")
        .labels
}

fn ids(model: &Model) -> (ClassId, ClassId, AttrId) {
    let personne = model.class_id("Personne").expect("Personne");
    let employe = model.class_id("Employe").expect("Employe");
    let nom = model.class(personne).attribute("nom").expect("nom");
    (personne, employe, nom)
}

/// Scenario "Sous-classe qui renomme".
#[test]
fn subclass_that_renames() {
    let model = model();
    let labels = labels(
        &model,
        &[
            ("Personne.nom", "fr", "Nom"),
            ("Personne.nom/Employe", "fr", "Nom d'usage"),
        ],
    );
    let (personne, employe, nom) = ids(&model);
    let mut lookup = LabelLookup::new(&labels, &model, "fr");
    assert_eq!(lookup.attribute(employe, nom), "Nom d'usage");
    assert_eq!(lookup.attribute(personne, nom), "Nom");
    assert!(lookup.missing().is_empty());
}

/// Scenario "Libellé de la classe mère".
#[test]
fn label_of_the_super_class() {
    let model = model();
    let labels = labels(&model, &[("Personne.nom", "fr", "Nom")]);
    let (_, employe, nom) = ids(&model);
    assert_eq!(
        LabelLookup::new(&labels, &model, "fr").attribute(employe, nom),
        "Nom"
    );
}

/// Scenarios "Aucun libellé" and "Libellé dans l'autre langue seulement": the key of the
/// class shown, between `#`, even when another language has a label.
#[test]
fn missing_label() {
    // Reaches `warn!("missing label")`, which another test captures: see `lock_log_tests`.
    let _lock = crate::test_support::lock_log_tests();
    let model = model();
    let labels = labels(&model, &[("Personne.prenom", "en", "First")]);
    let (personne, employe, _) = ids(&model);
    let prenom = model.class(personne).attribute("prenom").expect("prenom");
    let mut lookup = LabelLookup::new(&labels, &model, "fr");
    assert_eq!(lookup.attribute(personne, prenom), "#Personne.prenom#");
    assert_eq!(lookup.attribute(employe, prenom), "#Employe.prenom#");
    assert_eq!(lookup.missing(), ["Personne.prenom", "Employe.prenom"]);
    assert_eq!(
        LabelLookup::new(&labels, &model, "en").attribute(personne, prenom),
        "First"
    );
}

/// The literals of an enum, found or missing; each missing key is recorded once.
#[test]
fn literals() {
    let _lock = crate::test_support::lock_log_tests();
    let model = model();
    let labels = labels(&model, &[("Situation.MARIE", "fr", "Marié(e)")]);
    let employe = model.class_id("Employe").expect("Employe");
    let situation = model.class(employe).attribute("situation").expect("attr");
    let ortelia_model::metamodel::AttrType::Enum(id) = model.attribute(situation).attr_type()
    else {
        panic!("enum")
    };
    let mut lookup = LabelLookup::new(&labels, &model, "fr");
    assert_eq!(lookup.literal(id, 0), "Marié(e)");
    assert_eq!(lookup.literal(id, 1), "#Situation.VEUF#");
    assert_eq!(lookup.literal(id, 1), "#Situation.VEUF#");
    assert_eq!(lookup.missing(), ["Situation.VEUF"]);
}

/// A text, found or missing; a missing key looked up twice is recorded once. Scenario "Élément
/// cité comme un texte": a key does not designate an element.
#[test]
fn texts() {
    let _lock = crate::test_support::lock_log_tests();
    let model = model();
    let labels = labels(
        &model,
        &[("-aide", "fr", "Aide"), ("Personne", "fr", "Une personne")],
    );
    let mut lookup = LabelLookup::new(&labels, &model, "fr");
    assert_eq!(lookup.key("aide"), "Aide");
    assert_eq!(lookup.key("Personne"), "#Personne#");
    assert_eq!(lookup.key("Personne"), "#Personne#");
    assert_eq!(lookup.missing(), ["Personne"]);
    assert_eq!(lookup.class(ids(&model).0), "Une personne");
}

/// The unit follows the label between parentheses.
#[test]
fn label_with_unit() {
    assert_eq!(with_unit("Taille".into(), Some("m")), "Taille (m)");
    assert_eq!(with_unit("Nom".into(), None), "Nom");
}

/// Scenario "Nom qualifié" (`labels`): two classes `Personne`, each with its own labels;
/// the key of a missing label is the written name.
#[test]
fn qualified_keys() {
    let _lock = crate::test_support::lock_log_tests();
    let text = r#"{ "formatVersion": "0.11", "packages": [
            { "name": "annuaire", "classes": [
                { "name": "Racine", "references": [
                    { "name": "employes", "type": "rh.Personne", "upperBound": -1 } ] },
                { "name": "Personne", "attributes": [ { "name": "nom", "type": "String" } ] } ],
              "enums": [ { "name": "Etat", "literals": [ { "name": "ACTIF" } ] } ] },
            { "name": "rh", "classes": [
                { "name": "Personne", "attributes": [ { "name": "nom", "type": "String" } ] } ],
              "enums": [ { "name": "Etat", "literals": [ { "name": "ACTIF" } ] } ] } ] }"#;
    let model = Model::compile(&[ModelFile::parse(text).expect("parse")]).expect("compile");
    let labels = labels(
        &model,
        &[
            ("rh.Personne", "fr", "Salarié"),
            ("rh.Personne.nom", "fr", "Nom du salarié"),
            ("rh.Etat.ACTIF", "fr", "En poste"),
        ],
    );
    let rh = model.find_class("rh.Personne").expect("rh.Personne");
    let annuaire = model.find_class("annuaire.Personne").expect("annuaire");
    let nom = |class: ClassId| model.class(class).attribute("nom").expect("nom");
    let etat = |name: &str| model.find_enum(name).expect("Etat");
    let mut lookup = LabelLookup::new(&labels, &model, "fr");
    assert_eq!(lookup.class(rh), "Salarié");
    assert_eq!(lookup.class_label(rh), "Salarié");
    assert_eq!(lookup.attribute(rh, nom(rh)), "Nom du salarié");
    assert_eq!(lookup.literal(etat("rh.Etat"), 0), "En poste");
    // Without label: the written names, qualified.
    assert_eq!(lookup.class(annuaire), "annuaire.Personne");
    assert_eq!(
        lookup.attribute(annuaire, nom(annuaire)),
        "#annuaire.Personne.nom#"
    );
    assert_eq!(
        lookup.literal(etat("annuaire.Etat"), 0),
        "#annuaire.Etat.ACTIF#"
    );
}
