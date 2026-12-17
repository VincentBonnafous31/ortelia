//! The check of a condition against its class: every path resolved to identifiers, every value
//! read, every rule of the specification `conditions` verified once, when the file is opened.

use crate::document::OwnedValue;
use crate::metamodel::{AttrId, AttrType, ClassId, Model, NameError, RefId};
use crate::validation::Feature;
use crate::value::parse_storable;

use super::file::{AmongDef, CompareOp, ConditionDef, ConditionListDef, InDef, in_allowed};
use super::{CheckedCondition, ConditionError, ConditionErrorKind, Target};

/// Where the class of an `InstanceOf` is looked up.
#[derive(Clone, Copy)]
pub enum ClassNames<'a> {
    /// Among all the classes of the model (`app.json`).
    Model,
    /// By the resolver of a scope: the classes that a model file sees (the condition of a
    /// constraint). The resolver gives the class, or the error to report.
    Scope(&'a dyn Fn(&str) -> Result<ClassId, ConditionErrorKind>),
}

/// Checks `def` against `class`; `location` names it in the errors (`icon.rules[0].when`).
/// Every error is reported; `None` if there is one. The class of an `InstanceOf` is looked up
/// among all the classes of the model.
pub fn check_condition(
    model: &Model,
    class: ClassId,
    def: &ConditionDef,
    location: &str,
    errors: &mut Vec<ConditionError>,
) -> Option<CheckedCondition> {
    check_condition_in(model, ClassNames::Model, class, def, location, errors)
}

/// Checks `def` against `class`, as [`check_condition`] does, the class of an `InstanceOf`
/// looked up by `names`.
pub fn check_condition_in(
    model: &Model,
    names: ClassNames<'_>,
    class: ClassId,
    def: &ConditionDef,
    location: &str,
    errors: &mut Vec<ConditionError>,
) -> Option<CheckedCondition> {
    let mut checker = Checker {
        model,
        class,
        location,
        errors,
    };
    match def {
        ConditionDef::Compare(compare) => {
            let (via, attr) = checker.attribute(&compare.path)?;
            let attr_type = model.attribute(attr).attr_type();
            checker.operator(compare.op, attr_type, &compare.path)?;
            // A value that no stored value can equal is refused, as for the values of the
            // descriptions of attributes.
            let Some(value) = parse_storable(model, attr_type, &compare.value) else {
                return checker.fail(ConditionErrorKind::InvalidValue {
                    path: compare.path.clone(),
                    value: compare.value.clone(),
                });
            };
            Some(CheckedCondition::Compare {
                target: Target {
                    via,
                    feature: Feature::Attribute(attr),
                },
                op: compare.op,
                value: OwnedValue::from(value),
            })
        }
        ConditionDef::In(in_def) => checker.in_values(in_def),
        ConditionDef::IsSet(is_set) => checker.is_set(&is_set.path).map(CheckedCondition::IsSet),
        ConditionDef::CompareAttributes(compare) => {
            // Both paths are checked, so that every error is reported.
            let path = checker.attribute(&compare.path);
            let other = checker.attribute(&compare.other);
            let ((via, attr), (other_via, other_attr)) = (path?, other?);
            let attr_type = model.attribute(attr).attr_type();
            if attr_type != model.attribute(other_attr).attr_type() {
                return checker.fail(ConditionErrorKind::DifferentTypes {
                    path: compare.path.clone(),
                    other: compare.other.clone(),
                });
            }
            checker.operator(compare.op, attr_type, &compare.path)?;
            Some(CheckedCondition::CompareAttributes {
                path: Target {
                    via,
                    feature: Feature::Attribute(attr),
                },
                op: compare.op,
                other: Target {
                    via: other_via,
                    feature: Feature::Attribute(other_attr),
                },
            })
        }
        ConditionDef::InstanceOf(instance_of) => {
            let via = match &instance_of.path {
                Some(path) => checker.single_references(path).map(|(via, _)| via),
                None => Some(Vec::new()),
            };
            let found = match names {
                ClassNames::Model => {
                    model
                        .find_class(&instance_of.class)
                        .map_err(|error| match error {
                            NameError::Unknown => ConditionErrorKind::UnknownClass {
                                class: instance_of.class.clone(),
                            },
                            NameError::Ambiguous(candidates) => {
                                ConditionErrorKind::AmbiguousClass {
                                    class: instance_of.class.clone(),
                                    candidates,
                                }
                            }
                        })
                }
                ClassNames::Scope(resolve) => resolve(&instance_of.class),
            };
            let tested = match found {
                Ok(class) => Some(class),
                Err(kind) => {
                    checker.push(kind);
                    None
                }
            };
            Some(CheckedCondition::InstanceOf {
                via: via?,
                class: tested?,
            })
        }
        ConditionDef::Unique(unique) => {
            let attr = checker.own_attribute(&unique.path);
            let among_ok = checker.among(&unique.among);
            attr?;
            among_ok.then(|| CheckedCondition::Unique {
                attr: unique.path.clone(),
                among: unique.among.iter().map(|a| a.reference.clone()).collect(),
            })
        }
        ConditionDef::Cycle(cycle) => {
            let (via, target) = checker.single_references(&cycle.path)?;
            // The walk comes back to an object of `class` only through a reference whose
            // target class may hold one.
            if !related(model, class, target) {
                return checker.fail(ConditionErrorKind::CycleImpossible {
                    path: cycle.path.clone(),
                });
            }
            Some(CheckedCondition::Cycle { via })
        }
        ConditionDef::And(list) => {
            check_list(model, names, class, list, "And", location, checker.errors)
                .map(CheckedCondition::And)
        }
        ConditionDef::Or(list) => {
            check_list(model, names, class, list, "Or", location, checker.errors)
                .map(CheckedCondition::Or)
        }
        ConditionDef::Not(not) => check_condition_in(
            model,
            names,
            class,
            &not.condition,
            &format!("{location}.condition"),
            checker.errors,
        )
        .map(|condition| CheckedCondition::Not(Box::new(condition))),
    }
}

