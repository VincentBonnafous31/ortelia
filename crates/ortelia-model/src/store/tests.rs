//! Tests of the object store (specification `object-store`), inside the crate: the methods
//! that modify a store are `pub(crate)`, out of reach of an integration test.

use super::Slot;
use jiff::Timestamp;
use jiff::civil::Date;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use crate::metamodel::AttrId;
use crate::metamodel::{Model, ModelFile};
use crate::store::{LinkRef, ObjectId, Position, Referrers, Store, StoreError};
use crate::value::{OwnedValue, Value, Values};

use crate::test_support::{Names, lists_model, network_model, texts};

/// A store with a root `Reseau`.
fn new_store() -> (Store, Names, ObjectId) {
    let model = network_model();
    let names = Names::new(&model);
    let mut store = Store::new(model);
    let root = store.create_root(names.class("Reseau")).expect("root");
    (store, names, root)
}

fn add(
    store: &mut Store,
    n: &Names,
    parent: ObjectId,
    reference: (&str, &str),
    class: &str,
) -> ObjectId {
    store
        .create_child(
            parent,
            n.reference(reference.0, reference.1),
            Position::End,
            n.class(class),
        )
        .expect("create child")
}

fn station(store: &mut Store, n: &Names, root: ObjectId, name: &str) -> ObjectId {
    let station = add(store, n, root, ("Reseau", "stations"), "Station");
    store
        .set(station, n.attr("Station", "nom"), Value::Str(name))
        .expect("nom");
    station
}

fn names_of(store: &Store, n: &Names, ids: &[ObjectId]) -> Vec<String> {
    ids.iter()
        .map(|&id| match store.get(id, n.attr("Station", "nom")) {
            Value::Str(text) => text.to_owned(),
            other => panic!("{other:?}"),
        })
        .collect()
}

/// Scenario "Identifiant d'un objet supprimé".
#[test]
fn deleted_id_is_never_reused() {
    let (mut store, n, root) = new_store();
    let first = station(&mut store, &n, root, "Brest");
    store.delete(first);
    let second = station(&mut store, &n, root, "Quimper");
    assert_ne!(first, second);
    assert!(!store.is_alive(first));
    assert!(store.is_alive(second));
}

/// Scenario "Enfant ajouté en fin de liste".
#[test]
fn children_are_appended_in_order() {
    let (mut store, n, root) = new_store();
    let ids: Vec<ObjectId> = ["A", "B", "C"]
        .iter()
        .map(|name| station(&mut store, &n, root, name))
        .collect();
    assert_eq!(store.children(root, n.reference("Reseau", "stations")), ids);
}

/// Scenario "Enfant inséré à une position".
#[test]
fn child_inserted_at_a_position() {
    let (mut store, n, root) = new_store();
    let stations = n.reference("Reseau", "stations");
    station(&mut store, &n, root, "A");
    station(&mut store, &n, root, "C");
    let b = store
        .create_child(root, stations, Position::At(1), n.class("Station"))
        .expect("insert");
    store
        .set(b, n.attr("Station", "nom"), Value::Str("B"))
        .expect("nom");
    assert_eq!(
        names_of(&store, &n, store.children(root, stations)),
        ["A", "B", "C"]
    );
}

#[test]
fn position_past_the_end_is_refused() {
    let (mut store, n, root) = new_store();
    let stations = n.reference("Reseau", "stations");
    station(&mut store, &n, root, "A");
    let error = store
        .create_child(root, stations, Position::At(2), n.class("Station"))
        .expect_err("past the end");
    assert_eq!(
        error,
        StoreError::PositionOutOfRange {
            position: 2,
            len: 1
        }
    );
    assert_eq!(store.children(root, stations).len(), 1);
}

/// Scenario "Classe abstraite refusée".
#[test]
fn abstract_class_is_refused() {
    let (mut store, n, root) = new_store();
    let s = station(&mut store, &n, root, "A");
    let equipements = n.reference("Station", "equipements");
    let error = store
        .create_child(s, equipements, Position::End, n.class("Equipement"))
        .expect_err("abstract");
    assert_eq!(
        error,
        StoreError::AbstractClass {
            class: "Equipement".into()
        }
    );
    assert!(store.children(s, equipements).is_empty());
}

/// Scenario "Classe non conforme refusée".
#[test]
fn non_conforming_class_is_refused() {
    let (mut store, n, root) = new_store();
    let s = station(&mut store, &n, root, "A");
    add(&mut store, &n, s, ("Station", "equipements"), "Camera");
    let equipements = n.reference("Station", "equipements");
    let error = store
        .create_child(s, equipements, Position::End, n.class("Releve"))
        .expect_err("non conforming");
    assert_eq!(
        error,
        StoreError::NonConformingClass {
            class: "Releve".into(),
            expected: "Equipement".into()
        }
    );
    assert_eq!(store.children(s, equipements).len(), 1);
}

/// Scenario "Référence simple déjà occupée".
#[test]
fn occupied_single_reference_is_refused() {
    let (mut store, n, root) = new_store();
    let zone = add(&mut store, &n, root, ("Reseau", "zones"), "ZoneAlerte");
    let emprise = n.reference("ZoneAlerte", "emprise");
    let polygon = store
        .create_child(zone, emprise, Position::End, n.class("Polygone"))
        .expect("polygon");
    let error = store
        .create_child(zone, emprise, Position::End, n.class("Cercle"))
        .expect_err("occupied");
    assert_eq!(
        error,
        StoreError::ReferenceAlreadySet {
            reference: "emprise".into()
        }
    );
    assert_eq!(store.children(zone, emprise), [polygon]);
}

