//! The analysis of the models of Ortelia held by a document, such as the one the editor of
//! models edits: they are recognised by their class, converted into model files, compiled
//! together, and each error of the compilation is attached to the object and the feature of the
//! document that cause it, as a [`Problem`] of kind [`ProblemKind::Compile`].
//!
//! This module is the only code that knows the classes and the features of the metamodel by
//! their names (`Package.classes`, `Attribute.type`…): the test of the conversion keeps it in
//! step with the format of the model files.
//!
//! An object is a model of Ortelia if its class is the class `Model` of the metamodel built into
//! Ortelia, or one of its subclasses ([`Model::metamodel_class`]): never a class of an
//! application that only has the same name. A document without such a class is not walked.

use std::collections::HashMap;
use std::sync::Arc;

use crate::condition::{
    AmongDef, CompareAttributesDef, CompareDef, CompareOp, ConditionDef, ConditionListDef,
    CycleDef, InDef, InValueDef, InstanceOfDef, IsSetDef, NotDef, UniqueDef,
};
use crate::metamodel::file::{
    AttributeDef, ClassDef, ConstraintDef, DataTypeDef, EnumDef, LiteralDef, PackageDef,
    ReferenceDef, Severity,
};
use crate::metamodel::{
    AttrType, ClassId, CompileError, DeclPath, FeatureList, MODEL_FORMAT_VERSION, Model, ModelFile,
    Site, compile, location_steps,
};
use crate::store::{ObjectId, Store};
use crate::validation::{Feature, Problem, ProblemKind};
use crate::value::Value;

/// What the analysis of a revision gives.
#[derive(Debug, Default)]
pub struct Analysis {
    /// The partial model compiled from the models of the document (see `compile`); `None` if
    /// the document holds no model of Ortelia.
    pub model: Option<Arc<Model>>,
    /// The problems of the compilation, by object, each list in the order of the compilation.
    pub problems: HashMap<ObjectId, Vec<Problem>>,
    /// The class of `model` compiled from each object `Class` of the document that the
    /// conversion kept.
    classes: HashMap<ObjectId, ClassId>,
}

impl Analysis {
    /// The class of the partial model compiled from the object `Class` `obj` of the document;
    /// `None` for another object, or one that the conversion left out (a class without name).
    /// By the object, not by its name: a class renamed in a working copy keeps its class.
    pub fn class_of_object(&self, obj: ObjectId) -> Option<ClassId> {
        self.classes.get(&obj).copied()
    }

    /// The number of problems of the compilation.
    pub fn problem_count(&self) -> usize {
        self.problems.values().map(Vec::len).sum()
    }
}

/// Analyses the models of Ortelia held by the document of `store`: compiles them together, and
/// attaches each error to its object. Nothing to do for a document without such a model.
pub fn analyze(store: &Store) -> Analysis {
    let models = models_of(store);
    if models.is_empty() {
        return Analysis::default();
    }
    let reader = Reader::new(store);
    let (files, origins): (Vec<ModelFile>, Vec<Origins>) =
        models.iter().map(|&model| reader.model_file(model)).unzip();
    let compiled = compile(&files, &[]);
    let mut problems: HashMap<ObjectId, Vec<Problem>> = HashMap::new();
    for error in compiled.errors {
        let (object, feature) = locate(store, &origins, &error);
        problems.entry(object).or_default().push(Problem {
            object,
            feature,
            position: 0,
            severity: Severity::Error,
            kind: ProblemKind::Compile(error.error),
        });
    }
    // The compilation numbers the classes in the order of their declarations: file by file,
    // and in each package its classes, then those of its nested packages.
    let mut class_objects = Vec::new();
    for file in &origins {
        file.class_objects(&mut class_objects);
    }
    let classes = class_objects
        .into_iter()
        .take(compiled.model.classes().len())
        .zip(compiled.model.classes().iter().map(|class| class.id()))
        .collect();
    Analysis {
        model: Some(Arc::new(compiled.model)),
        problems,
        classes,
    }
}

/// The model of Ortelia `model` of the document of `store` as a model file: what writing it would
/// give, less the elements that lack a value the format requires (a nameless attribute, a
/// reference without type, a constraint whose condition is incomplete…), left out with what they
/// contain.
pub fn to_model_file(store: &Store, model: ObjectId) -> ModelFile {
    Reader::new(store).model_file(model).0
}

