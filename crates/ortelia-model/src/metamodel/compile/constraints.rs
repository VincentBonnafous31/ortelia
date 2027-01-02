//! The constraints and the default values of the classes, checked against the model compiled.

use std::collections::HashMap;
use std::sync::Arc;

use super::layout::Own;
use super::names::{Declarations, Scopes};
use super::{CompileError, FeatureList, FileInfo, Site, report};
use crate::condition::{
    CheckedCondition, ClassNames, ConditionDef, ConditionErrorKind, Target, check_condition_in,
};
use crate::metamodel::file::Severity;
use crate::metamodel::{Class, Constraint, Model, ModelError};
use crate::validation::{Feature, facet_problems};
use crate::value::{OwnedValue, parse_storable};

/// Reads the default value of every attribute compiled that declares one, in the canonical form
/// of the data files, and checks it against the facets of its data type. A faulty one is
/// ignored, as that of an attribute that has several values.
pub(super) fn compile_defaults(
    model: &mut Model,
    decls: &Declarations<'_>,
    owns: &[Own],
    errors: &mut Vec<CompileError>,
) {
    let mut defaults = HashMap::new();
    for (index, def) in decls.classes.iter().enumerate() {
        for (position, attr) in def.attributes.iter().enumerate() {
            let (Some(text), Some(id)) = (&attr.default_value, owns[index].attributes[position])
            else {
                continue;
            };
            let attribute = model.attribute(id);
            let site = Site::Feature {
                class: decls.class_paths[index].clone(),
                list: FeatureList::Attributes,
                index: position,
            };
            if attribute.is_many() {
                let error = ModelError::ListDefaultValue {
                    class: def.name.clone(),
                    attribute: attr.name.clone(),
                };
                report(errors, &site, "defaultValue", error);
                continue;
            }
            let value = parse_storable(model, attribute.attr_type(), text).filter(|value| {
                attribute
                    .facets()
                    .is_none_or(|facets| facet_problems(facets, *value).is_empty())
            });
            let Some(value) = value else {
                let error = ModelError::InvalidDefaultValue {
                    class: def.name.clone(),
                    attribute: attr.name.clone(),
                    value: text.as_str().into(),
                    type_name: attr.type_name.as_str().into(),
                };
                report(errors, &site, "defaultValue", error);
                continue;
            };
            defaults.insert(attribute.id(), OwnedValue::from(value));
        }
    }
    model.defaults = defaults;
}

/// Checks the constraints of every class against it, and prepares the list of those that apply
/// to each class, inherited ones first. A faulty constraint is left out, with one error per
/// error of its condition.
pub(super) fn compile_constraints(
    model: &Model,
    decls: &Declarations<'_>,
    scopes: &Scopes<'_>,
    info: &[FileInfo],
    errors: &mut Vec<CompileError>,
) -> (Vec<Constraint>, Vec<Vec<usize>>) {
    let mut constraints: Vec<Constraint> = Vec::new();
    let mut constraints_of: Vec<Vec<usize>> = vec![Vec::new(); decls.classes.len()];
    // Super classes before their subclasses, whose lists start with those of their parent.
    let mut order: Vec<usize> = (0..decls.classes.len()).collect();
    order.sort_by_key(|&index| model.classes[index].depth());
    for index in order {
        let class = &model.classes[index];
        let id = class.id;
        let def = decls.classes[index];
        let path = &decls.class_paths[index];
        let mut applying = match class.super_class() {
            Some(parent) => constraints_of[parent.index()].clone(),
            None => Vec::new(),
        };
        for (position, constraint) in def.constraints.iter().enumerate() {
            let duplicate = applying
                .iter()
                .any(|&other| constraints[other].name == constraint.name);
            if duplicate {
                let site = Site::Constraint {
                    class: path.clone(),
                    index: position,
                };
                let error = ModelError::DuplicateConstraint {
                    class: def.name.clone(),
                    constraint: constraint.name.clone(),
                };
                report(errors, &site, "name", error);
                continue;
            }
            let mut condition_errors = Vec::new();
            // The class of an `InstanceOf` is looked up in the scope of the file of the class.
            let resolve = |name: &str| scopes.condition_class(model, decls, info, path.file, name);
            let condition = check_condition_in(
                model,
                ClassNames::Scope(&resolve),
                id,
                &constraint.condition,
                "condition",
                &mut condition_errors,
            );
            let condition = condition.filter(|_| condition_errors.is_empty());
            for error in condition_errors {
                let key = condition_key(
                    &error.kind,
                    condition_at(&constraint.condition, &error.location),
                );
                let site = Site::Condition {
                    class: path.clone(),
                    constraint: position,
                    location: error.location.clone(),
                };
                let error = ModelError::Constraint {
                    class: def.name.clone(),
                    constraint: constraint.name.clone(),
                    error: Box::new(error),
                };
                report(errors, &site, key, error);
            }
            let Some(condition) = condition else {
                continue;
            };
            let features = constraint_features(class, &condition);
            applying.push(constraints.len());
            constraints.push(Constraint {
                name: constraint.name.clone(),
                class: id,
                severity: constraint.severity.unwrap_or(Severity::Error),
                message: constraint.message.clone(),
                features,
                global: condition.reads_neighbours(),
                condition,
            });
        }
        constraints_of[index] = applying;
    }
    (constraints, constraints_of)
}

