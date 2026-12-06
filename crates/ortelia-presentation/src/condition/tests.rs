//! Tests of the evaluation of the conditions (specification `conditions`, requirement
//! « Évaluation d'une condition »), on the directory and on the model editor.

use jiff::civil::Date;
use ortelia_config::{CheckedCondition, CompareOp, Shown};
use ortelia_model::document::OwnedValue;
use ortelia_model::metamodel::{AttrId, Model};
use ortelia_model::store::{ObjectId, Position};
use ortelia_model::value::Value;
use ortelia_service::app::AppContext;

use super::holds;
use crate::test_support::{directory, examples, name_of};

fn attr(model: &Model, class: &str, name: &str) -> AttrId {
    let class = model.class_id(class).expect("class");
    model.class(class).attribute(name).expect("attribute")
}

fn compare(attr: AttrId, op: CompareOp, value: OwnedValue) -> CheckedCondition {
    CheckedCondition::Compare { attr, op, value }
}

/// The person of the directory whose `nom` is `name`.
fn person(context: &AppContext, name: &str) -> ObjectId {
    let document = context.document();
    let store = document.store();
    let model = store.model();
    let racine = model.class(store.class_of(document.root()));
    let annuaire = store.children(document.root(), racine.reference("annuaire").unwrap())[0];
    let personnes = model
        .class(store.class_of(annuaire))
        .reference("personnes")
        .unwrap();
    store
        .children(annuaire, personnes)
        .iter()
        .copied()
        .find(|&p| name_of(store, p) == name)
        .unwrap_or_else(|| panic!("no person {name}"))
}

/// The model editor, with three new attributes of `Personne`, of upper bounds `bounds` (`None`:
/// no upper bound); the context and the attributes.
fn attributes_with_bounds(bounds: &[Option<i64>]) -> (AppContext, Vec<ObjectId>) {
    let mut context =
        AppContext::open(&examples().join("model-editor/app.json")).expect("model editor");
    // The identifiers are copied before the transaction, which borrows the document.
    let (store, model) = (context.document().store(), context.document().model());
    let class_class = model.class_id("Class").unwrap();
    let attributes = model.class(class_class).reference("attributes").unwrap();
    let attribute = model.class_id("Attribute").unwrap();
    let upper = attr(model, "Feature", "upperBound");
    let name = attr(model, "Class", "name");
    let personne = store
        .descendants(context.document().root())
        .into_iter()
        .find(|&o| store.class_of(o) == class_class && store.get(o, name) == Value::Str("Personne"))
        .expect("Personne");
    let mut edit = context.document_mut().edit();
    let mut created = Vec::new();
    for bound in bounds {
        let obj = edit
            .create_child(personne, attributes, Position::End, attribute)
            .expect("create");
        if let Some(bound) = bound {
            edit.set(obj, upper, Value::Int(*bound)).expect("set");
        }
        created.push(obj);
    }
    drop(edit);
    (context, created)
}

/// Scenario "Égalité d'un entier".
#[test]
fn integer_equality() {
    let (context, objs) = attributes_with_bounds(&[Some(-1), Some(1)]);
    let store = context.document().store();
    let upper = attr(store.model(), "Feature", "upperBound");
    let condition = compare(upper, CompareOp::Eq, OwnedValue::Int(-1));
    assert!(holds(&condition, store, objs[0]));
    assert!(!holds(&condition, store, objs[1]));
}

/// Scenario "Ordre d'un entier".
#[test]
fn integer_order() {
    let (context, objs) = attributes_with_bounds(&[Some(5), Some(1), Some(-1)]);
    let store = context.document().store();
    let upper = attr(store.model(), "Feature", "upperBound");
    let condition = compare(upper, CompareOp::Gt, OwnedValue::Int(1));
    let results: Vec<bool> = objs.iter().map(|&o| holds(&condition, store, o)).collect();
    assert_eq!(results, [true, false, false]);
    // The other operators, on 5, 1 and -1 against 1.
    let results = |op| -> Vec<bool> {
        let condition = compare(upper, op, OwnedValue::Int(1));
        objs.iter().map(|&o| holds(&condition, store, o)).collect()
    };
    assert_eq!(results(CompareOp::Ge), [true, true, false]);
    assert_eq!(results(CompareOp::Lt), [false, false, true]);
    assert_eq!(results(CompareOp::Le), [false, true, true]);
    assert_eq!(results(CompareOp::Ne), [true, false, true]);
}

