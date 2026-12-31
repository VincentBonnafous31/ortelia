//! The geographic coordinates (requirement "Coordonnée géographique").

use super::*;
use crate::metamodel::Coordinate;

/// A class `Station`, whose attribute `latitude` declares `attribute`, of a data type `Latitude`
/// that declares `data_type`.
fn station(attribute: &str, data_type: &str) -> Result<Model, ModelError> {
    compile_one(&format!(
        r#"{{ "name": "p",
            "classes": [ {{ "name": "Station", "attributes": [
                {{ "name": "latitude", "type": "Latitude" {attribute} }} ] }} ],
            "dataTypes": [ {{ "name": "Latitude", "coordinate": "latitude" {data_type} }} ] }}"#
    ))
}

/// Scenario "Latitude": the unit is that of the type, or that of the attribute.
#[test]
fn latitude() {
    let float = r#", "baseType": "Float""#;
    let in_degrees = format!(r#"{float}, "unit": "deg""#);
    for (attribute, data_type, unit) in [
        ("", in_degrees.as_str(), "deg"),
        (r#", "unit": "deg""#, float, "deg"),
        (r#", "unit": "rad""#, in_degrees.as_str(), "rad"),
    ] {
        let model = station(attribute, data_type).expect("compile");
        let latitude = &model.classes()[0].attributes()[0];
        assert_eq!(latitude.coordinate(), Some(Coordinate::Latitude));
        assert_eq!(latitude.unit(), Some(unit));
    }
}

/// Scenarios "Type de base refusé", "Unité refusée" and "Attribut sans unité": one error each.
#[test]
fn faulty_coordinates() {
    let unit = |name: &str| ModelError::CoordinateUnit { name: name.into() };
    for (attribute, data_type, expected) in [
        (
            r#", "unit": "deg""#,
            r#", "baseType": "String""#,
            ModelError::CoordinateType {
                data_type: "Latitude".into(),
            },
        ),
        (
            "",
            r#", "baseType": "Float", "unit": "m""#,
            unit("Latitude"),
        ),
        ("", r#", "baseType": "Float""#, unit("Station.latitude")),
        (
            r#", "unit": "m""#,
            r#", "baseType": "Float", "unit": "deg""#,
            unit("Station.latitude"),
        ),
    ] {
        let error = station(attribute, data_type).expect_err("a faulty coordinate");
        assert_eq!(error, expected);
    }
}
