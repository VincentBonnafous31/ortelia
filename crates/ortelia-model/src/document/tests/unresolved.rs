//! The unresolved references: counted, and resolved again after a transaction.

use super::*;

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
