//! Tests of the drafts (specification `form-contents`, design D120 to D122): copy of a branch,
//! operations, change of class, and graft by `Edit::replace`. On documents of the metamodel,
//! built object by object.

use super::*;
use crate::document::{Change, Target};
use crate::store::LinkRef;
use crate::test_support::Meta;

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

/// A target kept by full name is lost when its package is renamed in the document: the draft
/// must be given up (design D131). A change of another name does not lose it.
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

/// The fragment of a modified draft, grafted by `Edit::replace`: one change, and the target of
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
    let fragment = draft.into_fragment();
    let place = Target::Reference {
        parent: b.constraint,
        reference: condition,
    };
    b.meta
        .document
        .edit()
        .replace(place, fragment)
        .expect("replace");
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
