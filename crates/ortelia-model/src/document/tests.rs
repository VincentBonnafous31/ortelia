//! Tests of the document (specification `change-tracking`).

use super::*;
use crate::test_support::{Names, directory_model};
use jiff::civil::Date;

/// A directory document: root `Racine`, its `Annuaire`, and `count` persons named `P0`, `P1`...
/// created in one transaction (revision 1).
fn directory(count: usize) -> (Document, Names, ObjectId, Vec<ObjectId>) {
    let model = directory_model();
    let n = Names::new(&model);
    let mut document = Document::new(model, n.class("Racine")).expect("document");
    let root = document.root();
    let mut edit = document.edit();
    let annuaire = edit
        .create_child(
            root,
            n.reference("Racine", "annuaire"),
            Position::End,
            n.class("Annuaire"),
        )
        .expect("annuaire");
    let mut persons = Vec::new();
    for i in 0..count {
        let person = edit
            .create_child(
                annuaire,
                n.reference("Annuaire", "personnes"),
                Position::End,
                n.class("Personne"),
            )
            .expect("person");
        let name = format!("P{i}");
        edit.set(person, n.attr("Personne", "nom"), Value::Str(&name))
            .expect("nom");
        persons.push(person);
    }
    drop(edit);
    (document, n, annuaire, persons)
}

/// Scenario "Document neuf".
#[test]
fn new_document() {
    let model = directory_model();
    let n = Names::new(&model);
    let document = Document::new(model, n.class("Racine")).expect("document");
    let store = document.store();
    assert_eq!(store.class_of(document.root()), n.class("Racine"));
    assert_eq!(store.root(), Some(document.root()));
    assert!(
        store
            .children(document.root(), n.reference("Racine", "annuaire"))
            .is_empty()
    );
    assert_eq!(document.revision(), 0);
    assert!(document.journal().is_empty());
}

/// A document that continues the revisions of another: its first transaction gives the starting
/// revision plus one.
#[test]
fn document_starting_at_a_revision() {
    let model = directory_model();
    let n = Names::new(&model);
    let mut document = Document::starting_at(model, n.class("Racine"), 41).expect("document");
    assert_eq!(document.revision(), 41);
    assert!(document.journal().is_empty());
    assert!(document.changes_since(41).is_empty());
    let root = document.root();
    let mut edit = document.edit();
    edit.create_child(
        root,
        n.reference("Racine", "annuaire"),
        Position::End,
        n.class("Annuaire"),
    )
    .expect("annuaire");
    drop(edit);
    assert_eq!(document.revision(), 42);
    assert_eq!(document.changes_since(41).len(), 1);
    assert_eq!(document.journal()[0].revision, 42);
}

/// Scenario "Racine abstraite refusée".
#[test]
fn abstract_root_is_refused() {
    let model = crate::test_support::network_model();
    let n = Names::new(&model);
    let error = Document::new(model, n.class("Equipement")).expect_err("abstract");
    assert_eq!(
        error,
        StoreError::AbstractClass {
            class: "Equipement".into()
        }
    );
    assert!(error.to_string().contains("Equipement"));
}

/// Scenario "Suppression de la racine refusée".
#[test]
fn root_cannot_be_deleted() {
    let (mut document, _n, annuaire, _) = directory(1);
    let root = document.root();
    let mut edit = document.edit();
    assert_eq!(edit.delete(root), Err(StoreError::RootNotDeletable));
    // Nothing of a batch with the root is deleted.
    assert_eq!(
        edit.delete_many(&[annuaire, root]),
        Err(StoreError::RootNotDeletable)
    );
    drop(edit);
    assert!(document.store().is_alive(root));
    assert!(document.store().is_alive(annuaire));
    assert_eq!(document.revision(), 1);
    assert_eq!(document.journal().len(), 1);
}

/// Giving a float: compared by its bits, so that -0.0 is a change and NaN again is none.
#[test]
fn floats_are_compared_by_their_bits() {
    let model = network_model();
    let n = Names::new(&model);
    let mut document = Document::new(model, n.class("Reseau")).expect("document");
    let root = document.root();
    let mut edit = document.edit();
    let station = edit
        .create_child(
            root,
            n.reference("Reseau", "stations"),
            Position::End,
            n.class("Station"),
        )
        .expect("station");
    let latitude = n.attr("Station", "latitude");
    edit.set(station, latitude, Value::Float(0.0)).expect("0.0");
    drop(edit);
    // -0.0 == 0.0 for `==`, but it is another value: it is stored and recorded.
    let revision = document.revision();
    document
        .edit()
        .set(station, latitude, Value::Float(-0.0))
        .expect("-0.0");
    assert_eq!(document.revision(), revision + 1);
    let Value::Float(stored) = document.store().get(station, latitude) else {
        panic!("float")
    };
    assert!(stored.is_sign_negative());
    // NaN != NaN for `==`, but giving it again changes nothing: nothing is recorded.
    document
        .edit()
        .set(station, latitude, Value::Float(f64::NAN))
        .expect("NaN");
    let revision = document.revision();
    document
        .edit()
        .set(station, latitude, Value::Float(f64::NAN))
        .expect("NaN again");
    assert_eq!(document.revision(), revision);
}