/// The attribute that a path designates from a class, and its type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedAttribute {
    /// The single references followed from the class (none for an attribute of the class).
    pub references: Vec<RefId>,
    pub attribute: AttrId,
    /// The type of the attribute, a data type reduced to its base type.
    pub attr_type: AttrType,
}

/// The attribute that `path` designates from `class`, as the path of a `Compare` or an `In`
/// is checked: the same code, so that what the editor of models resolves and what the check
/// of a condition accepts never differ. The error is the first one the check would report.
pub fn resolve_attribute(
    model: &Model,
    class: ClassId,
    path: &str,
) -> Result<ResolvedAttribute, ConditionErrorKind> {
    let mut errors = Vec::new();
    let mut checker = Checker {
        model,
        class,
        location: "",
        errors: &mut errors,
    };
    match checker.attribute(path) {
        Some((references, attribute)) => Ok(ResolvedAttribute {
            references,
            attribute,
            attr_type: model.attribute(attribute).attr_type(),
        }),
        // The check reports exactly one error when it fails to resolve a path.
        None => Err(errors.remove(0).kind),
    }
}

/// Checks the conditions of an `And` or an `Or` (`kind`): at least one, each checked.
fn check_list(
    model: &Model,
    names: ClassNames<'_>,
    class: ClassId,
    list: &ConditionListDef,
    kind: &str,
    location: &str,
    errors: &mut Vec<ConditionError>,
) -> Option<Vec<CheckedCondition>> {
    if list.conditions.is_empty() {
        errors.push(ConditionError {
            location: location.to_owned(),
            kind: ConditionErrorKind::EmptyList {
                kind: kind.to_owned(),
            },
        });
        return None;
    }
    // Every condition is checked, even after an error, to report all of them.
    let checked: Vec<Option<CheckedCondition>> = list
        .conditions
        .iter()
        .enumerate()
        .map(|(i, def)| {
            check_condition_in(
                model,
                names,
                class,
                def,
                &format!("{location}.conditions[{i}]"),
                errors,
            )
        })
        .collect();
    // `collect` into an `Option<Vec<_>>` is `None` as soon as one element is `None`.
    checked.into_iter().collect()
}