/// A single reference emptied by a deletion accepts a new child.
#[test]
fn single_reference_can_be_refilled() {
    let (mut store, n, root) = new_store();
    let zone = add(&mut store, &n, root, ("Reseau", "zones"), "ZoneAlerte");
    let emprise = n.reference("ZoneAlerte", "emprise");
    let polygon = store
        .create_child(zone, emprise, Position::End, n.class("Polygone"))
        .expect("polygon");
    store.delete(polygon);
    assert!(store.children(zone, emprise).is_empty());
    let circle = store
        .create_child(zone, emprise, Position::End, n.class("Cercle"))
        .expect("circle");
    assert_eq!(store.children(zone, emprise), [circle]);
}

/// Scenario "Attribut jamais renseigné".
#[test]
fn attribute_never_set_is_unset() {
    let (mut store, n, root) = new_store();
    let s = add(&mut store, &n, root, ("Reseau", "stations"), "Station");
    assert_eq!(store.get(s, n.attr("Station", "nom")), Value::Unset);
}

/// An integer that was never set is not an integer that is 0 (task 2.5).
#[test]
fn unset_integer_is_not_zero() {
    let (mut store, n, root) = new_store();
    let altitude = n.attr("Station", "altitude");
    let a = station(&mut store, &n, root, "A");
    let b = station(&mut store, &n, root, "B");
    store.set(b, altitude, Value::Int(0)).expect("altitude");
    assert_eq!(store.get(a, altitude), Value::Unset);
    assert_eq!(store.get(b, altitude), Value::Int(0));
}

/// Scenario "Attribut hérité dans une liste polymorphe".
#[test]
fn inherited_attribute_in_a_polymorphic_list() {
    let (mut store, n, root) = new_store();
    let s = station(&mut store, &n, root, "A");
    let serial = n.attr("Equipement", "numero_serie");
    let thermometer = add(&mut store, &n, s, ("Station", "equipements"), "Thermometre");
    let camera = add(&mut store, &n, s, ("Station", "equipements"), "Camera");
    store
        .set(thermometer, serial, Value::Str("T-17"))
        .expect("serial");
    store
        .set(camera, serial, Value::Str("C-02"))
        .expect("serial");
    let read: Vec<Value<'_>> = store
        .children(s, n.reference("Station", "equipements"))
        .iter()
        .map(|&e| store.get(e, serial))
        .collect();
    assert_eq!(read, [Value::Str("T-17"), Value::Str("C-02")]);
}

/// Every type of value goes in and out unchanged.
#[test]
fn every_type_round_trips() {
    let (mut store, n, root) = new_store();
    let s = station(&mut store, &n, root, "Brest");
    let date: Date = "1985-03-12".parse().expect("date");
    let instant: Timestamp = "2026-03-12T10:15:00.123456Z".parse().expect("instant");
    let values = [
        ("latitude", Value::Float(48.4)),
        ("altitude", Value::Int(-12)),
        ("mise_en_service", Value::Date(date)),
        ("active", Value::Bool(true)),
        ("categorie", Value::Enum(2)),
        (
            "description",
            Value::Str("Station côtière, exposée à l’ouest"),
        ),
    ];
    for (name, value) in values {
        store.set(s, n.attr("Station", name), value).expect(name);
    }
    for (name, value) in values {
        assert_eq!(store.get(s, n.attr("Station", name)), value, "{name}");
    }
    let releve = new_releve(&mut store, &n, s);
    store
        .set(
            releve,
            n.attr("Mesure", "instant"),
            Value::DateTime(instant),
        )
        .expect("instant");
    assert_eq!(
        store.get(releve, n.attr("Mesure", "instant")),
        Value::DateTime(instant)
    );
}

fn new_releve(store: &mut Store, n: &Names, station: ObjectId) -> ObjectId {
    let thermometer = add(store, n, station, ("Station", "equipements"), "Thermometre");
    add(store, n, thermometer, ("Capteur", "mesures"), "Releve")
}

/// Scenario "Valeur modifiée".
#[test]
fn value_is_modified() {
    let (mut store, n, root) = new_store();
    let s = station(&mut store, &n, root, "A");
    let releve = new_releve(&mut store, &n, s);
    let valeur = n.attr("Releve", "valeur");
    store.set(releve, valeur, Value::Float(11.0)).expect("set");
    store.set(releve, valeur, Value::Float(12.5)).expect("set");
    assert_eq!(store.get(releve, valeur), Value::Float(12.5));
}

/// Scenario "Texte remplacé".
#[test]
fn text_is_replaced() {
    let (mut store, n, root) = new_store();
    let s = station(&mut store, &n, root, "Brest");
    store
        .set(s, n.attr("Station", "nom"), Value::Str("Brest-Guipavas"))
        .expect("set");
    assert_eq!(
        store.get(s, n.attr("Station", "nom")),
        Value::Str("Brest-Guipavas")
    );
}

/// Scenario "Valeur de mauvais type refusée", and other values that do not fit.
#[test]
fn wrong_value_type_is_refused() {
    let (mut store, n, root) = new_store();
    let s = station(&mut store, &n, root, "A");
    let altitude = n.attr("Station", "altitude");
    store.set(s, altitude, Value::Int(98)).expect("set");
    let error = store
        .set(s, altitude, Value::Str("haute"))
        .expect_err("wrong type");
    assert_eq!(
        error,
        StoreError::WrongValueType {
            attribute: "altitude".into(),
            expected: "Int".into()
        }
    );
    assert_eq!(store.get(s, altitude), Value::Int(98));

    // A literal outside the enum, an instant finer than the microsecond.
    let categorie = n.attr("Station", "categorie");
    assert!(store.set(s, categorie, Value::Enum(3)).is_err());
    assert_eq!(store.get(s, categorie), Value::Unset);
    let releve = new_releve(&mut store, &n, s);
    let nanos: Timestamp = "2026-03-12T10:15:00.123456789Z".parse().expect("instant");
    assert!(
        store
            .set(releve, n.attr("Mesure", "instant"), Value::DateTime(nanos))
            .is_err()
    );
}

