//! The transactions, their changes in the journal and their revision; a document without root.

use super::*;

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
