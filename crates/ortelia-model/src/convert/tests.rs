//! Tests of the conversion of a document to another model.

use super::*;
use crate::elements::ModelElements;
use crate::test_support::{Names, compiled, declared, texts};

/// A document of `model`, of root class `Root`, with the names of its model.
fn document(model: &Arc<Model>) -> (Document, Names) {
    let names = Names::new(model);
    let document = Document::new(model.clone(), names.class("Root")).expect("document");
    (document, names)
}

/// A child of `parent`, of class `class`, in `holder.reference`.
fn child(
    document: &mut Document,
    names: &Names,
    parent: ObjectId,
    (holder, reference): (&str, &str),
    class: &str,
) -> ObjectId {
    let (reference, class) = (names.reference(holder, reference), names.class(class));
    let mut edit = document.edit();
    edit.create_child(parent, reference, Position::End, class)
        .expect("child")
}

/// Converts `old` to `new`, the elements found by the objects of `before` and `after`.
fn converted(
    old: &Document,
    new: &Arc<Model>,
    before: &ModelElements,
    after: &ModelElements,
) -> Converted {
    let map = ElementMap::new((old.model(), before), (new, after));
    let root = new.class_id("Root").expect("Root");
    let converted = convert(old, new, Some(root), &map, old.revision() + 1);
    let store = converted.document.store();
    store.assert_consistent(&[converted.document.root()]);
    assert_eq!(store.unresolved_count(), store.unresolved_by_walk());
    assert_eq!(converted.document.revision(), old.revision() + 1);
    assert!(converted.document.journal().is_empty());
    converted
}

/// As [`converted`], by the names alone.
fn by_names(old: &Document, new: &Arc<Model>) -> Converted {
    let none = ModelElements::default();
    converted(old, new, &none, &none)
}

/// A root with one attribute `a` of type `attr_type`, and the enum `Etat` of literals
/// `literals`.
fn one_attribute(attr_type: &str, literals: &[&str]) -> Arc<Model> {
    let literals: Vec<String> = (literals.iter())
        .map(|name| format!(r#"{{ "name": "{name}" }}"#))
        .collect();
    compiled(&format!(
        r#""classes": [ {{ "name": "Root", "attributes": [
            {{ "name": "a", "type": "{attr_type}" }} ] }} ],
           "enums": [ {{ "name": "Etat", "literals": [ {} ] }} ]"#,
        literals.join(", ")
    ))
}

/// The value of `a` after its type changed from `from` to `to`, and the count of the values
/// lost.
fn retyped(from: &str, value: Value<'_>, to: &str) -> (OwnedValue, usize) {
    let (old, new) = (one_attribute(from, &["A", "B"]), one_attribute(to, &["B"]));
    let (mut old, names) = document(&old);
    let root = old.root();
    old.edit()
        .set(root, names.attr("Root", "a"), value)
        .expect("set");
    let converted = by_names(&old, &new);
    let value = converted.document.store().get(
        converted.document.root(),
        Names::new(&new).attr("Root", "a"),
    );
    (value.into(), converted.lost)
}

/// Scenarios of "Valeurs d'un type changé".
#[test]
fn type_changed() {
    let text = |text: &str| OwnedValue::Str(text.to_owned());
    assert_eq!(retyped("Int", Value::Int(2), "String"), (text("2"), 0));
    assert_eq!(
        retyped("Int", Value::Int(2), "Float"),
        (OwnedValue::Float(2.0), 0)
    );
    assert_eq!(
        retyped("String", Value::Str("12"), "Int"),
        (OwnedValue::Int(12), 0)
    );
    assert_eq!(
        retyped("String", Value::Str("douze"), "Int"),
        (OwnedValue::Unset, 1)
    );
    assert_eq!(
        retyped("Float", Value::Float(1.5), "Boolean"),
        (OwnedValue::Unset, 1)
    );
    assert_eq!(
        retyped("String", Value::Str("2026-01-02"), "Date").1,
        0,
        "a date written as the files do"
    );
    assert_eq!(retyped("Etat", Value::Enum(1), "String"), (text("B"), 0));
    assert_eq!(
        retyped("String", Value::Str("B"), "Etat"),
        (OwnedValue::Enum(0), 0)
    );
    // Not finite: a data file cannot hold it.
    assert_eq!(
        retyped("String", Value::Str("inf"), "Float"),
        (OwnedValue::Unset, 1)
    );
}

