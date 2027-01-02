//! Tests of the drafts (specification `form-contents`): copy of a branch, operations, change of
//! class, and graft by `Edit::apply_drafts`. On documents of the metamodel, built object by
//! object.

use super::*;
use crate::document::{Change, Document, Target};
use crate::store::LinkRef;
use crate::test_support::{Meta, Names, links_model};

/// A class `Personne` with a constraint `bornes` whose condition is
/// `Or[ Not[ IsSet lowerBound ], Compare upperBound EQ -1 ]`.
struct Bornes {
    meta: Meta,
    class: ObjectId,
    constraint: ObjectId,
    or: ObjectId,
    not: ObjectId,
    is_set: ObjectId,
    compare: ObjectId,
}

fn bornes() -> Bornes {
    let mut meta = Meta::new();
    let class = meta.class("Personne");
    let n = &meta.n;
    let (constraints, condition, conditions) = (
        n.reference("Class", "constraints"),
        n.reference("Constraint", "condition"),
        n.reference("Or", "conditions"),
    );
    let (not_condition, path, op, value) = (
        n.reference("Not", "condition"),
        n.attr("IsSet", "path"),
        n.attr("Compare", "op"),
        n.attr("Compare", "value"),
    );
    let compare_path = n.attr("Compare", "path");
    let classes = (
        n.class("Constraint"),
        n.class("Or"),
        n.class("Not"),
        n.class("IsSet"),
        n.class("Compare"),
    );
    let name = n.attr("Constraint", "name");
    let mut edit = meta.document.edit();
    let constraint = edit
        .create_child(class, constraints, Position::End, classes.0)
        .expect("constraint");
    edit.set(constraint, name, Value::Str("bornes"))
        .expect("name");
    let or = edit
        .create_child(constraint, condition, Position::End, classes.1)
        .expect("or");
    let not = edit
        .create_child(or, conditions, Position::End, classes.2)
        .expect("not");
    let is_set = edit
        .create_child(not, not_condition, Position::End, classes.3)
        .expect("is set");
    edit.set(is_set, path, Value::Str("lowerBound"))
        .expect("path");
    let compare = edit
        .create_child(or, conditions, Position::End, classes.4)
        .expect("compare");
    edit.set(compare, compare_path, Value::Str("upperBound"))
        .expect("path");
    // `EQ`, the first literal of `CompareOp`.
    edit.set(compare, op, Value::Enum(0)).expect("op");
    edit.set(compare, value, Value::Str("-1")).expect("value");
    drop(edit);
    Bornes {
        meta,
        class,
        constraint,
        or,
        not,
        is_set,
        compare,
    }
}

impl Bornes {
    /// The draft of the condition of the constraint.
    fn draft(&self) -> Draft {
        let condition = self.meta.n.reference("Constraint", "condition");
        Draft::copy(self.meta.store(), self.constraint, condition)
    }
}

/// The names of the classes of `objs`.
fn classes(store: &Store, objs: &[ObjectId]) -> Vec<String> {
    objs.iter()
        .map(|&obj| store.model().class(store.class_of(obj)).name().to_owned())
        .collect()
}

fn text(store: &Store, obj: ObjectId, attr: crate::metamodel::AttrId) -> Option<String> {
    match store.get(obj, attr) {
        Value::Str(text) => Some(text.to_owned()),
        _ => None,
    }
}

#[test]
fn copy_keeps_values_children_and_order() {
    let b = bornes();
    let draft = b.draft();
    let store = draft.store();
    let n = &b.meta.n;
    assert_eq!(classes(store, draft.heads()), ["Or"]);
    let or = draft.copy_of(b.or).expect("or copied");
    assert_eq!(draft.heads(), [or]);
    let conditions = store.children(or, n.reference("Or", "conditions")).to_vec();
    assert_eq!(classes(store, &conditions), ["Not", "Compare"]);
    assert_eq!(draft.copy_of(b.not), Some(conditions[0]));
    assert_eq!(draft.copy_of(b.compare), Some(conditions[1]));
    let is_set = draft.copy_of(b.is_set).expect("is set copied");
    assert_eq!(
        store.children(conditions[0], n.reference("Not", "condition")),
        [is_set]
    );
    assert_eq!(
        text(store, is_set, n.attr("IsSet", "path")).as_deref(),
        Some("lowerBound")
    );
    let compare = conditions[1];
    assert_eq!(
        text(store, compare, n.attr("Compare", "value")).as_deref(),
        Some("-1")
    );
    assert_eq!(store.get(compare, n.attr("Compare", "op")), Value::Enum(0));
    // The holder stands in for the constraint, without its values.
    assert_eq!(
        store.class_of(draft.holder()),
        b.meta.store().class_of(b.constraint)
    );
    assert_eq!(
        text(store, draft.holder(), n.attr("Constraint", "name")),
        None
    );
    // Nothing of the class is copied.
    assert_eq!(draft.copy_of(b.class), None);
}

#[test]
fn copy_keeps_targets_by_full_name() {
    let mut b = bornes();
    let n = b.meta.n.clone();
    let target = b.meta.class("Annuaire");
    let (instance, class_ref) = (n.class("InstanceOf"), n.reference("InstanceOf", "class"));
    let conditions = n.reference("Or", "conditions");
    let mut edit = b.meta.document.edit();
    let obj = edit
        .create_child(b.or, conditions, Position::End, instance)
        .expect("instance");
    edit.set_link(obj, class_ref, Some(target)).expect("link");
    drop(edit);
    let full_name = b.meta.document.store().full_name(target).expect("name");
    assert_eq!(full_name, "p.Annuaire");
    let draft = b.draft();
    let copy = draft.copy_of(obj).expect("copied");
    assert_eq!(
        draft.store().link(copy, class_ref),
        Some(LinkRef::Unresolved(full_name.as_str()))
    );
}

