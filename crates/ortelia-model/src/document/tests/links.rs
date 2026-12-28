//! The non-containment references: resolution, changes of a link, entries removed from a list.

use super::*;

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