/// Scenario "Littéral supprimé", and a literal that only moved.
#[test]
fn literal_deleted() {
    assert_eq!(
        retyped("Etat", Value::Enum(0), "Etat"),
        (OwnedValue::Unset, 1)
    );
    assert_eq!(
        retyped("Etat", Value::Enum(1), "Etat"),
        (OwnedValue::Enum(0), 0)
    );
}

/// A literal becomes a text as the data files write it, and is read from this text.
#[test]
fn text_of_a_literal() {
    let model = |attr_type: &str| {
        compiled(&format!(
            r#""classes": [ {{ "name": "Root", "attributes": [
                {{ "name": "a", "type": "{attr_type}" }} ] }} ],
               "enums": [ {{ "name": "Etat", "literals": [
                {{ "name": "en_cours", "literal": "en-cours" }} ] }} ]"#
        ))
    };
    let (as_enum, as_text) = (model("Etat"), model("String"));
    let (mut old, names) = document(&as_enum);
    let (root, a) = (old.root(), names.attr("Root", "a"));
    old.edit().set(root, a, Value::Enum(0)).expect("set");
    let text = by_names(&old, &as_text);
    assert_eq!(text.lost, 0);
    let document = text.document;
    let a = Names::new(&as_text).attr("Root", "a");
    let value = document.store().get(document.root(), a);
    assert_eq!(value, Value::Str("en-cours"));
    let back = by_names(&document, &as_enum);
    assert_eq!(back.lost, 0);
    let a = names.attr("Root", "a");
    let value = back.document.store().get(back.document.root(), a);
    assert_eq!(value, Value::Enum(0));
}

/// Root, with a containment reference `items` of upper bound `upper` to `Item` (attribute
/// `n`).
fn items_model(upper: i32) -> Arc<Model> {
    compiled(&format!(
        r#""classes": [
            {{ "name": "Root", "references": [
                {{ "name": "items", "type": "Item", "upperBound": {upper} }} ] }},
            {{ "name": "Item", "attributes": [ {{ "name": "n", "type": "Int" }} ] }} ]"#
    ))
}

/// Scenario "Liste devenue simple", and the order of a list.
#[test]
fn list_order_and_bounds() {
    let (mut old, names) = document(&items_model(-1));
    let root = old.root();
    let items: Vec<ObjectId> = (0..3)
        .map(|_| child(&mut old, &names, root, ("Root", "items"), "Item"))
        .collect();
    let same = by_names(&old, &items_model(-1));
    let images: Vec<ObjectId> = items.iter().filter_map(|&i| same.objects.get(i)).collect();
    let reference = Names::new(&items_model(-1)).reference("Root", "items");
    let root = same.document.root();
    assert_eq!(same.document.store().children(root, reference), images);
    assert_eq!((images.len(), same.lost), (3, 0));

    for (upper, kept) in [(1, 1), (2, 2)] {
        let bounded = by_names(&old, &items_model(upper));
        let found = items.iter().filter_map(|&i| bounded.objects.get(i));
        assert_eq!(found.count(), kept);
        assert_eq!(bounded.lost, 3 - kept);
    }
}

/// An object left out counts with its values; an object deleted before has no image.
#[test]
fn object_left_out() {
    let (mut old, names) = document(&items_model(-1));
    let root = old.root();
    let deleted = child(&mut old, &names, root, ("Root", "items"), "Item");
    let item = child(&mut old, &names, root, ("Root", "items"), "Item");
    let attr = names.attr("Item", "n");
    old.edit().set(item, attr, Value::Int(1)).expect("set");
    old.edit().delete(deleted).expect("delete");

    let abstract_item = compiled(
        r#""classes": [ { "name": "Root", "references": [
            { "name": "items", "type": "Item", "upperBound": -1 } ] },
            { "name": "Item", "abstract": true } ]"#,
    );
    let converted = by_names(&old, &abstract_item);
    assert_eq!(converted.lost, 2, "the object and its value");
    assert_eq!(converted.objects.get(item), None);
    assert_eq!(converted.objects.get(deleted), None);
    assert!(converted.objects.get(root).is_some());
    let dead = converted.objects.dead();
    assert!(!converted.document.store().is_alive(dead));
}