/// A target kept by full name is lost when its package is renamed in the document: the draft must
/// be given up. A change of another name does not lose it.
#[test]
fn target_lost_by_a_renamed_container() {
    let mut b = bornes();
    let n = b.meta.n.clone();
    let target = b.meta.class("Annuaire");
    let (instance, class_ref) = (n.class("InstanceOf"), n.reference("InstanceOf", "class"));
    let conditions = n.reference("Or", "conditions");
    let mut edit = b.meta.document.edit();
    let obj = edit
        .create_child(b.or, conditions, Position::End, instance)
        .expect("instance");
    edit.set_link(obj, class_ref, Some(target)).expect("link");
    drop(edit);
    let mut draft = b.draft();
    let store = b.meta.document.store();
    assert!(!draft.lost_targets(store));
    let package = store.container(target).expect("package").0;
    let name = n.attr("Package", "name");
    // Another name changed: the target still fits.
    let mut edit = b.meta.document.edit();
    edit.set(b.class, n.attr("Class", "name"), Value::Str("Individu"))
        .expect("rename");
    drop(edit);
    assert!(!draft.lost_targets(b.meta.document.store()));
    let mut edit = b.meta.document.edit();
    edit.set(package, name, Value::Str("q")).expect("rename");
    drop(edit);
    assert!(draft.lost_targets(b.meta.document.store()));
    // Checked once: the names that fit now are remembered.
    assert!(!draft.lost_targets(b.meta.document.store()));
}

/// A target replaced in the draft is no longer checked: a new revision does not give the draft
/// up. A target chosen after the copy is checked: its package renamed, it is lost.
#[test]
fn targets_replaced_and_chosen_in_the_draft() {
    let mut b = bornes();
    let n = b.meta.n.clone();
    let first = b.meta.class("Annuaire");
    let (instance, class_ref) = (n.class("InstanceOf"), n.reference("InstanceOf", "class"));
    let conditions = n.reference("Or", "conditions");
    let mut edit = b.meta.document.edit();
    let obj = edit
        .create_child(b.or, conditions, Position::End, instance)
        .expect("instance");
    edit.set_link(obj, class_ref, Some(first)).expect("link");
    drop(edit);
    let mut draft = b.draft();
    let copy = draft.copy_of(obj).expect("copied");
    // The target replaced, then its old name no longer designating anything: not lost.
    draft.set_target(copy, class_ref, Some("p.Personne"));
    let mut edit = b.meta.document.edit();
    edit.set(first, n.attr("Class", "name"), Value::Str("Carnet"))
        .expect("rename");
    drop(edit);
    assert!(!draft.lost_targets(b.meta.document.store()));
    // The target chosen, then its package renamed in the same revision: lost.
    let package = (b.meta.document.store().container(first))
        .expect("package")
        .0;
    let mut edit = b.meta.document.edit();
    edit.set(package, n.attr("Package", "name"), Value::Str("q"))
        .expect("rename");
    drop(edit);
    let mut draft = b.draft();
    let copy = draft.copy_of(obj).expect("copied");
    draft.set_target(copy, class_ref, Some("q.Personne"));
    let mut edit = b.meta.document.edit();
    edit.set(package, n.attr("Package", "name"), Value::Str("r"))
        .expect("rename");
    drop(edit);
    assert!(draft.lost_targets(b.meta.document.store()));
}

/// An object moved to another list keeps its content and its values; a place that does not suit
/// it changes nothing.
#[test]
fn moved_to_another_list() {
    let b = bornes();
    let n = &b.meta.n;
    let mut draft = b.draft();
    let copy = |obj| draft.copy_of(obj).expect("copied");
    let (or, not, is_set, compare) = (copy(b.or), copy(b.not), copy(b.is_set), copy(b.compare));
    let (conditions, condition) = (
        n.reference("Or", "conditions"),
        n.reference("Not", "condition"),
    );
    let holder = draft.holder();
    // Into its own content, itself, a full reference, a list past its end, a reference of
    // another class.
    assert!(!draft.move_to(or, or, conditions, 0));
    assert!(!draft.move_to(or, not, condition, 0));
    assert!(!draft.move_to(compare, not, condition, 0));
    assert!(!draft.move_to(is_set, or, conditions, 3));
    assert!(!draft.move_to(is_set, or, condition, 0));
    // The condition of the constraint is taken, and only this content is under the holder.
    assert!(!draft.move_to(is_set, holder, n.reference("Constraint", "condition"), 0));
    let children = |draft: &Draft, obj, reference| {
        classes(draft.store(), draft.store().children(obj, reference))
    };
    assert_eq!(children(&draft, or, conditions), ["Not", "Compare"]);
    assert_eq!(children(&draft, not, condition), ["IsSet"]);
    // Out of the `Not`, between the two others, then the `Compare` in its place.
    assert!(draft.move_to(is_set, or, conditions, 1));
    assert!(draft.move_to(compare, not, condition, 0));
    assert_eq!(children(&draft, or, conditions), ["Not", "IsSet"]);
    assert_eq!(
        text(draft.store(), is_set, n.attr("IsSet", "path")).as_deref(),
        Some("lowerBound")
    );
    // With its content: a second `Or` receives the `Not` and what it holds.
    let second = draft
        .create(or, conditions, n.class("Or"))
        .expect("created");
    assert!(draft.move_to(not, second, conditions, 0));
    assert_eq!(children(&draft, second, conditions), ["Not"]);
    assert_eq!(children(&draft, not, condition), ["Compare"]);
    assert_eq!(draft.copy_of(b.compare), Some(compare));
}

