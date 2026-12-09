//! Compilation of model files into a [`Model`], in four passes:
//! 1. index the classes, enums and data types by name;
//! 2. resolve the super classes and compute each chain of ancestors;
//! 3. build the layout of each class, ancestors first, resolving the types on the way;
//! 4. record which classes have subclasses.

use std::collections::HashMap;
use std::sync::Arc;

use super::file::{ClassDef, DataTypeDef, EnumDef, ModelFile, PackageDef, Severity};
use super::{
    AttrId, AttrType, Attribute, BASE_TYPES, Class, ClassId, Constraint, EnumId, EnumType, Facets,
    Model, ModelError, RefId, Reference,
};
use crate::condition::{CheckedCondition, Target, check_condition};
use crate::validation::{Feature, facet_problems};
use crate::value::{OwnedValue, parse_storable};

/// What a type name designates, before data types are reduced to their base type.
#[derive(Clone, Copy)]
enum TypeEntry {
    Base(AttrType),
    Enum(EnumId),
    /// Index in the list of data types.
    Data(usize),
}

/// A compilation error, with the index of the file that declares the class, enum or data type
/// in cause (`None` for an error about the whole model, such as [`ModelError::TooLarge`]).
#[derive(Debug)]
pub(super) struct Located {
    pub file: Option<usize>,
    pub error: ModelError,
}

impl Located {
    fn at(file: usize, error: ModelError) -> Located {
        Located {
            file: Some(file),
            error,
        }
    }
}

/// An error without a file: lets `?` convert the errors of [`small`].
impl From<ModelError> for Located {
    fn from(error: ModelError) -> Located {
        Located { file: None, error }
    }
}

/// The declarations of all the files, flattened (nested packages included), each with the index
/// of its file in a parallel vector.
#[derive(Default)]
struct Declarations<'f> {
    classes: Vec<&'f ClassDef>,
    class_files: Vec<usize>,
    enums: Vec<&'f EnumDef>,
    enum_files: Vec<usize>,
    data_types: Vec<&'f DataTypeDef>,
    data_type_files: Vec<usize>,
}

impl<'f> Declarations<'f> {
    fn collect(&mut self, package: &'f PackageDef, file: usize) {
        self.classes.extend(&package.classes);
        self.class_files
            .extend(std::iter::repeat_n(file, package.classes.len()));
        self.enums.extend(&package.enums);
        self.enum_files
            .extend(std::iter::repeat_n(file, package.enums.len()));
        self.data_types.extend(&package.data_types);
        self.data_type_files
            .extend(std::iter::repeat_n(file, package.data_types.len()));
        for nested in &package.packages {
            self.collect(nested, file);
        }
    }
}

/// The features of a class, inherited ones first.
#[derive(Clone, Default)]
struct Layout {
    attributes: Vec<Attribute>,
    references: Vec<Reference>,
}

/// A type name resolved: how its values are stored, and the facets of its data type, if it is
/// one that declares facets.
type ResolvedType = (AttrType, Option<Arc<Facets>>);

/// What pass 3 needs to lay out a class.
struct Context<'d, 'f> {
    decls: &'d Declarations<'f>,
    class_by_name: &'d HashMap<String, ClassId>,
    types: &'d HashMap<&'f str, TypeEntry>,
    /// Indexed like the data types: the base type of each one and its facets, resolved in
    /// pass 1, shared by the attributes of that type.
    data_types: &'d [ResolvedType],
}

pub(super) fn compile(files: &[ModelFile]) -> Result<Model, Located> {
    let mut decls = Declarations::default();
    for (file, model_file) in files.iter().enumerate() {
        for package in &model_file.packages {
            decls.collect(package, file);
        }
    }

    // Pass 1: names. A duplicate is reported in the file of its second declaration.
    let mut class_by_name = HashMap::new();
    for (index, class) in decls.classes.iter().enumerate() {
        let id = ClassId(small(index, "classes")?);
        if class_by_name.insert(class.name.clone(), id).is_some() {
            let error = ModelError::DuplicateClass {
                name: class.name.clone(),
            };
            return Err(Located::at(decls.class_files[index], error));
        }
    }
    let mut types: HashMap<&str, TypeEntry> = HashMap::new();
    for (name, base) in BASE_TYPES {
        types.insert(name, TypeEntry::Base(base));
    }
    for (index, e) in decls.enums.iter().enumerate() {
        let entry = TypeEntry::Enum(EnumId(small(index, "enums")?));
        if types.insert(&e.name, entry).is_some() {
            let error = ModelError::DuplicateType {
                name: e.name.clone(),
            };
            return Err(Located::at(decls.enum_files[index], error));
        }
    }
    for (index, d) in decls.data_types.iter().enumerate() {
        if types.insert(&d.name, TypeEntry::Data(index)).is_some() {
            let error = ModelError::DuplicateType {
                name: d.name.clone(),
            };
            return Err(Located::at(decls.data_type_files[index], error));
        }
    }
    // Every data type, used or not: its pattern, compiled once, and its base type, which must be
    // a base type (no chain of data types, no enum).
    let mut data_types = Vec::with_capacity(decls.data_types.len());
    for (index, d) in decls.data_types.iter().enumerate() {
        let file = decls.data_type_files[index];
        let pattern = match &d.pattern {
            None => None,
            Some(pattern) => match regex::Regex::new(pattern) {
                Ok(regex) => Some(regex),
                Err(_) => {
                    let error = ModelError::InvalidPattern {
                        data_type: d.name.clone(),
                        pattern: pattern.clone(),
                    };
                    return Err(Located::at(file, error));
                }
            },
        };
        let facets = Facets {
            pattern,
            min: d.min,
            max: d.max,
            min_length: d.min_length,
            max_length: d.max_length,
        };
        let Some(TypeEntry::Base(base)) = types.get(d.base_type.as_str()) else {
            let error = ModelError::DataTypeBase {
                name: d.name.clone(),
                base_type: d.base_type.clone(),
            };
            return Err(Located::at(file, error));
        };
        data_types.push((*base, (!facets.is_empty()).then(|| Arc::new(facets))));
    }

    // Pass 2: super classes and chains of ancestors.
    let mut super_of = Vec::with_capacity(decls.classes.len());
    for (index, class) in decls.classes.iter().enumerate() {
        let super_class = match &class.super_class {
            None => None,
            Some(name) => match class_by_name.get(name) {
                Some(id) => Some(*id),
                None => {
                    let error = ModelError::UnknownSuperClass {
                        class: class.name.clone(),
                        super_class: name.clone(),
                    };
                    return Err(Located::at(decls.class_files[index], error));
                }
            },
        };
        super_of.push(super_class);
    }
    let mut displays = Vec::with_capacity(decls.classes.len());
    for index in 0..decls.classes.len() {
        let display = display_of(index, &super_of, &decls.classes)
            .map_err(|error| Located::at(decls.class_files[index], error))?;
        displays.push(display);
    }

    // Pass 3: layouts, super classes before their subclasses (sorted by depth).
    let mut order: Vec<usize> = (0..decls.classes.len()).collect();
    order.sort_by_key(|&index| displays[index].len());
    let mut layouts: Vec<Option<Layout>> = vec![None; decls.classes.len()];
    let context = Context {
        decls: &decls,
        class_by_name: &class_by_name,
        types: &types,
        data_types: &data_types,
    };
    for index in order {
        let inherited = match super_of[index] {
            Some(parent) => layouts[parent.index()]
                .clone()
                .expect("parent laid out first"),
            None => Layout::default(),
        };
        layouts[index] = Some(context.lay_out(index, inherited)?);
    }

    // Pass 4: assemble the classes, and record which ones have subclasses.
    let mut classes = Vec::with_capacity(decls.classes.len());
    for (index, (def, layout)) in decls.classes.iter().zip(layouts).enumerate() {
        let Layout {
            attributes,
            references,
        } = layout.expect("every class laid out");
        let required_attributes = attributes
            .iter()
            .filter(|a| a.required)
            .map(|a| a.id)
            .collect();
        // At most one identifier attribute, declared or inherited.
        let mut identifiers = attributes.iter().filter(|a| a.identifier);
        let identifier = identifiers.next();
        if let (Some(first), Some(second)) = (identifier, identifiers.next()) {
            let error = ModelError::DuplicateIdentifier {
                class: def.name.clone(),
                first: first.name.clone(),
                second: second.name.clone(),
            };
            return Err(Located::at(decls.class_files[index], error));
        }
        let identifier = identifier.map(|a| a.id);
        classes.push(Class {
            name: def.name.clone(),
            id: ClassId(small(index, "classes")?),
            is_abstract: def.is_abstract,
            display: displays[index].clone(),
            has_subclasses: false,
            attributes,
            references,
            required_attributes,
            identifier,
        });
    }
    for parent in super_of.iter().flatten() {
        classes[parent.index()].has_subclasses = true;
    }
    let designable = check_links(&classes, &decls)?;
    let has_links = classes
        .iter()
        .any(|c| c.references.iter().any(|r| !r.containment));

    let mut enums = Vec::with_capacity(decls.enums.len());
    for (index, e) in decls.enums.iter().enumerate() {
        let literals: Vec<String> = e.literals.iter().map(|l| l.name.clone()).collect();
        // Enums are short: a quadratic search for a duplicate costs nothing.
        for (position, literal) in literals.iter().enumerate() {
            if literals[..position].contains(literal) {
                let error = ModelError::DuplicateLiteral {
                    enum_name: e.name.clone(),
                    literal: literal.clone(),
                };
                return Err(Located::at(decls.enum_files[index], error));
            }
        }
        enums.push(EnumType {
            name: e.name.clone(),
            literals,
        });
    }
    let mut model = Model {
        classes,
        enums,
        class_by_name,
        constraints: Vec::new(),
        constraints_of: Vec::new(),
        designable,
        has_links,
        defaults: HashMap::new(),
    };
    // Pass 5: the constraints, checked against the compiled model, which resolves their paths.
    compile_constraints(&mut model, &decls)?;
    // Pass 6: the default values, read against the compiled model, which knows the literals of
    // an enum declared after the class that uses it.
    compile_defaults(&mut model, &decls)?;
    Ok(model)
}

