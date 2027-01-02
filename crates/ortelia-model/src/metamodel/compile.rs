//! Compilation of model files into a [`Model`], in passes:
//! 1. index the classes, enums and data types by name, and check every data type;
//! 2. resolve the super classes and compute each chain of ancestors;
//! 3. build the layout of each class, ancestors first, resolving the types on the way;
//! 4. assemble the classes, record which ones have subclasses, check the non-containment
//!    references, the units read in the data and the enums;
//! 5. check the constraints against the compiled model;
//! 6. read the default values.
//!
//! The compilation is tolerant: an error is recorded with its site and the faulty element is left
//! out (an attribute of an unknown type, a super class not found, a constraint whose condition
//! does not check…), and the compilation goes on, as a Java compiler reports every diagnostic to
//! its listener. It gives every error and a partial model, which serves the analysis of a model
//! edited as data, never to run an application ([`Model::load`] refuses a model with an error).

mod constraints;
mod layout;
mod names;
mod unit_from;

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use super::file::ModelFile;
use super::{
    AttrType, BASE_TYPES, BuiltinModel, Class, ClassId, EnumId, EnumType, Facets, Model, ModelError,
};
use crate::naming::{NameIndex, join};
use constraints::{compile_constraints, compile_defaults};
use layout::{Context, Layout, Own, display_of, is_angle};
use names::{Declarations, Lookup, Names, TypeEntry};

pub(crate) use constraints::location_steps;

/// Where a declaration (class, enum, data type) is in the files: its file, the indices of the
/// packages from the file down to the one that declares it, and its index in the list of that
/// package.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct DeclPath {
    pub file: usize,
    pub packages: Vec<usize>,
    pub index: usize,
}

/// The list of a class that holds a feature.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FeatureList {
    Attributes,
    References,
}

/// The declaration a compilation error is about, by its position in the files rather than by
/// its name: two declarations of the same name are precisely an error, and the position tells
/// the second one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Site {
    /// No declaration in particular (a model too large).
    Model,
    Class(DeclPath),
    /// The feature at `index` of the list `list` of the class, as the file declares it.
    Feature {
        class: DeclPath,
        list: FeatureList,
        index: usize,
    },
    /// Where the attribute at `index` of the class reads its unit.
    UnitFrom {
        class: DeclPath,
        index: usize,
    },
    Enum(DeclPath),
    Literal {
        enumeration: DeclPath,
        index: usize,
    },
    DataType(DeclPath),
    Constraint {
        class: DeclPath,
        index: usize,
    },
    /// A condition of the constraint `constraint` of the class, at `location`
    /// (`condition.conditions[1]`, see [`location_steps`]).
    Condition {
        class: DeclPath,
        constraint: usize,
        location: String,
    },
}

impl Site {
    /// The index of the file of the declaration; `None` for the whole model.
    pub fn file(&self) -> Option<usize> {
        match self {
            Site::Model => None,
            Site::Class(path) | Site::Enum(path) | Site::DataType(path) => Some(path.file),
            Site::Feature { class, .. }
            | Site::UnitFrom { class, .. }
            | Site::Constraint { class, .. }
            | Site::Condition { class, .. } => Some(class.file),
            Site::Literal { enumeration, .. } => Some(enumeration.file),
        }
    }
}

/// A compilation error: the declaration in cause, the key of the file in cause (`name`, `type`,
/// `superClass`, `upperBound`, `path`…), and what is wrong.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CompileError {
    pub site: Site,
    pub key: Option<&'static str>,
    pub error: ModelError,
}

/// What the compilation gives: the partial model, and every error (none: the model is whole).
pub(crate) struct Compiled {
    pub model: Model,
    pub errors: Vec<CompileError>,
}

/// What the compilation knows of a file besides its text.
#[derive(Debug, Clone, Default)]
pub(crate) struct FileInfo {
    /// The name of the file in the messages (`NotImported`).
    pub name: String,
    /// The model built into Ortelia that this file is, if any.
    pub builtin: Option<BuiltinModel>,
    /// The files whose names this one sees, by their indices, itself included: itself and the
    /// files it imports directly. `None`: every file (tools and tests).
    pub scope: Option<Vec<usize>>,
}

/// Records an error of `site`, about its key `key`.
fn report(errors: &mut Vec<CompileError>, site: &Site, key: &'static str, error: ModelError) {
    errors.push(CompileError {
        site: site.clone(),
        key: Some(key),
        error,
    });
}

/// The identifier of the class at `index`, checked to fit by [`compile`].
fn class_id(index: usize) -> ClassId {
    ClassId(u16::try_from(index).expect("number of classes checked"))
}