/// The object moved keeps the target of its reference; a class that a list does not accept is
/// refused.
#[test]
fn moved_with_its_targets() {
    let mut b = bornes();
    let n = b.meta.n.clone();
    let target = b.meta.class("Annuaire");
    let class_ref = n.reference("InstanceOf", "class");
    let mut edit = b.meta.document.edit();
    let conditions = n.reference("Or", "conditions");
    let obj = edit
        .create_child(b.or, conditions, Position::End, n.class("InstanceOf"))
        .expect("instance");
    edit.set_link(obj, class_ref, Some(target)).expect("link");
    drop(edit);
    let mut draft = b.draft();
    let copy = |obj| draft.copy_of(obj).expect("copied");
    let (instance, not, is_set) = (copy(obj), copy(b.not), copy(b.is_set));
    assert!(draft.remove(is_set));
    assert!(draft.move_to(instance, not, n.reference("Not", "condition"), 0));
    assert_eq!(
        draft.store().link(instance, class_ref),
        Some(LinkRef::Unresolved("p.Annuaire"))
    );
    // A constraint is not a condition.
    let constraints = n.reference("Class", "constraints");
    let mut other = Draft::copy(b.meta.store(), b.class, constraints);
    let or = other.copy_of(b.or).expect("or");
    let constraint = other.heads()[0];
    let second = (other.create(other.holder(), constraints, n.class("Constraint"))).expect("new");
    assert!(!other.can_move_to(second, or, conditions));
    assert!(other.can_move_to(constraint, other.holder(), constraints));
}

#[test]
fn operations_of_a_draft() {
    let b = bornes();
    let n = &b.meta.n;
    let mut draft = b.draft();
    let or = draft.copy_of(b.or).expect("or");
    let conditions = n.reference("Or", "conditions");
    // Created at the end of the list.
    let cycle = draft
        .create(or, conditions, n.class("Cycle"))
        .expect("created");
    assert_eq!(
        classes(draft.store(), draft.store().children(or, conditions)),
        ["Not", "Compare", "Cycle"]
    );
    // An abstract class is refused.
    assert_eq!(draft.create(or, conditions, n.class("Condition")), None);
    // Moved up, then down; nothing past the ends.
    assert!(draft.move_by(cycle, true));
    assert_eq!(
        classes(draft.store(), draft.store().children(or, conditions)),
        ["Not", "Cycle", "Compare"]
    );
    assert!(draft.move_by(cycle, false));
    assert!(!draft.move_by(cycle, false));
    let not = draft.copy_of(b.not).expect("not");
    assert!(!draft.move_by(not, true));
    // A single reference that holds an object is full.
    let not_condition = n.reference("Not", "condition");
    assert!(draft.store().is_full(not, not_condition));
    assert_eq!(draft.create(not, not_condition, n.class("Cycle")), None);
    // A reference of another class is refused, not a panic of the store.
    assert_eq!(draft.create(not, conditions, n.class("Cycle")), None);
    // Values.
    let path = n.attr("Cycle", "path");
    draft
        .set(cycle, path, Value::Str("superClass"))
        .expect("set");
    assert_eq!(
        text(draft.store(), cycle, path).as_deref(),
        Some("superClass")
    );
    // Removed with its content: the `Not` and its `IsSet`.
    let is_set = draft.copy_of(b.is_set).expect("is set");
    assert!(draft.remove(not));
    assert!(!draft.store().is_alive(is_set));
    assert_eq!(draft.copy_of(b.is_set), None);
    assert_eq!(
        classes(draft.store(), draft.store().children(or, conditions)),
        ["Compare", "Cycle"]
    );
    // The document did not change.
    assert!(b.meta.store().is_alive(b.not));
}

#[test]
fn target_set_by_identifier() {
    let b = bornes();
    let n = &b.meta.n;
    let mut draft = b.draft();
    let or = draft.copy_of(b.or).expect("or");
    let class_ref = n.reference("InstanceOf", "class");
    let instance = draft
        .create(or, n.reference("Or", "conditions"), n.class("InstanceOf"))
        .expect("instance");
    draft.set_target(instance, class_ref, Some("Personne"));
    assert_eq!(
        draft.store().link(instance, class_ref),
        Some(LinkRef::Unresolved("Personne"))
    );
    draft.set_target(instance, class_ref, None);
    assert_eq!(draft.store().link(instance, class_ref), None);
}

#[test]
fn created_object_gets_default_values() {
    let b = bornes();
    let n = &b.meta.n;
    let draft = Draft::copy(b.meta.store(), b.class, n.reference("Class", "constraints"));
    let mut draft = draft;
    let holder = draft.holder();
    let constraint = draft
        .create(
            holder,
            n.reference("Class", "constraints"),
            n.class("Constraint"),
        )
        .expect("constraint");
    // `ERROR`, the default severity.
    assert_ne!(
        draft
            .store()
            .get(constraint, n.attr("Constraint", "severity")),
        Value::Unset
    );
}

