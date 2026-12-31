//! Tests of the catalogue of units and of its conversions (specification `units`).

use super::*;

/// `value` of the unit `from` in the unit `to`, by the catalogue of Ortelia.
fn converted(value: f64, from: &str, to: &str) -> f64 {
    let catalog = UnitCatalog::default();
    let find = |name| catalog.find(name).expect(name);
    (catalog.conversion(find(from), find(to))).map_or(value, |c| c.convert(value))
}

/// Requirement "Catalogue de grandeurs".
#[test]
fn quantities_of_ortelia() {
    let catalog = UnitCatalog::default();
    let names = |quantity: &Quantity| -> Vec<String> {
        quantity.units.iter().map(|u| u.name.clone()).collect()
    };
    let found: Vec<(&str, String)> = (catalog.quantities.iter())
        .map(|q| (q.name.as_str(), names(q).join(" ")))
        .collect();
    assert_eq!(
        found,
        [
            ("angle", "deg rad".to_owned()),
            ("distance", "mm cm m km NM".to_owned()),
            ("temperature", "K degC degF".to_owned()),
            ("duration", "ms s min h d".to_owned()),
            ("area", "mm2 cm2 m2 ha km2".to_owned()),
            ("speed", "m/s km/h kn".to_owned()),
            ("coordinate", "deg rad dms".to_owned()),
        ]
    );
    let celsius = catalog.unit(catalog.find("degC").expect("degC"));
    assert_eq!(celsius.symbol, "°C");
    assert_eq!(catalog.find("hPa"), None);
}

/// Requirement "Grandeur des coordonnées": outside coordinates, the names of its units are those of
/// angles, or of none.
#[test]
fn units_of_the_coordinates() {
    let catalog = UnitCatalog::default();
    let angle = catalog.find_quantity("angle").expect("angle");
    let quantity = catalog.find_quantity("coordinate").expect("coordinate");
    assert!(catalog.quantities[quantity].is_coordinates());
    assert_eq!(catalog.find("deg").map(|id| id.quantity), Some(angle));
    assert_eq!(catalog.find("dms"), None);
    assert_eq!(catalog.unit_of(angle, "dms"), None);
    let id = |name| UnitId {
        quantity,
        unit: catalog.unit_of(quantity, name).expect(name),
    };
    assert_eq!(catalog.unit(id("deg")).symbol, "°");
    assert_eq!(catalog.unit(id("dms")).symbol, "DMS");
    let written = catalog.conversion(id("rad"), id("dms")).expect("two units");
    assert!(written.is_dms() && !written.inverse().is_dms());
    assert_eq!(written.convert(1.0), 57.2957795131);
    // The same values, but not written in the same way.
    let written = catalog.conversion(id("deg"), id("dms")).expect("two units");
    assert_eq!(written.convert(48.4442), 48.4442);
    let from_radians = catalog.conversion(id("rad"), id("deg"));
    let own = Conversion::between(Some(written), from_radians);
    assert!(own.is_some_and(|own| !own.is_dms()));
}

/// Scenarios "Degrés Celsius en kelvins", "Mille marin" and "Nœud"; the noise of the computation goes.
#[test]
fn exact_conversions() {
    for (value, from, to, expected) in [
        (20.0, "degC", "K", 293.15),
        (36.6, "degC", "K", 309.75),
        (20.1, "degC", "K", 293.25),
        (293.25, "K", "degC", 20.1),
        (273.15, "K", "degC", 0.0),
        (32.0, "degF", "degC", 0.0),
        (100.0, "degC", "degF", 212.0),
        (1.0, "NM", "km", 1.852),
        (1250.0, "m", "km", 1.25),
        (100.0, "deg", "rad", 1.74532925199),
        (90.0, "min", "h", 1.5),
        (2.5, "ha", "m2", 25000.0),
        (-40.0, "degF", "degC", -40.0),
        (1.0, "kn", "km/h", 1.852),
        (10.0, "m/s", "km/h", 36.0),
    ] {
        let found = converted(value, from, to);
        assert_eq!(found, expected, "{value} {from} -> {to}");
        assert!(!(found == 0.0 && found.is_sign_negative()), "-0 {to}");
    }
}

/// Scenario "Aller et retour", for each pair of units of a quantity.
#[test]
fn there_and_back() {
    let catalog = UnitCatalog::default();
    // Those of the coordinates are not looked up by their name.
    for quantity in catalog.quantities.iter().filter(|q| !q.is_coordinates()) {
        for from in &quantity.units {
            for to in &quantity.units {
                for value in [0.0, 12.5, -7.0, 44.123_456] {
                    let there = converted(value, &from.name, &to.name);
                    let back = converted(there, &to.name, &from.name);
                    let place = format!("{value} {} -> {}", from.name, to.name);
                    let close = 1e-9 * value.abs().max(1.0);
                    assert!((back - value).abs() < close, "{place}: {back}");
                }
            }
        }
    }
}

/// The rounding of a value converted keeps its integer part.
#[test]
fn rounding() {
    for (value, digits, expected) in [
        (0.872_664_625_997, 6, 0.872_665),
        (1_234.567_89, 6, 1_234.57),
        (123_456_780.4, 6, 123_456_780.0),
        (0.000_012_345_678, 6, 0.000_012_345_7),
        (0.0, 6, 0.0),
        (-0.000_000_1, 1, -0.000_000_1),
    ] {
        assert_eq!(round_like(value, value, digits), expected, "{value}");
    }
}

/// From the unit of a class to that of another one, by way of the unit in which both are shown.
#[test]
fn conversion_between_two_units_shown_in_one() {
    let catalog = UnitCatalog::default();
    let to_km = |name| {
        let find = |name| catalog.find(name).expect(name);
        catalog.conversion(find(name), find("km"))
    };
    for (own, other, expected) in [
        ("m", "cm", Some(200.0)),
        ("m", "km", Some(0.002)),
        ("km", "m", Some(2000.0)),
        ("m", "m", None),
        ("km", "km", None),
    ] {
        let between = Conversion::between(to_km(own), to_km(other));
        let found = between.map(|conversion| conversion.convert(2.0));
        assert_eq!(found, expected, "{own} -> {other}");
    }
}