/// Scenario "Classe renommée": the objects stay, with their content.
#[test]
fn class_renamed_with_its_content() {
    let old_model = items_model(-1);
    let (mut old, names) = document(&old_model);
    let root = old.root();
    let item = child(&mut old, &names, root, ("Root", "items"), "Item");
    let attr = names.attr("Item", "n");
    old.edit().set(item, attr, Value::Int(7)).expect("set");

    let new = compiled(
        r#""classes": [ { "name": "Thing", "attributes": [ { "name": "count", "type": "Int" } ] },
            { "name": "Root", "references": [
                { "name": "things", "type": "Thing", "upperBound": -1 } ] } ]"#,
    );
    let before = declared(&old_model, &[("Item", 1), ("Item.n", 2), ("Root.items", 3)]);
    let after = declared(
        &new,
        &[("Thing", 1), ("Thing.count", 2), ("Root.things", 3)],
    );
    let converted = converted(&old, &new, &before, &after);
    let item = converted.objects.get(item).expect("kept");
    let store = converted.document.store();
    assert_eq!(store.class_of(item), new.class_id("Thing").expect("Thing"));
    let count = Names::new(&new).attr("Thing", "count");
    assert_eq!(store.get(item, count), Value::Int(7));
    assert_eq!(converted.lost, 0);
}

/// Root with `targets` (identifier `code`) and `holders`, whose `to` designates targets.
fn links_to(identifier: &str, holder_reference: &str) -> Arc<Model> {
    compiled(&format!(
        r#""classes": [
            {{ "name": "Root", "references": [
                {{ "name": "holders", "type": "Holder", "upperBound": -1 }},
                {{ "name": "targets", "type": "Target", "upperBound": -1 }} ] }},
            {{ "name": "Holder", "references": [ {{ "name": "to", {holder_reference} }} ] }},
            {{ "name": "Target", "attributes": [
                {{ "name": "{identifier}", "type": "String", "identifier": true }} ] }},
            {{ "name": "Other", "attributes": [
                {{ "name": "code", "type": "String", "identifier": true }} ] }} ]"#
    ))
}

/// A holder that designates two targets, the second identifier unknown, the holder being before
/// the targets in the document; and the first target.
fn linked() -> (Arc<Model>, Document, ObjectId, ObjectId) {
    let model = links_to(
        "code",
        r#""type": "Target", "containment": false, "upperBound": -1"#,
    );
    let (mut old, names) = document(&model);
    let root = old.root();
    let holder = child(&mut old, &names, root, ("Root", "holders"), "Holder");
    let target = child(&mut old, &names, root, ("Root", "targets"), "Target");
    let code = names.attr("Target", "code");
    (old.edit())
        .set(target, code, Value::Str("t"))
        .expect("set");
    let to = names.reference("Holder", "to");
    // As the sources are read, outside any transaction of the user.
    let mut store = std::mem::replace(&mut old, document(&model).0).into_store();
    store.add_link_to(holder, to, target);
    store.add_unresolved(holder, to, "absent");
    let old = Document::of_store(store, Some(names.class("Root")), 5);
    (model, old, holder, target)
}

/// Scenario "Identifiant d'une cible renommé", and an unresolved reference kept.
#[test]
fn links_kept() {
    let (old_model, old, holder, target) = linked();
    let new = links_to(
        "reference",
        r#""type": "Target", "containment": false, "upperBound": -1"#,
    );
    let before = declared(&old_model, &[("Target.code", 1)]);
    let after = declared(&new, &[("Target.reference", 1)]);
    let converted = converted(&old, &new, &before, &after);
    let holder = converted.objects.get(holder).expect("holder");
    let target = converted.objects.get(target).expect("target");
    let to = Names::new(&new).reference("Holder", "to");
    assert_eq!(
        converted.document.store().links(holder, to),
        [LinkRef::Object(target), LinkRef::Unresolved("absent")]
    );
    assert_eq!(converted.lost, 0);
}