/// `Compare` → `IsSet`: the path is kept, the operator and the value are gone.
#[test]
fn change_compare_to_is_set() {
    let b = bornes();
    let n = &b.meta.n;
    let mut draft = b.draft();
    let compare = draft.copy_of(b.compare).expect("compare");
    let is_set = draft
        .change_class(compare, n.class("IsSet"))
        .expect("changed");
    let store = draft.store();
    assert!(!store.is_alive(compare));
    assert_eq!(
        text(store, is_set, n.attr("IsSet", "path")).as_deref(),
        Some("upperBound")
    );
    let or = draft.copy_of(b.or).expect("or");
    assert_eq!(
        classes(store, store.children(or, n.reference("Or", "conditions"))),
        ["Not", "IsSet"]
    );
}

/// `Or` → `And`: the conditions are kept, in order, with their values.
#[test]
fn change_or_to_and() {
    let b = bornes();
    let n = &b.meta.n;
    let mut draft = b.draft();
    let or = draft.copy_of(b.or).expect("or");
    let not = draft.copy_of(b.not).expect("not");
    let compare = draft.copy_of(b.compare).expect("compare");
    let and = draft.change_class(or, n.class("And")).expect("changed");
    assert_eq!(draft.heads(), [and]);
    assert_eq!(
        draft
            .store()
            .children(and, n.reference("And", "conditions")),
        [not, compare]
    );
}

/// `Compare` → `Not`: the comparison goes into the negation.
#[test]
fn change_compare_to_not_wraps() {
    let b = bornes();
    let n = &b.meta.n;
    let mut draft = b.draft();
    let compare = draft.copy_of(b.compare).expect("compare");
    let not = draft
        .change_class(compare, n.class("Not"))
        .expect("changed");
    let store = draft.store();
    assert_eq!(
        store.children(not, n.reference("Not", "condition")),
        [compare]
    );
    assert_eq!(
        text(store, compare, n.attr("Compare", "value")).as_deref(),
        Some("-1")
    );
    let or = draft.copy_of(b.or).expect("or");
    assert_eq!(store.children(or, n.reference("Or", "conditions"))[1], not);
}

/// `Not` → `Cycle`: the condition the negation contained is lost.
#[test]
fn change_not_to_cycle_drops_the_content() {
    let b = bornes();
    let n = &b.meta.n;
    let mut draft = b.draft();
    let not = draft.copy_of(b.not).expect("not");
    let is_set = draft.copy_of(b.is_set).expect("is set");
    let cycle = draft.change_class(not, n.class("Cycle")).expect("changed");
    let store = draft.store();
    assert!(!store.is_alive(is_set));
    assert_eq!(text(store, cycle, n.attr("Cycle", "path")), None);
}

/// A class that does not suit the reference is refused, and the draft is unchanged.
#[test]
fn change_to_an_unsuitable_class_is_refused() {
    let b = bornes();
    let n = &b.meta.n;
    let mut draft = b.draft();
    let compare = draft.copy_of(b.compare).expect("compare");
    assert!(draft.change_class(compare, n.class("Class")).is_err());
    let or = draft.copy_of(b.or).expect("or");
    assert_eq!(
        draft.store().children(or, n.reference("Or", "conditions"))[1],
        compare
    );
}

/// A modified draft, grafted by `Edit::apply_drafts`: one change, and the target of
/// an `InstanceOf` linked again by its identifier at the end of the transaction.
#[test]
fn draft_grafted_into_the_document() {
    let mut b = bornes();
    let n = b.meta.n.clone();
    let target = b.meta.class("Annuaire");
    let condition = n.reference("Constraint", "condition");
    let mut draft = b.draft();
    let or = draft.copy_of(b.or).expect("or");
    let instance = draft
        .create(or, n.reference("Or", "conditions"), n.class("InstanceOf"))
        .expect("instance");
    draft.set_target(
        instance,
        n.reference("InstanceOf", "class"),
        Some("Annuaire"),
    );
    let place = Target::Reference {
        parent: b.constraint,
        reference: condition,
    };
    let mut edit = b.meta.document.edit();
    edit.apply_drafts(b.constraint, vec![draft])
        .expect("applied");
    drop(edit);
    let document = &b.meta.document;
    let store = document.store();
    let heads = store.children(b.constraint, condition).to_vec();
    assert_eq!(classes(store, &heads), ["Or"]);
    assert!(!store.is_alive(b.or));
    let conditions = store
        .children(heads[0], n.reference("Or", "conditions"))
        .to_vec();
    assert_eq!(
        classes(store, &conditions),
        ["Not", "Compare", "InstanceOf"]
    );
    assert_eq!(
        store.link(conditions[2], n.reference("InstanceOf", "class")),
        Some(LinkRef::Object(target))
    );
    assert_eq!(
        document.journal().last().expect("transaction").changes,
        [Change::Replaced {
            target: place,
            objects: heads
        }]
    );
}

// --- Objects grafted into a draft ---

/// The copy of a condition of the document, grafted in a draft: values, content and targets are
/// there, the objects stand for none of the document, and the original does not change.
#[test]
fn cutting_grafted_into_a_draft() {
    let b = bornes();
    let store = b.meta.store();
    let conditions = b.meta.n.reference("Or", "conditions");
    let cutting = Cutting::of(store, b.or);
    let mut draft = b.draft();
    let or = draft.copy_of(b.or).expect("or");
    let grafted = draft.graft(or, conditions, &cutting).expect("grafted");
    let held = draft.store();
    assert_eq!(
        classes(held, held.children(or, conditions)),
        ["Not", "Compare", "Or"]
    );
    assert_eq!(Cutting::of(held, grafted), cutting);
    assert!(!draft.originals().contains_key(&grafted));
    assert_eq!(store.children(b.or, conditions).len(), 2);

    // Refused by the list, nothing changes: a constraint is no condition.
    let constraint = Cutting::of(store, b.constraint);
    assert_eq!(draft.graft(or, conditions, &constraint), None);
    assert_eq!(draft.store().children(or, conditions).len(), 3);
}

