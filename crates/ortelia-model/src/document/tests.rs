//! Tests of the document (specification `change-tracking`).

mod defaults;
mod fragments;
mod links;
mod lists;
mod moves;
mod transactions;
mod unresolved;

use jiff::civil::Date;

use super::*;
use crate::test_support::{Names, directory_model, links_model, network_model};
// --- Integration of a fragment (`Edit::replace`) ---

use crate::builder::{Builder, DataPath, PathSegment};
// --- Non-containment references ---

use crate::store::LinkRef;
// --- Moves (`Edit::move_to`, `enclose`, `replace_by_child`) ---

use crate::test_support::metamodel_model;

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