/// A reference that holds one link only, designates another class, or contains its target.
#[test]
fn links_refused() {
    let (_, old, holder, _) = linked();
    let single = links_to("code", r#""type": "Target", "containment": false"#);
    let converted_single = by_names(&old, &single);
    assert_eq!(converted_single.lost, 1);

    let other = links_to(
        "code",
        r#""type": "Other", "containment": false, "upperBound": -1"#,
    );
    let converted_other = by_names(&old, &other);
    assert_eq!(converted_other.lost, 1);
    let to = Names::new(&other).reference("Holder", "to");
    let image = converted_other.objects.get(holder).expect("holder");
    assert_eq!(
        converted_other.document.store().links(image, to),
        [LinkRef::Unresolved("absent")]
    );

    let containment = links_to("code", r#""type": "Target", "upperBound": -1"#);
    assert_eq!(by_names(&old, &containment).lost, 2);
}

/// The target of a link left out by the conversion.
#[test]
fn target_left_out() {
    let (_, old, _, _) = linked();
    let new = compiled(
        r#""classes": [
            { "name": "Root", "references": [
                { "name": "holders", "type": "Holder", "upperBound": -1 } ] },
            { "name": "Holder", "references": [
                { "name": "to", "type": "Target", "containment": false, "upperBound": -1 } ] },
            { "name": "Target", "attributes": [
                { "name": "code", "type": "String", "identifier": true } ] } ]"#,
    );
    // The target, its identifier, and the link to it.
    assert_eq!(by_names(&old, &new).lost, 3);
}

/// A root whose attribute `a`, of type `attr_type`, has the upper bound `upper`.
fn many(attr_type: &str, upper: i32) -> Arc<Model> {
    compiled(&format!(
        r#""classes": [ {{ "name": "Root", "attributes": [
            {{ "name": "a", "type": "{attr_type}", "upperBound": {upper} }} ] }} ],
           "enums": [ {{ "name": "Etat", "literals": [ {{ "name": "A" }}, {{ "name": "B" }} ] }} ]"#
    ))
}

/// Scenarios "Attribut devenu une liste", "Liste devenue une valeur" and "Type d'une liste
/// changé": the value of `a`, and the count of the values lost.
#[test]
fn number_of_values_changed() {
    let changed = |from: Arc<Model>, value: &OwnedValue, to: Arc<Model>| {
        let (mut old, names) = document(&from);
        let root = old.root();
        old.edit()
            .set(root, names.attr("Root", "a"), value.as_value())
            .expect("set");
        let converted = by_names(&old, &to);
        let store = converted.document.store();
        let value = store.get(converted.document.root(), Names::new(&to).attr("Root", "a"));
        (OwnedValue::from(value), converted.lost)
    };
    let text = |text: &str| OwnedValue::Str(text.to_owned());
    let list = |list: &[&str]| OwnedValue::List(texts(list).into());
    let (one, several) = (|| many("String", 1), || many("String", -1));
    assert_eq!(changed(one(), &text("Ana"), several()), (list(&["Ana"]), 0));
    let tags = list(&["cote", "vent", "port"]);
    assert_eq!(changed(several(), &tags, one()), (text("cote"), 2));
    assert_eq!(changed(several(), &tags, several()), (tags.clone(), 0));
    // Longer than the new bound: whole, and the validation tells.
    assert_eq!(changed(several(), &tags, many("String", 2)), (tags, 0));

    let codes = list(&["12", "douze", "14"]);
    let numbers = OwnedValue::List([OwnedValue::Int(12), OwnedValue::Int(14)].into());
    assert_eq!(changed(several(), &codes, many("Int", -1)), (numbers, 1));
    let codes = list(&["douze", "12", "14"]);
    assert_eq!(
        changed(several(), &codes, many("Int", 1)),
        (OwnedValue::Int(12), 2)
    );
    let none = list(&["un", "deux"]);
    assert_eq!(
        changed(several(), &none, many("Int", -1)),
        (OwnedValue::Unset, 2)
    );
    let states = OwnedValue::List([OwnedValue::Enum(1), OwnedValue::Enum(0)].into());
    assert_eq!(
        changed(many("Etat", -1), &states, many("Etat", -1)),
        (states.clone(), 0)
    );
    assert_eq!(
        changed(many("Etat", -1), &states, several()),
        (list(&["B", "A"]), 0)
    );
}