/// Scenario "Attribut remis à l'état non renseigné".
#[test]
fn attribute_is_unset() {
    let (mut store, n, root) = new_store();
    let s = station(&mut store, &n, root, "A");
    let thermometer = add(&mut store, &n, s, ("Station", "equipements"), "Thermometre");
    let modele = n.attr("Equipement", "modele");
    store
        .set(thermometer, modele, Value::Str("PT100"))
        .expect("set");
    store.set(thermometer, modele, Value::Unset).expect("unset");
    assert_eq!(store.get(thermometer, modele), Value::Unset);
}

/// Scenario "Remontée jusqu'à la racine".
#[test]
fn walk_up_to_the_root() {
    let (mut store, n, root) = new_store();
    let zone = add(&mut store, &n, root, ("Reseau", "zones"), "ZoneAlerte");
    let cell = add(&mut store, &n, zone, ("ZoneAlerte", "mailles"), "Maille");
    let corner = add(&mut store, &n, cell, ("Maille", "coins"), "Point");
    let mut path = Vec::new();
    let mut current = corner;
    while let Some((parent, reference)) = store.container(current) {
        path.push((parent, store.model().reference(reference).name().to_owned()));
        current = parent;
    }
    assert_eq!(
        path,
        [
            (cell, "coins".to_owned()),
            (zone, "mailles".to_owned()),
            (root, "zones".to_owned())
        ]
    );
    assert_eq!(store.root(), Some(root));
    assert_eq!(store.container(root), None);
}

/// Every reference, declared or inherited, is reported by `container`: the root declares three
/// references and `Node` two, so the local index of a reference differs from its rank in the
/// whole model.
#[test]
fn container_reports_every_reference() {
    let text = r#"{
      "formatVersion": "0.14",
      "packages": [{ "name": "p", "classes": [
        { "name": "Root", "references": [
          { "name": "a", "type": "Node", "upperBound": -1 },
          { "name": "b", "type": "Node", "upperBound": -1 },
          { "name": "c", "type": "Node", "upperBound": -1 } ] },
        { "name": "Node", "references": [
          { "name": "x", "type": "Node", "upperBound": -1 },
          { "name": "y", "type": "Node", "upperBound": -1 } ] },
        { "name": "Leaf", "superClass": "Node" } ] }]
    }"#;
    let model = Model::compile(&[ModelFile::parse(text).expect("parse")]).expect("compile");
    let n = Names {
        model: Arc::new(model),
    };
    let mut store = Store::new(n.model.clone());
    let root = store.create_root(n.class("Root")).expect("root");
    let node = add(&mut store, &n, root, ("Root", "c"), "Node");
    let leaf = add(&mut store, &n, node, ("Node", "y"), "Leaf");
    let below_leaf = add(&mut store, &n, leaf, ("Node", "y"), "Node");
    let first = add(&mut store, &n, leaf, ("Node", "x"), "Node");
    for (child, parent, reference) in [
        (node, root, ("Root", "c")),
        (leaf, node, ("Node", "y")),
        (below_leaf, leaf, ("Node", "y")),
        (first, leaf, ("Node", "x")),
    ] {
        let expected = n.reference(reference.0, reference.1);
        assert_eq!(
            store.container(child),
            Some((parent, expected)),
            "{reference:?}"
        );
    }
}

/// Scenario "Liste polymorphe".
#[test]
fn polymorphic_list() {
    let (mut store, n, root) = new_store();
    let s = station(&mut store, &n, root, "A");
    let classes = ["Thermometre", "Camera", "Anemometre"];
    let ids: Vec<ObjectId> = classes
        .iter()
        .map(|c| add(&mut store, &n, s, ("Station", "equipements"), c))
        .collect();
    let children = store.children(s, n.reference("Station", "equipements"));
    assert_eq!(children, ids);
    let read: Vec<&str> = children
        .iter()
        .map(|&e| store.model().class(store.class_of(e)).name())
        .collect();
    assert_eq!(read, classes);
}

/// Scenario "Suppression au milieu d'une liste".
#[test]
fn delete_in_the_middle_of_a_list() {
    let (mut store, n, root) = new_store();
    let ids: Vec<ObjectId> = ["A", "B", "C"]
        .iter()
        .map(|name| station(&mut store, &n, root, name))
        .collect();
    store.delete(ids[1]);
    assert_eq!(
        store.children(root, n.reference("Reseau", "stations")),
        [ids[0], ids[2]]
    );
}

/// Scenario "Suppression d'un sous-arbre".
#[test]
fn delete_a_subtree() {
    let (mut store, n, root) = new_store();
    let doomed = station(&mut store, &n, root, "A");
    let kept = station(&mut store, &n, root, "B");
    let mut subtree = vec![doomed];
    for s in [doomed, kept] {
        let thermometer = add(&mut store, &n, s, ("Station", "equipements"), "Thermometre");
        let lacune = add(
            &mut store,
            &n,
            thermometer,
            ("Capteur", "mesures"),
            "Lacune",
        );
        let annotation = add(
            &mut store,
            &n,
            lacune,
            ("Mesure", "annotations"),
            "Annotation",
        );
        let panne = add(&mut store, &n, s, ("Station", "interventions"), "Panne");
        if s == doomed {
            subtree.extend([thermometer, lacune, annotation, panne]);
        }
    }
    store.delete(doomed);
    assert!(subtree.iter().all(|&id| !store.is_alive(id)));
    assert_eq!(
        store.children(root, n.reference("Reseau", "stations")),
        [kept]
    );
    assert_eq!(names_of(&store, &n, &[kept]), ["B"]);
    let thermometer = store.children(kept, n.reference("Station", "equipements"))[0];
    let lacune = store.children(thermometer, n.reference("Capteur", "mesures"))[0];
    assert_eq!(
        store
            .children(lacune, n.reference("Mesure", "annotations"))
            .len(),
        1
    );
}