/// The targets of a copy are kept by name, and designate their objects once applied.
#[test]
fn cutting_keeps_its_targets() {
    let mut l = linked();
    let [a, b, _] = l.items;
    let children = l.n.reference("Item", "children");
    let cutting = Cutting::of(l.document.store(), a);
    let mut draft = l.draft("items");
    let host = draft.copy_of(b).expect("b");
    draft.graft(host, children, &cutting).expect("grafted");
    l.apply(vec![draft]);
    let host = l.children("items")[1];
    let copy = l.document.store().children(host, children)[0];
    assert_eq!(l.links(copy, "type"), ["T"]);
    assert_eq!(l.links(copy, "uses"), ["T", "U"]);
    assert_eq!(l.document.store().children(copy, children).len(), 1);
}

/// An object is blank while it holds nothing but the target of the reference given.
#[test]
fn blank_objects() {
    let l = linked();
    let n = &l.n;
    let (items, by) = (n.reference("Root", "items"), n.reference("Item", "type"));
    let mut draft = l.draft("items");
    let holder = draft.holder();
    let new = |draft: &mut Draft| {
        let obj = draft.create(holder, items, n.class("Item")).expect("item");
        draft.set_target(obj, by, Some("U"));
        obj
    };
    let copied = draft.copy_of(l.items[0]).expect("a");
    assert!(!draft.is_blank(copied, by));
    let obj = new(&mut draft);
    assert!(draft.is_blank(obj, by));
    // The target of another reference counts.
    assert!(!draft.is_blank(obj, n.reference("Item", "next")));
    draft
        .set(obj, n.attr("Item", "code"), Value::Str("d"))
        .expect("set");
    assert!(!draft.is_blank(obj, by));
    let obj = new(&mut draft);
    let child = draft.create(obj, n.reference("Item", "children"), n.class("Item"));
    assert!(!draft.is_blank(obj, by));
    draft.remove(child.expect("child"));
    assert!(draft.is_blank(obj, by));
}

// --- References kept by Apply ---

/// A document of `links_model`: the types `T` (`DataType`) and `U` (`BaseType`), and the items
/// `a` (type `T`, uses `T` and `U`) and `b` (type `T`, next `a`), `a` containing `c` (next `b`).
struct Linked {
    document: Document,
    n: Names,
    root: ObjectId,
    types: [ObjectId; 2],
    items: [ObjectId; 3],
}

fn linked() -> Linked {
    let model = links_model();
    let n = Names::new(&model);
    let mut document = Document::new(model, n.class("Root")).expect("document");
    let root = document.root();
    let mut edit = document.edit();
    let mut create = |parent, (owner, reference), class: &str, attr, name| {
        let obj = edit
            .create_child(
                parent,
                n.reference(owner, reference),
                Position::End,
                n.class(class),
            )
            .expect("created");
        edit.set(obj, attr, Value::Str(name)).expect("named");
        obj
    };
    let (name, code) = (n.attr("Type", "name"), n.attr("Item", "code"));
    let t = create(root, ("Root", "types"), "DataType", name, "T");
    let u = create(root, ("Root", "types"), "BaseType", name, "U");
    let a = create(root, ("Root", "items"), "Item", code, "a");
    let b = create(root, ("Root", "items"), "Item", code, "b");
    let c = create(a, ("Item", "children"), "Item", code, "c");
    drop(edit);
    let mut linked = Linked {
        document,
        n,
        root,
        types: [t, u],
        items: [a, b, c],
    };
    // The list is filled through a draft: it takes names.
    let mut draft = linked.draft("items");
    let item = |obj| draft.copy_of(obj).expect("copied");
    let links = [
        (item(a), "type", "T"),
        (item(a), "uses", "T"),
        (item(a), "uses", "U"),
        (item(b), "type", "T"),
        (item(b), "next", "a"),
        (item(c), "next", "b"),
    ];
    for (obj, reference, name) in links {
        draft.set_target(obj, linked.n.reference("Item", reference), Some(name));
    }
    linked.apply(vec![draft]);
    let items = linked.children("items");
    let children = linked.n.reference("Item", "children");
    let inner = linked.document.store().children(items[0], children)[0];
    linked.items = [items[0], items[1], inner];
    linked
}

impl Linked {
    fn draft(&self, reference: &str) -> Draft {
        let reference = self.n.reference("Root", reference);
        Draft::copy(self.document.store(), self.root, reference)
    }

    fn apply(&mut self, drafts: Vec<Draft>) {
        let mut edit = self.document.edit();
        edit.apply_drafts(self.root, drafts).expect("applied");
        drop(edit);
        let store = self.document.store();
        store.assert_consistent(&[self.root]);
        assert_eq!(store.unresolved_count(), store.unresolved_by_walk());
    }

    fn children(&self, reference: &str) -> Vec<ObjectId> {
        let reference = self.n.reference("Root", reference);
        self.document
            .store()
            .children(self.root, reference)
            .to_vec()
    }

    /// The links of the reference `reference` of `obj`: the name of each target, between
    /// brackets for an unresolved one.
    fn links(&self, obj: ObjectId, reference: &str) -> Vec<String> {
        let store = self.document.store();
        (store
            .links(obj, self.n.reference("Item", reference))
            .into_iter())
        .map(|link| match link {
            LinkRef::Object(target) => store.identifier_of(target).unwrap_or("-").to_owned(),
            LinkRef::Unresolved(name) => format!("[{name}]"),
        })
        .collect()
    }

