//! The units read in the data (requirement "Unité déclarée sur un conteneur").

use super::*;
use crate::metamodel::UnitFrom;

/// A class `Releve`, whose attribute `valeur` declares `unit`, in a class `Capteur`.
fn readings(unit: &str) -> Result<Model, ModelError> {
    compile_one(&format!(
        r#"{{ "name": "p",
            "classes": [
                {{ "name": "Releve", "attributes": [
                    {{ "name": "valeur", "type": "Mesure", {unit} }} ] }},
                {{ "name": "Fin", "superClass": "Releve" }},
                {{ "name": "Equipement", "attributes": [ {{ "name": "unite", "type": "String" }} ] }},
                {{ "name": "Capteur", "superClass": "Equipement", "attributes": [
                    {{ "name": "frequence_s", "type": "Int" }},
                    {{ "name": "symboles", "type": "String", "upperBound": -1 }} ],
                    "references": [ {{ "name": "releves", "type": "Releve", "upperBound": -1 }} ] }} ],
            "dataTypes": [ {{ "name": "Mesure", "baseType": "Float", "unit": "m" }} ] }}"#
    ))
}

fn unit_from(of: &str, path: &str) -> String {
    format!(r#""unitFrom": {{ "of": "{of}", "path": "{path}" }}"#)
}

/// Scenario "Unité du capteur": on an inherited attribute, for a subclass too, and rather than the
/// unit of the data type.
#[test]
fn unit_of_the_sensor() {
    let model = readings(&unit_from("Capteur", "unite")).expect("compile");
    let class = |name| model.class(model.class_id(name).expect(name));
    let expected = UnitFrom {
        class: class("Capteur").id(),
        attr: class("Equipement").attribute("unite").expect("unite"),
    };
    for name in ["Releve", "Fin"] {
        let value = &class(name).attributes()[0];
        assert_eq!(value.unit_from(), Some(expected), "{name}");
        assert_eq!(value.unit(), None);
    }
    assert_eq!(class("Capteur").attributes()[0].unit_from(), None);
}

/// Scenarios "Attribut absent", "Attribut qui n'est pas un texte" and "Unité lue dans une liste", and
/// an unknown class.
#[test]
fn faulty_unit() {
    for (of, path, cited) in [
        ("Capteur", "unites", "unites"),
        ("Capteur", "frequence_s", "frequence_s"),
        ("Capteur", "symboles", "symboles"),
        ("Capteurs", "unite", "Capteurs"),
    ] {
        let error = readings(&unit_from(of, path)).expect_err(cited);
        let message = error.to_string();
        assert!(
            message.contains(cited) && message.contains(of) && message.contains("valeur"),
            "{message}"
        );
    }
}

/// Scenario "Deux unités".
#[test]
fn two_units() {
    let both = format!(r#""unit": "K", {}"#, unit_from("Capteur", "unite"));
    let error = readings(&both).expect_err("two units");
    assert_eq!(
        error,
        ModelError::TwoUnits {
            class: "Releve".into(),
            attribute: "valeur".into(),
        }
    );
}