/// Scenario "Descendants d'une station".
#[test]
fn descendants_of_a_station() {
    let (mut store, n, root) = new_store();
    let s = station(&mut store, &n, root, "A");
    let other = station(&mut store, &n, root, "B");
    let thermometer = add(&mut store, &n, s, ("Station", "equipements"), "Thermometre");
    let measures: Vec<ObjectId> = (0..3)
        .map(|_| {
            add(
                &mut store,
                &n,
                thermometer,
                ("Capteur", "mesures"),
                "Releve",
            )
        })
        .collect();
    let camera = add(&mut store, &n, s, ("Station", "equipements"), "Camera");
    add(&mut store, &n, other, ("Station", "equipements"), "Camera");

    let mut expected = vec![s, thermometer];
    expected.extend(&measures);
    expected.push(camera);
    assert_eq!(store.descendants(s), expected);
    assert_eq!(store.descendants(camera), [camera]);
}

/// A model where a node holds nodes, for deep trees.
fn tree_model() -> Names {
    let text = r#"{ "formatVersion": "0.14", "packages": [{ "name": "p", "classes": [
        { "name": "Node", "references": [ { "name": "next", "type": "Node" },
                                          { "name": "items", "type": "Node", "upperBound": -1 } ] } ] }] }"#;
    let model = Model::compile(&[ModelFile::parse(text).expect("parse")]).expect("compile");
    Names {
        model: Arc::new(model),
    }
}

/// Scenario "Arbre très profond".
#[test]
fn descendants_of_a_very_deep_tree() {
    let n = tree_model();
    let mut store = Store::new(n.model.clone());
    let root = store.create_root(n.class("Node")).expect("root");
    let mut last = root;
    for _ in 0..100_000 {
        last = add(&mut store, &n, last, ("Node", "next"), "Node");
    }
    let descendants = store.descendants(root);
    assert_eq!(descendants.len(), 100_001);
    assert_eq!((descendants[0], descendants[100_000]), (root, last));
    // Deleting it does not overflow the stack either.
    let first = store.children(root, n.reference("Node", "next"))[0];
    store.delete(first);
    assert!(!store.is_alive(last));
}

/// Scenario "Plusieurs objets d'une même liste" of `object-store`.
#[test]
fn delete_many_in_one_list() {
    let (mut store, n, root) = new_store();
    let ids: Vec<ObjectId> = ["A", "B", "C", "D", "E"]
        .iter()
        .map(|name| station(&mut store, &n, root, name))
        .collect();
    let thermometer = add(
        &mut store,
        &n,
        ids[2],
        ("Station", "equipements"),
        "Thermometre",
    );
    let stations = n.reference("Reseau", "stations");
    let deleted = store.delete_many(&[ids[0], ids[2], ids[4]]);
    assert_eq!(
        deleted,
        [
            (ids[0], root, stations, 0),
            (ids[2], root, stations, 2),
            (ids[4], root, stations, 4)
        ]
    );
    assert_eq!(store.children(root, stations), [ids[1], ids[3]]);
    for id in [ids[0], ids[2], ids[4], thermometer] {
        assert!(!store.is_alive(id), "{id:?}");
    }
}

/// Scenario "Grand lot".
#[test]
fn delete_many_large_batch() {
    let n = Names {
        model: crate::test_support::directory_model(),
    };
    let mut store = Store::new(n.model.clone());
    let root = store.create_root(n.class("Racine")).expect("root");
    let directory = add(&mut store, &n, root, ("Racine", "annuaire"), "Annuaire");
    let persons: Vec<ObjectId> = (0..100_000)
        .map(|_| {
            add(
                &mut store,
                &n,
                directory,
                ("Annuaire", "personnes"),
                "Personne",
            )
        })
        .collect();
    let (doomed, kept): (Vec<ObjectId>, Vec<ObjectId>) =
        persons.iter().partition(|id| id.index() % 2 == 0);
    let start = std::time::Instant::now();
    let deleted = store.delete_many(&doomed);
    let elapsed = start.elapsed();
    assert!(elapsed.as_secs_f64() < 1.0, "{elapsed:?}");
    assert_eq!(deleted.len(), 50_000);
    assert_eq!(
        store.children(directory, n.reference("Annuaire", "personnes")),
        kept
    );
}

/// Scenario "Objets de listes différentes", and objects given with their ancestor or twice.
#[test]
fn delete_many_across_lists() {
    let (mut store, n, root) = new_store();
    let stations: Vec<ObjectId> = ["A", "B", "C"]
        .iter()
        .map(|name| station(&mut store, &n, root, name))
        .collect();
    let zones: Vec<ObjectId> = (0..3)
        .map(|_| add(&mut store, &n, root, ("Reseau", "zones"), "ZoneAlerte"))
        .collect();
    let polygon = add(
        &mut store,
        &n,
        zones[0],
        ("ZoneAlerte", "emprise"),
        "Polygone",
    );
    let camera = add(
        &mut store,
        &n,
        stations[1],
        ("Station", "equipements"),
        "Camera",
    );

    let deleted = store.delete_many(&[camera, stations[1], polygon, zones[2], stations[1]]);
    let emprise = n.reference("ZoneAlerte", "emprise");
    assert_eq!(
        deleted,
        [
            (stations[1], root, n.reference("Reseau", "stations"), 1),
            (polygon, zones[0], emprise, 0),
            (zones[2], root, n.reference("Reseau", "zones"), 2)
        ]
    );
    assert_eq!(
        store.children(root, n.reference("Reseau", "stations")),
        [stations[0], stations[2]]
    );
    assert_eq!(
        store.children(root, n.reference("Reseau", "zones")),
        [zones[0], zones[1]]
    );
    assert!(store.children(zones[0], emprise).is_empty());
    assert!(!store.is_alive(camera));
}