    /// Names `obj`, a type of the draft `draft`.
    fn rename(&self, draft: &mut Draft, obj: ObjectId, name: &str) {
        let copy = draft.copy_of(obj).expect("copied");
        draft
            .set(copy, self.n.attr("Type", "name"), Value::Str(name))
            .expect("renamed");
    }
}

/// An object renamed: the references of the document follow it, single and in a list, with one
/// change in the journal. The copies stay designated even with a homonym.
#[test]
fn references_follow_a_renamed_object() {
    let mut l = linked();
    let mut draft = l.draft("types");
    l.rename(&mut draft, l.types[0], "T2");
    let revision = l.document.revision();
    l.apply(vec![draft]);
    let [a, b, _] = l.items;
    assert_eq!(l.links(a, "type"), ["T2"]);
    assert_eq!(l.links(a, "uses"), ["T2", "U"]);
    assert_eq!(l.links(b, "type"), ["T2"]);
    let [transaction] = l.document.changes_since(revision) else {
        panic!("one transaction");
    };
    assert!(matches!(transaction.changes[..], [Change::Replaced { .. }]));
    // Named as the other type: a resolution by name would no longer choose.
    let types = l.children("types");
    let mut draft = l.draft("types");
    l.rename(&mut draft, types[0], "U");
    l.apply(vec![draft]);
    let reference = l.n.reference("Item", "type");
    assert_eq!(
        l.document.store().link(a, reference),
        Some(LinkRef::Object(l.children("types")[0]))
    );
}

/// An object renamed in a draft and designated by an object changed in another one: both in one
/// transaction. The links inside a draft follow too, at any depth.
#[test]
fn references_between_drafts() {
    let mut l = linked();
    let mut types = l.draft("types");
    l.rename(&mut types, l.types[0], "T2");
    let mut items = l.draft("items");
    let code = l.n.attr("Item", "code");
    let b = items.copy_of(l.items[1]).expect("b");
    items.set(b, code, Value::Str("b2")).expect("renamed");
    l.apply(vec![types, items]);
    let found = l.children("items");
    assert_eq!(l.links(found[0], "uses"), ["T2", "U"]);
    assert_eq!(l.links(found[1], "type"), ["T2"]);
    assert_eq!(l.links(found[1], "next"), ["a"]);
    let children = l.n.reference("Item", "children");
    let c = l.document.store().children(found[0], children)[0];
    assert_eq!(l.links(c, "next"), ["b2"]);
}

/// An object removed: its references are unresolved, with its name, in the document as in
/// another draft; the other entries of a list stay.
#[test]
fn references_to_a_removed_object() {
    let remove = |l: &Linked| {
        let mut draft = l.draft("types");
        let copy = draft.copy_of(l.types[0]).expect("copied");
        assert!(draft.remove(copy));
        assert_eq!(draft.removed().collect::<Vec<_>>(), [l.types[0]]);
        draft
    };
    let mut l = linked();
    let draft = remove(&l);
    l.apply(vec![draft]);
    let [a, b, _] = l.items;
    assert_eq!(l.links(a, "uses"), ["[T]", "U"]);
    assert_eq!(l.links(b, "type"), ["[T]"]);
    let mut l = linked();
    let drafts = vec![remove(&l), l.draft("items")];
    l.apply(drafts);
    let found = l.children("items");
    assert_eq!(l.links(found[0], "uses"), ["[T]", "U"]);
    assert_eq!(l.links(found[1], "type"), ["[T]"]);
}

/// An object whose identifier was emptied: its references keep the name it had, which designates
/// it again once it is given back.
#[test]
fn references_to_an_object_without_name() {
    let mut l = linked();
    let mut draft = l.draft("types");
    let copy = draft.copy_of(l.types[0]).expect("copied");
    let name = l.n.attr("Type", "name");
    draft.set(copy, name, Value::Unset).expect("emptied");
    assert_eq!(draft.originals().get(&copy), Some(&l.types[0]));
    let items = l.draft("items");
    l.apply(vec![draft, items]);
    let found = l.children("items");
    assert_eq!(l.links(found[0], "uses"), ["[T]", "U"]);
    assert_eq!(l.links(found[1], "type"), ["[T]"]);
    // Another change of the items loses nothing.
    let mut draft = l.draft("types");
    let unnamed = l.children("types")[0];
    l.rename(&mut draft, unnamed, "T");
    let items = l.draft("items");
    l.apply(vec![draft, items]);
    let found = l.children("items");
    assert_eq!(l.links(found[0], "uses"), ["T", "U"]);
    assert_eq!(l.links(found[1], "type"), ["T"]);
}

/// An object whose class was changed keeps its place for the references that the new class
/// suits.
#[test]
fn references_to_an_object_of_a_new_class() {
    let mut l = linked();
    let mut draft = l.draft("types");
    let copy = draft.copy_of(l.types[0]).expect("copied");
    let new = draft
        .change_class(copy, l.n.class("BaseType"))
        .expect("changed");
    assert_eq!(draft.copy_of(l.types[0]), Some(new));
    assert_eq!(draft.removed().count(), 0);
    draft
        .set(new, l.n.attr("Type", "name"), Value::Str("T2"))
        .expect("renamed");
    l.apply(vec![draft]);
    assert_eq!(l.links(l.items[1], "type"), ["T2"]);
}