/// Reads the default value of every attribute that declares one, in the canonical form of the
/// data files, and checks it against the facets of its data type. An error is located in the
/// file of the class.
fn compile_defaults(model: &mut Model, decls: &Declarations<'_>) -> Result<(), Located> {
    let mut defaults = HashMap::new();
    for (index, def) in decls.classes.iter().enumerate() {
        let class = &model.classes[index];
        for attr in &def.attributes {
            let Some(text) = &attr.default_value else {
                continue;
            };
            // The attribute declared by this class: a name is unique in a layout.
            let id = class
                .attribute(&attr.name)
                .expect("a declared attribute is in the layout of its class");
            let attribute = model.attribute(id);
            let value = parse_storable(model, attribute.attr_type(), text).filter(|value| {
                attribute
                    .facets()
                    .is_none_or(|facets| facet_problems(facets, value).is_empty())
            });
            let Some(value) = value else {
                return Err(Located::at(
                    decls.class_files[index],
                    ModelError::InvalidDefaultValue {
                        class: def.name.clone(),
                        attribute: attr.name.clone(),
                        value: text.as_str().into(),
                        type_name: attr.type_name.as_str().into(),
                    },
                ));
            };
            defaults.insert(attribute.id(), OwnedValue::from(value));
        }
    }
    model.defaults = defaults;
    Ok(())
}