/// The models of Ortelia of the document, in the order of the document. The walk goes down only
/// through the classes that may hold one, at any depth, and not under a model found.
pub fn models_of(store: &Store) -> Vec<ObjectId> {
    let model = store.model();
    let walk = model.model_walk();
    let (Some(model_class), Some(root)) = (walk.model_class, store.root()) else {
        return Vec::new();
    };
    let mut found = Vec::new();
    let mut stack = vec![root];
    while let Some(obj) = stack.pop() {
        let class = store.class_of(obj);
        if model.is_subclass_of(class, model_class) {
            found.push(obj);
            continue;
        }
        // Pushed in reverse, so that they are popped in the order of the document.
        for reference in model.class(class).references().iter().rev() {
            if reference.is_containment() && walk.leads[reference.target().index()] {
                stack.extend(store.children(obj, reference.id()).iter().rev());
            }
        }
    }
    found
}

/// What the walk of [`models_of`] needs of the model of an application: it depends on the model
/// only, not on the document, so it is computed once per model ([`Model::model_walk`]), not at
/// each revision.
#[derive(Debug, Clone)]
pub(crate) struct ModelWalk {
    /// The class `Model` of the metamodel built into Ortelia; `None` without it: no walk.
    model_class: Option<ClassId>,
    /// Indexed by [`ClassId`]: `true` if a containment reference of this target class may hold
    /// a model, at some depth (the target or one of its subclasses is a model, or may contain
    /// one).
    leads: Vec<bool>,
}