/// A draft of another model is refused, and nothing changes.
#[test]
fn draft_of_another_model() {
    let mut l = linked();
    let other = linked();
    let drafts = vec![l.draft("types"), other.draft("items")];
    let revision = l.document.revision();
    let mut edit = l.document.edit();
    assert!(edit.apply_drafts(l.root, drafts).is_err());
    drop(edit);
    assert_eq!(l.document.revision(), revision);
    assert_eq!(l.children("types"), l.types);
}

// --- Objects added to a list ---

/// A draft begun empty holds no copy of the objects of the list; its objects go at the end of
/// the list, whose objects keep their identity, with one change in the journal, and their
/// targets are linked.
#[test]
fn objects_of_an_empty_draft_appended() {
    let mut linked = linked();
    let n = &linked.n;
    let (items, children) = (
        n.reference("Root", "items"),
        n.reference("Item", "children"),
    );
    let mut draft = Draft::empty(linked.document.store(), linked.root, items);
    assert!(draft.heads().is_empty());
    assert_eq!(draft.removed().count(), 0);
    let holder = draft.holder();
    let mut create = |parent, reference, code| {
        let obj = draft.create(parent, reference, n.class("Item"));
        let obj = obj.expect("created");
        let value = Value::Str(code);
        draft.set(obj, n.attr("Item", "code"), value).expect("set");
        obj
    };
    let d = create(holder, items, "d");
    create(d, children, "e");
    draft.set_target(d, n.reference("Item", "type"), Some("U"));
    draft.set_target(d, n.reference("Item", "next"), Some("a.c"));
    draft.set_target(d, n.reference("Item", "uses"), Some("T"));

    let before = linked.children("items");
    let revision = linked.document.revision();
    let mut edit = linked.document.edit();
    let created = edit.append_draft(linked.root, draft).expect("appended");
    drop(edit);

    let store = linked.document.store();
    store.assert_consistent(&[linked.root]);
    assert_eq!(store.unresolved_count(), 0);
    assert_eq!(store.unresolved_by_walk(), 0);
    let [d] = created[..] else {
        panic!("one object: {created:?}")
    };
    assert_eq!(linked.children("items"), [&before[..], &[d]].concat());
    assert_eq!(store.identifier_of(d), Some("d"));
    let inner = store.children(d, linked.n.reference("Item", "children"));
    assert_eq!(store.identifier_of(inner[0]), Some("e"));
    let links = ["type", "next", "uses"].map(|reference| linked.links(d, reference));
    assert_eq!(links, [["U"], ["c"], ["T"]]);
    assert_eq!(linked.document.revision(), revision + 1);
    assert_eq!(
        linked
            .document
            .journal()
            .last()
            .expect("transaction")
            .changes,
        [Change::Appended {
            parent: linked.root,
            reference: items,
            objects: created,
        }]
    );
}

/// Nothing changes for a draft made with another model.
#[test]
fn empty_draft_of_another_model() {
    let mut linked = linked();
    let other = self::linked();
    let items = other.n.reference("Root", "items");
    let draft = Draft::empty(other.document.store(), other.root, items);
    let before = linked.children("items");
    let error = linked.document.edit().append_draft(linked.root, draft);
    assert_eq!(error, Err(crate::document::IntegrateError::OtherModel));
    assert_eq!(linked.children("items"), before);
}

/// The name of an object to come: taken when a reference would no longer know which of the two
/// it designates, that is by their full names.
#[test]
fn name_taken_by_another_object() {
    let linked = linked();
    let store = linked.document.store();
    let taken = |container, class: &str, name: &str| {
        store.is_name_taken(container, linked.n.class(class), name)
    };
    let [a, _, _] = linked.items;
    assert!(taken(linked.root, "Item", "a"));
    // Another class, that the same references can designate.
    assert!(taken(linked.root, "BaseType", "T"));
    // Other references designate the types.
    assert!(!taken(linked.root, "Item", "T"));
    assert!(!taken(linked.root, "Item", "z"));
    // `c` is in `a`: its full name is `a.c`.
    assert!(!taken(linked.root, "Item", "c"));
    assert!(taken(a, "Item", "c"));
    assert!(!taken(a, "Item", "a"));
}

/// The same, for an object of a draft: the names of the draft, those of the document for the
/// objects of its list, but not the name that the object had itself.
#[test]
fn name_taken_in_a_draft() {
    let l = linked();
    let store = l.document.store();
    let (class, code) = (l.n.class("Item"), l.n.attr("Item", "code"));
    let mut draft = l.draft("items");
    let [a, b] = [l.items[0], l.items[1]].map(|obj| draft.copy_of(obj).expect("copied"));
    let items = l.n.reference("Root", "items");
    let new = draft.create(draft.holder(), items, class).expect("created");
    let children = l.n.reference("Item", "children");
    let inner = draft.create(a, children, class).expect("created");
    let taken = |draft: &Draft, obj, name: &str| draft.is_name_taken(store, l.root, obj, name);
    assert!(taken(&draft, new, "a"));
    assert!(!taken(&draft, new, "z"));
    assert!(taken(&draft, inner, "c"));
    assert!(!taken(&draft, inner, "b"));

    draft.set(b, code, Value::Str("z")).expect("renamed");
    assert!(taken(&draft, new, "z"));
    assert!(taken(&draft, new, "b"), "the document still has it");
    draft.set(b, code, Value::Unset).expect("emptied");
    assert!(!taken(&draft, b, "b"), "its own name");
    draft.set(new, code, Value::Str("b")).expect("named");
    assert!(taken(&draft, b, "b"), "given to another object");
}