/// Scenario "Ordre d'une date": Moreau was born on 1974-04-08, Dupont on 1985-03-12.
#[test]
fn date_order() {
    let context = directory();
    let store = context.document().store();
    let birth = attr(store.model(), "Personne", "date_naissance");
    let condition = compare(
        birth,
        CompareOp::Lt,
        OwnedValue::Date(Date::constant(1980, 1, 1)),
    );
    assert!(holds(&condition, store, person(&context, "Moreau")));
    assert!(!holds(&condition, store, person(&context, "Dupont")));
}

/// Scenario "Valeur absente": a person without a first name.
#[test]
fn absent_value() {
    let mut context = directory();
    let dupont = person(&context, "Dupont");
    let prenom = attr(context.document().model(), "Personne", "prenom");
    let mut edit = context.document_mut().edit();
    edit.set(dupont, prenom, Value::Unset).expect("unset");
    drop(edit);
    let store = context.document().store();
    let not_anne = compare(prenom, CompareOp::Ne, OwnedValue::Str("Anne".into()));
    let is_set = CheckedCondition::IsSet(Shown::Attribute(prenom));
    assert!(!holds(&not_anne, store, dupont));
    assert!(!holds(&is_set, store, dupont));
    assert!(holds(
        &CheckedCondition::Not(Box::new(is_set)),
        store,
        dupont
    ));
}

/// Scenario "Littéral et booléen": Dupont is married and accepts to be contacted.
#[test]
fn literal_and_boolean() {
    let context = directory();
    let store = context.document().store();
    let model = store.model();
    let dupont = person(&context, "Dupont");
    let marie = compare(
        attr(model, "Personne", "situation"),
        CompareOp::Eq,
        OwnedValue::Enum(1),
    );
    let contact = compare(
        attr(model, "Personne", "contact_autorise"),
        CompareOp::Eq,
        OwnedValue::Bool(true),
    );
    assert!(holds(&marie, store, dupont));
    assert!(holds(&contact, store, dupont));
    // And a text: equal to its own first name, different from another one.
    let prenom = attr(model, "Personne", "prenom");
    assert!(holds(
        &compare(prenom, CompareOp::Eq, OwnedValue::Str("Marie".into())),
        store,
        dupont
    ));
    assert!(holds(
        &compare(prenom, CompareOp::Ne, OwnedValue::Str("Anne".into())),
        store,
        dupont
    ));
}

/// Scenario "Combinaisons".
#[test]
fn combinations() {
    let (context, objs) = attributes_with_bounds(&[Some(-1), Some(3), Some(1)]);
    let store = context.document().store();
    let upper = attr(store.model(), "Feature", "upperBound");
    let multiple = CheckedCondition::Or(vec![
        compare(upper, CompareOp::Eq, OwnedValue::Int(-1)),
        compare(upper, CompareOp::Gt, OwnedValue::Int(1)),
    ]);
    let results: Vec<bool> = objs.iter().map(|&o| holds(&multiple, store, o)).collect();
    assert_eq!(results, [true, true, false]);

    // Dupont has a first name and no notes once they are removed.
    let mut context = directory();
    let dupont = person(&context, "Dupont");
    let notes = attr(context.document().model(), "Personne", "notes");
    let prenom = attr(context.document().model(), "Personne", "prenom");
    let mut edit = context.document_mut().edit();
    edit.set(dupont, notes, Value::Unset).expect("unset");
    drop(edit);
    let both = CheckedCondition::And(vec![
        CheckedCondition::IsSet(Shown::Attribute(prenom)),
        CheckedCondition::Not(Box::new(CheckedCondition::IsSet(Shown::Attribute(notes)))),
    ]);
    assert!(holds(&both, context.document().store(), dupont));
}