#[test]
fn second_root_is_refused() {
    let (mut store, n, _root) = new_store();
    assert_eq!(
        store.create_root(n.class("Reseau")),
        Err(StoreError::RootAlreadyExists)
    );
}

/// Scenario "Store construit dans un autre thread".
#[test]
fn store_built_in_another_thread() {
    let handle = std::thread::spawn(|| {
        let (mut store, n, root) = new_store();
        station(&mut store, &n, root, "Brest");
        store
    });
    let store = handle.join().expect("thread");
    let model = network_model();
    let n = Names { model };
    let root = store.root().expect("root");
    let stations = store.children(root, n.reference("Reseau", "stations"));
    assert_eq!(names_of(&store, &n, stations), ["Brest"]);
}

/// Compiles only if `T` can be sent to another thread.
fn assert_send<T: Send>() {}

#[test]
fn store_is_send() {
    assert_send::<Store>();
}

#[test]
fn slot_takes_16_bytes() {
    assert_eq!(size_of::<Slot>(), 16);
}

// --- Non-containment references ---

/// A store of the links model: a root with the types `String` (a `BaseType`) and `Texte` (a
/// `DataType`), and the items `a` and `b`.
fn links_store() -> (Store, Names, [ObjectId; 5]) {
    let model = crate::test_support::links_model();
    let n = Names::new(&model);
    let mut store = Store::new(model);
    let root = store.create_root(n.class("Root")).expect("root");
    let string = add(&mut store, &n, root, ("Root", "types"), "BaseType");
    let texte = add(&mut store, &n, root, ("Root", "types"), "DataType");
    let a = add(&mut store, &n, root, ("Root", "items"), "Item");
    let b = add(&mut store, &n, root, ("Root", "items"), "Item");
    for (obj, attr, value) in [
        (string, ("Type", "name"), "String"),
        (texte, ("Type", "name"), "Texte"),
        (a, ("Item", "code"), "a"),
        (b, ("Item", "code"), "b"),
    ] {
        store
            .set(obj, n.attr(attr.0, attr.1), Value::Str(value))
            .expect("set");
    }
    (store, n, [root, string, texte, a, b])
}