/// The identifier of the enum at `index`, checked to fit by [`compile`].
fn enum_id(index: usize) -> EnumId {
    EnumId(u16::try_from(index).expect("number of enums checked"))
}

/// The largest number of classes or enums that the `u16` identifiers can number.
const MAX_DECLARATIONS: usize = u16::MAX as usize + 1;

/// Compiles `files`; `info[i]` tells what the compilation knows of file `i` besides its text
/// (missing: a file of an application that sees every file).
pub(crate) fn compile(files: &[ModelFile], info: &[FileInfo]) -> Compiled {
    let mut decls = Declarations::default();
    for (file, model_file) in files.iter().enumerate() {
        let builtin = info.get(file).and_then(|i| i.builtin);
        for (index, package) in model_file.packages.iter().enumerate() {
            decls.collect(package, file, (&[index], &[&package.name]), builtin);
        }
    }
    let mut errors = Vec::new();
    // A model too large stops the compilation: its identifiers would not fit.
    for (count, what) in [
        (decls.classes.len(), "classes"),
        (decls.enums.len(), "enums"),
    ] {
        if count > MAX_DECLARATIONS {
            errors.push(CompileError {
                site: Site::Model,
                key: None,
                error: ModelError::TooLarge { what },
            });
            return Compiled {
                model: Model::default(),
                errors,
            };
        }
    }

    // Pass 1: full names (see `crate::naming`). A full name declared twice is reported on its
    // second declaration; the name designates the first one.
    let mut class_names: NameIndex<ClassId> = NameIndex::default();
    for (index, segments) in decls.class_names.iter().enumerate() {
        let name = join(segments);
        if class_names.has_full_name(&name) {
            let site = Site::Class(decls.class_paths[index].clone());
            report(
                &mut errors,
                &site,
                "name",
                ModelError::DuplicateClass { name },
            );
        } else {
            class_names.insert(segments, class_id(index));
        }
    }
    // The base types have their name for full name; enums and data types are in packages.
    let mut types: NameIndex<TypeEntry> = NameIndex::default();
    for (name, base) in BASE_TYPES {
        types.insert(&[name], TypeEntry::Base(base));
    }
    let enum_entries = decls
        .enum_names
        .iter()
        .enumerate()
        .map(|(index, segments)| {
            let id = enum_id(index);
            let site = Site::Enum(decls.enum_paths[index].clone());
            (segments, TypeEntry::Enum(id), site)
        });
    let data_entries = decls
        .data_type_names
        .iter()
        .enumerate()
        .map(|(index, segments)| {
            let site = Site::DataType(decls.data_type_paths[index].clone());
            (segments, TypeEntry::Data(index), site)
        });
    for (segments, entry, site) in enum_entries.chain(data_entries) {
        let name = join(segments);
        if types.has_full_name(&name) {
            report(
                &mut errors,
                &site,
                "name",
                ModelError::DuplicateType { name },
            );
        } else {
            types.insert(segments, entry);
        }
    }
    // The names that each file sees: its own declarations and those of the files it imports.
    let names = Names::new(&decls, info, &class_names, &types, files.len());
    // Every data type, used or not: its pattern, compiled once, and its base type, which must be
    // a base type (no chain of data types, no enum).
    let mut data_types = Vec::with_capacity(decls.data_types.len());
    for (index, d) in decls.data_types.iter().enumerate() {
        let site = Site::DataType(decls.data_type_paths[index].clone());
        let pattern = d
            .pattern
            .as_ref()
            .and_then(|pattern| match regex::Regex::new(pattern) {
                Ok(regex) => Some(regex),
                Err(_) => {
                    let error = ModelError::InvalidPattern {
                        data_type: d.name.clone(),
                        pattern: pattern.clone(),
                    };
                    report(&mut errors, &site, "pattern", error);
                    None
                }
            });
        let facets = Facets {
            pattern,
            min: d.min,
            max: d.max,
            min_length: d.min_length,
            max_length: d.max_length,
        };
        let file = decls.data_type_paths[index].file;
        // Faulty coordinates are ordinary numbers.
        let mut coordinate = d.coordinate;
        if coordinate.is_some() && d.unit.as_deref().is_some_and(|unit| !is_angle(unit)) {
            let name = d.name.clone();
            report(
                &mut errors,
                &site,
                "unit",
                ModelError::CoordinateUnit { name },
            );
            coordinate = None;
        }
        // A base type is in every scope: a name declared by a file not imported is not one.
        let resolved = match names.type_entry(file, &d.base_type) {
            Lookup::One(TypeEntry::Base(base)) => {
                if coordinate.is_some() && base != AttrType::Float {
                    let data_type = d.name.clone();
                    let error = ModelError::CoordinateType { data_type };
                    report(&mut errors, &site, "coordinate", error);
                    coordinate = None;
                }
                Some(layout::ResolvedType {
                    attr_type: base,
                    facets: (!facets.is_empty()).then(|| Arc::new(facets)),
                    unit: d.unit.clone(),
                    coordinate,
                })
            }
            Lookup::Ambiguous(candidates) => {
                let error = ModelError::AmbiguousName {
                    name: d.base_type.clone(),
                    candidates: decls.type_names(&candidates),
                };
                report(&mut errors, &site, "baseType", error);
                None
            }
            _ => {
                let error = ModelError::DataTypeBase {
                    name: d.name.clone(),
                    base_type: d.base_type.clone(),
                };
                report(&mut errors, &site, "baseType", error);
                None
            }
        };
        data_types.push(resolved);
    }

    // Pass 2: super classes and chains of ancestors. An unknown super class is ignored; the
    // classes of a cycle lose theirs.
    let mut super_of = Vec::with_capacity(decls.classes.len());
    for (index, class) in decls.classes.iter().enumerate() {
        let super_class = class.super_class.as_ref().and_then(|name| {
            let path = &decls.class_paths[index];
            let unknown = || ModelError::UnknownSuperClass {
                class: class.name.clone(),
                super_class: name.clone(),
            };
            let found = names.resolve_class(path.file, name, unknown);
            found
                .map_err(|error| {
                    report(&mut errors, &Site::Class(path.clone()), "superClass", error);
                })
                .ok()
        });
        super_of.push(super_class);
    }
    let mut displays = Vec::with_capacity(decls.classes.len());
    for index in 0..decls.classes.len() {
        // A class whose chain goes through a cycle meets it here first: the cycle is broken, and
        // the chain computed again. The chains computed before do not go through it.
        let display = loop {
            match display_of(index, &super_of) {
                Ok(display) => break display,
                Err(cycle) => {
                    let name = |id: &ClassId| decls.classes[id.index()].name.clone();
                    let mut names: Vec<String> = cycle.iter().map(name).collect();
                    names.push(name(&cycle[0]));
                    let site = Site::Class(decls.class_paths[cycle[0].index()].clone());
                    let error = ModelError::InheritanceCycle { classes: names };
                    report(&mut errors, &site, "superClass", error);
                    for class in &cycle {
                        super_of[class.index()] = None;
                    }
                }
            }
        };
        displays.push(display);
    }

    // Pass 3: layouts, super classes before their subclasses (sorted by depth).
    let mut order: Vec<usize> = (0..decls.classes.len()).collect();
    order.sort_by_key(|&index| displays[index].len());
    let mut layouts: Vec<Option<Layout>> = vec![None; decls.classes.len()];
    let mut owns: Vec<Own> = (0..decls.classes.len()).map(|_| Own::default()).collect();
    let context = Context {
        decls: &decls,
        names: &names,
        data_types: &data_types,
    };
    for index in order {
        let inherited = match super_of[index] {
            Some(parent) => layouts[parent.index()]
                .clone()
                .expect("parent laid out first"),
            None => Layout::default(),
        };
        let (layout, own) = context.lay_out(index, inherited, &mut errors);
        layouts[index] = Some(layout);
        owns[index] = own;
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
            .filter(|a| a.is_required())
            .map(|a| a.id)
            .collect();
        // At most one identifier attribute: a second one lost its role in pass 3.
        let identifier = attributes.iter().find(|a| a.identifier).map(|a| a.id);
        classes.push(Class {
            name: def.name.clone(),
            id: class_id(index),
            is_abstract: def.is_abstract,
            // The display holds the class itself and its ancestors.
            qualified: (displays[index].iter()).any(|c| decls.classes[c.index()].qualified),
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
    let designable = check_links(&classes, &decls, &owns, &mut errors);
    unit_from::resolve(&mut classes, &decls, &names, &owns, &mut errors);
    let has_links = classes
        .iter()
        .any(|c| c.references.iter().any(|r| !r.containment));

    let mut enums = Vec::with_capacity(decls.enums.len());
    for (index, e) in decls.enums.iter().enumerate() {
        let mut literals: Vec<String> = Vec::with_capacity(e.literals.len());
        let mut texts: Vec<String> = Vec::with_capacity(e.literals.len());
        let mut known_names: HashSet<&str> = HashSet::new();
        let mut known_texts: HashSet<&str> = HashSet::new();
        for (position, literal) in e.literals.iter().enumerate() {
            let site = || Site::Literal {
                enumeration: decls.enum_paths[index].clone(),
                index: position,
            };
            if !known_names.insert(&literal.name) {
                let error = ModelError::DuplicateLiteral {
                    enum_name: e.name.clone(),
                    literal: literal.name.clone(),
                };
                report(&mut errors, &site(), "name", error);
                continue;
            }
            let text = literal.text();
            if !known_texts.insert(text) {
                let error = ModelError::DuplicateLiteralText {
                    enum_name: e.name.clone(),
                    text: text.to_owned(),
                };
                let key = if literal.literal.is_some() {
                    "literal"
                } else {
                    "name"
                };
                report(&mut errors, &site(), key, error);
            }
            // Kept in both cases: a default value or a condition may name it.
            literals.push(literal.name.clone());
            texts.push(text.to_owned());
        }
        enums.push(EnumType::new(e.name.clone(), literals, texts));
    }
    // The scopes outlive the global indexes, moved into the model: pass 5 needs them.
    let scopes = names.scopes;
    // The enums by full name, a duplicate left out: the index of `Model::find_enum`.
    let mut enum_names: NameIndex<EnumId> = NameIndex::default();
    for (index, segments) in decls.enum_names.iter().enumerate() {
        let id = enum_id(index);
        if types.designates(&join(segments), TypeEntry::Enum(id)) {
            enum_names.insert(segments, id);
        }
    }
    let owned = |names: &[Vec<&str>]| -> Vec<Box<[String]>> {
        names
            .iter()
            .map(|segments| segments.iter().map(|s| (*s).to_owned()).collect())
            .collect()
    };
    let mut model = Model {
        classes,
        enums,
        class_names: class_names.into_owned(),
        class_full_names: owned(&decls.class_names),
        enum_names: enum_names.into_owned(),
        enum_full_names: owned(&decls.enum_names),
        constraints: Vec::new(),
        constraints_of: Vec::new(),
        designable,
        has_links,
        defaults: HashMap::new(),
        builtin_of: decls.class_builtin.clone(),
        model_walk: std::sync::OnceLock::new(),
    };
    // Pass 5: the constraints, checked against the compiled model, which resolves their paths.
    (model.constraints, model.constraints_of) =
        compile_constraints(&model, &decls, &scopes, info, &mut errors);
    // Pass 6: the default values, read against the compiled model, which knows the literals of
    // an enum declared after the class that uses it.
    compile_defaults(&mut model, &decls, &owns, &mut errors);
    Compiled { model, errors }
}

/// Checks the non-containment references: the target class of each must have an identifier
/// attribute stored as a text. A faulty one is reported and kept. Returns, indexed by class,
/// `true` for the classes that such a reference may designate: its target class and the
/// subclasses of it.
fn check_links(
    classes: &[Class],
    decls: &Declarations<'_>,
    owns: &[Own],
    errors: &mut Vec<CompileError>,
) -> Vec<bool> {
    let mut designable = vec![false; classes.len()];
    for class in classes {
        // Only the references declared by the class, at their positions in its declaration
        // (`None` for one left out): an inherited one is checked once, in the class that
        // declares it.
        let declared = owns[class.id.index()]
            .references
            .iter()
            .enumerate()
            .filter_map(|(position, id)| Some((position, &class.references[id.as_ref()?.index()])))
            .filter(|(_, reference)| !reference.containment);
        for (position, reference) in declared {
            let target = &classes[reference.target.index()];
            let site = Site::Feature {
                class: decls.class_paths[class.id.index()].clone(),
                list: FeatureList::References,
                index: position,
            };
            let Some(identifier) = target.identifier else {
                let error = ModelError::TargetWithoutIdentifier {
                    class: class.name.clone(),
                    reference: reference.name.clone(),
                    target: target.name.clone(),
                };
                report(errors, &site, "type", error);
                continue;
            };
            let attribute = &classes[identifier.owner.index()].attributes[identifier.index()];
            // A data type derived from `String` is stored as a `String`.
            if attribute.attr_type != AttrType::String {
                let error = ModelError::IdentifierNotText {
                    reference: format!("{}.{}", class.name, reference.name),
                    target: target.name.clone(),
                    attribute: attribute.name.clone(),
                };
                report(errors, &site, "type", error);
                continue;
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
    designable
}

#[cfg(test)]
mod tests;