/// The steps of the location of a condition in its constraint (`condition.conditions[1]`): the
/// name of each reference followed, with the index of the element in a list (`conditions`), from
/// the `condition` of the constraint down. `None` for a text of another form.
pub(crate) fn location_steps(location: &str) -> Option<Vec<(&str, Option<usize>)>> {
    location
        .split('.')
        .map(|segment| match segment.split_once('[') {
            None => Some((segment, None)),
            Some((name, rest)) => {
                let index = rest.strip_suffix(']')?.parse().ok()?;
                Some((name, Some(index)))
            }
        })
        .collect()
}

/// The condition at `location` in the condition `root` of a constraint: the first step is the
/// `condition` of the constraint itself, the others go down the `conditions` of an `And` or an
/// `Or` and the `condition` of a `Not`.
fn condition_at<'c>(root: &'c ConditionDef, location: &str) -> Option<&'c ConditionDef> {
    let steps = location_steps(location)?;
    let mut current = root;
    for step in steps.get(1..)? {
        current = match (current, *step) {
            (ConditionDef::And(list) | ConditionDef::Or(list), ("conditions", Some(index))) => {
                list.conditions.get(index)?
            }
            (ConditionDef::Not(not), ("condition", None)) => &not.condition,
            _ => return None,
        };
    }
    Some(current)
}

/// The key of the faulty condition `def` that an error of kind `kind` is about: its path (or
/// `other`, the second path of a `CompareAttributes`), its value (that of a value of an `In`,
/// located in it), its operator, its class, its conditions, its values or its `among`.
fn condition_key(kind: &ConditionErrorKind, def: Option<&ConditionDef>) -> &'static str {
    match kind {
        ConditionErrorKind::InvalidValue { .. } => "value",
        ConditionErrorKind::OperatorNotAllowed { .. }
        | ConditionErrorKind::OperatorOnList { .. } => "op",
        ConditionErrorKind::UnknownClass { .. }
        | ConditionErrorKind::AmbiguousClass { .. }
        | ConditionErrorKind::NotImported { .. } => "class",
        ConditionErrorKind::EmptyList { .. } => match def {
            Some(ConditionDef::In(_)) => "values",
            _ => "conditions",
        },
        ConditionErrorKind::UnknownSibling { .. } => "among",
        ConditionErrorKind::DifferentTypes { .. } => "other",
        ConditionErrorKind::UnknownSegment { path, .. }
        | ConditionErrorKind::ListInPath { path, .. }
        | ConditionErrorKind::AttributeInPath { path, .. }
        | ConditionErrorKind::NotAnAttribute { path }
        | ConditionErrorKind::ListNotAllowed { path, .. }
        | ConditionErrorKind::InNotAllowed { path }
        | ConditionErrorKind::ContainmentNotSet { path }
        | ConditionErrorKind::NotASingleReference { path }
        | ConditionErrorKind::CycleImpossible { path } => match def {
            Some(ConditionDef::CompareAttributes(compare))
                if compare.path != *path && compare.other == *path =>
            {
                "other"
            }
            _ => "path",
        },
    }
}

/// The properties of `class` that `condition` reads on the object: the first segment of each
/// of its paths, at any depth. A path through a reference gives the reference, the property the
/// user changes to fix the problem. Each once, in the order of the class: its attributes, then
/// its references, as the problems of an object.
fn constraint_features(class: &Class, condition: &CheckedCondition) -> Arc<[Feature]> {
    fn first(target: &Target) -> Feature {
        target
            .via
            .first()
            .copied()
            .map_or(target.feature, Feature::Reference)
    }
    fn collect(class: &Class, condition: &CheckedCondition, out: &mut Vec<Feature>) {
        match condition {
            CheckedCondition::Compare { target, .. }
            | CheckedCondition::In { target, .. }
            | CheckedCondition::IsSet(target) => {
                out.push(first(target));
            }
            CheckedCondition::CompareAttributes { path, other, .. } => {
                out.push(first(path));
                out.push(first(other));
            }
            CheckedCondition::InstanceOf { via, .. } | CheckedCondition::Cycle { via } => {
                out.extend(via.first().copied().map(Feature::Reference));
            }
            // The attribute of the object itself, compared with that of its neighbours.
            CheckedCondition::Unique { attr, .. } => out.extend(class.feature(attr)),
            CheckedCondition::And(conditions) | CheckedCondition::Or(conditions) => {
                for condition in conditions {
                    collect(class, condition, out);
                }
            }
            CheckedCondition::Not(condition) => collect(class, condition, out),
        }
    }
    let mut features = Vec::new();
    collect(class, condition, &mut features);
    features.sort_by_key(|feature| match feature {
        Feature::Attribute(attr) => (0, attr.index()),
        Feature::Reference(reference) => (1, reference.index()),
    });
    features.dedup();
    features.into()
}
