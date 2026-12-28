//! The moves (`Edit::move_to`, `enclose`, `replace_by_child`).

use super::*;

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
