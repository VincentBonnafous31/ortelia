//! The default values set at the creation, and the references reset.

use super::*;

/// A model whose `Personne` declares default values for `contact` and `enfants`, and has the
/// subclass `Employe`; a `Racine` contains them in `personnes`.
fn defaults_model() -> Arc<Model> {
    let text = r#"{ "formatVersion": "0.11", "packages": [ { "name": "p", "classes": [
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
    let text = r#"{ "formatVersion": "0.11", "packages": [ { "name": "p", "classes": [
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
