//! The lists of values of an attribute.

use super::*;
use crate::test_support::{Names, lists_model, station_document, texts};
use crate::value::Values;

/// The document of [`station_document`], whose `tags` are `tags`; then gives them
/// `given`: the revisions counted and the changes recorded.
fn tags_changed(tags: &[&str], given: &[&str]) -> (u64, Vec<(OwnedValue, OwnedValue)>) {
    let (mut document, n, station) = station_document("Station");
    let attr = n.attr("Station", "tags");
    (document.edit())
        .set(station, attr, Value::List(Values::owned(&texts(tags))))
        .expect("set");
    let (revision, transactions) = (document.revision(), document.journal().len());
    document
        .edit()
        .set(station, attr, Value::List(Values::owned(&texts(given))))
        .expect("set");
    let changes = (document.journal()[transactions..].iter())
        .flat_map(|transaction| &transaction.changes)
        .map(|change| match change {
            Change::Set { old, new, .. } => (old.clone(), new.clone()),
            other => panic!("{other:?}"),
        })
        .collect();
    (document.revision() - revision, changes)
}

/// Scenarios "Liste changée", "Liste égale" and "Liste vidée".
#[test]
fn list_changed() {
    let list = |tags: &[&str]| OwnedValue::List(texts(tags).into());
    assert_eq!(
        tags_changed(&["cote", "vent"], &["cote", "port"]),
        (1, vec![(list(&["cote", "vent"]), list(&["cote", "port"]))])
    );
    assert_eq!(
        tags_changed(&["cote", "vent"], &["vent", "cote"]).1.len(),
        1,
        "the order counts"
    );
    assert_eq!(
        tags_changed(&["cote", "vent"], &["cote", "vent"]),
        (0, vec![])
    );
    assert_eq!(
        tags_changed(&["cote"], &[]),
        (1, vec![(list(&["cote"]), OwnedValue::Unset)])
    );
    assert_eq!(tags_changed(&[], &[]), (0, vec![]));
}

/// Scenario "Objet créé" of the default values: a list starts empty.
#[test]
fn list_of_a_new_object() {
    let model = lists_model();
    let n = Names::new(&model);
    let defaults = model.defaults_of(n.class("Station")).count();
    assert_eq!(defaults, 0);
}
