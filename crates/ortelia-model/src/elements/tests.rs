//! Tests of the correspondence of the elements of two models (design D209 of the preview).

use super::*;
use crate::metamodel::ModelFile;
use crate::test_support::{compiled, declared};

/// The name of the attribute that `class.attr` of `old` corresponds to in `new`.
fn attribute<'m>(
    map: &ElementMap,
    (old, new): (&Model, &'m Model),
    class: &str,
    attr: &str,
) -> Option<&'m str> {
    let class = old.class_id(class).expect("class");
    let attr = old.class(class).attribute(attr).expect("attribute");
    Some(new.attribute(map.attribute(class, attr)?).name())
}

/// A model of one class `Personne` with attributes of type `String`.
fn person(attributes: &[&str]) -> std::sync::Arc<Model> {
    let attributes: Vec<String> = (attributes.iter())
        .map(|name| format!(r#"{{ "name": "{name}", "type": "String" }}"#))
        .collect();
    compiled(&format!(
        r#""classes": [ {{ "name": "Personne", "attributes": [ {} ] }} ]"#,
        attributes.join(", ")
    ))
}

/// Without objects, the names alone: an attribute renamed is another one.
#[test]
fn by_names_alone() {
    let (old, new) = (person(&["nom", "surnom"]), person(&["pseudo", "nom"]));
    let none = ModelElements::default();
    let map = ElementMap::new((&old, &none), (&new, &none));
    let models = (&*old, &*new);
    assert_eq!(attribute(&map, models, "Personne", "nom"), Some("nom"));
    assert_eq!(attribute(&map, models, "Personne", "surnom"), None);
}

/// Scenario "Attribut renommé": the same object, whatever its name.
#[test]
fn by_object_first() {
    let (old, new) = (person(&["nom", "surnom"]), person(&["pseudo", "nom"]));
    let before = declared(&old, &[("Personne", 1), ("Personne.surnom", 2)]);
    let after = declared(&new, &[("Personne", 1), ("Personne.pseudo", 2)]);
    let map = ElementMap::new((&old, &before), (&new, &after));
    let models = (&*old, &*new);
    assert_eq!(
        attribute(&map, models, "Personne", "surnom"),
        Some("pseudo")
    );
    assert_eq!(attribute(&map, models, "Personne", "nom"), Some("nom"));
}

/// Two attributes that exchange their names keep their values.
#[test]
fn names_exchanged() {
    let (old, new) = (person(&["a", "b"]), person(&["b", "a"]));
    let before = declared(&old, &[("Personne.a", 1), ("Personne.b", 2)]);
    let after = declared(&new, &[("Personne.b", 1), ("Personne.a", 2)]);
    let map = ElementMap::new((&old, &before), (&new, &after));
    let models = (&*old, &*new);
    assert_eq!(attribute(&map, models, "Personne", "a"), Some("b"));
    assert_eq!(attribute(&map, models, "Personne", "b"), Some("a"));
}

/// An attribute deleted whose name another one takes: the name does not win over the object.
#[test]
fn name_taken_by_another_attribute() {
    let (old, new) = (person(&["a", "b"]), person(&["a"]));
    let before = declared(&old, &[("Personne.a", 1), ("Personne.b", 2)]);
    let after = declared(&new, &[("Personne.a", 2)]);
    let map = ElementMap::new((&old, &before), (&new, &after));
    let models = (&*old, &*new);
    assert_eq!(attribute(&map, models, "Personne", "a"), None);
    assert_eq!(attribute(&map, models, "Personne", "b"), Some("a"));
}

/// Scenario "Classe renommée": its features follow it.
#[test]
fn class_renamed() {
    let old = person(&["nom"]);
    let new = compiled(
        r#""classes": [ { "name": "Individu", "attributes": [
            { "name": "nom", "type": "String" } ] } ]"#,
    );
    let before = declared(&old, &[("Personne", 1)]);
    let after = declared(&new, &[("Individu", 1)]);
    let map = ElementMap::new((&old, &before), (&new, &after));
    let class = old.class_id("Personne").expect("class");
    assert_eq!(map.class(class), new.class_id("Individu"));
    let models = (&*old, &*new);
    assert_eq!(attribute(&map, models, "Personne", "nom"), Some("nom"));
}

/// Scenario "Attribut remonté dans une super-classe": another object, found by its name among
/// the inherited attributes.
#[test]
fn attribute_moved_to_the_super_class() {
    let old = compiled(
        r#""classes": [ { "name": "Base" }, { "name": "Personne", "superClass": "Base",
            "attributes": [ { "name": "nom", "type": "String" } ] } ]"#,
    );
    let new = compiled(
        r#""classes": [ { "name": "Base", "attributes": [ { "name": "nom", "type": "String" } ] },
            { "name": "Personne", "superClass": "Base" } ]"#,
    );
    let before = declared(&old, &[("Base", 1), ("Personne", 2), ("Personne.nom", 3)]);
    let after = declared(&new, &[("Base", 1), ("Personne", 2), ("Base.nom", 4)]);
    let map = ElementMap::new((&old, &before), (&new, &after));
    let models = (&*old, &*new);
    assert_eq!(attribute(&map, models, "Personne", "nom"), Some("nom"));
}