/// Checks the constraints of every class against it, and prepares the list of those that apply
/// to each class, inherited ones first. An error is located in the file of the class.
fn compile_constraints(model: &mut Model, decls: &Declarations<'_>) -> Result<(), Located> {
    let mut constraints: Vec<Constraint> = Vec::new();
    let mut constraints_of: Vec<Vec<usize>> = vec![Vec::new(); decls.classes.len()];
    // Super classes before their subclasses, whose lists start with those of their parent.
    let mut order: Vec<usize> = (0..decls.classes.len()).collect();
    order.sort_by_key(|&index| model.classes[index].depth());
    for index in order {
        let class = &model.classes[index];
        let id = class.id;
        let def = decls.classes[index];
        let fail = |error| Err(Located::at(decls.class_files[index], error));
        let mut applying = match class.super_class() {
            Some(parent) => constraints_of[parent.index()].clone(),
            None => Vec::new(),
        };
        for constraint in &def.constraints {
            let duplicate = applying
                .iter()
                .any(|&other| constraints[other].name == constraint.name);
            if duplicate {
                return fail(ModelError::DuplicateConstraint {
                    class: def.name.clone(),
                    constraint: constraint.name.clone(),
                });
            }
            let mut errors = Vec::new();
            let condition =
                check_condition(model, id, &constraint.condition, "condition", &mut errors);
            let Some(condition) = condition.filter(|_| errors.is_empty()) else {
                let error = errors
                    .into_iter()
                    .next()
                    .expect("an error without a condition");
                return fail(ModelError::Constraint {
                    class: def.name.clone(),
                    constraint: constraint.name.clone(),
                    error: Box::new(error),
                });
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
    model.constraints = constraints;
    model.constraints_of = constraints_of;
    Ok(())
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
            CheckedCondition::Compare { target, .. } | CheckedCondition::IsSet(target) => {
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

impl Context<'_, '_> {
    /// Lays out class `index`: the inherited features, then its own, with their types resolved.
    /// An error is located in the file of the class (the data types are checked in pass 1).
    fn lay_out(&self, index: usize, inherited: Layout) -> Result<Layout, Located> {
        let Layout {
            mut attributes,
            mut references,
        } = inherited;
        let decls = self.decls;
        let def = decls.classes[index];
        let file = decls.class_files[index];
        let fail = |error| Err(Located::at(file, error));
        let id = ClassId(small(index, "classes")?);
        let declared_in = |name: &str, attributes: &[Attribute], references: &[Reference]| {
            let owner = attributes
                .iter()
                .find(|a| a.name == name)
                .map(|a| a.id.owner)
                .or_else(|| {
                    references
                        .iter()
                        .find(|r| r.name == name)
                        .map(|r| r.id.owner)
                })?;
            Some(decls.classes[owner.index()].name.clone())
        };

        for attr in &def.attributes {
            if let Some(declared_in) = declared_in(&attr.name, &attributes, &references) {
                return fail(duplicate(&attr.name, def, declared_in));
            }
            // An attribute holds at most one value, so its lower bound is 0 or 1; an upper bound
            // other than 1 is valid but not supported yet.
            if !matches!(attr.lower_bound, 0 | 1) || !valid_bounds(0, attr.upper_bound) {
                return fail(invalid_bounds(
                    def,
                    &attr.name,
                    attr.lower_bound,
                    attr.upper_bound,
                ));
            }
            if attr.upper_bound != 1 {
                return fail(ModelError::MultiValuedAttribute {
                    class: def.name.clone(),
                    attribute: attr.name.clone(),
                });
            }
            let Some((attr_type, facets)) = self.resolve_type(&attr.type_name) else {
                return fail(ModelError::UnknownType {
                    type_name: attr.type_name.clone(),
                    class: def.name.clone(),
                    feature: attr.name.clone(),
                });
            };
            let position = small(attributes.len(), "attributes")?;
            attributes.push(Attribute {
                name: attr.name.clone(),
                id: AttrId {
                    owner: id,
                    index: position,
                },
                attr_type,
                required: attr.lower_bound == 1,
                unit: attr.unit.clone(),
                identifier: attr.identifier,
                facets,
            });
        }

        for reference in &def.references {
            if let Some(declared_in) = declared_in(&reference.name, &attributes, &references) {
                return fail(duplicate(&reference.name, def, declared_in));
            }
            if !valid_bounds(reference.lower_bound, reference.upper_bound) {
                return fail(invalid_bounds(
                    def,
                    &reference.name,
                    reference.lower_bound,
                    reference.upper_bound,
                ));
            }
            let Some(&target) = self.class_by_name.get(&reference.type_name) else {
                return fail(ModelError::UnknownType {
                    type_name: reference.type_name.clone(),
                    class: def.name.clone(),
                    feature: reference.name.clone(),
                });
            };
            let position = small(references.len(), "references")?;
            references.push(Reference {
                name: reference.name.clone(),
                id: RefId {
                    owner: id,
                    index: position,
                },
                target,
                many: reference.upper_bound != 1,
                // -1 (unbounded) does not convert; the bounds were checked above.
                upper_bound: usize::try_from(reference.upper_bound).ok(),
                // Not negative: the bounds were checked above.
                lower_bound: usize::try_from(reference.lower_bound).unwrap_or(0),
                containment: reference.containment,
                ordered: reference.ordered,
            });
        }
        Ok(Layout {
            attributes,
            references,
        })
    }

    /// Resolves a type name to the way its values are stored, with the facets of its data type.
    /// `None` if the name is unknown.
    fn resolve_type(&self, name: &str) -> Option<ResolvedType> {
        match self.types.get(name)? {
            TypeEntry::Base(base) => Some((*base, None)),
            TypeEntry::Enum(id) => Some((AttrType::Enum(*id), None)),
            TypeEntry::Data(index) => Some(self.data_types[*index].clone()),
        }
    }
}

/// Checks the non-containment references: the target class of each must have an identifier
/// attribute stored as a text. Returns, indexed by class, `true` for the classes that such a
/// reference may designate: its target class and the subclasses of it. An error is located in
/// the file of the class that declares the reference.
fn check_links(classes: &[Class], decls: &Declarations<'_>) -> Result<Vec<bool>, Located> {
    let mut designable = vec![false; classes.len()];
    for class in classes {
        // Only the references declared by the class: an inherited one is checked once, in the
        // class that declares it.
        let declared = class
            .references
            .iter()
            .filter(|r| !r.containment && r.id.owner == class.id);
        for reference in declared {
            let target = &classes[reference.target.index()];
            let fail = |error| Err(Located::at(decls.class_files[class.id.index()], error));
            let Some(identifier) = target.identifier else {
                return fail(ModelError::TargetWithoutIdentifier {
                    class: class.name.clone(),
                    reference: reference.name.clone(),
                    target: target.name.clone(),
                });
            };
            let attribute = &classes[identifier.owner.index()].attributes[identifier.index()];
            // A data type derived from `String` is stored as a `String`.
            if attribute.attr_type != AttrType::String {
                return fail(ModelError::IdentifierNotText {
                    reference: format!("{}.{}", class.name, reference.name),
                    target: target.name.clone(),
                    attribute: attribute.name.clone(),
                });
            }
            // The target and its subclasses: the classes whose chain of ancestors holds it at
            // its depth (see `Model::is_subclass_of`).
            let depth = target.depth();
            for other in classes {
                if other.display.get(depth) == Some(&target.id) {
                    designable[other.id.index()] = true;
                }
            }
        }
    }
    Ok(designable)
}

/// Chain of ancestors of a class, from the root class down to the class itself.
fn display_of(
    index: usize,
    super_of: &[Option<ClassId>],
    classes: &[&ClassDef],
) -> Result<Vec<ClassId>, ModelError> {
    let mut chain = vec![ClassId(small(index, "classes")?)];
    let mut current = super_of[index];
    while let Some(parent) = current {
        if let Some(start) = chain.iter().position(|&c| c == parent) {
            // Walking up reached a class already met: report the cycle, closed on its start.
            let mut names: Vec<String> = chain[start..]
                .iter()
                .map(|c| classes[c.index()].name.clone())
                .collect();
            names.push(classes[parent.index()].name.clone());
            return Err(ModelError::InheritanceCycle { classes: names });
        }
        chain.push(parent);
        current = super_of[parent.index()];
    }
    chain.reverse();
    Ok(chain)
}

fn duplicate(name: &str, class: &ClassDef, declared_in: String) -> ModelError {
    ModelError::DuplicateFeature {
        name: name.to_owned(),
        class: class.name.clone(),
        declared_in,
    }
}

/// `true` if a lower and an upper bound are consistent: the lower bound is positive or zero, the
/// upper bound is -1 (unbounded) or at least 1, and a limited upper bound is not below the lower
/// bound.
fn valid_bounds(lower: i32, upper: i32) -> bool {
    lower >= 0 && (upper == -1 || (upper >= 1 && lower <= upper))
}

fn invalid_bounds(class: &ClassDef, feature: &str, lower: i32, upper: i32) -> ModelError {
    ModelError::InvalidBounds {
        class: class.name.clone(),
        feature: feature.to_owned(),
        lower,
        upper,
    }
}

/// Converts a position to the `u16` of identifiers, or fails if the model is too large.
fn small(index: usize, what: &'static str) -> Result<u16, ModelError> {
    u16::try_from(index).map_err(|_| ModelError::TooLarge { what })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::validation::Feature;

    fn example(path: &str) -> ModelFile {
        let full = format!("{}/../../examples/{path}", env!("CARGO_MANIFEST_DIR"));
        let text = std::fs::read_to_string(&full).unwrap_or_else(|e| panic!("{full}: {e}"));
        ModelFile::parse(&text).expect("parse")
    }

    /// Builds a model file from the JSON text of its single package.
    fn package(json: &str) -> ModelFile {
        ModelFile::parse(&format!(
            r#"{{ "formatVersion": "0.6", "packages": [ {json} ] }}"#
        ))
        .expect("parse")
    }

    fn compile_one(json: &str) -> Result<Model, ModelError> {
        Model::compile(&[package(json)])
    }

    fn names(class: &Class) -> Vec<&str> {
        class.attributes().iter().map(Attribute::name).collect()
    }

    /// Scenario "Modèle de l'annuaire".
    #[test]
    fn directory_model() {
        let model = Model::compile(&[example("annuaire/annuaire.model.json")]).expect("compile");
        let class = |name| model.class(model.class_id(name).expect(name));
        let (root, directory, person) = (class("Racine"), class("Annuaire"), class("Personne"));

        let annuaire = model.reference(root.reference("annuaire").expect("annuaire"));
        assert!(!annuaire.is_many());
        assert_eq!(annuaire.target(), directory.id());
        let persons = model.reference(directory.reference("personnes").expect("personnes"));
        assert!(persons.is_many());
        assert_eq!(persons.target(), person.id());

        assert_eq!(
            names(person),
            [
                "nom",
                "prenom",
                "date_naissance",
                "nombre_enfants",
                "taille",
                "contact_autorise",
                "situation",
                "inscription",
                "notes"
            ]
        );
        let types: Vec<String> = person
            .attributes()
            .iter()
            .map(|a| model.type_name(a.attr_type()).to_owned())
            .collect();
        assert_eq!(
            types,
            [
                "String",
                "String",
                "Date",
                "Int",
                "Float",
                "Boolean",
                "SituationFamiliale",
                "DateTime",
                // `TexteLong` is derived from String, and stored as one.
                "String"
            ]
        );
        let AttrType::Enum(situation) = person.attributes()[6].attr_type() else {
            panic!("situation is not an enum");
        };
        assert_eq!(
            model.enum_type(situation).literals(),
            ["CELIBATAIRE", "MARIE", "PACSE", "DIVORCE", "VEUF"]
        );
        // The data type `TexteLong` is the one declared for `notes`.
        let file = example("annuaire/annuaire.model.json");
        let notes = &file.packages[0].classes[2].attributes[8];
        assert_eq!(
            (notes.name.as_str(), notes.type_name.as_str()),
            ("notes", "TexteLong")
        );
        assert_eq!(file.packages[0].data_types[0].base_type, "String");
    }

    /// Scenario "Valeur par défaut égale à la version lue": a model created in the editor gets
    /// the version of the format Ortelia reads. Fails at the next change of format until the
    /// metamodel follows.
    #[test]
    fn metamodel_default_format_version() {
        let model = Model::compile(&[example("model-editor/metamodel.model.json")])
            .expect("compile the metamodel");
        let class = model.class(model.class_id("Model").expect("Model"));
        let attr = class.attribute("formatVersion").expect("formatVersion");
        assert_eq!(
            model.default_value(attr),
            Some(&OwnedValue::Str(
                super::super::MODEL_FORMAT_VERSION.to_owned()
            ))
        );
    }

    /// Scenario "Compilation du métamodèle".
    #[test]
    fn metamodel_compiles() {
        let model = Model::compile(&[example("model-editor/metamodel.model.json")])
            .expect("compile the metamodel");
        let classes: Vec<&str> = model.classes().iter().map(Class::name).collect();
        assert_eq!(
            classes,
            [
                "Model",
                "Package",
                "Class",
                "Feature",
                "Attribute",
                "Reference",
                "Type",
                "DataType",
                "Enum",
                "EnumLiteral",
                "BaseType",
                "Constraint",
                "Condition",
                "Compare",
                "IsSet",
                "CompareAttributes",
                "InstanceOf",
                "Unique",
                "Among",
                "Cycle",
                "And",
                "Or",
                "Not"
            ]
        );
        let abstract_classes: Vec<&str> = model
            .classes()
            .iter()
            .filter(|class| class.is_abstract())
            .map(Class::name)
            .collect();
        assert_eq!(abstract_classes, ["Feature", "Type", "Condition"]);
        let id = |name: &str| model.class_id(name).expect(name);
        assert_eq!(model.class(id("BaseType")).super_class(), Some(id("Type")));
    }

    /// Scenarios "Propriétés de `bornes`", "Chemin à travers une référence" and "Propriété
    /// héritée": the features of the constraints of the metamodel, by name.
    #[test]
    fn features_of_the_metamodel_constraints() {
        let model = Model::compile(&[example("model-editor/metamodel.model.json")])
            .expect("compile the metamodel");
        let features_of = |class_name: &str, constraint: &str| -> Vec<String> {
            let class = model.class(model.class_id(class_name).expect(class_name));
            let constraint = model
                .constraints_of(class.id())
                .find(|c| c.name() == constraint)
                .expect(constraint);
            constraint
                .features()
                .iter()
                .map(|feature| match *feature {
                    Feature::Attribute(attr) => model.attribute(attr).name().to_owned(),
                    Feature::Reference(reference) => model.reference(reference).name().to_owned(),
                })
                .collect()
        };
        assert_eq!(
            features_of("Feature", "bornes"),
            ["lowerBound", "upperBound"]
        );
        assert_eq!(
            features_of("DataType", "facetteMotif"),
            ["pattern", "baseType"]
        );
        assert_eq!(
            features_of("Attribute", "identifiantObligatoire"),
            ["lowerBound", "identifier"]
        );
        assert_eq!(features_of("Class", "cycleHeritage"), ["superClass"]);
        assert_eq!(features_of("Package", "packageUnique"), ["name"]);
    }

    /// Scenario "Contrainte et conditions".
    #[test]
    fn constraint_and_conditions() {
        let model = Model::compile(&[example("model-editor/metamodel.model.json")])
            .expect("compile the metamodel");
        let id = |name: &str| model.class_id(name).expect(name);
        let constraint = model.class(id("Constraint"));
        let attributes: Vec<&str> = constraint
            .attributes()
            .iter()
            .map(Attribute::name)
            .collect();
        assert_eq!(attributes, ["name", "severity", "message"]);
        assert!(
            model
                .attribute(constraint.attribute("name").expect("name"))
                .is_required()
        );
        assert_eq!(
            model
                .attribute(constraint.attribute("severity").expect("severity"))
                .attr_type(),
            AttrType::Enum(model.enum_id("Severity").expect("Severity"))
        );
        let condition = model.reference(constraint.reference("condition").expect("condition"));
        assert!(condition.is_containment() && !condition.is_many() && condition.is_required());
        assert_eq!(condition.target(), id("Condition"));
        assert!(model.class(id("Condition")).is_abstract());
        for kind in [
            "Compare",
            "IsSet",
            "CompareAttributes",
            "InstanceOf",
            "Unique",
            "Cycle",
            "And",
            "Or",
            "Not",
        ] {
            assert!(model.is_subclass_of(id(kind), id("Condition")), "{kind}");
        }
        let instance_of = model.class(id("InstanceOf"));
        let class = model.reference(instance_of.reference("class").expect("class"));
        assert!(!class.is_containment() && class.is_required());
        assert_eq!(class.target(), id("Class"));
        let unique = model.class(id("Unique"));
        let among = model.reference(unique.reference("among").expect("among"));
        assert!(among.is_containment() && among.is_many());
        assert_eq!(among.target(), id("Among"));
        let reference = model
            .class(id("Among"))
            .attribute("reference")
            .expect("reference");
        assert!(model.attribute(reference).is_required());
        let op = model.class(id("Compare")).attribute("op").expect("op");
        assert_eq!(
            model.attribute(op).attr_type(),
            AttrType::Enum(model.enum_id("CompareOp").expect("CompareOp"))
        );
    }

    /// Scenario "Littéraux contenus par leur énuméré".
    #[test]
    fn literals_are_contained_by_their_enum() {
        let file = example("model-editor/metamodel.model.json");
        let model = Model::compile(std::slice::from_ref(&file)).expect("compile");
        let id = |name: &str| model.class_id(name).expect(name);
        let enum_class = model.class(id("Enum"));
        assert_eq!(enum_class.super_class(), Some(id("Type")));
        assert!(!model.is_subclass_of(id("Enum"), id("DataType")));
        let literals = model.reference(enum_class.reference("literals").expect("literals"));
        assert!(literals.is_many());
        assert_eq!(literals.target(), id("EnumLiteral"));
        // `name` is required, and declared as an `Identifier` (a data type stored as a String).
        let literal = model.class(id("EnumLiteral"));
        let name = model.attribute(literal.attribute("name").expect("name"));
        assert!(name.is_required());
        assert_eq!(name.attr_type(), AttrType::String);
        let declared = file.packages[0]
            .classes
            .iter()
            .find(|class| class.name == "EnumLiteral")
            .expect("EnumLiteral");
        assert_eq!(declared.attributes[0].type_name, "Identifier");
    }

    /// Scenario "Références par nom".
    #[test]
    fn references_by_name() {
        let model =
            Model::compile(&[example("model-editor/metamodel.model.json")]).expect("compile");
        let id = |name: &str| model.class_id(name).expect(name);
        let reference = |class: &str, name: &str| {
            let class = model.class(id(class));
            model.reference(class.reference(name).expect(name))
        };
        for (class, name, target, required) in [
            ("Class", "superClass", "Class", false),
            ("Attribute", "type", "Type", true),
            ("Reference", "type", "Class", true),
            ("DataType", "baseType", "BaseType", true),
        ] {
            let r = reference(class, name);
            assert!(!r.is_containment() && !r.is_many(), "{class}.{name}");
            assert_eq!(
                (r.target(), r.is_required()),
                (id(target), required),
                "{class}.{name}"
            );
        }
        let containment = model.class(id("Reference")).attribute("containment");
        assert!(containment.is_some_and(|a| model.attribute(a).attr_type() == AttrType::Boolean));
        assert!(model.class(id("Attribute")).attribute("refersTo").is_none());
        // Scenario "Ordre dans le métamodèle".
        let ordered = model
            .class(id("Reference"))
            .attribute("ordered")
            .expect("ordered");
        assert_eq!(model.attribute(ordered).attr_type(), AttrType::Boolean);
        assert_eq!(model.default_value(ordered), Some(&OwnedValue::Bool(true)));
    }

    /// Scenario "Classes de l'éditeur", and the base types of the editor: `base-types.json`
    /// names the base types that the compilation knows, in the same order. `BaseType` comes
    /// from the metamodel, not from `editor.model.json`.
    #[test]
    fn classes_of_the_editor() {
        let model = Model::compile(&[
            example("model-editor/metamodel.model.json"),
            example("model-editor/editor.model.json"),
        ])
        .expect("compile");
        let id = |name: &str| model.class_id(name).expect(name);
        let reference = |class: &str, name: &str| {
            let class = model.class(id(class));
            model.reference(class.reference(name).expect(name))
        };
        for (class, name, target, many) in [
            ("Workspace", "model", "Model", false),
            ("Workspace", "baseTypes", "BaseTypes", false),
            ("BaseTypes", "types", "BaseType", true),
        ] {
            let r = reference(class, name);
            assert!(r.is_containment(), "{class}.{name}");
            assert_eq!(
                (r.target(), r.is_many()),
                (id(target), many),
                "{class}.{name}"
            );
        }
        assert_eq!(model.class(id("BaseType")).super_class(), Some(id("Type")));
        let editor = example("model-editor/editor.model.json");
        assert!(
            editor.packages[0]
                .classes
                .iter()
                .all(|class| class.name != "BaseType"),
            "BaseType declared by editor.model.json"
        );

        let path = format!(
            "{}/../../examples/model-editor/base-types.json",
            env!("CARGO_MANIFEST_DIR")
        );
        let text = std::fs::read_to_string(&path).expect("base-types.json");
        let types: Vec<serde_json::Value> = serde_json::from_str(&text).expect("JSON");
        let names: Vec<&str> = types
            .iter()
            .map(|t| t["name"].as_str().expect("name"))
            .collect();
        let known: Vec<&str> = BASE_TYPES.iter().map(|(name, _)| *name).collect();
        assert_eq!(names, known);
    }

    /// Scenario "Modèle réparti sur deux fichiers".
    #[test]
    fn model_split_over_two_files() {
        let first = package(
            r#"{ "name": "a", "classes": [ { "name": "Base",
                "attributes": [ { "name": "code", "type": "String" } ] } ] }"#,
        );
        let second = package(
            r#"{ "name": "b", "classes": [ { "name": "Derived", "superClass": "Base",
                "attributes": [ { "name": "size", "type": "Int" } ] } ] }"#,
        );
        let model = Model::compile(&[first, second]).expect("compile");
        let derived = model.class(model.class_id("Derived").expect("Derived"));
        assert_eq!(names(derived), ["code", "size"]);
    }

    /// Scenario "Attribut d'un type de base".
    #[test]
    fn attribute_of_a_base_type() {
        let model = compile_one(
            r#"{ "name": "p", "classes": [ { "name": "Station",
                "attributes": [ { "name": "altitude", "type": "Int" } ] } ] }"#,
        )
        .expect("compile");
        let station = model.class(model.class_id("Station").expect("Station"));
        let altitude = station.attribute("altitude").expect("altitude");
        assert_eq!(model.attribute(altitude).attr_type(), AttrType::Int);
    }

    /// Scenario "Type inconnu".
    #[test]
    fn unknown_type() {
        let error = compile_one(
            r#"{ "name": "p", "classes": [ { "name": "Station",
                "attributes": [ { "name": "altitude", "type": "Entier" } ] } ] }"#,
        )
        .expect_err("unknown type");
        assert_eq!(
            error,
            ModelError::UnknownType {
                type_name: "Entier".into(),
                class: "Station".into(),
                feature: "altitude".into()
            }
        );
        let message = error.to_string();
        assert!(
            message.contains("Entier") && message.contains("altitude"),
            "{message}"
        );
    }

    /// Scenario "Littéraux d'un énuméré".
    #[test]
    fn enum_literals() {
        let model = compile_one(
            r#"{ "name": "p", "enums": [ { "name": "Qualite", "literals": [
                { "name": "BONNE" }, { "name": "DOUTEUSE" }, { "name": "FAUSSE" } ] } ],
                "classes": [ { "name": "Releve", "attributes": [ { "name": "qualite", "type": "Qualite" } ] } ] }"#,
        )
        .expect("compile");
        let releve = model.class(model.class_id("Releve").expect("Releve"));
        let AttrType::Enum(id) = releve.attributes()[0].attr_type() else {
            panic!("not an enum");
        };
        assert_eq!(
            model.enum_type(id).literals(),
            ["BONNE", "DOUTEUSE", "FAUSSE"]
        );
        assert_eq!(model.enum_type(id).literal("FAUSSE"), Some(2));
    }

    /// Scenario "Type dérivé d'un type de base".
    #[test]
    fn derived_type_is_stored_as_its_base_type() {
        let model = compile_one(
            r#"{ "name": "p",
                "dataTypes": [ { "name": "Identifier", "baseType": "String" },
                               { "name": "Note", "baseType": "Int" } ],
                "classes": [ { "name": "A", "attributes": [
                    { "name": "id", "type": "Identifier" }, { "name": "note", "type": "Note" } ] } ] }"#,
        )
        .expect("compile");
        let a = model.class(model.class_id("A").expect("A"));
        assert_eq!(a.attributes()[0].attr_type(), AttrType::String);
        assert_eq!(a.attributes()[1].attr_type(), AttrType::Int);
    }

    /// The error of a data type whose base type `base_type` is not a base type, declared in
    /// `package` (which declares `CodeCourt`).
    fn base_type_error(package: &str, base_type: &str) -> ModelError {
        let error = compile_one(package).expect_err("not a base type");
        assert_eq!(
            error,
            ModelError::DataTypeBase {
                name: "CodeCourt".into(),
                base_type: base_type.into()
            }
        );
        let message = error.to_string();
        assert!(
            message.contains("CodeCourt") && message.contains(base_type),
            "{message}"
        );
        error
    }

    /// Scenario "Type dérivé d'un type de données".
    #[test]
    fn derived_from_a_data_type() {
        base_type_error(
            r#"{ "name": "p", "dataTypes": [
                { "name": "Code", "baseType": "String" },
                { "name": "CodeCourt", "baseType": "Code" } ] }"#,
            "Code",
        );
    }

    /// Scenario "Type dérivé d'un énuméré".
    #[test]
    fn derived_from_an_enum() {
        base_type_error(
            r#"{ "name": "p",
                "enums": [ { "name": "Qualite", "literals": [ { "name": "BONNE" } ] } ],
                "dataTypes": [ { "name": "CodeCourt", "baseType": "Qualite" } ] }"#,
            "Qualite",
        );
    }

    /// Scenario "Type de base inconnu d'un type inutilisé".
    #[test]
    fn unknown_base_type_of_an_unused_type() {
        base_type_error(
            r#"{ "name": "p", "dataTypes": [ { "name": "CodeCourt", "baseType": "Texte" } ] }"#,
            "Texte",
        );
    }

    /// Scenario "Facette du type Identifier".
    #[test]
    fn identifier_facet() {
        let model =
            Model::compile(&[example("model-editor/metamodel.model.json")]).expect("compile");
        let class = model.class(model.class_id("Class").expect("Class"));
        let name = model.attribute(class.attribute("name").expect("name"));
        assert_eq!(name.attr_type(), AttrType::String);
        let facets = name.facets().expect("facets");
        let pattern = facets.pattern().map(regex::Regex::as_str);
        assert_eq!(pattern, Some("^[A-Za-z_][A-Za-z0-9_]*$"));
        // The attributes of a same data type share its facets.
        let package = model.class(model.class_id("Package").expect("Package"));
        let package_name = model.attribute(package.attribute("name").expect("name"));
        assert!(std::ptr::eq(
            name.facets().expect("class"),
            package_name.facets().expect("package")
        ));
    }

    /// Scenario "Facettes d'un type de donnée".
    #[test]
    fn facets_of_a_data_type() {
        let model = compile_one(
            r#"{ "name": "p",
                "dataTypes": [
                    { "name": "Code", "baseType": "String", "minLength": 2, "maxLength": 4,
                      "pattern": "^[A-Z]" },
                    { "name": "Note", "baseType": "Int", "min": 0, "max": 20 } ],
                "classes": [ { "name": "A", "attributes": [
                    { "name": "code", "type": "Code" }, { "name": "note", "type": "Note" } ] } ] }"#,
        )
        .expect("compile");
        let a = model.class(model.class_id("A").expect("A"));
        let code = a.attributes()[0].facets().expect("code");
        assert_eq!((code.min_length(), code.max_length()), (Some(2), Some(4)));
        assert_eq!(code.pattern().map(regex::Regex::as_str), Some("^[A-Z]"));
        let note = a.attributes()[1].facets().expect("note");
        assert_eq!((note.min(), note.max()), (Some(0.0), Some(20.0)));
        assert_eq!(a.attributes()[1].attr_type(), AttrType::Int);
    }

    /// Scenario "Facettes d'un type dérivé d'un type dérivé": refused, nothing is merged.
    #[test]
    fn facets_of_a_derived_derived_type() {
        base_type_error(
            r#"{ "name": "p", "dataTypes": [
                { "name": "Code", "baseType": "String", "minLength": 2 },
                { "name": "CodeCourt", "baseType": "Code", "maxLength": 3 } ],
                "classes": [ { "name": "A", "attributes": [
                    { "name": "court", "type": "CodeCourt" } ] } ] }"#,
            "Code",
        );
    }

    /// Scenario "Attribut d'un type de base", for the facets; a data type without facet gives
    /// none either.
    #[test]
    fn base_type_has_no_facet() {
        let model = Model::compile(&[example("annuaire/annuaire.model.json")]).expect("compile");
        let person = model.class(model.class_id("Personne").expect("Personne"));
        for attribute in person.attributes() {
            assert!(attribute.facets().is_none(), "{}", attribute.name());
        }
    }

    /// Scenario "Motif invalide".
    #[test]
    fn invalid_pattern() {
        let error = compile_one(
            r#"{ "name": "p", "dataTypes": [ { "name": "Code", "baseType": "String", "pattern": "[A-Z" } ] }"#,
        )
        .expect_err("invalid pattern");
        assert_eq!(
            error,
            ModelError::InvalidPattern {
                data_type: "Code".into(),
                pattern: "[A-Z".into()
            }
        );
        assert!(error.to_string().contains("Code"), "{error}");
    }

    const EQUIPMENTS: &str = r#"{ "name": "p", "classes": [
        { "name": "Equipement", "abstract": true, "attributes": [
            { "name": "numero_serie", "type": "String" }, { "name": "modele", "type": "String" } ] },
        { "name": "Thermometre", "superClass": "Capteur", "attributes": [
            { "name": "plage_min", "type": "Float" } ] },
        { "name": "Capteur", "superClass": "Equipement", "abstract": true,
          "attributes": [ { "name": "frequence_s", "type": "Int" } ],
          "references": [ { "name": "mesures", "type": "Mesure", "upperBound": -1 } ] },
        { "name": "Camera", "superClass": "Equipement", "attributes": [
            { "name": "resolution", "type": "String" } ] },
        { "name": "Mesure", "attributes": [ { "name": "instant", "type": "DateTime" } ] },
        { "name": "Releve", "superClass": "Mesure" } ] }"#;

    /// Scenario "Héritage sur trois niveaux" (the subclass is declared before its super class).
    #[test]
    fn inheritance_over_three_levels() {
        let model = compile_one(EQUIPMENTS).expect("compile");
        let thermometer = model.class(model.class_id("Thermometre").expect("Thermometre"));
        assert_eq!(
            names(thermometer),
            ["numero_serie", "modele", "frequence_s", "plage_min"]
        );
        let mesures = thermometer.reference("mesures").expect("mesures");
        assert_eq!(mesures.owner(), model.class_id("Capteur").expect("Capteur"));
        let ancestors: Vec<&str> = thermometer
            .ancestors()
            .map(|c| model.class(c).name())
            .collect();
        assert_eq!(ancestors, ["Capteur", "Equipement"]);
    }

    #[test]
    fn subclass_test_and_subclass_presence() {
        let model = compile_one(EQUIPMENTS).expect("compile");
        let id = |name| model.class_id(name).expect(name);
        assert!(model.is_subclass_of(id("Thermometre"), id("Equipement")));
        assert!(model.is_subclass_of(id("Thermometre"), id("Thermometre")));
        assert!(!model.is_subclass_of(id("Camera"), id("Capteur")));
        assert!(!model.is_subclass_of(id("Equipement"), id("Capteur")));
        assert!(!model.is_subclass_of(id("Releve"), id("Equipement")));
        assert!(model.class(id("Equipement")).has_subclasses());
        assert!(!model.class(id("Camera")).has_subclasses());
    }

    /// Scenario "Super-classe introuvable".
    #[test]
    fn unknown_super_class() {
        let error = compile_one(
            r#"{ "name": "p", "classes": [ { "name": "Camera", "superClass": "Equipment" } ] }"#,
        )
        .expect_err("unknown super class");
        assert!(error.to_string().contains("Equipment"), "{error}");
    }

    /// Scenario "Cycle d'héritage".
    #[test]
    fn inheritance_cycle() {
        let error = compile_one(
            r#"{ "name": "p", "classes": [ { "name": "A", "superClass": "B" },
                                            { "name": "B", "superClass": "A" } ] }"#,
        )
        .expect_err("cycle");
        assert_eq!(
            error,
            ModelError::InheritanceCycle {
                classes: vec!["A".into(), "B".into(), "A".into()]
            }
        );
        assert_eq!(error.to_string(), "inheritance cycle: A -> B -> A");
    }

    /// Scenario "Attribut hérité dans deux sous-classes".
    #[test]
    fn inherited_attribute_has_the_same_id_in_two_subclasses() {
        let model = compile_one(EQUIPMENTS).expect("compile");
        let id = |name| model.class(model.class_id(name).expect(name));
        assert_eq!(
            id("Thermometre").attribute("numero_serie"),
            id("Camera").attribute("numero_serie")
        );
    }

    /// Scenarios "Attribut hérité trouvé depuis la sous-classe" and "Nom inconnu".
    #[test]
    fn name_lookup() {
        let model = compile_one(EQUIPMENTS).expect("compile");
        let releve = model.class(model.class_id("Releve").expect("Releve"));
        let mesure = model.class(model.class_id("Mesure").expect("Mesure"));
        assert_eq!(releve.attribute("instant"), mesure.attribute("instant"));
        assert!(releve.attribute("instant").is_some());
        assert_eq!(releve.attribute("temperature"), None);
        assert_eq!(model.class_id("Temperature"), None);
    }

    /// Scenario "Classe en double".
    #[test]
    fn duplicate_class() {
        let first = package(r#"{ "name": "a", "classes": [ { "name": "Point" } ] }"#);
        let second = package(r#"{ "name": "b", "classes": [ { "name": "Point" } ] }"#);
        let error = Model::compile(&[first, second]).expect_err("duplicate");
        assert_eq!(
            error,
            ModelError::DuplicateClass {
                name: "Point".into()
            }
        );
        assert!(error.to_string().contains("Point"));
    }

    /// Scenario "Attribut qui redéclare un attribut hérité".
    #[test]
    fn redeclared_inherited_attribute() {
        let json = EQUIPMENTS.replace(
            r#"{ "name": "plage_min", "type": "Float" }"#,
            r#"{ "name": "plage_min", "type": "Float" }, { "name": "modele", "type": "String" }"#,
        );
        let error = compile_one(&json).expect_err("redeclared");
        assert_eq!(
            error,
            ModelError::DuplicateFeature {
                name: "modele".into(),
                class: "Thermometre".into(),
                declared_in: "Equipement".into()
            }
        );
        let message = error.to_string();
        assert!(message.contains("modele") && message.contains("Thermometre"));
        assert!(message.contains("Equipement"));
    }

    #[test]
    fn reference_with_the_name_of_an_attribute() {
        let error = compile_one(
            r#"{ "name": "p", "classes": [ { "name": "A",
                "attributes": [ { "name": "x", "type": "Int" } ],
                "references": [ { "name": "x", "type": "A" } ] } ] }"#,
        )
        .expect_err("duplicate");
        assert!(
            matches!(error, ModelError::DuplicateFeature { .. }),
            "{error}"
        );
    }

    /// Scenario "Attribut multivalué".
    #[test]
    fn multi_valued_attribute() {
        let error = compile_one(
            r#"{ "name": "p", "classes": [ { "name": "Station", "attributes": [
                { "name": "mots_cles", "type": "String", "upperBound": -1 } ] } ] }"#,
        )
        .expect_err("multi-valued");
        let message = error.to_string();
        assert!(
            message.contains("mots_cles") && message.contains("not supported"),
            "{message}"
        );
    }

    /// The test model of the weather network (task 1.4).
    #[test]
    fn weather_network_model() {
        let model = Model::compile(&[example("reseau-meteo/reseau.model.json")]).expect("compile");
        let class = |name| model.class(model.class_id(name).expect(name));
        let ancestors: Vec<&str> = class("Thermometre")
            .ancestors()
            .map(|c| model.class(c).name())
            .collect();
        assert_eq!(ancestors, ["Capteur", "Equipement"]);
        assert_eq!(
            class("Thermometre").attribute("numero_serie"),
            class("Camera").attribute("numero_serie")
        );
        // `Code` is a data type derived from String.
        assert_eq!(
            class("Station").attributes()[0].attr_type(),
            AttrType::String
        );
        // `annotations` is declared in `Mesure`, so `Lacune` has it too.
        assert!(class("Lacune").reference("annotations").is_some());
        let emprise = model.reference(class("ZoneAlerte").reference("emprise").expect("emprise"));
        assert!(!emprise.is_many());
        assert!(model.class(emprise.target()).is_abstract());
    }

    /// Scenario "Attribut obligatoire", and required attributes inherited by a subclass.
    #[test]
    fn required_attributes() {
        let model = compile_one(
            r#"{ "name": "p", "classes": [
                { "name": "Personne", "attributes": [
                    { "name": "nom", "type": "String", "lowerBound": 1 },
                    { "name": "prenom", "type": "String" } ] },
                { "name": "Salarie", "superClass": "Personne", "attributes": [
                    { "name": "matricule", "type": "String", "lowerBound": 1 },
                    { "name": "poste", "type": "String", "lowerBound": 0 } ] } ] }"#,
        )
        .expect("compile");
        let person = model.class(model.class_id("Personne").expect("Personne"));
        let nom = person.attribute("nom").expect("nom");
        assert!(model.attribute(nom).is_required());
        assert!(
            !model
                .attribute(person.attribute("prenom").expect("prenom"))
                .is_required()
        );
        assert_eq!(person.required_attributes(), [nom]);
        let employee = model.class(model.class_id("Salarie").expect("Salarie"));
        let matricule = employee.attribute("matricule").expect("matricule");
        assert_eq!(employee.required_attributes(), [nom, matricule]);
    }

    /// Compiles a class `A` with one reference `r` of the given bounds.
    fn reference_bounds(lower: i32, upper: i32) -> Result<Model, ModelError> {
        compile_one(&format!(
            r#"{{ "name": "p", "classes": [ {{ "name": "A", "references": [
                {{ "name": "r", "type": "A", "lowerBound": {lower}, "upperBound": {upper} }} ] }} ] }}"#
        ))
    }

    fn assert_invalid_bounds(
        result: Result<Model, ModelError>,
        feature: &str,
        lower: i32,
        upper: i32,
    ) {
        let error = result.expect_err("invalid bounds");
        assert_eq!(
            error,
            ModelError::InvalidBounds {
                class: "A".into(),
                feature: feature.into(),
                lower,
                upper
            }
        );
        let message = error.to_string();
        assert!(
            message.contains(&format!("A.{feature}"))
                && message.contains(&format!("lowerBound {lower}"))
                && message.contains(&format!("upperBound {upper}")),
            "{message}"
        );
    }

    /// Scenarios "Borne inférieure négative", "Bornes inversées" and "Borne supérieure nulle".
    #[test]
    fn invalid_reference_bounds() {
        assert_invalid_bounds(reference_bounds(-1, 1), "r", -1, 1);
        assert_invalid_bounds(reference_bounds(3, 2), "r", 3, 2);
        assert_invalid_bounds(reference_bounds(0, 0), "r", 0, 0);
        assert_invalid_bounds(reference_bounds(0, -2), "r", 0, -2);
        for (lower, upper) in [(0, 1), (1, 1), (0, -1), (2, -1), (2, 5)] {
            assert!(reference_bounds(lower, upper).is_ok(), "{lower}..{upper}");
        }
    }

    /// Scenario "Attribut de borne inférieure 2", and a negative lower bound.
    #[test]
    fn invalid_attribute_bounds() {
        for lower in [2, -1] {
            let result = compile_one(&format!(
                r#"{{ "name": "p", "classes": [ {{ "name": "A", "attributes": [
                    {{ "name": "x", "type": "Int", "lowerBound": {lower} }} ] }} ] }}"#
            ));
            assert_invalid_bounds(result, "x", lower, 1);
        }
    }

    /// Scenario "Littéral en double".
    #[test]
    fn duplicate_literal() {
        let error = compile_one(
            r#"{ "name": "p", "enums": [ { "name": "Qualite", "literals": [
                { "name": "BONNE" }, { "name": "DOUTEUSE" }, { "name": "BONNE" } ] } ] }"#,
        )
        .expect_err("duplicate literal");
        assert_eq!(
            error,
            ModelError::DuplicateLiteral {
                enum_name: "Qualite".into(),
                literal: "BONNE".into()
            }
        );
        let message = error.to_string();
        assert!(
            message.contains("Qualite") && message.contains("BONNE"),
            "{message}"
        );
    }

    #[test]
    fn unknown_reference_type() {
        let error = compile_one(
            r#"{ "name": "p", "classes": [ { "name": "A",
                "references": [ { "name": "items", "type": "Item", "upperBound": -1 } ] } ] }"#,
        )
        .expect_err("unknown type");
        assert!(error.to_string().contains("Item"));
    }

    // --- Non-containment references ---

    /// A small model with a non-containment reference `type` of `Attribute` to the abstract
    /// class `Type`, identified by `name`, an `Identifier` derived from `String`.
    const LINKS: &str = r#"{ "name": "p",
        "classes": [
            { "name": "Attribute", "references": [
                { "name": "type", "type": "Type", "lowerBound": 1, "containment": false } ] },
            { "name": "Type", "abstract": true, "attributes": [
                { "name": "name", "type": "Identifier", "lowerBound": 1, "identifier": true } ] },
            { "name": "DataType", "superClass": "Type" },
            { "name": "Other", "attributes": [ { "name": "name", "type": "String" } ] } ],
        "dataTypes": [ { "name": "Identifier", "baseType": "String" } ] }"#;

    /// Scenario "Référence non contenante".
    #[test]
    fn non_containment_reference() {
        let model = compile_one(LINKS).expect("compile");
        let class = |name| model.class(model.class_id(name).expect(name));
        let reference = model.reference(class("Attribute").reference("type").expect("type"));
        assert!(!reference.is_containment());
        assert_eq!(reference.target(), class("Type").id());
        assert!(model.has_links());
        let name = class("Type").identifier().expect("identifier");
        assert_eq!(model.attribute(name).name(), "name");
        assert!(model.attribute(name).is_identifier());
        // The identifier is inherited.
        assert_eq!(class("DataType").identifier(), Some(name));
        // The target and its subclass may be designated, the others not.
        assert!(model.is_designable(class("Type").id()));
        assert!(model.is_designable(class("DataType").id()));
        assert!(!model.is_designable(class("Attribute").id()));
        assert!(!model.is_designable(class("Other").id()));
    }

    /// Scenario "Contenance par défaut".
    #[test]
    fn references_contain_by_default() {
        let model = Model::compile(&[example("annuaire/annuaire.model.json")]).expect("compile");
        for (class, reference) in [("Racine", "annuaire"), ("Annuaire", "personnes")] {
            let class = model.class(model.class_id(class).expect(class));
            let reference = model.reference(class.reference(reference).expect("reference"));
            assert!(reference.is_containment());
        }
        assert!(!model.has_links());
    }

    /// Scenario "Ordre par défaut".
    #[test]
    fn references_ordered_by_default() {
        let model = Model::compile(&[example("annuaire/annuaire.model.json")]).expect("compile");
        let directory = model.class(model.class_id("Annuaire").expect("Annuaire"));
        let persons = model.reference(directory.reference("personnes").expect("personnes"));
        assert!(persons.is_ordered());
    }

    /// Scenario "Liste non ordonnée": the compiled model says so.
    #[test]
    fn unordered_list() {
        let model = compile_one(
            r#"{ "name": "p", "classes": [
                { "name": "Texte", "references": [
                    { "name": "mots", "type": "Mot", "upperBound": -1, "ordered": false } ] },
                { "name": "Mot", "attributes": [ { "name": "valeur", "type": "String" } ] } ] }"#,
        )
        .expect("compile");
        let text = model.class(model.class_id("Texte").expect("Texte"));
        let words = model.reference(text.reference("mots").expect("mots"));
        assert!(!words.is_ordered());
    }

    /// Scenario "Cible sans identifiant".
    #[test]
    fn target_without_identifier() {
        let error = compile_one(
            r#"{ "name": "p", "classes": [
                { "name": "Station", "references": [
                    { "name": "mesure", "type": "Mesure", "containment": false } ] },
                { "name": "Mesure" } ] }"#,
        )
        .expect_err("no identifier");
        assert_eq!(
            error,
            ModelError::TargetWithoutIdentifier {
                class: "Station".into(),
                reference: "mesure".into(),
                target: "Mesure".into()
            }
        );
    }

    /// Scenario "Identifiant qui n'est pas un texte".
    #[test]
    fn identifier_that_is_not_a_text() {
        let error = compile_one(
            r#"{ "name": "p", "classes": [
                { "name": "Station", "references": [
                    { "name": "capteur", "type": "Capteur", "containment": false } ] },
                { "name": "Capteur", "attributes": [
                    { "name": "numero", "type": "Int", "identifier": true } ] } ] }"#,
        )
        .expect_err("not a text");
        assert_eq!(
            error,
            ModelError::IdentifierNotText {
                reference: "Station.capteur".into(),
                target: "Capteur".into(),
                attribute: "numero".into()
            }
        );
        let message = error.to_string();
        assert!(
            message.contains("numero") && message.contains("Capteur"),
            "{message}"
        );
    }

    /// A class has at most one identifier attribute, inherited ones included.
    #[test]
    fn two_identifiers() {
        let error = compile_one(
            r#"{ "name": "p", "classes": [
                { "name": "A", "attributes": [
                    { "name": "code", "type": "String", "identifier": true } ] },
                { "name": "B", "superClass": "A", "attributes": [
                    { "name": "nom", "type": "String", "identifier": true } ] } ] }"#,
        )
        .expect_err("two identifiers");
        assert_eq!(
            error,
            ModelError::DuplicateIdentifier {
                class: "B".into(),
                first: "code".into(),
                second: "nom".into()
            }
        );
    }

    /// A package with the abstract class `Feature` (bounds), declaring `constraints`, and its
    /// subclass `Attribute`, declaring `own`.
    fn bounded(constraints: &str, own: &str) -> String {
        format!(
            r#"{{ "name": "p", "classes": [
                {{ "name": "Feature", "abstract": true, "attributes": [
                    {{ "name": "lowerBound", "type": "Int" }},
                    {{ "name": "upperBound", "type": "Int" }} ],
                  "constraints": [ {constraints} ] }},
                {{ "name": "Attribute", "superClass": "Feature", "constraints": [ {own} ] }} ] }}"#
        )
    }

    const BOUNDS: &str = r#"{ "name": "bornes",
        "message": "contrainte.bornes",
        "condition": { "_type_": "CompareAttributes", "path": "lowerBound", "op": "LE",
                       "other": "upperBound" } }"#;

    /// Scenarios "Contrainte lue" and "Sévérité absente", and the constraint inherited.
    #[test]
    fn constraint_compiled() {
        let model = compile_one(&bounded(BOUNDS, "")).expect("compile");
        let feature = model.class_id("Feature").expect("Feature");
        let attribute = model.class_id("Attribute").expect("Attribute");
        let constraints: Vec<&Constraint> = model.constraints_of(feature).collect();
        assert_eq!(constraints.len(), 1);
        let bounds = constraints[0];
        assert_eq!(bounds.name(), "bornes");
        assert_eq!(bounds.class(), feature);
        assert_eq!(bounds.severity(), Severity::Error);
        assert_eq!(bounds.message(), Some("contrainte.bornes"));
        let lower = model
            .class(feature)
            .attribute("lowerBound")
            .expect("lowerBound");
        let upper = model
            .class(feature)
            .attribute("upperBound")
            .expect("upperBound");
        assert_eq!(
            &**bounds.features(),
            [Feature::Attribute(lower), Feature::Attribute(upper)]
        );
        assert!(!bounds.is_global());
        let inherited: Vec<&str> = model
            .constraints_of(attribute)
            .map(Constraint::name)
            .collect();
        assert_eq!(inherited, ["bornes"]);
        assert_eq!(model.constraints().len(), 1);
    }

    /// The constraints of a class follow those of its super classes, each in its order.
    #[test]
    fn inherited_constraints_first() {
        let own = r#"{ "name": "a", "condition": { "_type_": "IsSet", "path": "lowerBound" } },
                     { "name": "b", "severity": "WARNING",
                       "condition": { "_type_": "Unique", "path": "lowerBound" } }"#;
        let model = compile_one(&bounded(BOUNDS, own)).expect("compile");
        let attribute = model.class_id("Attribute").expect("Attribute");
        let names: Vec<&str> = model
            .constraints_of(attribute)
            .map(Constraint::name)
            .collect();
        assert_eq!(names, ["bornes", "a", "b"]);
        let b = model.constraints_of(attribute).last().expect("b");
        assert_eq!(b.severity(), Severity::Warning);
        assert!(b.is_global(), "a Unique reads the neighbours");
        let lower = model
            .class(attribute)
            .attribute("lowerBound")
            .expect("lowerBound");
        assert_eq!(&**b.features(), [Feature::Attribute(lower)]);
    }

    /// Scenario "Attribut inconnu dans la condition": the error names the class, the constraint
    /// and the attribute, in the file of the class.
    #[test]
    fn unknown_attribute_in_a_condition() {
        let constraint = BOUNDS.replace(r#""other": "upperBound""#, r#""other": "upperBond""#);
        let error = compile_one(&bounded(&constraint, "")).expect_err("upperBond");
        let ModelError::Constraint {
            class,
            constraint,
            error,
        } = &error
        else {
            panic!("{error:?}");
        };
        assert_eq!((class.as_str(), constraint.as_str()), ("Feature", "bornes"));
        assert_eq!(error.location, "condition");
        let text = error.to_string();
        assert!(text.contains("upperBond"), "{text}");
        let named = crate::metamodel::NamedModelFile {
            name: "a.model.json".into(),
            text: format!(
                r#"{{ "formatVersion": "0.6", "packages": [ {} ] }}"#,
                bounded(&BOUNDS.replace("upperBound\"", "upperBond\""), "")
            ),
        };
        let error = Model::load(&[named]).expect_err("upperBond");
        let message = error.to_string();
        for part in ["a.model.json", "Feature", "bornes", "upperBond"] {
            assert!(message.contains(part), "{part}: {message}");
        }
    }

    /// Scenario "Erreur dans une condition imbriquée".
    #[test]
    fn error_in_a_nested_condition() {
        let constraint = r#"{ "name": "bornes", "condition": { "_type_": "Or", "conditions": [
            { "_type_": "IsSet", "path": "lowerBound" },
            { "_type_": "Compare", "path": "upperBound", "op": "EQ", "value": "beaucoup" } ] } }"#;
        let error = compile_one(&bounded(constraint, "")).expect_err("beaucoup");
        let ModelError::Constraint { error, .. } = &error else {
            panic!("{error:?}");
        };
        assert_eq!(error.location, "condition.conditions[1]");
        assert!(error.to_string().contains("beaucoup"), "{error}");
    }

    /// Scenario "Propriété inconnue": a path of the condition that names nothing of the class.
    #[test]
    fn unknown_feature() {
        let constraint = BOUNDS.replace(r#""path": "lowerBound""#, r#""path": "lowBound""#);
        let error = compile_one(&bounded(&constraint, "")).expect_err("lowBound");
        let ModelError::Constraint {
            class,
            constraint,
            error,
        } = &error
        else {
            panic!("{error:?}");
        };
        assert_eq!((class.as_str(), constraint.as_str()), ("Feature", "bornes"));
        assert!(format!("{error}").contains("lowBound"), "{error}");
    }

    /// Scenario "Ancienne clé `feature`": refused at the reading, as any unknown key.
    #[test]
    fn old_feature_key_refused() {
        let constraint = BOUNDS.replace(
            r#""name": "bornes","#,
            r#""name": "bornes", "feature": "lowerBound","#,
        );
        let json = format!(
            r#"{{ "formatVersion": "0.6", "packages": [ {} ] }}"#,
            bounded(&constraint, "")
        );
        let error = ModelFile::parse(&json).expect_err("feature");
        assert!(error.to_string().contains("feature"), "{error}");
    }

    /// Scenario "Chemins de chaque genre de condition": the first segment of each path, at any
    /// depth, each once, in the order of the class; a path through a reference gives it.
    #[test]
    fn features_of_every_kind_of_condition() {
        let model = compile_one(
            r#"{ "name": "p", "classes": [
                { "name": "Feature", "abstract": true, "attributes": [
                    { "name": "lowerBound", "type": "Int" },
                    { "name": "upperBound", "type": "Int" } ] },
                { "name": "Attribute", "superClass": "Feature",
                  "attributes": [ { "name": "name", "type": "String", "identifier": true,
                                    "lowerBound": 1 },
                                  { "name": "identifier", "type": "Boolean" } ],
                  "references": [ { "name": "type", "type": "Attribute", "containment": false } ],
                  "constraints": [ { "name": "tout", "condition": { "_type_": "Or", "conditions": [
                      { "_type_": "Not", "condition": { "_type_": "IsSet", "path": "identifier" } },
                      { "_type_": "And", "conditions": [
                          { "_type_": "Compare", "path": "type.lowerBound", "op": "EQ", "value": "1" },
                          { "_type_": "Unique", "path": "name" } ] },
                      { "_type_": "CompareAttributes", "path": "upperBound", "op": "GE",
                        "other": "lowerBound" } ] } } ] } ] }"#,
        )
        .expect("compile");
        let attribute = model.class_id("Attribute").expect("Attribute");
        let class = model.class(attribute);
        let tout = model
            .constraints_of(attribute)
            .find(|c| c.name() == "tout")
            .expect("tout");
        let names: Vec<&str> = tout
            .features()
            .iter()
            .map(|feature| match *feature {
                Feature::Attribute(attr) => class.attributes()[attr.index()].name(),
                Feature::Reference(reference) => class.references()[reference.index()].name(),
            })
            .collect();
        assert_eq!(
            names,
            ["lowerBound", "upperBound", "name", "identifier", "type"]
        );
    }

    /// Scenario "Condition sans chemin": an `InstanceOf` of the object itself reads nothing.
    #[test]
    fn condition_without_a_path() {
        let own = r#"{ "name": "instance",
                       "condition": { "_type_": "InstanceOf", "class": "Attribute" } }"#;
        let model = compile_one(&bounded(BOUNDS, own)).expect("compile");
        let attribute = model.class_id("Attribute").expect("Attribute");
        let instance = model
            .constraints_of(attribute)
            .find(|c| c.name() == "instance")
            .expect("instance");
        assert!(instance.features().is_empty());
    }

    /// Scenario "Nom repris par une sous-classe".
    #[test]
    fn constraint_name_taken_again_by_a_subclass() {
        let error = compile_one(&bounded(BOUNDS, BOUNDS)).expect_err("bornes twice");
        assert_eq!(
            error,
            ModelError::DuplicateConstraint {
                class: "Attribute".into(),
                constraint: "bornes".into(),
            }
        );
    }

    /// A package with a class `Personne` whose attributes are given, and the enum
    /// `SituationFamiliale` declared after it (the default values are read once it is known).
    fn person(attributes: &str) -> Result<Model, ModelError> {
        compile_one(&format!(
            r#"{{ "name": "p",
                "classes": [ {{ "name": "Personne", "attributes": [ {attributes} ] }},
                             {{ "name": "Employe", "superClass": "Personne" }} ],
                "dataTypes": [ {{ "name": "Code", "baseType": "String", "maxLength": 3 }},
                               {{ "name": "Note", "baseType": "Int", "min": 0, "max": 20 }} ],
                "enums": [ {{ "name": "SituationFamiliale", "literals": [
                    {{ "name": "CELIBATAIRE" }}, {{ "name": "MARIE" }} ] }} ] }}"#
        ))
    }

    /// Scenario "Valeurs de chaque type".
    #[test]
    fn default_value_of_each_type() {
        let model = person(
            r#"{ "name": "nom", "type": "String", "defaultValue": "Inconnu" },
               { "name": "enfants", "type": "Int", "defaultValue": "2" },
               { "name": "taille", "type": "Float", "defaultValue": "1.75" },
               { "name": "contact", "type": "Boolean", "defaultValue": "true" },
               { "name": "naissance", "type": "Date", "defaultValue": "2000-01-01" },
               { "name": "inscription", "type": "DateTime", "defaultValue": "2026-01-01T08:00:00Z" },
               { "name": "situation", "type": "SituationFamiliale", "defaultValue": "MARIE" },
               { "name": "code", "type": "Code", "defaultValue": "AB" }"#,
        )
        .expect("compile");
        let person = model.class(model.class_id("Personne").expect("Personne"));
        let default = |name: &str| {
            let attr = person.attribute(name).expect(name);
            model.default_value(attr).cloned()
        };
        assert_eq!(default("nom"), Some(OwnedValue::Str("Inconnu".into())));
        assert_eq!(default("enfants"), Some(OwnedValue::Int(2)));
        assert_eq!(default("taille"), Some(OwnedValue::Float(1.75)));
        assert_eq!(default("contact"), Some(OwnedValue::Bool(true)));
        assert_eq!(
            default("naissance"),
            Some(OwnedValue::Date(jiff::civil::date(2000, 1, 1)))
        );
        assert_eq!(
            default("inscription"),
            Some(OwnedValue::DateTime(
                "2026-01-01T08:00:00Z".parse().expect("instant")
            ))
        );
        assert_eq!(default("situation"), Some(OwnedValue::Enum(1)));
        assert_eq!(default("code"), Some(OwnedValue::Str("AB".into())));
    }

    /// Scenario "Attribut sans valeur par défaut", and the defaults of a class, inherited ones
    /// included, in the order of the attributes.
    #[test]
    fn defaults_of_a_class() {
        let model = person(
            r#"{ "name": "nom", "type": "String" },
               { "name": "contact", "type": "Boolean", "defaultValue": "true" },
               { "name": "enfants", "type": "Int", "defaultValue": "0" }"#,
        )
        .expect("compile");
        let person = model.class(model.class_id("Personne").expect("Personne"));
        assert_eq!(
            model.default_value(person.attribute("nom").expect("nom")),
            None
        );
        let employee = model.class_id("Employe").expect("Employe");
        let defaults: Vec<(AttrId, OwnedValue)> = model
            .defaults_of(employee)
            .map(|(attr, value)| (attr, value.clone()))
            .collect();
        assert_eq!(
            defaults,
            [
                (
                    person.attribute("contact").expect("contact"),
                    OwnedValue::Bool(true)
                ),
                (
                    person.attribute("enfants").expect("enfants"),
                    OwnedValue::Int(0)
                ),
            ]
        );
    }

    fn invalid_default(attribute: &str, value: &str, type_name: &str) -> ModelError {
        ModelError::InvalidDefaultValue {
            class: "Personne".into(),
            attribute: attribute.into(),
            value: value.into(),
            type_name: type_name.into(),
        }
    }

    /// Scenarios "Nombre illisible", "Littéral inconnu" and "Facette non respectée", and the
    /// values a store would not keep.
    #[test]
    fn invalid_default_values() {
        for (attribute, type_name, value) in [
            ("nombre_enfants", "Int", "deux"),
            ("nombre_enfants", "Int", "2.5"),
            ("situation", "SituationFamiliale", "INCONNU"),
            ("code", "Code", "abcd"),
            ("note", "Note", "21"),
            ("contact", "Boolean", "oui"),
            ("naissance", "Date", "01/01/2000"),
            ("taille", "Float", "NaN"),
            ("inscription", "DateTime", "2026-01-01T08:00:00.0000001Z"),
        ] {
            let error = person(&format!(
                r#"{{ "name": "{attribute}", "type": "{type_name}", "defaultValue": "{value}" }}"#
            ))
            .expect_err(value);
            assert_eq!(
                error,
                invalid_default(attribute, value, type_name),
                "{value}"
            );
            let message = error.to_string();
            for part in ["Personne", attribute, value, type_name] {
                assert!(message.contains(part), "{part}: {message}");
            }
        }
    }
}