/// `true` if an object of `class` may be held by a reference of target `target`: `target` is
/// `class`, one of its super classes, or one of its subclasses (an object of `class` being
/// perhaps of that subclass).
fn related(model: &Model, class: ClassId, target: ClassId) -> bool {
    model.is_subclass_of(class, target) || model.is_subclass_of(target, class)
}

/// What the check of one condition needs: the model, its class, its location, and where its
/// errors go.
struct Checker<'a> {
    model: &'a Model,
    class: ClassId,
    location: &'a str,
    errors: &'a mut Vec<ConditionError>,
}

impl Checker<'_> {
    fn push(&mut self, kind: ConditionErrorKind) {
        self.errors.push(ConditionError {
            location: self.location.to_owned(),
            kind,
        });
    }

    /// Reports `kind`, and gives `None`: `return checker.fail(..)`.
    fn fail<T>(&mut self, kind: ConditionErrorKind) -> Option<T> {
        self.push(kind);
        None
    }

    /// Follows the segments of `path` before the last one, each a single reference of the
    /// class reached by the previous ones (the class of the condition first): the references
    /// followed, the class reached and the last segment.
    fn follow<'p>(&mut self, path: &'p str) -> Option<(Vec<RefId>, ClassId, &'p str)> {
        // `rsplit_once` cuts at the last point: `a.b.c` gives `a.b` and `c`.
        let (head, last) = match path.rsplit_once('.') {
            Some((head, last)) => (Some(head), last),
            None => (None, path),
        };
        let mut via = Vec::new();
        let mut class = self.class;
        for segment in head.into_iter().flat_map(|head| head.split('.')) {
            let Some(reference) = self.model.class(class).reference(segment) else {
                if self.model.class(class).attribute(segment).is_some() {
                    return self.fail(ConditionErrorKind::AttributeInPath {
                        path: path.to_owned(),
                        segment: segment.to_owned(),
                    });
                }
                self.unknown(path, segment, class);
                return None;
            };
            let reference = self.model.reference(reference);
            if reference.is_many() {
                return self.fail(ConditionErrorKind::ListInPath {
                    path: path.to_owned(),
                    segment: segment.to_owned(),
                });
            }
            via.push(reference.id());
            class = reference.target();
        }
        Some((via, class, last))
    }

    /// The error of a segment `segment` of `path` that `class` does not know.
    fn unknown(&mut self, path: &str, segment: &str, class: ClassId) {
        self.push(ConditionErrorKind::UnknownSegment {
            path: path.to_owned(),
            segment: segment.to_owned(),
            class: self.model.class(class).name().to_owned(),
        });
    }

    /// The path `path` up to an attribute: the references followed, and the attribute.
    fn attribute(&mut self, path: &str) -> Option<(Vec<RefId>, AttrId)> {
        let (via, class, last) = self.follow(path)?;
        let reached = self.model.class(class);
        if let Some(attr) = reached.attribute(last) {
            return Some((via, attr));
        }
        if reached.reference(last).is_some() {
            return self.fail(ConditionErrorKind::NotAnAttribute {
                path: path.to_owned(),
            });
        }
        self.unknown(path, last, class);
        None
    }

    /// An attribute of the class itself, without a path (`Unique`).
    fn own_attribute(&mut self, name: &str) -> Option<AttrId> {
        if name.contains('.') {
            self.unknown(name, name, self.class);
            return None;
        }
        self.attribute(name).map(|(_, attr)| attr)
    }

    /// The path of an `IsSet`: up to an attribute or a non-containment reference.
    fn is_set(&mut self, path: &str) -> Option<Target> {
        let (via, class, last) = self.follow(path)?;
        let reached = self.model.class(class);
        if let Some(attr) = reached.attribute(last) {
            return Some(Target {
                via,
                feature: Feature::Attribute(attr),
            });
        }
        match reached.reference(last) {
            Some(reference) if !self.model.reference(reference).is_containment() => Some(Target {
                via,
                feature: Feature::Reference(reference),
            }),
            Some(_) => self.fail(ConditionErrorKind::ContainmentNotSet {
                path: path.to_owned(),
            }),
            None => {
                self.unknown(path, last, class);
                None
            }
        }
    }

    /// The path `path`, single references up to its last segment included: the references
    /// followed and the target class of the last one (`InstanceOf`, `Cycle`).
    fn single_references(&mut self, path: &str) -> Option<(Vec<RefId>, ClassId)> {
        let (mut via, class, last) = self.follow(path)?;
        let reached = self.model.class(class);
        match reached.reference(last).map(|r| self.model.reference(r)) {
            Some(reference) if !reference.is_many() => {
                via.push(reference.id());
                Some((via, reference.target()))
            }
            None if reached.attribute(last).is_none() => {
                self.unknown(path, last, class);
                None
            }
            // A multiple reference, or an attribute.
            _ => self.fail(ConditionErrorKind::NotASingleReference {
                path: path.to_owned(),
            }),
        }
    }

    /// Checks that `op` may compare values of type `attr_type`.
    fn operator(&mut self, op: CompareOp, attr_type: AttrType, path: &str) -> Option<()> {
        if !op.allowed_for(attr_type) {
            return self.fail(ConditionErrorKind::OperatorNotAllowed {
                path: path.to_owned(),
                op: op.name().to_owned(),
            });
        }
        Some(())
    }

    /// Checks an `In`: its path up to an attribute of a type it may test, at least one value,
    /// and each value read by the type of the attribute. The error of a value is located in it
    /// (`values[1]`). Every error is reported.
    fn in_values(&mut self, in_def: &InDef) -> Option<CheckedCondition> {
        let (via, attr) = self.attribute(&in_def.path)?;
        let attr_type = self.model.attribute(attr).attr_type();
        if !in_allowed(attr_type) {
            return self.fail(ConditionErrorKind::InNotAllowed {
                path: in_def.path.clone(),
            });
        }
        if in_def.values.is_empty() {
            return self.fail(ConditionErrorKind::EmptyList {
                kind: "In".to_owned(),
            });
        }
        let mut values = Vec::with_capacity(in_def.values.len());
        let mut ok = true;
        for (index, value) in in_def.values.iter().enumerate() {
            match parse_storable(self.model, attr_type, &value.value) {
                Some(read) => values.push(OwnedValue::from(read)),
                None => {
                    ok = false;
                    self.errors.push(ConditionError {
                        location: format!("{}.values[{index}]", self.location),
                        kind: ConditionErrorKind::InvalidValue {
                            path: in_def.path.clone(),
                            value: value.value.clone(),
                        },
                    });
                }
            }
        }
        ok.then_some(CheckedCondition::In {
            target: Target {
                via,
                feature: Feature::Attribute(attr),
            },
            values,
        })
    }

    /// Checks the names of the `among` of a `Unique`: each a containment reference of a class
    /// that can contain an object of the class of the condition (one of whose containment
    /// references has for target this class, one of its super classes or, for an object of a
    /// subclass, one of its subclasses). `true` if all are.
    fn among(&mut self, among: &[AmongDef]) -> bool {
        let model = self.model;
        let class = self.class;
        // The classes that may contain the object; a class declares its inherited references
        // too, so that a subclass of a container is one as well.
        let containers: Vec<ClassId> = model
            .classes()
            .iter()
            .filter(|container| {
                container.references().iter().any(|reference| {
                    reference.is_containment() && related(model, class, reference.target())
                })
            })
            .map(|container| container.id())
            .collect();
        let mut ok = true;
        for name in among.iter().map(|a| &a.reference) {
            let known = containers.iter().any(|&container| {
                model
                    .class(container)
                    .reference(name)
                    .is_some_and(|reference| model.reference(reference).is_containment())
            });
            if !known {
                self.push(ConditionErrorKind::UnknownSibling { name: name.clone() });
                ok = false;
            }
        }
        ok
    }
}