/// The literals by their object, then by their name.
#[test]
fn literals() {
    let of = |literals: &str| {
        compiled(&format!(
            r#""enums": [ {{ "name": "Etat", "literals": [ {literals} ] }} ]"#
        ))
    };
    let old = of(r#"{ "name": "A" }, { "name": "B" }, { "name": "C" }"#);
    let new = of(r#"{ "name": "C" }, { "name": "Z" }"#);
    let before = declared(&old, &[("Etat", 1), ("Etat.A", 2), ("Etat.B", 3)]);
    let after = declared(&new, &[("Etat", 1), ("Etat.Z", 2)]);
    let map = ElementMap::new((&old, &before), (&new, &after));
    let id = old.enum_id("Etat").expect("enum");
    assert_eq!(map.enum_type(id), new.enum_id("Etat"));
    assert_eq!(map.literal(id, 0), Some(1), "renamed");
    assert_eq!(map.literal(id, 1), None, "deleted");
    assert_eq!(map.literal(id, 2), Some(0), "by its name");
}

/// The elements of an application opened before the edition: by their names.
#[test]
fn elements_by_names() {
    let (application, edited) = (person(&["nom", "age"]), person(&["age", "nom"]));
    let names = [("Personne", 1), ("Personne.nom", 2), ("Personne.age", 3)];
    let elements = ModelElements::by_names(&application, (&edited, &declared(&edited, &names)));
    assert_eq!(elements, declared(&application, &names));
}

/// Scenario "Modèle rechargé": `nom` was renamed `titre`, not saved; the model read again has
/// new objects, and the elements kept from the renamed model designate them.
#[test]
fn elements_read_again() {
    let (saved, renamed) = (person(&["nom"]), person(&["titre", "ajout"]));
    let before = declared(&saved, &[("Personne", 1), ("Personne.nom", 2)]);
    let followed = declared(
        &renamed,
        &[
            ("Personne", 1),
            ("Personne.titre", 2),
            ("Personne.ajout", 3),
        ],
    );
    let read = declared(&saved, &[("Personne", 11), ("Personne.nom", 12)]);
    let again = followed.read_again((&saved, &before), (&saved, &read));
    assert_eq!(
        again,
        declared(&renamed, &[("Personne", 11), ("Personne.titre", 12)])
    );
    let map = ElementMap::new((&renamed, &again), (&saved, &read));
    let models = (&*renamed, &*saved);
    assert_eq!(attribute(&map, models, "Personne", "titre"), Some("nom"));
    assert_eq!(attribute(&map, models, "Personne", "ajout"), None);
}

// --- Names ---

/// A model whose packages `annuaire` and `rh` each declare a class `Personne`.
fn homonyms() -> Model {
    let text = r#"{ "formatVersion": "0.9", "packages": [
        { "name": "annuaire", "classes": [
            { "name": "Racine", "references": [
                { "name": "salaries", "type": "Salarie", "upperBound": -1 } ] },
            { "name": "Personne", "attributes": [ { "name": "nom", "type": "String" } ] },
            { "name": "Salarie", "superClass": "annuaire.Personne" } ],
          "enums": [ { "name": "Etat", "literals": [ { "name": "ACTIF" }, { "name": "PARTI" } ] } ] },
        { "name": "rh", "classes": [
            { "name": "Personne", "attributes": [
                { "name": "nom", "type": "String" },
                { "name": "matricule", "type": "String" } ] } ] } ] }"#;
    Model::compile(&[ModelFile::parse(text).expect("parse")]).expect("compile")
}

/// A class, a feature and a literal, by a suffix or by the full name; an inherited attribute has
/// only the name of the class that declares it, and an enum none.
#[test]
fn elements_by_name() {
    let model = homonyms();
    let names = ElementNames::new(&model);
    let class = |name: &str| model.find_class(name).expect("class");
    let attr = |owner: &str, name: &str| model.class(class(owner)).attribute(name).expect("attr");
    let etat = model.find_enum("Etat").expect("Etat");
    let salaries = model.class(class("Racine")).reference("salaries");
    for (name, element) in [
        ("Racine", Element::Class(class("Racine"))),
        ("annuaire.Racine", Element::Class(class("Racine"))),
        ("rh.Personne", Element::Class(class("rh.Personne"))),
        (
            "Racine.salaries",
            Element::Reference(salaries.expect("salaries")),
        ),
        (
            "rh.Personne.nom",
            Element::Attribute(attr("rh.Personne", "nom")),
        ),
        (
            "Personne.matricule",
            Element::Attribute(attr("rh.Personne", "matricule")),
        ),
        ("Etat.PARTI", Element::Literal(etat, 1)),
        ("annuaire.Etat.ACTIF", Element::Literal(etat, 0)),
    ] {
        assert_eq!(names.find(name), Ok(element), "{name}");
    }
    for name in ["Salarie.nom", "Etat", "Etat.ABSENT", "p.Racine", ""] {
        assert_eq!(names.find(name), Err(NameError::Unknown), "{name}");
    }
}

/// A name that fits two elements: their full names, sorted.
#[test]
fn ambiguous_element() {
    let model = homonyms();
    let names = ElementNames::new(&model);
    for (name, candidates) in [
        ("Personne", ["annuaire.Personne", "rh.Personne"]),
        ("Personne.nom", ["annuaire.Personne.nom", "rh.Personne.nom"]),
    ] {
        let candidates = candidates.map(str::to_owned).to_vec();
        assert_eq!(names.find(name), Err(NameError::Ambiguous(candidates)));
    }
}