/// Scenario "Trois modifications dans une transaction".
#[test]
fn three_changes_in_one_transaction() {
    let (mut document, n, _, persons) = directory(1);
    let person = persons[0];
    let nom = n.attr("Personne", "nom");
    for i in 0..3 {
        // Revisions 2 to 4.
        let name = format!("Q{i}");
        document
            .edit()
            .set(person, nom, Value::Str(&name))
            .expect("nom");
    }
    assert_eq!(document.revision(), 4);

    let date: Date = "1985-03-12".parse().expect("date");
    let mut edit = document.edit();
    edit.set(person, nom, Value::Str("Dupont")).expect("nom");
    edit.set(person, n.attr("Personne", "prenom"), Value::Str("Marie"))
        .expect("prenom");
    edit.set(
        person,
        n.attr("Personne", "date_naissance"),
        Value::Date(date),
    )
    .expect("date");
    drop(edit);

    assert_eq!(document.revision(), 5);
    assert_eq!(document.journal().len(), 5);
    let last = document.journal().last().expect("transaction");
    assert_eq!(last.revision, 5);
    let attrs: Vec<AttrId> = last
        .changes
        .iter()
        .map(|change| match change {
            Change::Set { attr, .. } => *attr,
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(
        attrs,
        [
            nom,
            n.attr("Personne", "prenom"),
            n.attr("Personne", "date_naissance")
        ]
    );
}

/// Scenario "Transaction vide".
#[test]
fn empty_transaction() {
    let (mut document, _, _, _) = directory(2);
    let journal = document.journal().to_vec();
    drop(document.edit());
    assert_eq!(document.revision(), 1);
    assert_eq!(document.journal(), journal);
}

/// Scenario "Ancienne et nouvelle valeur".
#[test]
fn old_and_new_value() {
    let (mut document, n, _, persons) = directory(1);
    let nom = n.attr("Personne", "nom");
    document
        .edit()
        .set(persons[0], nom, Value::Str("Dupont"))
        .expect("nom");
    document
        .edit()
        .set(persons[0], nom, Value::Str("Dupond"))
        .expect("nom");
    let last = document.journal().last().expect("transaction");
    assert_eq!(
        last.changes,
        [Change::Set {
            obj: persons[0],
            attr: nom,
            old: OwnedValue::Str("Dupont".into()),
            new: OwnedValue::Str("Dupond".into())
        }]
    );
    // A value absent before is recorded as such.
    let prenom = n.attr("Personne", "prenom");
    document
        .edit()
        .set(persons[0], prenom, Value::Str("Marie"))
        .expect("prenom");
    let Change::Set { old, new, .. } = &document.journal().last().expect("tx").changes[0] else {
        panic!("not a set");
    };
    assert_eq!(
        (old, new.as_value()),
        (&OwnedValue::Unset, Value::Str("Marie"))
    );
}

/// Scenario "Valeur inchangée".
#[test]
fn unchanged_value() {
    let (mut document, n, _, persons) = directory(1);
    let nom = n.attr("Personne", "nom");
    document
        .edit()
        .set(persons[0], nom, Value::Str("Dupont"))
        .expect("nom");
    let revision = document.revision();
    document
        .edit()
        .set(persons[0], nom, Value::Str("Dupont"))
        .expect("nom");
    assert_eq!(document.revision(), revision);
    assert_eq!(document.journal().len(), 2);
}

/// Scenario "Valeur refusée".
#[test]
fn refused_value() {
    let (mut document, n, _, persons) = directory(1);
    let children = n.attr("Personne", "nombre_enfants");
    document
        .edit()
        .set(persons[0], children, Value::Int(2))
        .expect("children");
    let revision = document.revision();
    let mut edit = document.edit();
    let error = edit
        .set(persons[0], children, Value::Str("deux"))
        .expect_err("wrong type");
    assert!(
        matches!(error, StoreError::WrongValueType { .. }),
        "{error}"
    );
    drop(edit);
    assert_eq!(document.store().get(persons[0], children), Value::Int(2));
    assert_eq!(document.revision(), revision);
}

/// Scenario "Création enregistrée", at the end and at a position.
#[test]
fn creation_is_recorded() {
    let (mut document, n, annuaire, _) = directory(10);
    let personnes = n.reference("Annuaire", "personnes");
    let class = n.class("Personne");
    let mut edit = document.edit();
    let last = edit
        .create_child(annuaire, personnes, Position::End, class)
        .expect("person");
    let first = edit
        .create_child(annuaire, personnes, Position::At(0), class)
        .expect("person");
    drop(edit);
    let changes = &document.journal().last().expect("transaction").changes;
    assert_eq!(
        changes,
        &[
            Change::Created {
                obj: last,
                class,
                parent: annuaire,
                reference: personnes,
                index: 10
            },
            Change::Created {
                obj: first,
                class,
                parent: annuaire,
                reference: personnes,
                index: 0
            }
        ]
    );
    // A refused creation records nothing.
    let revision = document.revision();
    let error = document
        .edit()
        .create_child(annuaire, personnes, Position::At(99), class)
        .expect_err("past the end");
    assert!(matches!(error, StoreError::PositionOutOfRange { .. }));
    assert_eq!(document.revision(), revision);
}

/// Scenario "Suppression enregistrée".
#[test]
fn deletion_is_recorded() {
    let (mut document, n, annuaire, persons) = directory(5);
    document.edit().delete(persons[2]).expect("delete");
    let changes = &document.journal().last().expect("transaction").changes;
    assert_eq!(
        changes,
        &[Change::Deleted {
            obj: persons[2],
            parent: annuaire,
            reference: n.reference("Annuaire", "personnes"),
            index: 2
        }]
    );
    assert!(!document.store().is_alive(persons[2]));
}

/// Scenario "Suppression en lot" of `change-tracking`.
#[test]
fn batch_deletion_is_one_transaction() {
    let (mut document, n, annuaire, persons) = directory(5);
    let revision = document.revision();
    document
        .edit()
        .delete_many(&[persons[0], persons[2], persons[4]])
        .expect("delete");
    let personnes = n.reference("Annuaire", "personnes");
    assert_eq!(
        document.store().children(annuaire, personnes),
        [persons[1], persons[3]]
    );
    assert_eq!(document.revision(), revision + 1);
    let changes = &document.journal().last().expect("transaction").changes;
    let deleted: Vec<(ObjectId, usize)> = changes
        .iter()
        .map(|change| match change {
            Change::Deleted { obj, index, .. } => (*obj, *index),
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(deleted, [(persons[0], 0), (persons[2], 2), (persons[4], 4)]);
}

/// Scenario "Changements depuis une révision".
#[test]
fn changes_since_a_revision() {
    let (mut document, n, _, persons) = directory(1);
    let nom = n.attr("Personne", "nom");
    for name in ["A", "B"] {
        document
            .edit()
            .set(persons[0], nom, Value::Str(name))
            .expect("nom");
    }
    let noted = document.revision();
    assert_eq!(noted, 3);
    for name in ["C", "D"] {
        document
            .edit()
            .set(persons[0], nom, Value::Str(name))
            .expect("nom");
    }
    let since = document.changes_since(noted);
    let revisions: Vec<u64> = since.iter().map(|t| t.revision).collect();
    assert_eq!(revisions, [4, 5]);
    assert_eq!(since, &document.journal()[3..]);
    assert!(document.changes_since(document.revision()).is_empty());
    assert_eq!(document.changes_since(0).len(), 5);
}

/// Scenario "Lectures sans effet".
#[test]
fn reads_leave_the_revision_unchanged() {
    let (document, n, annuaire, persons) = directory(3);
    let revision = document.revision();
    let nom = n.attr("Personne", "nom");
    let personnes = n.reference("Annuaire", "personnes");
    for i in 0..1000 {
        let store = document.store();
        assert_eq!(store.children(annuaire, personnes).len(), 3);
        let name = format!("P{}", i % 3);
        assert_eq!(store.get(persons[i % 3], nom), Value::Str(&name));
    }
    assert_eq!(document.revision(), revision);
}

// --- Integration of a fragment (`Edit::replace`) ---

use crate::builder::{Builder, DataPath, PathSegment};
use crate::test_support::network_model;

/// A network document: two stations with a thermometer each, and one zone (revision 1).
struct Network {
    document: Document,
    n: Names,
    stations: Vec<ObjectId>,
    thermometers: Vec<ObjectId>,
    zone: ObjectId,
}

fn network() -> Network {
    let model = network_model();
    let n = Names::new(&model);
    let mut document = Document::new(model, n.class("Reseau")).expect("document");
    let root = document.root();
    let mut edit = document.edit();
    let mut stations = Vec::new();
    let mut thermometers = Vec::new();
    for name in ["Brest", "Quimper"] {
        let station = edit
            .create_child(
                root,
                n.reference("Reseau", "stations"),
                Position::End,
                n.class("Station"),
            )
            .expect("station");
        edit.set(station, n.attr("Station", "nom"), Value::Str(name))
            .expect("nom");
        let thermometer = edit
            .create_child(
                station,
                n.reference("Station", "equipements"),
                Position::End,
                n.class("Thermometre"),
            )
            .expect("thermometer");
        stations.push(station);
        thermometers.push(thermometer);
    }
    let zone = edit
        .create_child(
            root,
            n.reference("Reseau", "zones"),
            Position::End,
            n.class("ZoneAlerte"),
        )
        .expect("zone");
    drop(edit);
    Network {
        document,
        n,
        stations,
        thermometers,
        zone,
    }
}

/// The fragment of a builder that recorded no error.
fn fragment_of(builder: Builder) -> Fragment {
    builder.finish().expect("no load error").fragment
}

fn branch_path(names: &[&str]) -> DataPath {
    DataPath(
        names
            .iter()
            .map(|name| PathSegment::Name((*name).to_owned()))
            .collect(),
    )
}

/// A fragment for the branch `stations`: one station per name, each with a camera.
fn stations_fragment(model: &Arc<Model>, n: &Names, names: &[&str]) -> Fragment {
    let shape = Shape::of(model, n.reference("Reseau", "stations"));
    let mut builder = Builder::new(model.clone(), shape, branch_path(&["stations"]));
    for name in names {
        assert!(builder.begin_head(n.class("Station")));
        builder.set_text(n.attr("Station", "nom"), name);
        builder.begin_reference(n.reference("Station", "equipements"));
        assert!(builder.begin_object(n.class("Camera")));
        builder.end_object();
        builder.end_reference();
        builder.end_object();
    }
    fragment_of(builder)
}

fn name_of(store: &Store, n: &Names, station: ObjectId) -> String {
    match store.get(station, n.attr("Station", "nom")) {
        Value::Str(text) => text.to_owned(),
        other => panic!("{other:?}"),
    }
}

/// Scenario "Remplacement d'une liste", then a second integration in the same branch.
#[test]
fn replace_a_list() {
    let Network {
        mut document,
        n,
        stations: old_stations,
        thermometers,
        zone,
    } = network();
    // A fragment must be built with the document's model: the same `Arc`.
    let model = document.store().model_arc().clone();
    let stations = n.reference("Reseau", "stations");
    let root = document.root();
    let target = Target::Reference {
        parent: root,
        reference: stations,
    };
    let fragment = stations_fragment(&model, &n, &["A", "B", "C"]);
    let revision = document.revision();
    document.edit().replace(target, fragment).expect("replace");

    let store = document.store();
    store.assert_consistent(&[root]);
    let new_stations = store.children(root, stations).to_vec();
    let names: Vec<String> = new_stations
        .iter()
        .map(|&s| name_of(store, &n, s))
        .collect();
    assert_eq!(names, ["A", "B", "C"]);
    for old in old_stations.iter().chain(&thermometers) {
        assert!(!store.is_alive(*old), "{old:?}");
    }
    assert!(store.is_alive(zone));
    assert_eq!(store.children(root, n.reference("Reseau", "zones")), [zone]);
    assert_eq!(document.revision(), revision + 1);
    assert_eq!(
        document.journal().last().expect("transaction").changes,
        [Change::Replaced {
            target,
            objects: new_stations.clone()
        }]
    );

    // A second integration in the same branch replaces the first one.
    let fragment = stations_fragment(&model, &n, &["D"]);
    document.edit().replace(target, fragment).expect("replace");
    let store = document.store();
    store.assert_consistent(&[root]);
    let last = store.children(root, stations);
    assert_eq!(last.len(), 1);
    assert_eq!(name_of(store, &n, last[0]), "D");
    assert!(new_stations.iter().all(|&s| !store.is_alive(s)));
    assert!(last[0] > *new_stations.last().expect("station"));
}

/// A fragment of one station named `name`, for the end of the branch `stations`.
fn one_station(model: &Arc<Model>, n: &Names, name: &str) -> Fragment {
    let shape = Shape {
        class: n.class("Station"),
        many: false,
    };
    let mut builder = Builder::new(model.clone(), shape, branch_path(&["stations"]));
    assert!(builder.begin_head(n.class("Station")));
    builder.set_text(n.attr("Station", "nom"), name);
    builder.end_object();
    fragment_of(builder)
}

/// `Edit::append`: the objects of a fragment go at the end of a list, the others stay, and
/// the transaction records one `Change::Appended`; a fragment of a list is refused.
#[test]
fn append_to_a_list() {
    let Network {
        mut document,
        n,
        stations: old_stations,
        ..
    } = network();
    let model = document.store().model_arc().clone();
    let stations = n.reference("Reseau", "stations");
    let root = document.root();
    let revision = document.revision();
    let appended = {
        let mut edit = document.edit();
        edit.append(root, stations, one_station(&model, &n, "Z"))
            .expect("append")
    };
    let store = document.store();
    store.assert_consistent(&[root]);
    let children = store.children(root, stations);
    assert_eq!(&children[..old_stations.len()], &old_stations[..]);
    assert_eq!(&children[old_stations.len()..], &appended[..]);
    assert_eq!(name_of(store, &n, appended[0]), "Z");
    assert_eq!(document.revision(), revision + 1);
    assert_eq!(
        document.journal().last().expect("transaction").changes,
        [Change::Appended {
            parent: root,
            reference: stations,
            objects: appended,
        }]
    );

    // A fragment of a list is not one object of the list: nothing changes.
    let list = stations_fragment(&model, &n, &["A"]);
    let before = document.store().children(root, stations).len();
    let error = document.edit().append(root, stations, list);
    assert!(
        matches!(error, Err(IntegrateError::WrongShape { .. })),
        "{error:?}"
    );
    assert_eq!(document.store().children(root, stations).len(), before);
}

/// Scenario "Valeurs intactes après intégration": every base type, a text longer than a block
/// of the string arena, children, and identifiers never given before.
#[test]
fn values_are_intact_after_integration() {
    let Network {
        mut document, n, ..
    } = network();
    let model = document.store().model_arc().clone();
    let root = document.root();
    // Identifiers are indexes in creation order: all those given so far are below this one.
    let next_id = document
        .store()
        .descendants(root)
        .iter()
        .max()
        .expect("root")
        .index()
        + 1;
    let long = "é".repeat(600_000); // 1.2 MB: a block of its own
    let shape = Shape::of(&model, n.reference("Reseau", "stations"));
    let mut builder = Builder::new(model.clone(), shape, branch_path(&["stations"]));
    assert!(builder.begin_head(n.class("Station")));
    let texts = [
        ("nom", "Brest-Guipavas"),
        ("latitude", "48.44"),
        ("altitude", "94"),
        ("mise_en_service", "1985-03-12"),
        ("active", "true"),
        ("categorie", "SYNOPTIQUE"),
        ("description", long.as_str()),
    ];
    for (attr, text) in texts {
        builder.set_text(n.attr("Station", attr), text);
    }
    builder.begin_reference(n.reference("Station", "equipements"));
    assert!(builder.begin_object(n.class("Thermometre")));
    builder.begin_reference(n.reference("Capteur", "mesures"));
    assert!(builder.begin_object(n.class("Releve")));
    builder.set_text(n.attr("Mesure", "instant"), "2026-03-12T10:15:00.123456Z");
    for _ in 0..2 {
        builder.end_object();
        builder.end_reference();
    }
    builder.end_object();
    let fragment = fragment_of(builder);
    // What the fragment holds, read before the integration.
    let expected = dump(fragment.store(), fragment.heads()[0]);

    let target = Target::Reference {
        parent: root,
        reference: n.reference("Reseau", "stations"),
    };
    document.edit().replace(target, fragment).expect("replace");
    let store = document.store();
    store.assert_consistent(&[root]);
    let station = store.children(root, n.reference("Reseau", "stations"))[0];
    assert_eq!(dump(store, station), expected);
    assert!(
        store
            .descendants(station)
            .iter()
            .all(|id| id.index() >= next_id),
        "identifiers reused"
    );
    assert_eq!(
        store.get(station, n.attr("Station", "description")),
        Value::Str(&long)
    );
}

/// The classes and values of a subtree, depth first.
fn dump(store: &Store, obj: ObjectId) -> Vec<String> {
    let model = store.model();
    store
        .descendants(obj)
        .into_iter()
        .map(|id| {
            let class = model.class(store.class_of(id));
            let values: Vec<String> = class
                .attributes()
                .iter()
                .map(|a| format!("{}={:?}", a.name(), store.get(id, a.id())))
                .collect();
            format!("{} {}", class.name(), values.join(" "))
        })
        .collect()
}

/// Scenario "Remplacement de la racine".
#[test]
fn replace_the_root() {
    let Network {
        mut document,
        n,
        stations,
        zone,
        ..
    } = network();
    let model = document.store().model_arc().clone();
    let old_root = document.root();
    let shape = Shape::root(n.class("Reseau"));
    let mut builder = Builder::new(model.clone(), shape, DataPath::default());
    assert!(builder.begin_head(n.class("Reseau")));
    builder.set_text(n.attr("Reseau", "nom"), "Bretagne");
    builder.begin_reference(n.reference("Reseau", "stations"));
    assert!(builder.begin_object(n.class("Station")));
    builder.end_object();
    builder.end_reference();
    builder.end_object();
    document
        .edit()
        .replace(Target::Root, fragment_of(builder))
        .expect("replace");

    let root = document.root();
    let store = document.store();
    store.assert_consistent(&[root]);
    assert_ne!(root, old_root);
    assert_eq!(store.root(), Some(root));
    assert_eq!(
        store.get(root, n.attr("Reseau", "nom")),
        Value::Str("Bretagne")
    );
    assert_eq!(
        store
            .children(root, n.reference("Reseau", "stations"))
            .len(),
        1
    );
    for old in stations.iter().chain([&old_root, &zone]) {
        assert!(!store.is_alive(*old), "{old:?}");
    }
    assert_eq!(
        document.journal().last().expect("transaction").changes,
        [Change::Replaced {
            target: Target::Root,
            objects: vec![root]
        }]
    );
}

/// A single reference is replaced too, here twice in a row.
#[test]
fn replace_a_single_reference() {
    let (mut document, n, annuaire, persons) = directory(2);
    let model = document.store().model_arc().clone();
    let root = document.root();
    let reference = n.reference("Racine", "annuaire");
    let target = Target::Reference {
        parent: root,
        reference,
    };
    for _ in 0..2 {
        let shape = Shape::of(&model, reference);
        let mut builder = Builder::new(model.clone(), shape, branch_path(&["annuaire"]));
        assert!(builder.begin_head(n.class("Annuaire")));
        builder.begin_reference(n.reference("Annuaire", "personnes"));
        assert!(builder.begin_object(n.class("Personne")));
        builder.end_object();
        builder.end_reference();
        builder.end_object();
        document
            .edit()
            .replace(target, fragment_of(builder))
            .expect("replace");
        document.store().assert_consistent(&[root]);
    }
    let store = document.store();
    assert!(!store.is_alive(annuaire));
    assert!(persons.iter().all(|&p| !store.is_alive(p)));
    let new = store.children(root, reference);
    assert_eq!(new.len(), 1);
    assert_eq!(
        store
            .children(new[0], n.reference("Annuaire", "personnes"))
            .len(),
        1
    );
}

/// Scenario "Fragment d'un autre type".
#[test]
fn fragment_of_another_type_is_refused() {
    let Network {
        mut document,
        n,
        stations,
        ..
    } = network();
    let model = document.store().model_arc().clone();
    let shape = Shape::of(&model, n.reference("Reseau", "zones"));
    let fragment = fragment_of(Builder::new(model, shape, branch_path(&["zones"])));
    let root = document.root();
    let revision = document.revision();
    let target = Target::Reference {
        parent: root,
        reference: n.reference("Reseau", "stations"),
    };
    let error = document
        .edit()
        .replace(target, fragment)
        .expect_err("other type");
    assert_eq!(
        error,
        IntegrateError::WrongShape {
            expected: "a list of `Station`".into(),
            found: "a list of `ZoneAlerte`".into()
        }
    );
    assert_eq!(
        document
            .store()
            .children(root, n.reference("Reseau", "stations")),
        stations
    );
    assert_eq!(document.revision(), revision);
    assert_eq!(document.journal().len(), 1);
}

/// Scenario "Liste pour une référence simple".
#[test]
fn list_for_a_single_reference_is_refused() {
    let (mut document, n, annuaire, _) = directory(1);
    let model = document.store().model_arc().clone();
    let shape = Shape {
        class: n.class("Annuaire"),
        many: true,
    };
    let fragment = fragment_of(Builder::new(model, shape, DataPath::default()));
    let root = document.root();
    let reference = n.reference("Racine", "annuaire");
    let target = Target::Reference {
        parent: root,
        reference,
    };
    let error = document.edit().replace(target, fragment).expect_err("list");
    assert!(
        matches!(error, IntegrateError::WrongShape { .. }),
        "{error}"
    );
    assert_eq!(document.store().children(root, reference), [annuaire]);
}

/// Scenario "Racine vide".
#[test]
fn empty_root_fragment_is_refused() {
    let (mut document, n, annuaire, _) = directory(1);
    let model = document.store().model_arc().clone();
    let shape = Shape::root(n.class("Racine"));
    let fragment = fragment_of(Builder::new(model, shape, DataPath::default()));
    let root = document.root();
    let error = document
        .edit()
        .replace(Target::Root, fragment)
        .expect_err("empty");
    assert_eq!(error, IntegrateError::EmptyRoot);
    assert_eq!(document.root(), root);
    assert!(document.store().is_alive(annuaire));
}

/// A fragment built with another model (even compiled from the same file) is refused.
#[test]
fn fragment_of_another_model_is_refused() {
    let (mut document, n, _, _) = directory(1);
    let other = directory_model();
    let shape = Shape::root(n.class("Racine"));
    let fragment = fragment_of(Builder::new(other, shape, DataPath::default()));
    let error = document
        .edit()
        .replace(Target::Root, fragment)
        .expect_err("other model");
    assert_eq!(error, IntegrateError::OtherModel);
}

/// Scenario "Fragment lu dans un autre thread".
#[test]
fn fragment_read_in_another_thread() {
    let Network {
        mut document, n, ..
    } = network();
    let model = document.store().model_arc().clone();
    let names = n.clone();
    let handle = std::thread::spawn(move || stations_fragment(&model, &names, &["Lointaine"]));
    let fragment = handle.join().expect("thread");
    let root = document.root();
    let stations = n.reference("Reseau", "stations");
    let target = Target::Reference {
        parent: root,
        reference: stations,
    };
    document.edit().replace(target, fragment).expect("replace");
    let store = document.store();
    let station = store.children(root, stations)[0];
    assert_eq!(name_of(store, &n, station), "Lointaine");
}

// --- Non-containment references ---

use crate::store::LinkRef;
use crate::test_support::links_model;

/// A document of the links model: the branch `types` holds the given types (class and name),
/// read from one fragment, and the branch `items` the given items (code, identifier of their
/// `type`, identifiers they `use`), read from another, as two sources would be.
fn links_document(
    types: &[(&str, &str)],
    items: &[(&str, &str, &[&str])],
) -> (Document, Names, Vec<ObjectId>, Vec<ObjectId>) {
    let model = links_model();
    let n = Names::new(&model);
    let mut document = Document::new(model.clone(), n.class("Root")).expect("document");
    let root = document.root();

    let types_ref = n.reference("Root", "types");
    let mut builder = Builder::new(
        model.clone(),
        Shape::of(&model, types_ref),
        branch_path(&["types"]),
    );
    for (class, name) in types {
        assert!(builder.begin_head(n.class(class)));
        builder.set_text(n.attr("Type", "name"), name);
        builder.end_object();
    }
    let target = Target::Reference {
        parent: root,
        reference: types_ref,
    };
    document
        .edit()
        .replace(target, fragment_of(builder))
        .expect("types");

    let items_ref = n.reference("Root", "items");
    let mut builder = Builder::new(
        model.clone(),
        Shape::of(&model, items_ref),
        branch_path(&["items"]),
    );
    for (code, r#type, uses) in items {
        assert!(builder.begin_head(n.class("Item")));
        builder.set_text(n.attr("Item", "code"), code);
        builder.add_link(n.reference("Item", "type"), r#type);
        for used in *uses {
            builder.add_link(n.reference("Item", "uses"), used);
        }
        builder.end_object();
    }
    let target = Target::Reference {
        parent: root,
        reference: items_ref,
    };
    document
        .edit()
        .replace(target, fragment_of(builder))
        .expect("items");
    let store = document.store();
    let types = store.children(root, types_ref).to_vec();
    let items = store.children(root, items_ref).to_vec();
    (document, n, types, items)
}

/// Resolution: a target in the other fragment, a target of a subclass, an identifier not found
/// and an ambiguous one left unresolved: the second fragment resolves them when its transaction
/// ends. A resolution asked again changes neither the revision nor the journal.
#[test]
fn links_resolved_across_fragments() {
    let (mut document, n, types, items) = links_document(
        &[
            ("BaseType", "String"),
            ("DataType", "Texte"),
            ("DataType", "Double"),
            ("BaseType", "Double"),
        ],
        &[
            ("a", "String", &["Texte", "Inconnu", "String"]),
            ("b", "Double", &[]),
        ],
    );
    let revision = document.revision();
    let journal = document.journal().len();
    assert_eq!(document.resolve_links(), 2);
    assert_eq!(document.revision(), revision);
    assert_eq!(document.journal().len(), journal);

    let store = document.store();
    let (r#type, uses) = (n.reference("Item", "type"), n.reference("Item", "uses"));
    assert_eq!(
        store.link(items[0], r#type),
        Some(LinkRef::Object(types[0]))
    );
    assert_eq!(
        store.links(items[0], uses),
        [
            LinkRef::Object(types[1]),
            LinkRef::Unresolved("Inconnu"),
            LinkRef::Object(types[0])
        ]
    );
    assert_eq!(
        store.link(items[1], r#type),
        Some(LinkRef::Unresolved("Double"))
    );
    assert_eq!(store.unresolved_count(), 2);
    assert_eq!(store.unresolved_by_walk(), 2);
}

/// A model without non-containment references has nothing to resolve.
#[test]
fn nothing_to_resolve_without_links() {
    let (mut document, ..) = directory(3);
    assert_eq!(document.resolve_links(), 0);
}

/// Scenario "Suppression d'une cible": the links to a deleted type become unresolved with its
/// name, in a single reference and in a list; the item that held them stays.
#[test]
fn deleted_target_becomes_unresolved() {
    let (mut document, n, types, items) = links_document(
        &[("BaseType", "String"), ("DataType", "Texte")],
        &[("a", "Texte", &["String", "Texte"]), ("b", "String", &[])],
    );
    assert_eq!(document.resolve_links(), 0);
    document.edit().delete(types[1]).expect("delete");
    let store = document.store();
    let (r#type, uses) = (n.reference("Item", "type"), n.reference("Item", "uses"));
    assert!(store.is_alive(items[0]));
    assert_eq!(
        store.link(items[0], r#type),
        Some(LinkRef::Unresolved("Texte"))
    );
    assert_eq!(
        store.links(items[0], uses),
        [LinkRef::Object(types[0]), LinkRef::Unresolved("Texte")]
    );
    assert_eq!(
        store.link(items[1], r#type),
        Some(LinkRef::Object(types[0]))
    );
}

/// The same for several targets deleted at once, and for a target deleted with its ancestor.
#[test]
fn deleted_targets_in_a_batch_and_with_an_ancestor() {
    let (mut document, n, types, items) = links_document(
        &[("BaseType", "String"), ("DataType", "Texte")],
        &[("a", "Texte", &["String"]), ("b", "String", &[])],
    );
    document.resolve_links();
    document
        .edit()
        .delete_many(&[types[0], types[1]])
        .expect("delete");
    let store = document.store();
    let r#type = n.reference("Item", "type");
    assert_eq!(
        store.link(items[0], r#type),
        Some(LinkRef::Unresolved("Texte"))
    );
    assert_eq!(
        store.link(items[1], r#type),
        Some(LinkRef::Unresolved("String"))
    );
    assert_eq!(
        store.links(items[0], n.reference("Item", "uses")),
        [LinkRef::Unresolved("String")]
    );

    // `a` designates `c`, a child of `b`: deleting `b` deletes `c`, and `a` keeps its name.
    let (mut document, n, _, items) = links_document(
        &[("BaseType", "String")],
        &[("a", "String", &[]), ("b", "String", &[])],
    );
    document.resolve_links();
    let next = n.reference("Item", "next");
    // No transaction sets a link yet: the store does it directly, as a later resolution would.
    let mut edit = document.edit();
    let c = edit
        .create_child(
            items[1],
            n.reference("Item", "children"),
            Position::End,
            n.class("Item"),
        )
        .expect("c");
    edit.set(c, n.attr("Item", "code"), Value::Str("c"))
        .expect("code");
    drop(edit);
    document.store.add_link_to(items[0], next, c);
    document.edit().delete(items[1]).expect("delete");
    assert!(document.store().is_alive(items[0]));
    assert_eq!(
        document.store().link(items[0], next),
        Some(LinkRef::Unresolved("c"))
    );
}

/// A branch replaced (read again): the links to its old objects become unresolved references,
/// as for a deletion, and never designate a freed object.
#[test]
fn replaced_branch_leaves_unresolved_links() {
    let (mut document, n, _types, items) = links_document(
        &[("BaseType", "String"), ("DataType", "Texte")],
        &[("a", "Texte", &["String"])],
    );
    assert_eq!(document.resolve_links(), 0);
    let model = document.store().model_arc().clone();
    let types_ref = n.reference("Root", "types");
    let builder = Builder::new(
        model.clone(),
        Shape::of(&model, types_ref),
        branch_path(&["types"]),
    );
    let target = Target::Reference {
        parent: document.root(),
        reference: types_ref,
    };
    document
        .edit()
        .replace(target, fragment_of(builder))
        .expect("replace");
    let store = document.store();
    assert_eq!(
        store.link(items[0], n.reference("Item", "type")),
        Some(LinkRef::Unresolved("Texte"))
    );
    assert_eq!(
        store.links(items[0], n.reference("Item", "uses")),
        [LinkRef::Unresolved("String")]
    );
}

// --- Change of a link (scenarios of "Changement de lien enregistré") ---

/// A document of the links model with the types `String` and `Texte`, and the items `a`, whose
/// type is `String`, and `b`, whose type `Inconnu` is unresolved.
fn typed_items() -> (Document, Names, Vec<ObjectId>, Vec<ObjectId>) {
    let (mut document, n, types, items) = links_document(
        &[("BaseType", "String"), ("DataType", "Texte")],
        &[("a", "String", &[]), ("b", "Inconnu", &[])],
    );
    document.resolve_links();
    (document, n, types, items)
}

/// Scenario "Ancien et nouveau lien".
#[test]
fn old_and_new_link() {
    let (mut document, n, types, items) = typed_items();
    let r#type = n.reference("Item", "type");
    let revision = document.revision();
    document
        .edit()
        .set_link(items[0], r#type, Some(types[1]))
        .expect("link");
    assert_eq!(document.revision(), revision + 1);
    assert_eq!(
        document.changes_since(revision)[0].changes,
        [Change::Linked {
            obj: items[0],
            reference: r#type,
            old: Some(OwnedLink::Object(types[0])),
            new: Some(OwnedLink::Object(types[1])),
        }]
    );
}

/// Scenario "Référence non résolue remplacée".
#[test]
fn unresolved_link_replaced() {
    let (mut document, n, types, items) = typed_items();
    let r#type = n.reference("Item", "type");
    let revision = document.revision();
    document
        .edit()
        .set_link(items[1], r#type, Some(types[0]))
        .expect("link");
    assert_eq!(
        document.changes_since(revision)[0].changes,
        [Change::Linked {
            obj: items[1],
            reference: r#type,
            old: Some(OwnedLink::Unresolved("Inconnu".into())),
            new: Some(OwnedLink::Object(types[0])),
        }]
    );
    assert_eq!(
        document.store().link(items[1], r#type),
        Some(LinkRef::Object(types[0]))
    );
}

/// Scenario "Lien non résolu déplacé", then a resolved one, and none.
#[test]
fn link_moved() {
    let (mut document, n, types, items) = typed_items();
    let r#type = n.reference("Item", "type");
    let unresolved = document.store().unresolved_count();
    let revision = document.revision();
    let linked = |obj, old, new| Change::Linked {
        obj,
        reference: r#type,
        old,
        new,
    };
    let (first, unknown) = (
        Some(OwnedLink::Object(types[0])),
        Some(OwnedLink::Unresolved("Inconnu".into())),
    );
    let mut edit = document.edit();
    edit.move_link(items[1], items[0], r#type).expect("moved");
    drop(edit);
    assert_eq!(
        document.changes_since(revision)[0].changes,
        [
            linked(items[0], first, unknown.clone()),
            linked(items[1], unknown, None)
        ]
    );
    assert_eq!(document.store().unresolved_count(), unresolved);

    let mut edit = document.edit();
    edit.set_link(items[0], r#type, Some(types[1]))
        .expect("link");
    edit.move_link(items[0], items[1], r#type).expect("moved");
    edit.move_link(items[0], items[1], r#type).expect("nothing");
    drop(edit);
    let link = |item| document.store().link(item, r#type);
    assert_eq!(link(items[0]), None);
    assert_eq!(link(items[1]), Some(LinkRef::Object(types[1])));
}

/// Scenario "Lien vidé".
#[test]
fn link_emptied() {
    let (mut document, n, types, items) = typed_items();
    let r#type = n.reference("Item", "type");
    let revision = document.revision();
    document
        .edit()
        .set_link(items[0], r#type, None)
        .expect("empty");
    assert_eq!(document.store().link(items[0], r#type), None);
    assert_eq!(
        document.changes_since(revision)[0].changes,
        [Change::Linked {
            obj: items[0],
            reference: r#type,
            old: Some(OwnedLink::Object(types[0])),
            new: None,
        }]
    );
}

/// Scenario "Lien inchangé".
#[test]
fn unchanged_link() {
    let (mut document, n, types, items) = typed_items();
    let revision = document.revision();
    let journal = document.journal().len();
    document
        .edit()
        .set_link(items[0], n.reference("Item", "type"), Some(types[0]))
        .expect("same link");
    assert_eq!(document.revision(), revision);
    assert_eq!(document.journal().len(), journal);
}

/// Scenarios "Cible d'une autre classe refusée" and "Cible supprimée refusée".
#[test]
fn refused_targets() {
    let (mut document, n, types, items) = typed_items();
    let r#type = n.reference("Item", "type");
    let revision = document.revision();
    let result = document.edit().set_link(items[0], r#type, Some(items[1]));
    assert!(matches!(result, Err(StoreError::NonConformingClass { .. })));
    assert_eq!(document.revision(), revision);
    document.edit().delete(types[1]).expect("delete");
    let revision = document.revision();
    let result = document.edit().set_link(items[0], r#type, Some(types[1]));
    assert!(matches!(result, Err(StoreError::DeadTarget { .. })));
    assert_eq!(document.revision(), revision);
    assert_eq!(
        document.store().link(items[0], r#type),
        Some(LinkRef::Object(types[0]))
    );
}

// --- Entries removed from a list of links ---

/// The types `String`, `Texte` and `Date`, and an item `a` whose `uses` designate them all, then
/// an unknown identifier; links resolved.
fn item_using_three_types() -> (Document, Names, Vec<ObjectId>, ObjectId) {
    let (mut document, n, types, items) = links_document(
        &[
            ("BaseType", "String"),
            ("DataType", "Texte"),
            ("BaseType", "Date"),
        ],
        &[("a", "String", &["String", "Texte", "Date", "Inconnu"])],
    );
    document.resolve_links();
    (document, n, types, items[0])
}

/// Scenario "Entrée retirée".
#[test]
fn entry_removed() {
    let (mut document, n, types, a) = item_using_three_types();
    let uses = n.reference("Item", "uses");
    let revision = document.revision();
    document.edit().remove_link(a, uses, 1).expect("remove");
    assert_eq!(
        document.store().links(a, uses),
        [
            LinkRef::Object(types[0]),
            LinkRef::Object(types[2]),
            LinkRef::Unresolved("Inconnu")
        ]
    );
    assert_eq!(
        document.changes_since(revision)[0].changes,
        [Change::Unlinked {
            obj: a,
            reference: uses,
            index: 1,
            old: OwnedLink::Object(types[1]),
        }]
    );
}

/// A link added at the end of a list, by the document edited; a target of another class refused.
#[test]
fn entry_added() {
    let (mut document, n, types, a) = item_using_three_types();
    let uses = n.reference("Item", "uses");
    let revision = document.revision();
    document.edit().add_link(a, uses, types[1]).expect("added");
    let links = document.store().links(a, uses);
    assert_eq!(links.last(), Some(&LinkRef::Object(types[1])));
    assert_eq!(links.len(), 5);
    assert_eq!(
        document.changes_since(revision)[0].changes,
        [Change::LinkAdded {
            obj: a,
            reference: uses,
            target: types[1],
        }]
    );
    let revision = document.revision();
    assert!(document.edit().add_link(a, uses, a).is_err());
    assert_eq!(document.store().links(a, uses).len(), 5);
    assert_eq!(document.revision(), revision);
}

/// Scenario "Référence non résolue retirée".
#[test]
fn unresolved_entry_removed() {
    let (mut document, n, _, a) = item_using_three_types();
    let uses = n.reference("Item", "uses");
    let revision = document.revision();
    document.edit().remove_link(a, uses, 3).expect("remove");
    assert_eq!(document.store().links(a, uses).len(), 3);
    assert_eq!(
        document.changes_since(revision)[0].changes,
        [Change::Unlinked {
            obj: a,
            reference: uses,
            index: 3,
            old: OwnedLink::Unresolved("Inconnu".into()),
        }]
    );
}

/// Scenario "Position hors de la liste".
#[test]
fn entry_out_of_the_list_refused() {
    let (mut document, n, _, a) = item_using_three_types();
    let uses = n.reference("Item", "uses");
    let revision = document.revision();
    assert_eq!(
        document.edit().remove_link(a, uses, 5),
        Err(StoreError::PositionOutOfRange {
            position: 5,
            len: 4
        })
    );
    assert_eq!(document.store().links(a, uses).len(), 4);
    assert_eq!(document.revision(), revision);
}

/// The links to the targets taken away: the single reference emptied, the entries of the list
/// removed from the last to the first, the unresolved entry and the other links kept.
#[test]
fn links_to_targets_taken_away() {
    let (mut document, n, types, a) = item_using_three_types();
    let (r#type, uses) = (n.reference("Item", "type"), n.reference("Item", "uses"));
    let targets = HashSet::from([types[0], types[2]]);
    let revision = document.revision();
    {
        let mut edit = document.edit();
        edit.unlink_targets(a, r#type, &targets);
        edit.unlink_targets(a, uses, &targets);
    }
    let store = document.store();
    assert_eq!(store.link(a, r#type), None);
    assert_eq!(
        store.links(a, uses),
        [LinkRef::Object(types[1]), LinkRef::Unresolved("Inconnu")]
    );
    let changes = &document.changes_since(revision)[0].changes;
    assert_eq!(
        changes[..],
        [
            Change::Linked {
                obj: a,
                reference: r#type,
                old: Some(OwnedLink::Object(types[0])),
                new: None,
            },
            Change::Unlinked {
                obj: a,
                reference: uses,
                index: 2,
                old: OwnedLink::Object(types[2]),
            },
            Change::Unlinked {
                obj: a,
                reference: uses,
                index: 0,
                old: OwnedLink::Object(types[0]),
            },
        ]
    );
    // Replaying the removals in order on the list as it was read gives the list now.
    let mut replayed = vec![
        LinkRef::Object(types[0]),
        LinkRef::Object(types[1]),
        LinkRef::Object(types[2]),
        LinkRef::Unresolved("Inconnu"),
    ];
    for change in changes {
        if let Change::Unlinked { index, .. } = change {
            replayed.remove(*index);
        }
    }
    assert_eq!(document.store().links(a, uses), replayed);
}

/// A reference that designates none of the targets is left as it is, without change.
#[test]
fn links_to_other_targets_kept() {
    let (mut document, n, types, a) = item_using_three_types();
    let revision = document.revision();
    document
        .edit()
        .unlink_targets(a, n.reference("Item", "type"), &HashSet::from([types[1]]));
    assert_eq!(document.revision(), revision);
    assert_eq!(
        document.store().link(a, n.reference("Item", "type")),
        Some(LinkRef::Object(types[0]))
    );
}

/// The links to the deleted objects taken away, then the objects deleted, in one transaction;
/// with the root among the objects, nothing changes, not even a link.
#[test]
fn deletion_that_clears_its_links() {
    let (mut document, n, types, a) = item_using_three_types();
    let (r#type, uses) = (n.reference("Item", "type"), n.reference("Item", "uses"));
    let found = document.store().referrers(&[types[1]]);
    assert_eq!(found.found, [(a, uses)]);
    let root = document.root();
    let revision = document.revision();
    assert_eq!(
        document
            .edit()
            .delete_many_clearing(&[types[1], root], &found.found, &found.targets),
        Err(StoreError::RootNotDeletable)
    );
    assert_eq!(document.revision(), revision);
    assert_eq!(document.store().links(a, uses).len(), 4);

    document
        .edit()
        .delete_many_clearing(&[types[1]], &found.found, &found.targets)
        .expect("delete");
    assert_eq!(document.revision(), revision + 1);
    assert!(!document.store().is_alive(types[1]));
    assert_eq!(
        document.store().links(a, uses),
        [
            LinkRef::Object(types[0]),
            LinkRef::Object(types[2]),
            LinkRef::Unresolved("Inconnu")
        ]
    );
    assert_eq!(
        document.store().link(a, r#type),
        Some(LinkRef::Object(types[0]))
    );
}

// --- Unresolved references counted, and resolved again after a transaction ---

/// The counter of the unresolved references equals a walk of the whole store.
fn assert_unresolved_counted(document: &Document) {
    let store = document.store();
    assert_eq!(store.unresolved_count(), store.unresolved_by_walk());
}

/// The counter follows every kind of operation: reading, deletion of a target, a link emptied or
/// replaced, an entry removed, a branch replaced, a resolution, the deletion of an object that
/// holds unresolved references.
#[test]
fn unresolved_count_follows_every_operation() {
    let (mut document, n, types, items) = links_document(
        &[("BaseType", "String"), ("DataType", "Texte")],
        &[
            ("a", "Texte", &["String", "Inconnu", "Texte"]),
            ("b", "Inconnu", &["Autre"]),
        ],
    );
    let (r#type, uses) = (n.reference("Item", "type"), n.reference("Item", "uses"));
    // Read: `Inconnu` twice and `Autre`.
    assert_eq!(document.store().unresolved_count(), 3);
    assert_unresolved_counted(&document);

    // A target deleted: `Texte` twice more.
    document.edit().delete(types[1]).expect("delete");
    assert_eq!(document.store().unresolved_count(), 5);
    assert_unresolved_counted(&document);

    // An unresolved single reference replaced by a link, then emptied.
    document
        .edit()
        .set_link(items[1], r#type, Some(types[0]))
        .expect("link");
    assert_unresolved_counted(&document);
    document
        .edit()
        .set_link(items[0], r#type, None)
        .expect("empty");
    assert_eq!(document.store().unresolved_count(), 3);
    assert_unresolved_counted(&document);

    // An unresolved entry removed from a list.
    document
        .edit()
        .remove_link(items[0], uses, 1)
        .expect("remove");
    assert_eq!(document.store().unresolved_count(), 2);
    assert_unresolved_counted(&document);

    // The branch of the types replaced by an empty one: `String` twice more (`Texte` and
    // `Autre` were left).
    let model = document.store().model_arc().clone();
    let types_ref = n.reference("Root", "types");
    let builder = Builder::new(
        model.clone(),
        Shape::of(&model, types_ref),
        branch_path(&["types"]),
    );
    let target = Target::Reference {
        parent: document.root(),
        reference: types_ref,
    };
    document
        .edit()
        .replace(target, fragment_of(builder))
        .expect("replace");
    assert_eq!(document.store().unresolved_count(), 4);
    assert_unresolved_counted(&document);

    // A type named `String` created: two references resolved at the end of the transaction.
    let mut edit = document.edit();
    let string = edit
        .create_child(edit.root(), types_ref, Position::End, n.class("BaseType"))
        .expect("type");
    edit.set(string, n.attr("Type", "name"), Value::Str("String"))
        .expect("name");
    drop(edit);
    assert_eq!(document.store().unresolved_count(), 2);
    assert_unresolved_counted(&document);

    // The items deleted with their unresolved references.
    document.edit().delete_many(&items).expect("delete");
    assert_eq!(document.store().unresolved_count(), 0);
    assert_unresolved_counted(&document);
}

/// Scenario "Classe recréée": the type deleted while keeping its name, then created again with
/// that name, is designated again, outside the journal.
#[test]
fn target_created_again() {
    let (mut document, n, types, items) = links_document(
        &[("BaseType", "String"), ("DataType", "Texte")],
        &[("a", "Texte", &[])],
    );
    let r#type = n.reference("Item", "type");
    document.edit().delete(types[1]).expect("delete");
    assert_eq!(
        document.store().link(items[0], r#type),
        Some(LinkRef::Unresolved("Texte"))
    );
    let revision = document.revision();
    let mut edit = document.edit();
    let texte = edit
        .create_child(
            edit.root(),
            n.reference("Root", "types"),
            Position::End,
            n.class("DataType"),
        )
        .expect("type");
    edit.set(texte, n.attr("Type", "name"), Value::Str("Texte"))
        .expect("name");
    drop(edit);
    assert_eq!(
        document.store().link(items[0], r#type),
        Some(LinkRef::Object(texte))
    );
    // The transaction holds the creation and the name, not the resolution.
    let changes = &document.changes_since(revision)[0].changes;
    assert_eq!(changes.len(), 2);
    assert!(
        changes
            .iter()
            .all(|change| !matches!(change, Change::Linked { .. }))
    );
}

/// Scenarios "Ambiguïté levée" and "Sans modification de source": renaming one of two types of
/// the same name resolves the reference that named them; the transaction holds the renaming
/// only.
#[test]
fn ambiguity_lifted() {
    let (mut document, n, types, items) = links_document(
        &[("BaseType", "String"), ("DataType", "String")],
        &[("a", "String", &[])],
    );
    let r#type = n.reference("Item", "type");
    assert_eq!(
        document.store().link(items[0], r#type),
        Some(LinkRef::Unresolved("String"))
    );
    let revision = document.revision();
    document
        .edit()
        .set(types[1], n.attr("Type", "name"), Value::Str("Chaine"))
        .expect("rename");
    assert_eq!(
        document.store().link(items[0], r#type),
        Some(LinkRef::Object(types[0]))
    );
    let changes = &document.changes_since(revision)[0].changes;
    assert!(matches!(changes[..], [Change::Set { .. }]), "{changes:?}");
}

/// Scenario "Lien inchangé": a second type of the same name does not change a resolved link.
#[test]
fn resolved_link_unchanged() {
    let (mut document, n, types, items) = links_document(
        &[("BaseType", "String")],
        &[("a", "String", &[]), ("b", "Inconnu", &[])],
    );
    let r#type = n.reference("Item", "type");
    let mut edit = document.edit();
    let second = edit
        .create_child(
            edit.root(),
            n.reference("Root", "types"),
            Position::End,
            n.class("DataType"),
        )
        .expect("type");
    edit.set(second, n.attr("Type", "name"), Value::Str("String"))
        .expect("name");
    drop(edit);
    // A resolution was done (`b` is unresolved), and left the link of `a` alone.
    assert_eq!(
        document.store().link(items[0], r#type),
        Some(LinkRef::Object(types[0]))
    );
    assert_eq!(
        crate::validation::validate(document.store())
            .iter()
            .filter(|p| p.kind == crate::validation::ProblemKind::DuplicateIdentifier)
            .map(|p| p.object)
            .collect::<Vec<_>>(),
        [types[0], second]
    );
}

/// While the resolution is suspended, as when an application opens, a transaction resolves
/// nothing: the items read after a first `String` do not designate it, and once a second one is
/// created, the resolution asked at last finds the identifier ambiguous.
#[test]
fn resolution_suspended() {
    let model = links_model();
    let n = Names::new(&model);
    let mut document = Document::new(model.clone(), n.class("Root")).expect("document");
    document.set_resolve_on_edit(false);
    let root = document.root();
    let (types_ref, items_ref) = (n.reference("Root", "types"), n.reference("Root", "items"));
    let mut edit = document.edit();
    let first = edit
        .create_child(root, types_ref, Position::End, n.class("DataType"))
        .expect("type");
    edit.set(first, n.attr("Type", "name"), Value::Str("String"))
        .expect("name");
    drop(edit);

    let mut builder = Builder::new(
        model.clone(),
        Shape::of(&model, items_ref),
        branch_path(&["items"]),
    );
    assert!(builder.begin_head(n.class("Item")));
    builder.add_link(n.reference("Item", "type"), "String");
    builder.end_object();
    let target = Target::Reference {
        parent: root,
        reference: items_ref,
    };
    document
        .edit()
        .replace(target, fragment_of(builder))
        .expect("items");
    let item = document.store().children(root, items_ref)[0];
    let r#type = n.reference("Item", "type");
    assert_eq!(
        document.store().link(item, r#type),
        Some(LinkRef::Unresolved("String"))
    );

    let mut edit = document.edit();
    let second = edit
        .create_child(root, types_ref, Position::End, n.class("BaseType"))
        .expect("type");
    edit.set(second, n.attr("Type", "name"), Value::Str("String"))
        .expect("name");
    drop(edit);
    document.set_resolve_on_edit(true);
    assert_eq!(document.resolve_links(), 1);
    assert_eq!(
        document.store().link(item, r#type),
        Some(LinkRef::Unresolved("String"))
    );
}

/// A model whose `Personne` declares default values for `contact` and `enfants`, and has the
/// subclass `Employe`; a `Racine` contains them in `personnes`.
fn defaults_model() -> Arc<Model> {
    let text = r#"{ "formatVersion": "0.9", "packages": [ { "name": "p", "classes": [
        { "name": "Racine", "references": [
            { "name": "personnes", "type": "Personne", "upperBound": -1 } ] },
        { "name": "Personne", "attributes": [
            { "name": "nom", "type": "String" },
            { "name": "contact", "type": "Boolean", "defaultValue": "true" },
            { "name": "enfants", "type": "Int", "defaultValue": "0" } ] },
        { "name": "Employe", "superClass": "Personne" } ] } ] }"#;
    let file = crate::metamodel::file::ModelFile::parse(text).expect("parse");
    Arc::new(Model::compile(&[file]).expect("compile"))
}

/// Scenarios "Valeurs par défaut posées à la création" and "Attribut hérité": the creation and
/// the default values form one transaction, one `Set` per default value.
#[test]
fn defaults_set_in_the_creation_transaction() {
    let model = defaults_model();
    let n = Names::new(&model);
    let mut document = Document::new(model, n.class("Racine")).expect("document");
    let root = document.root();
    let personnes = n.reference("Racine", "personnes");
    let (contact, enfants) = (n.attr("Personne", "contact"), n.attr("Personne", "enfants"));
    for class in ["Personne", "Employe"] {
        let revision = document.revision();
        let mut edit = document.edit();
        let obj = edit
            .create_child(root, personnes, Position::End, n.class(class))
            .expect("create");
        edit.set_defaults(obj);
        drop(edit);
        assert_eq!(document.revision(), revision + 1, "{class}");
        let changes = &document.journal().last().expect("transaction").changes;
        assert_eq!(changes.len(), 3, "{class}: {changes:?}");
        assert_eq!(
            changes[1..],
            [
                Change::Set {
                    obj,
                    attr: contact,
                    old: OwnedValue::Unset,
                    new: OwnedValue::Bool(true)
                },
                Change::Set {
                    obj,
                    attr: enfants,
                    old: OwnedValue::Unset,
                    new: OwnedValue::Int(0)
                }
            ]
        );
        let store = document.store();
        assert_eq!(store.get(obj, n.attr("Personne", "nom")), Value::Unset);
        assert_eq!(store.get(obj, contact), Value::Bool(true));
    }
}

/// An attribute that already has a value keeps it.
#[test]
fn defaults_keep_a_value() {
    let model = defaults_model();
    let n = Names::new(&model);
    let mut document = Document::new(model, n.class("Racine")).expect("document");
    let root = document.root();
    let contact = n.attr("Personne", "contact");
    let mut edit = document.edit();
    let obj = edit
        .create_child(
            root,
            n.reference("Racine", "personnes"),
            Position::End,
            n.class("Personne"),
        )
        .expect("create");
    edit.set(obj, contact, Value::Bool(false)).expect("set");
    edit.set_defaults(obj);
    drop(edit);
    assert_eq!(document.store().get(obj, contact), Value::Bool(false));
    assert_eq!(
        document.store().get(obj, n.attr("Personne", "enfants")),
        Value::Int(0)
    );
}

/// Requirement "Branche vide d'une source" (`data-sources`): a list is emptied, its old objects
/// deleted (the links to them become unresolved by the same code as for `replace`).
#[test]
fn reset_a_list() {
    let (mut document, n, annuaire, persons) = directory(3);
    let revision = document.revision();
    let target = Target::Reference {
        parent: annuaire,
        reference: n.reference("Annuaire", "personnes"),
    };
    let head = document.edit().reset(target);
    assert_eq!(head, None);
    let store = document.store();
    assert!(
        store
            .children(annuaire, n.reference("Annuaire", "personnes"))
            .is_empty()
    );
    assert!(persons.iter().all(|&p| !store.is_alive(p)));
    store.assert_consistent(&[document.root()]);
    assert_eq!(document.revision(), revision + 1);
    assert_eq!(
        document.journal().last().expect("transaction").changes,
        [Change::Replaced {
            target,
            objects: Vec::new()
        }]
    );
}

/// A model whose root holds a single `Personne` with default values, and a single abstract
/// `Chose`.
fn reset_model() -> Arc<Model> {
    let text = r#"{ "formatVersion": "0.9", "packages": [ { "name": "p", "classes": [
        { "name": "Racine", "attributes": [
            { "name": "titre", "type": "String", "defaultValue": "Sans titre" } ],
          "references": [
            { "name": "personne", "type": "Personne" },
            { "name": "chose", "type": "Chose" } ] },
        { "name": "Personne", "attributes": [
            { "name": "nom", "type": "String" },
            { "name": "enfants", "type": "Int", "defaultValue": "0" } ] },
        { "name": "Chose", "abstract": true },
        { "name": "Outil", "superClass": "Chose" } ] } ] }"#;
    let file = crate::metamodel::file::ModelFile::parse(text).expect("parse");
    Arc::new(Model::compile(&[file]).expect("compile"))
}

/// Scenario "Modèle vide de l'éditeur", in small: a single reference gets a new head with its
/// default values, in the same transaction; the old head is deleted.
#[test]
fn reset_a_single_reference() {
    let model = reset_model();
    let n = Names::new(&model);
    let mut document = Document::new(model, n.class("Racine")).expect("document");
    let root = document.root();
    let personne = n.reference("Racine", "personne");
    let mut edit = document.edit();
    let old = edit
        .create_child(root, personne, Position::End, n.class("Personne"))
        .expect("create");
    edit.set(old, n.attr("Personne", "nom"), Value::Str("Dupont"))
        .expect("nom");
    drop(edit);
    let revision = document.revision();
    let target = Target::Reference {
        parent: root,
        reference: personne,
    };
    let head = document.edit().reset(target).expect("head");
    let store = document.store();
    assert!(!store.is_alive(old));
    assert_eq!(store.children(root, personne), [head]);
    assert_eq!(store.get(head, n.attr("Personne", "nom")), Value::Unset);
    assert_eq!(
        store.get(head, n.attr("Personne", "enfants")),
        Value::Int(0)
    );
    assert_eq!(document.revision(), revision + 1);
    let changes = &document.journal().last().expect("transaction").changes;
    assert_eq!(
        changes[0],
        Change::Replaced {
            target,
            objects: vec![head]
        }
    );
    assert_eq!(changes.len(), 2, "{changes:?}");
}

/// The root is replaced by a new root, with its default values.
#[test]
fn reset_the_root() {
    let model = reset_model();
    let n = Names::new(&model);
    let mut document = Document::new(model, n.class("Racine")).expect("document");
    let old = document.root();
    let mut edit = document.edit();
    edit.create_child(
        old,
        n.reference("Racine", "personne"),
        Position::End,
        n.class("Personne"),
    )
    .expect("create");
    drop(edit);
    let head = document.edit().reset(Target::Root).expect("head");
    assert_eq!(document.root(), head);
    let store = document.store();
    assert!(!store.is_alive(old));
    assert_eq!(
        store.get(head, n.attr("Racine", "titre")),
        Value::Str("Sans titre")
    );
    assert!(
        store
            .children(head, n.reference("Racine", "personne"))
            .is_empty()
    );
    store.assert_consistent(&[head]);
}

/// A single reference whose class is abstract is left empty.
#[test]
fn reset_an_abstract_single_reference() {
    let model = reset_model();
    let n = Names::new(&model);
    let mut document = Document::new(model, n.class("Racine")).expect("document");
    let root = document.root();
    let chose = n.reference("Racine", "chose");
    let mut edit = document.edit();
    let old = edit
        .create_child(root, chose, Position::End, n.class("Outil"))
        .expect("create");
    drop(edit);
    let head = document.edit().reset(Target::Reference {
        parent: root,
        reference: chose,
    });
    assert_eq!(head, None);
    assert!(!document.store().is_alive(old));
    assert!(document.store().children(root, chose).is_empty());
}

/// A deleted target whose identifier alone fits a homonym: the reference keeps its written
/// form (`rh.Personne`), and is not resolved to the homonym (`p.Personne`).
#[test]
fn deleted_target_kept_by_its_written_form() {
    use crate::test_support::Meta;
    let mut meta = Meta::new();
    let homonym = meta.class("Personne");
    let n = meta.n.clone();
    let root = meta.document.root();
    let mut edit = meta.document.edit();
    let rh = edit
        .create_child(
            root,
            n.reference("Model", "packages"),
            Position::End,
            n.class("Package"),
        )
        .expect("package");
    edit.set(rh, n.attr("Package", "name"), Value::Str("rh"))
        .expect("name");
    let target = edit
        .create_child(
            rh,
            n.reference("Package", "classes"),
            Position::End,
            n.class("Class"),
        )
        .expect("class");
    edit.set(target, n.attr("Class", "name"), Value::Str("Personne"))
        .expect("name");
    drop(edit);
    let owner = meta.class("Service");
    let reference = meta.reference(owner, None, None, Some(target));
    meta.delete(target);
    let type_ref = n.reference("Reference", "type");
    assert_eq!(
        meta.store().link(reference, type_ref),
        Some(LinkRef::Unresolved("rh.Personne"))
    );
    assert_ne!(
        meta.store().link(reference, type_ref),
        Some(LinkRef::Object(homonym))
    );
}

// --- Without root ---

/// A document without root has no object, and its empty transactions make no revision.
#[test]
fn document_without_root() {
    let mut document = Document::without_root(directory_model());
    assert_eq!(document.store().root(), None);
    drop(document.edit());
    assert_eq!(document.resolve_links(), 0);
    assert_eq!(document.revision(), 0);
    assert!(crate::validation::validate(document.store()).is_empty());
}

#[test]
#[should_panic(expected = "the application declares its class")]
fn root_of_a_document_without_root() {
    Document::without_root(Arc::new(Model::empty())).root();
}

// --- Moves (`Edit::move_to`, `enclose`, `replace_by_child`) ---

use crate::test_support::metamodel_model;

/// A model with two packages, `a` with the classes `A0`, `A1` and `A2`, `b` with `B0`.
struct Packages {
    document: Document,
    n: Names,
    a: ObjectId,
    b: ObjectId,
    classes: Vec<ObjectId>,
}

fn packages() -> Packages {
    let model = metamodel_model();
    let n = Names::new(&model);
    let mut document = Document::new(model, n.class("Model")).expect("document");
    let root = document.root();
    let mut edit = document.edit();
    let mut add = |parent, holder: &str, reference: &str, class: &str, name: &str| {
        let obj = edit
            .create_child(
                parent,
                n.reference(holder, reference),
                Position::End,
                n.class(class),
            )
            .expect("object");
        edit.set(obj, n.attr(class, "name"), Value::Str(name))
            .expect("name");
        obj
    };
    let a = add(root, "Model", "packages", "Package", "a");
    let b = add(root, "Model", "packages", "Package", "b");
    let mut classes: Vec<ObjectId> = ["A0", "A1", "A2"]
        .iter()
        .map(|name| add(a, "Package", "classes", "Class", name))
        .collect();
    classes.push(add(b, "Package", "classes", "Class", "B0"));
    drop(edit);
    Packages {
        document,
        n,
        a,
        b,
        classes,
    }
}

/// Scenario "Objet déplacé d'un conteneur à l'autre".
#[test]
fn moved_to_another_container() {
    let mut p = packages();
    let list = p.n.reference("Package", "classes");
    let attributes = p.n.reference("Class", "attributes");
    let mut edit = p.document.edit();
    let attribute = edit
        .create_child(
            p.classes[0],
            attributes,
            Position::End,
            p.n.class("Attribute"),
        )
        .expect("attribute");
    drop(edit);
    let before = p.document.revision();
    assert!(p.document.edit().move_to(p.classes[0], p.b, list, 1));
    let store = p.document.store();
    assert_eq!(store.children(p.a, list), &p.classes[1..3]);
    assert_eq!(store.children(p.b, list), &[p.classes[3], p.classes[0]]);
    assert_eq!(store.children(p.classes[0], attributes), &[attribute]);
    assert_eq!(
        store.get(p.classes[0], p.n.attr("Class", "name")),
        Value::Str("A0")
    );
    store.assert_consistent(&[p.document.root()]);
    let journal = p.document.changes_since(before);
    assert_eq!(journal.len(), 1);
    assert_eq!(
        journal[0].changes,
        [Change::Moved {
            obj: p.classes[0],
            from: Place {
                parent: p.a,
                reference: list,
                index: 0
            },
            to: Place {
                parent: p.b,
                reference: list,
                index: 1
            },
        }]
    );
}

/// Scenario "Référence vers un objet déplacé".
#[test]
fn moved_target_stays_designated() {
    let mut p = packages();
    let list = p.n.reference("Package", "classes");
    let super_class = p.n.reference("Class", "superClass");
    p.document
        .edit()
        .set_link(p.classes[1], super_class, Some(p.classes[0]))
        .expect("link");
    assert!(p.document.edit().move_to(p.classes[0], p.b, list, 0));
    assert_eq!(
        p.document.store().link(p.classes[1], super_class),
        Some(LinkRef::Object(p.classes[0]))
    );
}

/// Scenario "Déplacement sans effet", and a move within a list.
#[test]
fn moved_within_a_list() {
    let mut p = packages();
    let list = p.n.reference("Package", "classes");
    let before = p.document.revision();
    assert!(p.document.edit().move_to(p.classes[1], p.a, list, 1));
    assert_eq!(p.document.revision(), before);
    assert!(p.document.edit().move_to(p.classes[0], p.a, list, 2));
    assert_eq!(
        p.document.store().children(p.a, list),
        &[p.classes[1], p.classes[2], p.classes[0]]
    );
    p.document.store().assert_consistent(&[p.document.root()]);
}

/// Scenarios "Objet dans lui-même" and "Référence simple occupée", and the other refusals.
#[test]
fn refused_moves() {
    let mut p = packages();
    let root = p.document.root();
    let n = &p.n;
    let (packages, classes) = (
        n.reference("Package", "packages"),
        n.reference("Package", "classes"),
    );
    let (constraints, condition) = (
        n.reference("Class", "constraints"),
        n.reference("Constraint", "condition"),
    );
    let mut edit = p.document.edit();
    let inner = edit
        .create_child(p.a, packages, Position::End, n.class("Package"))
        .expect("package");
    let mut conditions = Vec::new();
    for _ in 0..2 {
        let constraint = edit
            .create_child(
                p.classes[0],
                constraints,
                Position::End,
                n.class("Constraint"),
            )
            .expect("constraint");
        let held = edit
            .create_child(constraint, condition, Position::End, n.class("IsSet"))
            .expect("condition");
        conditions.push((constraint, held));
    }
    drop(edit);
    let before = p.document.revision();
    let mut edit = p.document.edit();
    assert!(!edit.move_to(p.a, inner, packages, 0), "in itself");
    assert!(
        !edit.move_to(conditions[0].1, conditions[1].0, condition, 0),
        "a single reference that holds another object"
    );
    assert!(!edit.move_to(p.classes[0], p.b, packages, 0), "class");
    assert!(!edit.move_to(p.classes[0], p.b, classes, 2), "position");
    assert!(!edit.move_to(root, p.b, packages, 0), "root");
    assert!(!edit.replace_by_child(p.a), "the holder is the root");
    assert_eq!(edit.enclose(root, n.class("Package"), packages), None);
    assert_eq!(
        edit.enclose(p.classes[0], n.class("Package"), classes),
        None,
        "a package is not a class"
    );
    drop(edit);
    assert_eq!(p.document.revision(), before);
    p.document.store().assert_consistent(&[root]);
}

/// Scenario "Objet enveloppé dans une référence simple", then its reverse.
#[test]
fn enclosed_in_a_single_reference() {
    let mut p = packages();
    let n = &p.n;
    let condition = n.reference("Constraint", "condition");
    let negated = n.reference("Not", "condition");
    let mut edit = p.document.edit();
    let constraint = edit
        .create_child(
            p.classes[0],
            n.reference("Class", "constraints"),
            Position::End,
            n.class("Constraint"),
        )
        .expect("constraint");
    let held = edit
        .create_child(constraint, condition, Position::End, n.class("IsSet"))
        .expect("condition");
    drop(edit);
    let before = p.document.revision();
    let not = p
        .document
        .edit()
        .enclose(held, n.class("Not"), negated)
        .expect("enclosed");
    let store = p.document.store();
    assert_eq!(store.children(constraint, condition), &[not]);
    assert_eq!(store.children(not, negated), &[held]);
    store.assert_consistent(&[p.document.root()]);
    let outer = Place {
        parent: constraint,
        reference: condition,
        index: 0,
    };
    let inner = Place {
        parent: not,
        reference: negated,
        index: 0,
    };
    assert_eq!(
        p.document.changes_since(before)[0].changes,
        [
            Change::Created {
                obj: not,
                class: n.class("Not"),
                parent: constraint,
                reference: condition,
                index: 0
            },
            Change::Moved {
                obj: held,
                from: outer,
                to: inner
            },
        ]
    );

    assert!(p.document.edit().replace_by_child(held));
    let store = p.document.store();
    assert_eq!(store.children(constraint, condition), &[held]);
    assert!(!store.is_alive(not));
    store.assert_consistent(&[p.document.root()]);
}

/// Scenario "Conteneur remplacé par son enfant", and an object enclosed in a list.
#[test]
fn enclosed_and_replaced_in_a_list() {
    let mut p = packages();
    let root = p.document.root();
    let list = p.n.reference("Model", "packages");
    let inner = p.n.reference("Package", "packages");
    let package = p.n.class("Package");
    let mut edit = p.document.edit();
    let last = edit
        .create_child(root, list, Position::End, package)
        .expect("package");
    let holder = edit.enclose(p.b, package, inner).expect("enclosed");
    let other = edit
        .create_child(holder, inner, Position::End, package)
        .expect("package");
    drop(edit);
    assert_eq!(
        p.document.store().children(root, list),
        &[p.a, holder, last]
    );

    assert!(p.document.edit().replace_by_child(p.b));
    let store = p.document.store();
    assert_eq!(store.children(root, list), &[p.a, p.b, last]);
    assert!(!store.is_alive(holder) && !store.is_alive(other));
    assert_eq!(
        store.children(p.b, p.n.reference("Package", "classes")),
        &[p.classes[3]]
    );
    store.assert_consistent(&[root]);
}