/// A non-containment reference starts empty; an identifier read stays unresolved, with its
/// text.
#[test]
fn unresolved_link_keeps_its_identifier() {
    let (mut store, n, [_, _, _, a, _]) = links_store();
    let r#type = n.reference("Item", "type");
    assert_eq!(store.link(a, r#type), None);
    assert!(store.links(a, r#type).is_empty());
    store.add_unresolved(a, r#type, "Texte");
    assert_eq!(store.link(a, r#type), Some(LinkRef::Unresolved("Texte")));
    assert_eq!(store.links(a, r#type), [LinkRef::Unresolved("Texte")]);
}

/// A list keeps its links and identifiers in order.
#[test]
fn list_of_links_in_order() {
    let (mut store, n, [_, string, _, a, _]) = links_store();
    let uses = n.reference("Item", "uses");
    assert!(store.links(a, uses).is_empty());
    store.add_unresolved(a, uses, "b");
    store.add_link_to(a, uses, string);
    store.add_unresolved(a, uses, "a");
    assert_eq!(
        store.links(a, uses),
        [
            LinkRef::Unresolved("b"),
            LinkRef::Object(string),
            LinkRef::Unresolved("a")
        ]
    );
}

/// Scenario "Sous-arbre sans les objets désignés", on the links model: a link is not a child.
#[test]
fn subtree_without_the_designated_objects() {
    let (mut store, n, [root, string, _, a, b]) = links_store();
    store.add_link_to(a, n.reference("Item", "type"), string);
    store.add_link_to(a, n.reference("Item", "next"), b);
    assert_eq!(store.descendants(a), [a]);
    assert_eq!(store.container(string).map(|(c, _)| c), Some(root));
    assert_eq!(
        store.link(a, n.reference("Item", "type")),
        Some(LinkRef::Object(string))
    );
    // Deleting the item that holds the links leaves their targets.
    store.delete(a);
    assert!(store.is_alive(string) && store.is_alive(b));
    store.assert_consistent(&[root]);
}

/// A store whose references `target` may designate a class or a property, of qualified names: the
/// classes `Personne` of two packages, each with a property `nom`, and a property without
/// identified container.
fn qualified_store(second: bool) -> (Store, Names, HashMap<&'static str, ObjectId>) {
    let model = crate::test_support::compiled(
        r#""classes": [
            { "name": "Root", "references": [
                { "name": "packages", "type": "Package", "upperBound": -1 },
                { "name": "free", "type": "Property", "upperBound": -1 },
                { "name": "target", "type": "Element", "containment": false } ] },
            { "name": "Package", "attributes": [
                { "name": "name", "type": "String", "identifier": true } ],
              "references": [ { "name": "classes", "type": "Type", "upperBound": -1 } ] },
            { "name": "Element", "abstract": true, "attributes": [
                { "name": "name", "type": "String", "identifier": true } ] },
            { "name": "Type", "superClass": "Element", "references": [
                { "name": "properties", "type": "Property", "upperBound": -1 } ] },
            { "name": "Property", "superClass": "Element", "qualified": true } ]"#,
    );
    let n = Names::new(&model);
    let mut store = Store::new(model);
    let root = store.create_root(n.class("Root")).expect("root");
    let mut found = HashMap::from([("root", root)]);
    let named = |store: &mut Store, parent, reference, class, name| {
        let obj = add(store, &n, parent, reference, class);
        let attribute = if class == "Package" {
            "Package"
        } else {
            "Element"
        };
        store
            .set(obj, n.attr(attribute, "name"), Value::Str(name))
            .expect("name");
        obj
    };
    let packages = if second { 2 } else { 1 };
    let keys = [
        ("annuaire", "annuaire.Personne", "annuaire.Personne.nom"),
        ("rh", "rh.Personne", "rh.Personne.nom"),
    ];
    for (package, class, property) in keys.into_iter().take(packages) {
        let parent = named(&mut store, root, ("Root", "packages"), "Package", package);
        let parent = named(
            &mut store,
            parent,
            ("Package", "classes"),
            "Type",
            "Personne",
        );
        found.insert(class, parent);
        let parent = named(
            &mut store,
            parent,
            ("Type", "properties"),
            "Property",
            "nom",
        );
        found.insert(property, parent);
    }
    let free = named(&mut store, root, ("Root", "free"), "Property", "libre");
    found.insert("libre", free);
    (store, n, found)
}

/// Scenarios "Propriété écrite avec sa classe", "Homonyme d'un nom qualifié" and "Nom court
/// toujours lu" (`qualified-names`), and an object without identified container.
#[test]
fn written_names_of_a_qualified_class() {
    let written = |second: bool, target: &str| {
        let (mut store, n, found) = qualified_store(second);
        let reference = n.reference("Root", "target");
        store
            .set_link(found["root"], reference, Some(found[target]))
            .expect("link");
        store.link_names(found["root"], reference)[0].to_string()
    };
    assert_eq!(written(false, "annuaire.Personne.nom"), "Personne.nom");
    assert_eq!(written(false, "annuaire.Personne"), "Personne");
    assert_eq!(written(true, "rh.Personne.nom"), "rh.Personne.nom");
    assert_eq!(written(true, "rh.Personne"), "rh.Personne");
    assert_eq!(written(false, "libre"), "libre");

    let (mut store, n, found) = qualified_store(false);
    let reference = n.reference("Root", "target");
    store.add_unresolved(found["root"], reference, "nom");
    assert_eq!(store.resolve_links().left, 0);
    assert_eq!(
        store.link(found["root"], reference),
        Some(LinkRef::Object(found["annuaire.Personne.nom"]))
    );
}

/// The links of a fragment move with its objects, their identifiers and texts rewritten.
#[test]
fn links_absorbed_with_their_fragment() {
    let (mut store, n, [root, _, _, _, _]) = links_store();
    let (mut other, _, [_, string, _, a, b]) = links_store();
    other.add_link_to(a, n.reference("Item", "type"), string);
    other.add_unresolved(a, n.reference("Item", "uses"), "Texte");
    other.add_link_to(a, n.reference("Item", "uses"), b);
    // `a` and `string` are moved without their root: a fragment holds heads.
    let heads = store.absorb(other, vec![a, string]);
    let (a, string) = (heads[0], heads[1]);
    assert_eq!(
        store.link(a, n.reference("Item", "type")),
        Some(LinkRef::Object(string))
    );
    let uses = store.links(a, n.reference("Item", "uses"));
    assert_eq!(uses[0], LinkRef::Unresolved("Texte"));
    let LinkRef::Object(b) = uses[1] else {
        panic!("link to b");
    };
    assert_eq!(store.get(b, n.attr("Item", "code")), Value::Str("b"));
    assert_eq!(store.root(), Some(root));
}

/// A containment walk refuses a non-containment reference: a programming error.
#[test]
#[should_panic(expected = "not a containment reference")]
fn children_of_a_link_panics() {
    let (store, n, [_, _, _, a, _]) = links_store();
    let _ = store.children(a, n.reference("Item", "type"));
}

/// A link set, replaced, emptied; an unresolved reference replaced by a link.
#[test]
fn set_link_changes_a_single_reference() {
    let (mut store, n, [_, string, texte, a, _]) = links_store();
    let r#type = n.reference("Item", "type");
    store.set_link(a, r#type, Some(string)).expect("set");
    assert_eq!(store.link(a, r#type), Some(LinkRef::Object(string)));
    store.set_link(a, r#type, Some(texte)).expect("replace");
    assert_eq!(store.link(a, r#type), Some(LinkRef::Object(texte)));
    store.set_link(a, r#type, None).expect("empty");
    assert_eq!(store.link(a, r#type), None);
    store.add_unresolved(a, r#type, "Inconnu");
    store.set_link(a, r#type, Some(string)).expect("resolve");
    assert_eq!(store.link(a, r#type), Some(LinkRef::Object(string)));
}

/// A target of another class, or deleted, is refused and the link stays.
#[test]
fn set_link_refuses_a_wrong_or_dead_target() {
    let (mut store, n, [_, string, texte, a, b]) = links_store();
    let r#type = n.reference("Item", "type");
    store.set_link(a, r#type, Some(string)).expect("set");
    assert_eq!(
        store.set_link(a, r#type, Some(b)),
        Err(StoreError::NonConformingClass {
            class: "Item".into(),
            expected: "Type".into()
        })
    );
    store.delete(texte);
    assert_eq!(
        store.set_link(a, r#type, Some(texte)),
        Err(StoreError::DeadTarget {
            reference: "type".into()
        })
    );
    assert_eq!(store.link(a, r#type), Some(LinkRef::Object(string)));
}

/// Only a single non-containment reference takes a link this way.
#[test]
#[should_panic(expected = "not a single non-containment reference")]
fn set_link_on_a_list_panics() {
    let (mut store, n, [_, string, _, a, _]) = links_store();
    let _ = store.set_link(a, n.reference("Item", "uses"), Some(string));
}

#[test]
#[should_panic(expected = "not a single non-containment reference")]
fn set_link_on_a_containment_panics() {
    let (mut store, n, [_, _, _, a, b]) = links_store();
    let _ = store.set_link(a, n.reference("Item", "children"), Some(b));
}

// --- References that designate objects about to be deleted ---

/// A designated object: the references to it, in the order of the document then of the
/// references of the class; unresolved references and references to other objects ignored.
#[test]
fn referrers_of_a_designated_object() {
    let (mut store, n, [_, string, texte, a, b]) = links_store();
    let (r#type, uses, next) = (
        n.reference("Item", "type"),
        n.reference("Item", "uses"),
        n.reference("Item", "next"),
    );
    store.add_link_to(a, r#type, texte);
    store.add_link_to(a, uses, string);
    store.add_link_to(a, uses, texte);
    store.add_link_to(a, uses, texte);
    store.add_link_to(b, r#type, string);
    store.add_unresolved(b, uses, "Texte");
    store.add_link_to(b, next, a);
    let referrers = store.referrers(&[texte]);
    // `uses` of `a` counted once, though two of its entries designate `Texte`.
    assert_eq!(referrers.found, [(a, r#type), (a, uses)]);
    assert_eq!(referrers.targets, HashSet::from([texte]));
}

/// The references held by objects deleted with the targets do not count, but the deleted
/// descendants are targets too.
#[test]
fn referrers_held_by_deleted_objects_ignored() {
    let (mut store, n, [_, string, _, a, b]) = links_store();
    let children = n.reference("Item", "children");
    let child = store
        .create_child(a, children, Position::End, n.class("Item"))
        .expect("child");
    store.add_link_to(a, n.reference("Item", "next"), child);
    store.add_link_to(child, n.reference("Item", "type"), string);
    store.add_link_to(b, n.reference("Item", "next"), child);
    // `child` designated by `a`, deleted with it, and by `b`, which stays.
    let referrers = store.referrers(&[a]);
    assert_eq!(referrers.found, [(b, n.reference("Item", "next"))]);
    assert_eq!(referrers.targets, HashSet::from([a, child]));
    // Both items deleted: nothing remains to designate them.
    assert!(store.referrers(&[a, b]).found.is_empty());
}

/// The order is that of the document, not that of the creation of the objects.
#[test]
fn referrers_in_the_order_of_the_document() {
    let (mut store, n, [root, string, _, a, _]) = links_store();
    let first = store
        .create_child(
            root,
            n.reference("Root", "items"),
            Position::At(0),
            n.class("Item"),
        )
        .expect("first");
    let r#type = n.reference("Item", "type");
    store.add_link_to(a, r#type, string);
    store.add_link_to(first, r#type, string);
    assert_eq!(
        store.referrers(&[string]).found,
        [(first, r#type), (a, r#type)]
    );
}

/// Without non-containment references in the model, nothing is looked for.
#[test]
fn referrers_without_links_in_the_model() {
    let (mut store, n, root) = new_store();
    let brest = station(&mut store, &n, root, "Brest");
    assert_eq!(store.referrers(&[brest]), Referrers::default());
}

/// An entry removed from a list, the others in order; a position past the end refused.
#[test]
fn remove_link_from_a_list() {
    let (mut store, n, [_, string, texte, a, b]) = links_store();
    let uses = n.reference("Item", "uses");
    store.add_link_to(a, uses, string);
    store.add_unresolved(a, uses, "Inconnu");
    store.add_link_to(a, uses, texte);
    assert_eq!(
        store.remove_link(a, uses, 1),
        Ok(LinkRef::Unresolved("Inconnu"))
    );
    assert_eq!(
        store.links(a, uses),
        [LinkRef::Object(string), LinkRef::Object(texte)]
    );
    assert_eq!(
        store.remove_link(a, uses, 2),
        Err(StoreError::PositionOutOfRange {
            position: 2,
            len: 2
        })
    );
    // An empty list, never created.
    assert_eq!(
        store.remove_link(b, uses, 0),
        Err(StoreError::PositionOutOfRange {
            position: 0,
            len: 0
        })
    );
}

#[test]
#[should_panic(expected = "not a list of non-containment references")]
fn remove_link_from_a_single_reference_panics() {
    let (mut store, n, [_, _, _, a, _]) = links_store();
    let _ = store.remove_link(a, n.reference("Item", "type"), 0);
}

// --- Objects designated by their identifier ---

/// The designations follow the rule of the resolution: by target class, subclasses included;
/// an identifier carried by two objects of a target class designates nothing.
#[test]
fn designations_by_target_class() {
    let (mut store, n, [_, string, texte, a, b]) = links_store();
    let type_class = n.reference("Item", "type");
    let item_class = n.reference("Item", "next");
    let (type_class, item_class) = (
        store.model().reference(type_class).target(),
        store.model().reference(item_class).target(),
    );
    let designations = store.designations();
    assert_eq!(designations.target(type_class, "String"), Some(string));
    assert_eq!(designations.target(type_class, "Texte"), Some(texte));
    assert_eq!(designations.target(item_class, "a"), Some(a));
    assert_eq!(designations.target(type_class, "a"), None);
    assert_eq!(designations.target(item_class, "inconnu"), None);
    // `b` renamed `a`: two items carry `a`.
    store
        .set(b, n.attr("Item", "code"), Value::Str("a"))
        .expect("set");
    assert_eq!(store.designations().target(item_class, "a"), None);
}

// --- Lists of values ---

/// A store of [`lists_model`] with a root and one station.
fn store_of_lists() -> (Store, Names, ObjectId, ObjectId) {
    let model = lists_model();
    let n = Names::new(&model);
    let mut store = Store::new(model);
    let root = store.create_root(n.class("Root")).expect("root");
    let station = add(&mut store, &n, root, ("Root", "stations"), "Station");
    (store, n, root, station)
}

fn set_list(
    store: &mut Store,
    obj: ObjectId,
    attr: AttrId,
    values: &[OwnedValue],
) -> Result<(), StoreError> {
    store.set(obj, attr, Value::List(Values::owned(values)))
}

fn list_of(store: &Store, obj: ObjectId, attr: AttrId) -> OwnedValue {
    store.get(obj, attr).into()
}

/// Scenarios "Liste remplacée" and "Liste vide".
#[test]
fn list_replaced_then_emptied() {
    let (mut store, n, root, station) = store_of_lists();
    let tags = n.attr("Station", "tags");
    assert_eq!(store.get(station, tags), Value::Unset);
    for list in [
        texts(&["cote", "vent"]),
        texts(&["vent", "port", "vent"]),
        texts(&["é"]),
    ] {
        set_list(&mut store, station, tags, &list).expect("set");
        assert_eq!(
            list_of(&store, station, tags),
            OwnedValue::List(list.into())
        );
    }
    set_list(&mut store, station, tags, &[]).expect("an empty list");
    assert_eq!(store.get(station, tags), Value::Unset);
    // An attribute that had no value, then `Unset` instead of the empty list.
    let codes = n.attr("Station", "codes");
    set_list(&mut store, station, codes, &[]).expect("an empty list");
    assert_eq!(store.get(station, codes), Value::Unset);
    set_list(&mut store, station, tags, &texts(&["mer"])).expect("set again");
    store.set(station, tags, Value::Unset).expect("removed");
    assert_eq!(store.get(station, tags), Value::Unset);
    store.assert_consistent(&[root]);
}

/// A value of each type, extreme ones included, is read as it was given.
#[test]
fn list_of_each_type() {
    let (mut store, n, _, station) = store_of_lists();
    let instant: Timestamp = "2026-01-12T08:30:00.000001Z".parse().expect("instant");
    for (attr, list) in [
        (
            "codes",
            vec![
                OwnedValue::Int(i64::MIN),
                OwnedValue::Int(-1),
                OwnedValue::Int(i64::MAX),
            ],
        ),
        (
            "seuils",
            vec![OwnedValue::Float(-0.5), OwnedValue::Float(1e300)],
        ),
        (
            "options",
            vec![OwnedValue::Bool(true), OwnedValue::Bool(false)],
        ),
        (
            "revisions",
            vec![
                OwnedValue::Date(Date::constant(2026, 1, 12)),
                OwnedValue::Date(Date::constant(-44, 3, 15)),
            ],
        ),
        ("pannes", vec![OwnedValue::DateTime(instant)]),
        ("niveaux", vec![OwnedValue::Enum(2), OwnedValue::Enum(0)]),
    ] {
        let attr = n.attr("Station", attr);
        set_list(&mut store, station, attr, &list).expect("set");
        assert_eq!(
            list_of(&store, station, attr),
            OwnedValue::List(list.into())
        );
    }
}

/// Scenarios "Valeur d'un autre type" and "Valeur seule"; a list for a single value, an absent
/// value or a literal out of range in a list: refused, and the attribute keeps its values.
#[test]
fn list_that_does_not_fit() {
    let (mut store, n, _, station) = store_of_lists();
    let codes = n.attr("Station", "codes");
    let kept = vec![OwnedValue::Int(10), OwnedValue::Int(20)];
    set_list(&mut store, station, codes, &kept).expect("set");
    let list = [OwnedValue::Int(12), OwnedValue::Str("vent".into())];
    let refused = Err(StoreError::WrongValueType {
        attribute: "codes".into(),
        expected: "Int".into(),
    });
    assert_eq!(set_list(&mut store, station, codes, &list), refused);
    let list = [OwnedValue::Int(12), OwnedValue::Unset];
    assert_eq!(set_list(&mut store, station, codes, &list), refused);
    assert_eq!(store.set(station, codes, Value::Int(12)), refused);
    assert_eq!(
        list_of(&store, station, codes),
        OwnedValue::List(kept.into())
    );

    let (nom, niveaux) = (n.attr("Station", "nom"), n.attr("Station", "niveaux"));
    assert!(set_list(&mut store, station, nom, &texts(&["Brest"])).is_err());
    assert!(set_list(&mut store, station, niveaux, &[OwnedValue::Enum(3)]).is_err());
}

/// Scenario "Liste lue dans un autre thread": the lists of a fragment, texts included, move with
/// their objects; those of a deleted object are freed.
#[test]
fn lists_absorbed_with_their_fragment() {
    let (mut store, n, root, station) = store_of_lists();
    let (mut other, _, _, read) = store_of_lists();
    let (tags, codes) = (n.attr("Station", "tags"), n.attr("Station", "codes"));
    set_list(&mut store, station, tags, &texts(&["mer"])).expect("set");
    set_list(&mut other, read, codes, &[OwnedValue::Int(7)]).expect("set");
    let list = texts(&["cote", "", "vent"]);
    set_list(&mut other, read, tags, &list).expect("set");
    let heads = store.absorb(other, vec![read]);
    assert_eq!(
        list_of(&store, heads[0], tags),
        OwnedValue::List(list.into())
    );
    assert_eq!(
        list_of(&store, heads[0], codes),
        OwnedValue::List([OwnedValue::Int(7)].into())
    );
    assert_eq!(
        list_of(&store, station, tags),
        OwnedValue::List(texts(&["mer"]).into())
    );
    store.delete(station);
    assert!(
        store
            .children(root, n.reference("Root", "stations"))
            .is_empty()
    );
    assert_eq!(
        store
            .value_lists
            .iter()
            .filter(|list| !list.is_empty())
            .count(),
        2
    );
}