impl ModelWalk {
    pub(crate) fn of(model: &Model) -> ModelWalk {
        let Some(model_class) = model.metamodel_class("Model") else {
            return ModelWalk {
                model_class: None,
                leads: Vec::new(),
            };
        };
        let classes = model.classes();
        // `holds[c]`: an object of class `c` may contain a model, at some depth. A reference of
        // target `t` may hold an object of any subclass of `t`. Computed to a fixed point:
        // models have a few dozen classes.
        let leads = |holds: &[bool], target: ClassId| {
            classes.iter().any(|class| {
                model.is_subclass_of(class.id(), target)
                    && (model.is_subclass_of(class.id(), model_class) || holds[class.id().index()])
            })
        };
        let mut holds = vec![false; classes.len()];
        loop {
            let mut changed = false;
            for class in classes {
                if !holds[class.id().index()]
                    && class
                        .references()
                        .iter()
                        .any(|r| r.is_containment() && leads(&holds, r.target()))
                {
                    holds[class.id().index()] = true;
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
        ModelWalk {
            model_class: Some(model_class),
            leads: classes
                .iter()
                .map(|class| leads(&holds, class.id()))
                .collect(),
        }
    }
}

/// The object and the feature of the document that an error is about.
fn locate(store: &Store, origins: &[Origins], error: &CompileError) -> (ObjectId, Option<Feature>) {
    // An error about the whole compilation goes to the first model.
    let Some(file) = error.site.file() else {
        return (origins[0].model, None);
    };
    let object = origins[file].object(store, &error.site);
    let class = store.model().class(store.class_of(object));
    (object, error.key.and_then(|key| class.feature(key)))
}

/// The objects of the document that the declarations of a converted model file come from, at
/// the same positions as the declarations (see [`Site`]).
#[derive(Debug)]
struct Origins {
    model: ObjectId,
    packages: Vec<PackageOrigin>,
}

#[derive(Debug)]
struct PackageOrigin {
    packages: Vec<PackageOrigin>,
    classes: Vec<ClassOrigin>,
    enums: Vec<EnumOrigin>,
    data_types: Vec<ObjectId>,
}

#[derive(Debug)]
struct ClassOrigin {
    object: ObjectId,
    attributes: Vec<ObjectId>,
    references: Vec<ObjectId>,
    constraints: Vec<ObjectId>,
}

#[derive(Debug)]
struct EnumOrigin {
    object: ObjectId,
    literals: Vec<ObjectId>,
}

impl Origins {
    /// Appends the objects of the classes of this file, in the order of their compilation.
    fn class_objects(&self, out: &mut Vec<ObjectId>) {
        fn package(origin: &PackageOrigin, out: &mut Vec<ObjectId>) {
            out.extend(origin.classes.iter().map(|class| class.object));
            for nested in &origin.packages {
                package(nested, out);
            }
        }
        for origin in &self.packages {
            package(origin, out);
        }
    }

    /// The object of the declaration of `site`, in this file.
    fn object(&self, store: &Store, site: &Site) -> ObjectId {
        let package = |packages: &[usize]| {
            let (first, rest) = packages.split_first().expect("a package");
            rest.iter().fold(&self.packages[*first], |package, &index| {
                &package.packages[index]
            })
        };
        let class = |path: &DeclPath| &package(&path.packages).classes[path.index];
        match site {
            Site::Model => self.model,
            Site::Class(path) => class(path).object,
            Site::Feature {
                class: path,
                list,
                index,
            } => match list {
                FeatureList::Attributes => class(path).attributes[*index],
                FeatureList::References => class(path).references[*index],
            },
            Site::Enum(path) => package(&path.packages).enums[path.index].object,
            Site::Literal { enumeration, index } => {
                package(&enumeration.packages).enums[enumeration.index].literals[*index]
            }
            Site::DataType(path) => package(&path.packages).data_types[path.index],
            Site::Constraint { class: path, index } => class(path).constraints[*index],
            Site::Condition {
                class: path,
                constraint,
                location,
            } => {
                let constraint = class(path).constraints[*constraint];
                condition_object(store, constraint, location).unwrap_or(constraint)
            }
        }
    }
}

/// The condition at `location` (`condition.conditions[1]`) under the constraint `constraint`:
/// each step a containment reference of that name, and the element at its index in a list.
fn condition_object(store: &Store, constraint: ObjectId, location: &str) -> Option<ObjectId> {
    let mut current = constraint;
    for (name, index) in location_steps(location)? {
        let class = store.model().class(store.class_of(current));
        let children = store.children(current, class.reference(name)?);
        current = *children.get(index.unwrap_or(0))?;
    }
    Some(current)
}

/// Reads the objects of a model of the document as the declarations of a model file.
struct Reader<'s> {
    store: &'s Store,
}

impl<'s> Reader<'s> {
    fn new(store: &'s Store) -> Reader<'s> {
        Reader { store }
    }

    /// The model of the document `model` as a model file, and the objects its declarations
    /// come from.
    fn model_file(&self, model: ObjectId) -> (ModelFile, Origins) {
        let (packages, package_origins) = self.packages(model);
        let file = ModelFile {
            // Not checked by the compilation; a model without one is reported by the validation.
            format_version: self
                .text(model, "formatVersion")
                .unwrap_or_else(|| MODEL_FORMAT_VERSION.to_owned()),
            packages,
        };
        let origins = Origins {
            model,
            packages: package_origins,
        };
        (file, origins)
    }

    /// The children of `owner` in its reference `name` that `read` can read, each with its
    /// object, in two lists of the same length: a child that `read` leaves out (`None`, an
    /// incomplete element) is absent from both, and the next ones take its position.
    fn list<T>(
        &self,
        owner: ObjectId,
        name: &str,
        read: impl Fn(ObjectId) -> Option<T>,
    ) -> (Vec<T>, Vec<ObjectId>) {
        self.children(owner, name)
            .iter()
            .filter_map(|&child| Some((read(child)?, child)))
            .unzip()
    }

    /// The packages of `owner` (a model or a package), each complete one with its origin.
    fn packages(&self, owner: ObjectId) -> (Vec<PackageDef>, Vec<PackageOrigin>) {
        self.children(owner, "packages")
            .iter()
            .filter_map(|&package| self.package(package))
            .unzip()
    }

    fn package(&self, package: ObjectId) -> Option<(PackageDef, PackageOrigin)> {
        let name = self.text(package, "name")?;
        let (packages, package_origins) = self.packages(package);
        let (classes, class_origins) = self
            .children(package, "classes")
            .iter()
            .filter_map(|&class| self.class(class))
            .unzip();
        let (enums, enum_origins) = self
            .children(package, "enums")
            .iter()
            .filter_map(|&e| self.enumeration(e))
            .unzip();
        let (data_types, data_type_origins) =
            self.list(package, "dataTypes", |data_type| self.data_type(data_type));
        let def = PackageDef {
            name,
            packages,
            classes,
            enums,
            data_types,
        };
        let origin = PackageOrigin {
            packages: package_origins,
            classes: class_origins,
            enums: enum_origins,
            data_types: data_type_origins,
        };
        Some((def, origin))
    }

    fn class(&self, class: ObjectId) -> Option<(ClassDef, ClassOrigin)> {
        let name = self.text(class, "name")?;
        let (attributes, attribute_origins) =
            self.list(class, "attributes", |attr| self.attribute(attr));
        let (references, reference_origins) =
            self.list(class, "references", |reference| self.reference(reference));
        let (constraints, constraint_origins) = self.list(class, "constraints", |constraint| {
            self.constraint(constraint)
        });
        let def = ClassDef {
            name,
            super_class: self.link(class, "superClass"),
            is_abstract: self.boolean(class, "abstract").unwrap_or(false),
            attributes,
            references,
            constraints,
        };
        let origin = ClassOrigin {
            object: class,
            attributes: attribute_origins,
            references: reference_origins,
            constraints: constraint_origins,
        };
        Some((def, origin))
    }

    /// The bounds of `feature`, their defaults if absent. A bound beyond the range of an `i32`
    /// is kept as an invalid bound, so that the compilation reports it on its key
    /// (`InvalidBounds`) instead of leaving the feature out without a word: a lower bound is
    /// clamped (negative or above any upper bound), an upper bound becomes `i32::MIN`.
    fn bounds(&self, feature: ObjectId) -> (i32, i32) {
        let lower = self.int(feature, "lowerBound").map_or(0, |value| {
            i32::try_from(value).unwrap_or(if value < 0 { i32::MIN } else { i32::MAX })
        });
        let upper = self
            .int(feature, "upperBound")
            .map_or(1, |value| i32::try_from(value).unwrap_or(i32::MIN));
        (lower, upper)
    }

    fn attribute(&self, attr: ObjectId) -> Option<AttributeDef> {
        let (lower_bound, upper_bound) = self.bounds(attr);
        Some(AttributeDef {
            name: self.text(attr, "name")?,
            type_name: self.link(attr, "type")?,
            lower_bound,
            upper_bound,
            default_value: self.text(attr, "defaultValue"),
            unit: self.text(attr, "unit"),
            identifier: self.boolean(attr, "identifier").unwrap_or(false),
        })
    }

    fn reference(&self, reference: ObjectId) -> Option<ReferenceDef> {
        let (lower_bound, upper_bound) = self.bounds(reference);
        Some(ReferenceDef {
            name: self.text(reference, "name")?,
            type_name: self.link(reference, "type")?,
            lower_bound,
            upper_bound,
            containment: self.boolean(reference, "containment").unwrap_or(true),
            ordered: self.boolean(reference, "ordered").unwrap_or(true),
        })
    }

    fn enumeration(&self, e: ObjectId) -> Option<(EnumDef, EnumOrigin)> {
        let name = self.text(e, "name")?;
        let (literals, literal_origins) = self.list(e, "literals", |literal| {
            Some(LiteralDef {
                name: self.text(literal, "name")?,
            })
        });
        let origin = EnumOrigin {
            object: e,
            literals: literal_origins,
        };
        Some((EnumDef { name, literals }, origin))
    }

    fn data_type(&self, data_type: ObjectId) -> Option<DataTypeDef> {
        Some(DataTypeDef {
            name: self.text(data_type, "name")?,
            base_type: self.link(data_type, "baseType")?,
            pattern: self.text(data_type, "pattern"),
            min: self.float(data_type, "min"),
            max: self.float(data_type, "max"),
            min_length: self.int(data_type, "minLength"),
            max_length: self.int(data_type, "maxLength"),
        })
    }

    /// A constraint, complete with its condition: a condition that lacks a required value
    /// leaves the whole constraint out, so that the conditions written keep the positions of
    /// the objects (see [`condition_object`]).
    fn constraint(&self, constraint: ObjectId) -> Option<ConstraintDef> {
        Some(ConstraintDef {
            name: self.text(constraint, "name")?,
            condition: self.condition(self.child(constraint, "condition")?)?,
            severity: self.literal(constraint, "severity").and_then(severity),
            message: self.text(constraint, "message"),
        })
    }

    fn condition(&self, condition: ObjectId) -> Option<ConditionDef> {
        let text = |name| self.text(condition, name);
        let op = || self.literal(condition, "op").and_then(CompareOp::by_name);
        let list = || -> Option<ConditionListDef> {
            let conditions = self
                .children(condition, "conditions")
                .iter()
                .map(|&child| self.condition(child))
                .collect::<Option<Vec<_>>>()?;
            Some(ConditionListDef { conditions })
        };
        let def = match self.kind(condition)? {
            "Compare" => ConditionDef::Compare(CompareDef {
                path: text("path")?,
                op: op()?,
                value: text("value")?,
            }),
            "In" => ConditionDef::In(InDef {
                path: text("path")?,
                values: self
                    .children(condition, "values")
                    .iter()
                    .map(|&value| {
                        Some(InValueDef {
                            value: self.text(value, "value")?,
                        })
                    })
                    .collect::<Option<Vec<_>>>()?,
            }),
            "IsSet" => ConditionDef::IsSet(IsSetDef {
                path: text("path")?,
            }),
            "CompareAttributes" => ConditionDef::CompareAttributes(CompareAttributesDef {
                path: text("path")?,
                op: op()?,
                other: text("other")?,
            }),
            "InstanceOf" => ConditionDef::InstanceOf(InstanceOfDef {
                path: text("path"),
                class: self.link(condition, "class")?,
            }),
            "Unique" => ConditionDef::Unique(UniqueDef {
                path: text("path")?,
                among: self
                    .children(condition, "among")
                    .iter()
                    .map(|&among| {
                        Some(AmongDef {
                            reference: self.text(among, "reference")?,
                        })
                    })
                    .collect::<Option<Vec<_>>>()?,
            }),
            "Cycle" => ConditionDef::Cycle(CycleDef {
                path: text("path")?,
            }),
            "And" => ConditionDef::And(list()?),
            "Or" => ConditionDef::Or(list()?),
            "Not" => ConditionDef::Not(NotDef {
                condition: Box::new(self.condition(self.child(condition, "condition")?)?),
            }),
            _ => return None,
        };
        Some(def)
    }

    /// The kind of a condition: the name of the class of the metamodel it is an instance of.
    fn kind(&self, condition: ObjectId) -> Option<&'static str> {
        const KINDS: [&str; 10] = [
            "Compare",
            "In",
            "IsSet",
            "CompareAttributes",
            "InstanceOf",
            "Unique",
            "Cycle",
            "And",
            "Or",
            "Not",
        ];
        let model = self.store.model();
        let class = self.store.class_of(condition);
        KINDS.into_iter().find(|kind| {
            model
                .metamodel_class(kind)
                .is_some_and(|kind| model.is_subclass_of(class, kind))
        })
    }

    // --- Values of the objects, read by the names of their features ---

    fn value(&self, obj: ObjectId, name: &str) -> Value<'s> {
        let class = self.store.model().class(self.store.class_of(obj));
        match class.attribute(name) {
            Some(attr) => self.store.get(obj, attr),
            None => Value::Unset,
        }
    }

    fn text(&self, obj: ObjectId, name: &str) -> Option<String> {
        match self.value(obj, name) {
            Value::Str(text) => Some(text.to_owned()),
            _ => None,
        }
    }

    fn int(&self, obj: ObjectId, name: &str) -> Option<i64> {
        match self.value(obj, name) {
            Value::Int(value) => Some(value),
            _ => None,
        }
    }

    fn float(&self, obj: ObjectId, name: &str) -> Option<f64> {
        match self.value(obj, name) {
            Value::Float(value) => Some(value),
            Value::Int(value) => Some(value as f64),
            _ => None,
        }
    }

    fn boolean(&self, obj: ObjectId, name: &str) -> Option<bool> {
        match self.value(obj, name) {
            Value::Bool(value) => Some(value),
            _ => None,
        }
    }

    /// The name of the literal of an attribute of an enum.
    fn literal(&self, obj: ObjectId, name: &str) -> Option<&'s str> {
        let model = self.store.model();
        let class = model.class(self.store.class_of(obj));
        let attr = model.attribute(class.attribute(name)?);
        match (self.store.get(obj, attr.id()), attr.attr_type()) {
            (Value::Enum(index), AttrType::Enum(id)) => model
                .enum_type(id)
                .literals()
                .get(usize::try_from(index).ok()?)
                .map(String::as_str),
            _ => None,
        }
    }

    /// The children of a containment reference; none if the class has no such reference.
    fn children(&self, obj: ObjectId, name: &str) -> &'s [ObjectId] {
        let class = self.store.model().class(self.store.class_of(obj));
        match class.reference(name) {
            Some(reference) => self.store.children(obj, reference),
            None => &[],
        }
    }

    fn child(&self, obj: ObjectId, name: &str) -> Option<ObjectId> {
        self.children(obj, name).first().copied()
    }

    /// The identifier that a single non-containment reference designates, as a file writes it:
    /// that of its target, or the one an unresolved reference keeps.
    fn link(&self, obj: ObjectId, name: &str) -> Option<String> {
        let class = self.store.model().class(self.store.class_of(obj));
        let reference = class.reference(name)?;
        self.store
            .link_identifiers(obj, reference)
            .first()
            .map(|&identifier| identifier.to_owned())
    }
}

fn severity(literal: &str) -> Option<Severity> {
    match literal {
        "ERROR" => Some(Severity::Error),
        "WARNING" => Some(Severity::Warning),
        "INFO" => Some(Severity::Info),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