/// A class with qualified names: the full names are compared too, the same name in another
/// container being free.
#[test]
fn qualified_name_taken() {
    let model = crate::test_support::compiled(
        r#""classes": [
            { "name": "Root", "references": [
                { "name": "owners", "type": "Owner", "upperBound": -1 },
                { "name": "cited", "type": "Member", "containment": false } ] },
            { "name": "Owner",
              "attributes": [ { "name": "name", "type": "String", "identifier": true } ],
              "references": [ { "name": "members", "type": "Member", "upperBound": -1 } ] },
            { "name": "Member", "qualified": true,
              "attributes": [ { "name": "name", "type": "String", "identifier": true } ] } ]"#,
    );
    let n = Names::new(&model);
    let mut document = Document::new(model, n.class("Root")).expect("document");
    let root = document.root();
    let mut edit = document.edit();
    let mut create = |parent, (owner, reference), class: &str, name| {
        let reference = n.reference(owner, reference);
        let obj = edit.create_child(parent, reference, Position::End, n.class(class));
        let obj = obj.expect("created");
        edit.set(obj, n.attr(class, "name"), Value::Str(name))
            .expect("named");
        obj
    };
    let person = create(root, ("Root", "owners"), "Owner", "Personne");
    let company = create(root, ("Root", "owners"), "Owner", "Societe");
    create(person, ("Owner", "members"), "Member", "nom");
    drop(edit);
    let store = document.store();
    assert!(store.is_name_taken(person, n.class("Member"), "nom"));
    assert!(!store.is_name_taken(company, n.class("Member"), "nom"));
}

/// The problems of the objects of a draft: those of each object, and a name already taken.
#[test]
fn problems_of_new_objects() {
    use crate::validation::{Feature, ProblemKind, validate_new};
    let mut meta = Meta::new();
    let person = meta.class("Personne");
    let n = &meta.n;
    let (attributes, name) = (
        n.reference("Class", "attributes"),
        n.attr("Attribute", "name"),
    );
    let store = meta.store();
    let (package, classes) = store.container(person).expect("in a package");
    let mut draft = Draft::empty(store, package, classes);
    let class = (draft.create(draft.holder(), classes, n.class("Class"))).expect("created");
    let class_name = n.attr("Class", "name");
    let kinds = |draft: &Draft| -> Vec<(ObjectId, Option<Feature>, ProblemKind)> {
        (validate_new(store, package, draft).into_iter())
            .map(|p| (p.object, p.feature, p.kind))
            .collect()
    };
    let on_name = |kind| (class, Some(Feature::Attribute(class_name)), kind);
    assert_eq!(
        kinds(&draft),
        [on_name(ProblemKind::Required { lower_bound: 1 })]
    );
    let set =
        |draft: &mut Draft, name| draft.set(class, class_name, Value::Str(name)).expect("set");
    set(&mut draft, "Personne");
    assert_eq!(kinds(&draft), [on_name(ProblemKind::DuplicateIdentifier)]);
    set(&mut draft, "a.b");
    // The pattern of the names refuses it too.
    assert!(kinds(&draft).contains(&on_name(ProblemKind::IdentifierSeparator)));
    set(&mut draft, "Societe");
    assert_eq!(kinds(&draft), []);
    // A target chosen, kept by name in the draft, is no problem.
    draft.set_target(class, n.reference("Class", "superClass"), Some("Personne"));
    assert_eq!(kinds(&draft), []);
    // An object inside the new one.
    let attribute = (draft.create(class, attributes, n.class("Attribute"))).expect("created");
    let found = kinds(&draft);
    let required = ProblemKind::Required { lower_bound: 1 };
    assert!(found.contains(&(attribute, Some(Feature::Attribute(name)), required)));
}

/// Scenario "Contrainte à travers une référence": a constraint that reads the target of a
/// reference chosen in the draft, which keeps it by name, is left to the document; with the
/// reference empty, it is evaluated.
#[test]
fn constraint_through_a_link_of_a_new_object() {
    use crate::metamodel::{Model, ModelFile};
    use crate::validation::validate_new;
    let model = r#"{ "formatVersion": "0.14", "packages": [ { "name": "p", "classes": [
        { "name": "Root", "references": [ { "name": "people", "type": "Person", "upperBound": -1 } ] },
        { "name": "Person",
          "attributes": [
            { "name": "name", "type": "String", "lowerBound": 1, "identifier": true },
            { "name": "active", "type": "Boolean" } ],
          "references": [ { "name": "chief", "type": "Person", "containment": false } ],
          "constraints": [ { "name": "activeChief", "message": "m",
            "condition": { "_type_": "And", "conditions": [
              { "_type_": "IsSet", "path": "chief" },
              { "_type_": "Compare", "path": "chief.active", "op": "EQ", "value": "true" } ] } } ] }
        ] } ] }"#;
    let model = Model::compile(&[ModelFile::parse(model).expect("parse")]).expect("compile");
    let class = |name: &str| model.class_id(name).expect("class");
    let (root, person) = (class("Root"), class("Person"));
    let people = model.class(root).reference("people").expect("people");
    let chief = model.class(person).reference("chief").expect("chief");
    let name = model.class(person).attribute("name").expect("name");
    let mut store = Store::new(Arc::new(model));
    let holder = store.create_root(root).expect("root");
    let mut draft = Draft::empty(&store, holder, people);
    let new = (draft.create(draft.holder(), people, person)).expect("created");
    draft.set(new, name, Value::Str("B")).expect("set");
    assert_eq!(validate_new(&store, holder, &draft).len(), 1, "no chief");
    draft.set_target(new, chief, Some("A"));
    assert_eq!(validate_new(&store, holder, &draft), []);
}
