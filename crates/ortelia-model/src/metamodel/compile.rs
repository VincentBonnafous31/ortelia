//! Compilation of model files into a [`Model`], in passes:
//! 1. index the classes, enums and data types by name, and check every data type;
//! 2. resolve the super classes and compute each chain of ancestors;
//! 3. build the layout of each class, ancestors first, resolving the types on the way;
//! 4. assemble the classes, record which ones have subclasses, check the non-containment
//!    references and the enums;
//! 5. check the constraints against the compiled model;
//! 6. read the default values.
//!
//! The compilation is tolerant: an error is recorded with its site and the faulty element is left
//! out (an attribute of an unknown type, a super class not found, a constraint whose condition
//! does not check…), and the compilation goes on, as a Java compiler reports every diagnostic to
//! its listener. It gives every error and a partial model, which serves the analysis of a model
//! edited as data, never to run an application ([`Model::load`] refuses a model with an error).

use std::collections::HashMap;
use std::sync::Arc;

use super::file::{ClassDef, DataTypeDef, EnumDef, ModelFile, PackageDef, Severity};
use super::{
    AttrId, AttrType, Attribute, BASE_TYPES, BuiltinModel, Class, ClassId, Constraint, EnumId,
    EnumType, Facets, Model, ModelError, RefId, Reference,
};
use crate::condition::{
    CheckedCondition, ClassNames, ConditionDef, ConditionErrorKind, Target, check_condition_in,
};
use crate::naming::{NameIndex, Resolved, join};
use crate::validation::{Feature, facet_problems};
use crate::value::{OwnedValue, parse_storable};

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

/// What a type name designates, before data types are reduced to their base type.
#[derive(Clone, Copy, PartialEq)]
enum TypeEntry {
    Base(AttrType),
    Enum(EnumId),
    /// Index in the list of data types.
    Data(usize),
}

/// The declarations of all the files, flattened (nested packages included), each with its
/// position and its full name (the names of its packages, then its own) in parallel vectors.
#[derive(Default)]
struct Declarations<'f> {
    classes: Vec<&'f ClassDef>,
    class_paths: Vec<DeclPath>,
    class_names: Vec<Vec<&'f str>>,
    /// Parallel to `classes`: the model built into Ortelia that declares the class.
    class_builtin: Vec<Option<BuiltinModel>>,
    enums: Vec<&'f EnumDef>,
    enum_paths: Vec<DeclPath>,
    enum_names: Vec<Vec<&'f str>>,
    data_types: Vec<&'f DataTypeDef>,
    data_type_paths: Vec<DeclPath>,
    data_type_names: Vec<Vec<&'f str>>,
}

impl<'f> Declarations<'f> {
    /// Collects the declarations of `package`, whose position is `packages` in `file` and whose
    /// full name is `names` (the names of the packages that contain it, then its own).
    fn collect(
        &mut self,
        package: &'f PackageDef,
        file: usize,
        (packages, names): (&[usize], &[&'f str]),
        builtin: Option<BuiltinModel>,
    ) {
        let path = |index| DeclPath {
            file,
            packages: packages.to_vec(),
            index,
        };
        let full_name = |name: &'f str| {
            let mut full = names.to_vec();
            full.push(name);
            full
        };
        for (index, class) in package.classes.iter().enumerate() {
            self.classes.push(class);
            self.class_paths.push(path(index));
            self.class_names.push(full_name(&class.name));
            self.class_builtin.push(builtin);
        }
        for (index, e) in package.enums.iter().enumerate() {
            self.enums.push(e);
            self.enum_paths.push(path(index));
            self.enum_names.push(full_name(&e.name));
        }
        for (index, d) in package.data_types.iter().enumerate() {
            self.data_types.push(d);
            self.data_type_paths.push(path(index));
            self.data_type_names.push(full_name(&d.name));
        }
        for (index, nested) in package.packages.iter().enumerate() {
            let mut inner = packages.to_vec();
            inner.push(index);
            self.collect(nested, file, (&inner, &full_name(&nested.name)), builtin);
        }
    }

    /// The full names of the types `candidates`, sorted: for the error of an ambiguous name.
    fn type_names(&self, candidates: &[TypeEntry]) -> Vec<String> {
        let mut names: Vec<String> = candidates
            .iter()
            .map(|entry| match *entry {
                TypeEntry::Base(base) => base_type_name(base).to_owned(),
                TypeEntry::Enum(id) => join(&self.enum_names[usize::from(id.0)]),
                TypeEntry::Data(index) => join(&self.data_type_names[index]),
            })
            .collect();
        names.sort();
        names
    }

    /// The full names of the classes `candidates`, sorted.
    fn class_full_names(&self, candidates: &[ClassId]) -> Vec<String> {
        let mut names: Vec<String> = candidates
            .iter()
            .map(|id| join(&self.class_names[id.index()]))
            .collect();
        names.sort();
        names
    }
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

/// The indexes of the names that the files of a same scope see: the classes and the types that
/// they declare, a duplicate left out (it is not in the global indexes either).
struct Scope<'f> {
    classes: NameIndex<'f, ClassId>,
    types: NameIndex<'f, TypeEntry>,
}

/// A name looked up in the scope of a file.
enum Lookup<T> {
    One(T),
    /// Several elements of the scope fit: those of the scope.
    Ambiguous(Vec<T>),
    Unknown,
    /// No element of the scope fits, but a single one of all the files: `T`, declared by a file
    /// that this one does not import.
    NotImported(T),
}

/// The scopes of the files: each distinct one indexed once.
struct Scopes<'f> {
    list: Vec<Scope<'f>>,
    /// Indexed by file: the index of its scope in `list`, `None` if it sees every file.
    of_file: Vec<Option<usize>>,
}

impl<'f> Scopes<'f> {
    fn of(&self, file: usize) -> Option<&Scope<'f>> {
        let index = (*self.of_file.get(file)?)?;
        Some(&self.list[index])
    }

    /// Looks up the class of an `InstanceOf` of a constraint of `file` (pass 5, once the
    /// global index is in `model`): the class, or the error of the condition.
    fn condition_class(
        &self,
        model: &Model,
        decls: &Declarations<'_>,
        info: &[FileInfo],
        file: usize,
        name: &str,
    ) -> Result<ClassId, ConditionErrorKind> {
        let class = name.to_owned();
        match lookup(self.of(file).map(|s| &s.classes), &model.class_names, name) {
            Lookup::One(id) => Ok(id),
            Lookup::Ambiguous(ids) => Err(ConditionErrorKind::AmbiguousClass {
                class,
                candidates: decls.class_full_names(&ids),
            }),
            Lookup::NotImported(id) => Err(ConditionErrorKind::NotImported {
                class,
                file: file_name(info, decls.class_paths[id.index()].file),
            }),
            Lookup::Unknown => Err(ConditionErrorKind::UnknownClass { class }),
        }
    }
}

/// Looks up `name` in the index `scope` of the names a file sees (`None`: it sees every
/// file), and in `global`, the index of every file, for a name that only a file not imported
/// declares.
fn lookup<T: Copy + PartialEq>(
    scope: Option<&NameIndex<'_, T>>,
    global: &NameIndex<'_, T>,
    name: &str,
) -> Lookup<T> {
    let Some(scope) = scope else {
        return Lookup::from(global.resolve(name));
    };
    match scope.resolve(name) {
        Resolved::None => match global.resolve(name) {
            Resolved::One(value) => Lookup::NotImported(value),
            _ => Lookup::Unknown,
        },
        resolved => Lookup::from(resolved),
    }
}

/// The name of the file `file` in the messages.
fn file_name(info: &[FileInfo], file: usize) -> String {
    info.get(file).map(|i| i.name.clone()).unwrap_or_default()
}

/// The names that each file sees (pass 1): the global indexes, and those of each scope.
struct Names<'d, 'f> {
    decls: &'d Declarations<'f>,
    info: &'d [FileInfo],
    classes: &'d NameIndex<'f, ClassId>,
    types: &'d NameIndex<'f, TypeEntry>,
    scopes: Scopes<'f>,
}

impl<'d, 'f> Names<'d, 'f> {
    /// Builds the index of each distinct scope once: files of the same scope share it.
    fn new(
        decls: &'d Declarations<'f>,
        info: &'d [FileInfo],
        classes: &'d NameIndex<'f, ClassId>,
        types: &'d NameIndex<'f, TypeEntry>,
        file_count: usize,
    ) -> Names<'d, 'f> {
        let mut list = Vec::new();
        let mut known: HashMap<Vec<usize>, usize> = HashMap::new();
        let mut of_file = Vec::with_capacity(file_count);
        for file in 0..file_count {
            let Some(scope) = info.get(file).and_then(|i| i.scope.as_ref()) else {
                of_file.push(None);
                continue;
            };
            let mut key = scope.clone();
            key.sort_unstable();
            key.dedup();
            // A scope of every file is the global index.
            if key.len() == file_count {
                of_file.push(None);
                continue;
            }
            let index = *known.entry(key).or_insert_with_key(|key| {
                list.push(Scope::new(decls, classes, types, key));
                list.len() - 1
            });
            of_file.push(Some(index));
        }
        Names {
            decls,
            info,
            classes,
            types,
            scopes: Scopes { list, of_file },
        }
    }

    /// Looks up the class name `name` written in `file`.
    fn class(&self, file: usize, name: &str) -> Lookup<ClassId> {
        lookup(self.scopes.of(file).map(|s| &s.classes), self.classes, name)
    }

    /// Looks up the type name `name` written in `file`.
    fn type_entry(&self, file: usize, name: &str) -> Lookup<TypeEntry> {
        lookup(self.scopes.of(file).map(|s| &s.types), self.types, name)
    }

    /// The name of the file that declares the class `id`.
    fn class_file(&self, id: ClassId) -> String {
        file_name(self.info, self.decls.class_paths[id.index()].file)
    }

    /// The name of the file that declares the type `entry` (an enum or a data type: a base
    /// type is in every scope).
    fn type_file(&self, entry: TypeEntry) -> String {
        match entry {
            TypeEntry::Base(_) => String::new(),
            TypeEntry::Enum(id) => {
                file_name(self.info, self.decls.enum_paths[usize::from(id.0)].file)
            }
            TypeEntry::Data(index) => file_name(self.info, self.decls.data_type_paths[index].file),
        }
    }
}

impl<'f> Scope<'f> {
    /// The index of the declarations of the files `files` (sorted), each designated by its full
    /// name in the global indexes.
    fn new(
        decls: &Declarations<'f>,
        classes: &NameIndex<'f, ClassId>,
        types: &NameIndex<'f, TypeEntry>,
        files: &[usize],
    ) -> Scope<'f> {
        let visible = |path: &DeclPath| files.binary_search(&path.file).is_ok();
        let mut scope = Scope {
            classes: NameIndex::default(),
            types: NameIndex::default(),
        };
        for (index, segments) in decls.class_names.iter().enumerate() {
            let id = class_id(index);
            if visible(&decls.class_paths[index]) && classes.designates(&join(segments), id) {
                scope.classes.insert(segments, id);
            }
        }
        for (name, base) in BASE_TYPES {
            scope.types.insert(&[name], TypeEntry::Base(base));
        }
        let enums = (decls.enum_names.iter().zip(&decls.enum_paths).enumerate())
            .map(|(index, (segments, path))| (segments, path, TypeEntry::Enum(enum_id(index))));
        let data = (decls
            .data_type_names
            .iter()
            .zip(&decls.data_type_paths)
            .enumerate())
        .map(|(index, (segments, path))| (segments, path, TypeEntry::Data(index)));
        for (segments, path, entry) in enums.chain(data) {
            if visible(path) && types.designates(&join(segments), entry) {
                scope.types.insert(segments, entry);
            }
        }
        scope
    }
}

impl<T> From<Resolved<T>> for Lookup<T> {
    fn from(resolved: Resolved<T>) -> Lookup<T> {
        match resolved {
            Resolved::One(value) => Lookup::One(value),
            Resolved::Ambiguous(values) => Lookup::Ambiguous(values),
            Resolved::None => Lookup::Unknown,
        }
    }
}

/// The name of a base type.
fn base_type_name(base: AttrType) -> &'static str {
    BASE_TYPES
        .iter()
        .find(|(_, t)| *t == base)
        .map_or("?", |(name, _)| *name)
}

/// The features of a class, inherited ones first.
#[derive(Clone, Default)]
struct Layout {
    attributes: Vec<Attribute>,
    references: Vec<Reference>,
}

/// What became of the features a class declares, indexed like its lists in the file: the
/// identifier of each one compiled, `None` for one left out.
#[derive(Default)]
struct Own {
    attributes: Vec<Option<AttrId>>,
    references: Vec<Option<RefId>>,
}

/// A type name resolved: how its values are stored, and the facets of its data type, if it is
/// one that declares facets.
type ResolvedType = (AttrType, Option<Arc<Facets>>);

/// A type name looked up.
enum Resolution {
    Type(ResolvedType),
    /// A data type whose base type is not one: its error is reported once, on the data type.
    Faulty,
    Unknown,
    /// The full names of the types that the name fits, sorted.
    Ambiguous(Vec<String>),
    /// Declared by a file that the file of the name does not import: that file.
    NotImported(String),
}

/// What pass 3 needs to lay out a class.
struct Context<'d, 'f> {
    decls: &'d Declarations<'f>,
    names: &'d Names<'d, 'f>,
    /// Indexed like the data types: the base type of each one and its facets, resolved in
    /// pass 1, shared by the attributes of that type; `None` for a faulty one.
    data_types: &'d [Option<ResolvedType>],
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
        // A base type is in every scope: a name declared by a file not imported is not one.
        let resolved = match names.type_entry(file, &d.base_type) {
            Lookup::One(TypeEntry::Base(base)) => {
                Some((base, (!facets.is_empty()).then(|| Arc::new(facets))))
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
            let site = Site::Class(decls.class_paths[index].clone());
            let error = match names.class(decls.class_paths[index].file, name) {
                Lookup::One(found) => return Some(found),
                Lookup::Ambiguous(candidates) => ModelError::AmbiguousName {
                    name: name.clone(),
                    candidates: decls.class_full_names(&candidates),
                },
                Lookup::NotImported(found) => ModelError::NotImported {
                    name: name.clone(),
                    file: names.class_file(found),
                },
                Lookup::Unknown => ModelError::UnknownSuperClass {
                    class: class.name.clone(),
                    super_class: name.clone(),
                },
            };
            report(&mut errors, &site, "superClass", error);
            None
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
            .filter(|a| a.required)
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
    let has_links = classes
        .iter()
        .any(|c| c.references.iter().any(|r| !r.containment));

    let mut enums = Vec::with_capacity(decls.enums.len());
    for (index, e) in decls.enums.iter().enumerate() {
        let mut literals: Vec<String> = Vec::with_capacity(e.literals.len());
        for (position, literal) in e.literals.iter().enumerate() {
            // Enums are short: a quadratic search for a duplicate costs nothing.
            if literals.contains(&literal.name) {
                let site = Site::Literal {
                    enumeration: decls.enum_paths[index].clone(),
                    index: position,
                };
                let error = ModelError::DuplicateLiteral {
                    enum_name: e.name.clone(),
                    literal: literal.name.clone(),
                };
                report(&mut errors, &site, "name", error);
            } else {
                literals.push(literal.name.clone());
            }
        }
        enums.push(EnumType {
            name: e.name.clone(),
            literals,
        });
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

/// Reads the default value of every attribute compiled that declares one, in the canonical form
/// of the data files, and checks it against the facets of its data type. A faulty one is
/// ignored.
fn compile_defaults(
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
            let value = parse_storable(model, attribute.attr_type(), text).filter(|value| {
                attribute
                    .facets()
                    .is_none_or(|facets| facet_problems(facets, value).is_empty())
            });
            let Some(value) = value else {
                let site = Site::Feature {
                    class: decls.class_paths[index].clone(),
                    list: FeatureList::Attributes,
                    index: position,
                };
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
fn compile_constraints(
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
        ConditionErrorKind::OperatorNotAllowed { .. } => "op",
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

impl Context<'_, '_> {
    /// Lays out class `index`: the inherited features, then its own, with their types resolved.
    /// A faulty feature is reported and left out, or kept with default bounds.
    fn lay_out(
        &self,
        index: usize,
        inherited: Layout,
        errors: &mut Vec<CompileError>,
    ) -> (Layout, Own) {
        let Layout {
            mut attributes,
            mut references,
        } = inherited;
        let mut own = Own::default();
        let decls = self.decls;
        let def = decls.classes[index];
        let path = &decls.class_paths[index];
        let id = class_id(index);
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
        let site = |list, index| Site::Feature {
            class: path.clone(),
            list,
            index,
        };

        for (position, attr) in def.attributes.iter().enumerate() {
            own.attributes.push(None);
            let site = site(FeatureList::Attributes, position);
            if let Some(declared_in) = declared_in(&attr.name, &attributes, &references) {
                report(
                    errors,
                    &site,
                    "name",
                    duplicate(&attr.name, def, declared_in),
                );
                continue;
            }
            // An attribute holds at most one value, so its lower bound is 0 or 1; an upper bound
            // other than 1 is valid but not supported yet. Invalid bounds give way to the
            // default ones.
            let mut required = attr.lower_bound == 1;
            let mut keep = true;
            if !matches!(attr.lower_bound, 0 | 1) || !valid_bounds(0, attr.upper_bound) {
                let key = bound_key(attr.lower_bound, 1);
                let error = invalid_bounds(def, &attr.name, attr.lower_bound, attr.upper_bound);
                report(errors, &site, key, error);
                required = false;
            } else if attr.upper_bound != 1 {
                let error = ModelError::MultiValuedAttribute {
                    class: def.name.clone(),
                    attribute: attr.name.clone(),
                };
                report(errors, &site, "upperBound", error);
                keep = false;
            }
            let resolved = match self.resolve_type(path.file, &attr.type_name) {
                Resolution::Type(resolved) => Some(resolved),
                Resolution::Faulty => None,
                Resolution::Ambiguous(candidates) => {
                    let error = ModelError::AmbiguousName {
                        name: attr.type_name.clone(),
                        candidates,
                    };
                    report(errors, &site, "type", error);
                    None
                }
                Resolution::NotImported(file) => {
                    let error = ModelError::NotImported {
                        name: attr.type_name.clone(),
                        file,
                    };
                    report(errors, &site, "type", error);
                    None
                }
                Resolution::Unknown => {
                    let error = ModelError::UnknownType {
                        type_name: attr.type_name.clone(),
                        class: def.name.clone(),
                        feature: attr.name.clone(),
                    };
                    report(errors, &site, "type", error);
                    None
                }
            };
            let Some((attr_type, facets)) = resolved.filter(|_| keep) else {
                continue;
            };
            let Ok(position_in_layout) = u16::try_from(attributes.len()) else {
                let error = ModelError::TooLarge { what: "attributes" };
                report(errors, &site, "name", error);
                continue;
            };
            // At most one identifier attribute, declared or inherited: a second one loses its
            // role, so that the subclasses do not report it again.
            let mut identifier = attr.identifier;
            if identifier && let Some(first) = attributes.iter().find(|a| a.identifier) {
                let error = ModelError::DuplicateIdentifier {
                    class: def.name.clone(),
                    first: first.name.clone(),
                    second: attr.name.clone(),
                };
                report(errors, &site, "identifier", error);
                identifier = false;
            }
            let attr_id = AttrId {
                owner: id,
                index: position_in_layout,
            };
            attributes.push(Attribute {
                name: attr.name.clone(),
                id: attr_id,
                attr_type,
                required,
                unit: attr.unit.clone(),
                identifier,
                facets,
            });
            own.attributes[position] = Some(attr_id);
        }

        for (position, reference) in def.references.iter().enumerate() {
            own.references.push(None);
            let site = site(FeatureList::References, position);
            if let Some(declared_in) = declared_in(&reference.name, &attributes, &references) {
                report(
                    errors,
                    &site,
                    "name",
                    duplicate(&reference.name, def, declared_in),
                );
                continue;
            }
            let (mut lower, mut upper) = (reference.lower_bound, reference.upper_bound);
            if !valid_bounds(lower, upper) {
                let key = bound_key(lower, i32::MAX);
                report(
                    errors,
                    &site,
                    key,
                    invalid_bounds(def, &reference.name, lower, upper),
                );
                (lower, upper) = (0, 1);
            }
            let target = match self.names.class(path.file, &reference.type_name) {
                Lookup::One(target) => target,
                Lookup::NotImported(found) => {
                    let error = ModelError::NotImported {
                        name: reference.type_name.clone(),
                        file: self.names.class_file(found),
                    };
                    report(errors, &site, "type", error);
                    continue;
                }
                Lookup::Ambiguous(candidates) => {
                    let error = ModelError::AmbiguousName {
                        name: reference.type_name.clone(),
                        candidates: decls.class_full_names(&candidates),
                    };
                    report(errors, &site, "type", error);
                    continue;
                }
                Lookup::Unknown => {
                    let error = ModelError::UnknownType {
                        type_name: reference.type_name.clone(),
                        class: def.name.clone(),
                        feature: reference.name.clone(),
                    };
                    report(errors, &site, "type", error);
                    continue;
                }
            };
            let Ok(position_in_layout) = u16::try_from(references.len()) else {
                let error = ModelError::TooLarge { what: "references" };
                report(errors, &site, "name", error);
                continue;
            };
            let ref_id = RefId {
                owner: id,
                index: position_in_layout,
            };
            references.push(Reference {
                name: reference.name.clone(),
                id: ref_id,
                target,
                many: upper != 1,
                // -1 (unbounded) does not convert; the bounds were checked above.
                upper_bound: usize::try_from(upper).ok(),
                // Not negative: the bounds were checked above.
                lower_bound: usize::try_from(lower).unwrap_or(0),
                containment: reference.containment,
                ordered: reference.ordered,
            });
            own.references[position] = Some(ref_id);
        }
        (
            Layout {
                attributes,
                references,
            },
            own,
        )
    }

    /// Looks up a type name: the way its values are stored, with the facets of its data type.
    /// `name` is written in `file`, whose scope it is looked up in.
    fn resolve_type(&self, file: usize, name: &str) -> Resolution {
        match self.names.type_entry(file, name) {
            Lookup::Unknown => Resolution::Unknown,
            Lookup::NotImported(entry) => Resolution::NotImported(self.names.type_file(entry)),
            Lookup::Ambiguous(candidates) => {
                Resolution::Ambiguous(self.decls.type_names(&candidates))
            }
            Lookup::One(TypeEntry::Base(base)) => Resolution::Type((base, None)),
            Lookup::One(TypeEntry::Enum(id)) => Resolution::Type((AttrType::Enum(id), None)),
            Lookup::One(TypeEntry::Data(index)) => match &self.data_types[index] {
                Some(resolved) => Resolution::Type(resolved.clone()),
                None => Resolution::Faulty,
            },
        }
    }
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

/// Chain of ancestors of a class, from the root class down to the class itself; or, if walking
/// up meets a cycle, the classes of the cycle, from the first one met.
fn display_of(index: usize, super_of: &[Option<ClassId>]) -> Result<Vec<ClassId>, Vec<ClassId>> {
    let mut chain = vec![class_id(index)];
    let mut current = super_of[index];
    while let Some(parent) = current {
        if let Some(start) = chain.iter().position(|&c| c == parent) {
            return Err(chain.split_off(start));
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

/// The key in cause of inconsistent bounds: the lower bound if it is negative or above
/// `max_lower` (1 for an attribute), else the upper bound.
fn bound_key(lower: i32, max_lower: i32) -> &'static str {
    if lower < 0 || lower > max_lower {
        "lowerBound"
    } else {
        "upperBound"
    }
}

fn invalid_bounds(class: &ClassDef, feature: &str, lower: i32, upper: i32) -> ModelError {
    ModelError::InvalidBounds {
        class: class.name.clone(),
        feature: feature.to_owned(),
        lower,
        upper,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::metamodel::NameError;
    use crate::validation::Feature;

    fn example(path: &str) -> ModelFile {
        let full = format!("{}/../../examples/{path}", env!("CARGO_MANIFEST_DIR"));
        let text = std::fs::read_to_string(&full).unwrap_or_else(|e| panic!("{full}: {e}"));
        ModelFile::parse(&text).expect("parse")
    }

    /// Builds a model file from the JSON text of its single package.
    fn package(json: &str) -> ModelFile {
        ModelFile::parse(&format!(
            r#"{{ "formatVersion": "0.9", "packages": [ {json} ] }}"#
        ))
        .expect("parse")
    }

    /// The result of a compilation that gives one error at most: that error.
    fn single(result: Result<Model, Vec<ModelError>>) -> Result<Model, ModelError> {
        result.map_err(|mut errors| {
            assert_eq!(errors.len(), 1, "{errors:?}");
            errors.remove(0)
        })
    }

    fn compile_one(json: &str) -> Result<Model, ModelError> {
        single(Model::compile(&[package(json)]))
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
        let model = Model::compile(&[example(
            "../crates/ortelia-model/builtin/metamodel.model.json",
        )])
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
        let model = Model::compile(&[example(
            "../crates/ortelia-model/builtin/metamodel.model.json",
        )])
        .expect("compile the metamodel");
        let classes: Vec<&str> = model.classes().iter().map(Class::name).collect();
        assert_eq!(
            classes,
            [
                "Model",
                "Import",
                "Package",
                "ModelElement",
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
                "In",
                "IsSet",
                "CompareAttributes",
                "InstanceOf",
                "Unique",
                "Among",
                "InValue",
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
        assert_eq!(
            abstract_classes,
            ["ModelElement", "Feature", "Type", "Condition"]
        );
        let id = |name: &str| model.class_id(name).expect(name);
        assert_eq!(model.class(id("BaseType")).super_class(), Some(id("Type")));
    }

    /// Scenario "Imports d'un modèle": `Model.imports`, before `packages`, holds `Import`
    /// objects whose `model` is a required `String`.
    #[test]
    fn metamodel_describes_the_imports() {
        let model = Model::compile(&[example(
            "../crates/ortelia-model/builtin/metamodel.model.json",
        )])
        .expect("compile the metamodel");
        let id = |name: &str| model.class_id(name).expect(name);
        let class = model.class(id("Model"));
        let names: Vec<&str> = class.references().iter().map(|r| r.name()).collect();
        assert_eq!(names, ["imports", "packages"]);
        let imports = &class.references()[0];
        assert!(imports.is_containment());
        assert_eq!(imports.target(), id("Import"));
        assert_eq!(imports.upper_bound(), None);
        let model_attr = model
            .class(id("Import"))
            .attribute("model")
            .expect("Import.model");
        let attr = model.attribute(model_attr);
        assert_eq!(attr.attr_type(), AttrType::String);
        assert!(attr.is_required());
    }

    /// Scenarios "Propriétés de `bornes`", "Chemin à travers une référence" and "Propriété
    /// héritée": the features of the constraints of the metamodel, by name.
    #[test]
    fn features_of_the_metamodel_constraints() {
        let model = Model::compile(&[example(
            "../crates/ortelia-model/builtin/metamodel.model.json",
        )])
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
        let model = Model::compile(&[example(
            "../crates/ortelia-model/builtin/metamodel.model.json",
        )])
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
            "In",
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
        let in_class = model.class(id("In"));
        let path = in_class.attribute("path").expect("path");
        assert!(model.attribute(path).is_required());
        let values = model.reference(in_class.reference("values").expect("values"));
        assert!(values.is_containment() && values.is_many() && values.is_required());
        assert_eq!(values.target(), id("InValue"));
        let value = model
            .class(id("InValue"))
            .attribute("value")
            .expect("value");
        assert!(model.attribute(value).is_required());
        let op = model.class(id("Compare")).attribute("op").expect("op");
        let compare_op = model.enum_id("CompareOp").expect("CompareOp");
        assert_eq!(model.attribute(op).attr_type(), AttrType::Enum(compare_op));
        let literals: Vec<&str> = model
            .enum_type(compare_op)
            .literals()
            .iter()
            .map(String::as_str)
            .collect();
        assert_eq!(
            literals,
            [
                "EQ",
                "NE",
                "LT",
                "LE",
                "GT",
                "GE",
                "CONTAINS",
                "STARTS_WITH"
            ]
        );
        // The same names and order as the operators of the conditions.
        assert_eq!(
            literals,
            crate::condition::CompareOp::ALL.map(crate::condition::CompareOp::name)
        );
    }

    /// Scenario "Littéraux contenus par leur énuméré".
    #[test]
    fn literals_are_contained_by_their_enum() {
        let file = example("../crates/ortelia-model/builtin/metamodel.model.json");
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
            .find(|class| class.name == "ModelElement")
            .expect("ModelElement");
        assert_eq!(declared.attributes[0].type_name, "Identifier");
    }

    /// Scenarios "Valeur par défaut" and "Valeur héritée" (`metamodel`, qualified names).
    #[test]
    fn qualified_classes() {
        let model = Model::compile(&[example("annuaire/annuaire.model.json")]).expect("compile");
        assert!(model.classes().iter().all(|class| !class.is_qualified()));
        let model = Model::compile(&[example(
            "../crates/ortelia-model/builtin/metamodel.model.json",
        )])
        .expect("compile");
        let qualified: Vec<&str> = (model.classes().iter())
            .filter(|class| class.is_qualified())
            .map(|class| class.name())
            .collect();
        assert_eq!(
            qualified,
            ["Feature", "Attribute", "Reference", "EnumLiteral"]
        );
        // A subclass cannot come back on it.
        let model = compile_one(
            r#"{ "name": "p", "classes": [
                { "name": "B", "superClass": "A", "qualified": false },
                { "name": "A", "qualified": true }, { "name": "C" } ] }"#,
        )
        .expect("compile");
        let qualified = |name| {
            model
                .class(model.class_id(name).expect(name))
                .is_qualified()
        };
        assert!(qualified("A") && qualified("B") && !qualified("C"));
    }

    /// Scenario "Héritage des éléments".
    #[test]
    fn model_elements_of_the_metamodel() {
        let model = Model::compile(&[example(
            "../crates/ortelia-model/builtin/metamodel.model.json",
        )])
        .expect("compile");
        let id = |name: &str| model.class_id(name).expect(name);
        let element = id("ModelElement");
        assert!(model.class(element).is_abstract());
        let is_element = |name: &str| model.is_subclass_of(id(name), element);
        for name in ["Class", "Feature", "Attribute", "Reference", "EnumLiteral"] {
            assert!(is_element(name), "{name}");
            // The name stays the first attribute: the first key of a file written.
            assert_eq!(model.class(id(name)).attributes()[0].name(), "name");
        }
        for name in ["Package", "Type", "Enum", "DataType", "BaseType"] {
            assert!(!is_element(name), "{name}");
        }
    }

    /// Scenario "Références par nom".
    #[test]
    fn references_by_name() {
        let model = Model::compile(&[example(
            "../crates/ortelia-model/builtin/metamodel.model.json",
        )])
        .expect("compile");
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
            example("../crates/ortelia-model/builtin/metamodel.model.json"),
            example("../crates/ortelia-model/builtin/app.model.json"),
            example("../crates/ortelia-service/builtin/design/editor.model.json"),
        ])
        .expect("compile");
        let id = |name: &str| model.class_id(name).expect(name);
        let reference = |class: &str, name: &str| {
            let class = model.class(id(class));
            model.reference(class.reference(name).expect(name))
        };
        for (class, name, target, many) in [
            ("Workspace", "model", "Model", false),
            ("Workspace", "application", "Application", false),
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
        let editor = example("../crates/ortelia-service/builtin/design/editor.model.json");
        assert!(
            editor.packages[0]
                .classes
                .iter()
                .all(|class| class.name != "BaseType"),
            "BaseType declared by editor.model.json"
        );

        let path = format!(
            "{}/../ortelia-service/builtin/design/base-types.json",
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
        let model = Model::compile(&[example(
            "../crates/ortelia-model/builtin/metamodel.model.json",
        )])
        .expect("compile");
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
        let geo = package(
            r#"{ "name": "geo", "classes": [ { "name": "Point" }, { "name": "Point" } ] }"#,
        );
        let error = single(Model::compile(&[geo])).expect_err("duplicate");
        assert_eq!(
            error,
            ModelError::DuplicateClass {
                name: "geo.Point".into()
            }
        );
        assert!(error.to_string().contains("Point"));
    }

    /// Two packages `geo` and `dessin`, each with a class `Point`, and a class `Figure` whose
    /// reference `point` has for type `point_type`.
    fn two_points(point_type: &str) -> Vec<ModelFile> {
        let geo = package(r#"{ "name": "geo", "classes": [ { "name": "Point" } ] }"#);
        let dessin = package(&format!(
            r#"{{ "name": "dessin", "classes": [ {{ "name": "Point" }},
                {{ "name": "Figure", "references": [
                    {{ "name": "point", "type": "{point_type}" }} ] }} ] }}"#
        ));
        vec![geo, dessin]
    }

    /// Scenario "Classes de même nom dans deux packages".
    #[test]
    fn classes_of_a_same_name_in_two_packages() {
        for (written, package) in [("geo.Point", 0), ("dessin.Point", 1)] {
            let model = Model::compile(&two_points(written)).expect("compile");
            let figure = model.class(model.class_id("Figure").expect("Figure"));
            let point = model.reference(figure.reference("point").expect("point"));
            assert_eq!(point.target(), ClassId(package), "{written}");
            assert_eq!(model.full_name(point.target()), written);
            // A homonym: the written name of each class is qualified.
            assert_eq!(model.class_name(point.target()), written);
        }
        let model = Model::compile(&two_points("geo.Point")).expect("compile");
        assert_eq!(model.class_name(ClassId(2)), "Figure");
        assert_eq!(model.find_class("dessin.Figure"), Ok(ClassId(2)));
        assert_eq!(
            model.find_class("Point"),
            Err(NameError::Ambiguous(vec![
                "dessin.Point".into(),
                "geo.Point".into()
            ]))
        );
        assert_eq!(model.find_class("Inconnue"), Err(NameError::Unknown));
        assert_eq!(model.class_id("Point"), None);
    }

    /// Scenario "Nom ambigu" (`metamodel`), and "Deux classes de même nom" (`qualified-names`).
    #[test]
    fn an_ambiguous_name_is_an_error_on_its_key() {
        let compiled = compile(&two_points("Point"), &[]);
        let expected = ModelError::AmbiguousName {
            name: "Point".into(),
            candidates: vec!["dessin.Point".into(), "geo.Point".into()],
        };
        assert_eq!(errors_of(&compiled), [&expected]);
        assert_eq!(compiled.errors[0].key, Some("type"));
        assert!(matches!(
            compiled.errors[0].site,
            Site::Feature {
                list: FeatureList::References,
                index: 0,
                ..
            }
        ));
        let message = expected.to_string();
        for part in ["`Point`", "`dessin.Point`", "`geo.Point`"] {
            assert!(message.contains(part), "{message}");
        }

        // A super class, then the type of an attribute and the base type of a data type.
        let super_class = package(
            r#"{ "name": "p", "packages": [
                { "name": "a", "classes": [ { "name": "X" } ],
                  "enums": [ { "name": "E", "literals": [ { "name": "L" } ] } ],
                  "dataTypes": [ { "name": "Texte", "baseType": "String" } ] },
                { "name": "b", "classes": [ { "name": "X" } ],
                  "enums": [ { "name": "E", "literals": [ { "name": "L" } ] } ],
                  "dataTypes": [ { "name": "Texte", "baseType": "String" } ] } ],
              "classes": [ { "name": "Y", "superClass": "X",
                  "attributes": [ { "name": "e", "type": "E" }, { "name": "t", "type": "b.Texte" } ] } ],
              "dataTypes": [ { "name": "Code", "baseType": "Texte" } ] }"#,
        );
        let compiled = compile(&[super_class], &[]);
        let found: Vec<(Option<&str>, &ModelError)> = compiled
            .errors
            .iter()
            .map(|error| (error.key, &error.error))
            .collect();
        let ambiguous = |name: &str, candidates: [&str; 2]| ModelError::AmbiguousName {
            name: name.into(),
            candidates: candidates.map(String::from).to_vec(),
        };
        assert_eq!(
            found,
            [
                (
                    Some("baseType"),
                    &ambiguous("Texte", ["p.a.Texte", "p.b.Texte"])
                ),
                (Some("superClass"), &ambiguous("X", ["p.a.X", "p.b.X"])),
                (Some("type"), &ambiguous("E", ["p.a.E", "p.b.E"])),
            ]
        );
        // The qualified type resolves.
        let model = &compiled.model;
        let y = model.class(model.class_id("Y").expect("Y"));
        assert_eq!(names(y), ["t"]);
        assert_eq!(
            model.find_enum("E"),
            Err(NameError::Ambiguous(vec!["p.a.E".into(), "p.b.E".into()]))
        );
        let b_e = model.find_enum("b.E").expect("b.E");
        assert_eq!(model.enum_full_name(b_e), "p.b.E");
        assert_eq!(model.enum_name(b_e), "b.E");
    }

    /// Scenario "Type de donnée nommé comme un type de base".
    #[test]
    fn a_data_type_named_like_a_base_type() {
        let annuaire = package(
            r#"{ "name": "annuaire",
                "dataTypes": [ { "name": "String", "baseType": "String", "maxLength": 3 } ],
                "classes": [ { "name": "Personne", "attributes": [
                    { "name": "nom", "type": "String" },
                    { "name": "code", "type": "annuaire.String" } ] } ] }"#,
        );
        let model = Model::compile(&[annuaire]).expect("compile");
        let person = model.class(model.class_id("Personne").expect("Personne"));
        let nom = model.attribute(person.attribute("nom").expect("nom"));
        assert_eq!(
            (nom.attr_type(), nom.facets().is_none()),
            (AttrType::String, true)
        );
        let code = model.attribute(person.attribute("code").expect("code"));
        assert_eq!(code.facets().and_then(|f| f.max_length()), Some(3));
    }

    /// Scenario "Packages imbriqués" (`qualified-names`).
    #[test]
    fn nested_packages_make_the_full_name() {
        let rh = package(
            r#"{ "name": "rh", "packages": [ { "name": "paie", "classes": [
                { "name": "Bulletin" } ] } ],
              "classes": [ { "name": "Salarie", "references": [
                { "name": "bulletins", "type": "paie.Bulletin", "upperBound": -1 } ] } ] }"#,
        );
        let model = Model::compile(&[rh]).expect("compile");
        let bulletin = model.find_class("rh.paie.Bulletin").expect("Bulletin");
        assert_eq!(model.full_name(bulletin), "rh.paie.Bulletin");
        assert_eq!(model.class_name(bulletin), "Bulletin");
        assert_eq!(model.find_class("paie.Bulletin"), Ok(bulletin));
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
        "message": "contrainte-bornes",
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
        assert_eq!(bounds.message(), Some("contrainte-bornes"));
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
        let text = format!(
            r#"{{ "formatVersion": "0.9", "packages": [ {} ] }}"#,
            bounded(&BOUNDS.replace("upperBound\"", "upperBond\""), "")
        );
        let errors =
            Model::load_texts("a.model.json", &[("a.model.json", &text)]).expect_err("upperBond");
        assert_eq!(errors.len(), 1, "{errors:?}");
        let message = errors[0].to_string();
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
            r#"{{ "formatVersion": "0.9", "packages": [ {} ] }}"#,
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

    // --- Tolerant compilation ---

    /// Compiles one package, tolerantly.
    fn partial(json: &str) -> Compiled {
        compile(&[package(json)], &[])
    }

    /// The errors of a compilation, without their sites.
    fn errors_of(compiled: &Compiled) -> Vec<&ModelError> {
        compiled.errors.iter().map(|error| &error.error).collect()
    }

    /// The position of the declaration at `index` in the single package of a test file.
    fn decl(index: usize) -> DeclPath {
        DeclPath {
            file: 0,
            packages: vec![0],
            index,
        }
    }

    /// Scenario "Deux erreurs dans deux classes".
    #[test]
    fn two_errors_in_two_classes() {
        let compiled = partial(
            r#"{ "name": "p", "classes": [
                { "name": "A", "attributes": [ { "name": "x", "type": "Entier" } ] },
                { "name": "B", "attributes": [ { "name": "y", "type": "Reel" } ] } ] }"#,
        );
        let messages: Vec<String> = errors_of(&compiled)
            .iter()
            .map(ToString::to_string)
            .collect();
        assert_eq!(messages.len(), 2, "{messages:?}");
        assert!(messages[0].contains('A') && messages[0].contains("Entier"));
        assert!(messages[1].contains('B') && messages[1].contains("Reel"));
    }

    /// Scenario "Attribut au type inconnu écarté".
    #[test]
    fn attribute_of_an_unknown_type_left_out() {
        let compiled = partial(
            r#"{ "name": "p", "classes": [ { "name": "Personne", "attributes": [
                { "name": "nom", "type": "String" }, { "name": "age", "type": "Entier" } ] } ] }"#,
        );
        assert_eq!(
            errors_of(&compiled),
            [&ModelError::UnknownType {
                type_name: "Entier".into(),
                class: "Personne".into(),
                feature: "age".into()
            }]
        );
        let model = &compiled.model;
        let person = model.class(model.class_id("Personne").expect("Personne"));
        assert_eq!(names(person), ["nom"]);
    }

    /// Scenario "Super-classe inconnue ignorée".
    #[test]
    fn unknown_super_class_ignored() {
        let compiled = partial(
            r#"{ "name": "p", "classes": [ { "name": "Releve", "superClass": "Inconnue",
                "attributes": [ { "name": "valeur", "type": "Float" } ] } ] }"#,
        );
        assert_eq!(
            errors_of(&compiled),
            [&ModelError::UnknownSuperClass {
                class: "Releve".into(),
                super_class: "Inconnue".into()
            }]
        );
        let model = &compiled.model;
        let releve = model.class(model.class_id("Releve").expect("Releve"));
        assert_eq!(releve.super_class(), None);
        assert_eq!(names(releve), ["valeur"]);
    }

    /// Scenario "Cycle d'héritage coupé".
    #[test]
    fn inheritance_cycle_broken() {
        let compiled = partial(
            r#"{ "name": "p", "classes": [ { "name": "A", "superClass": "B" },
                                            { "name": "B", "superClass": "A" } ] }"#,
        );
        assert_eq!(
            errors_of(&compiled),
            [&ModelError::InheritanceCycle {
                classes: vec!["A".into(), "B".into(), "A".into()]
            }]
        );
        let model = &compiled.model;
        for name in ["A", "B"] {
            let class = model.class(model.class_id(name).expect(name));
            assert_eq!(class.super_class(), None, "{name}");
        }
        assert!(
            !model
                .class(model.class_id("A").expect("A"))
                .has_subclasses()
        );
    }

    /// A class whose chain leads into a cycle keeps its super class; the cycle is reported once.
    #[test]
    fn class_leading_into_a_cycle() {
        let compiled = partial(
            r#"{ "name": "p", "classes": [ { "name": "C", "superClass": "A" },
                                            { "name": "A", "superClass": "B" },
                                            { "name": "B", "superClass": "A" } ] }"#,
        );
        assert_eq!(compiled.errors.len(), 1, "{:?}", compiled.errors);
        assert_eq!(compiled.errors[0].site, Site::Class(decl(1)));
        let model = &compiled.model;
        let c = model.class(model.class_id("C").expect("C"));
        assert_eq!(c.super_class(), model.class_id("A"));
    }

    /// Scenario "Contrainte fautive écartée".
    #[test]
    fn faulty_constraint_left_out() {
        let compiled = partial(
            r#"{ "name": "p", "classes": [ { "name": "Personne",
                "attributes": [ { "name": "nom", "type": "String" } ],
                "constraints": [
                    { "name": "ageConnu", "condition": { "_type_": "IsSet", "path": "age" } },
                    { "name": "nomConnu", "condition": { "_type_": "IsSet", "path": "nom" } } ] } ] }"#,
        );
        assert_eq!(compiled.errors.len(), 1, "{:?}", compiled.errors);
        let message = compiled.errors[0].error.to_string();
        for part in ["Personne", "ageConnu", "age"] {
            assert!(message.contains(part), "{part}: {message}");
        }
        let model = &compiled.model;
        let person = model.class_id("Personne").expect("Personne");
        let constraints: Vec<&str> = model.constraints_of(person).map(Constraint::name).collect();
        assert_eq!(constraints, ["nomConnu"]);
    }

    /// Scenario "Classe en double".
    #[test]
    fn duplicate_class_keeps_the_first() {
        let first = package(
            r#"{ "name": "a", "classes": [ { "name": "Point",
                "attributes": [ { "name": "x", "type": "Int" } ] } ] }"#,
        );
        // The same package in a second file: the same full name.
        let second = package(r#"{ "name": "a", "classes": [ { "name": "Point" } ] }"#);
        let compiled = compile(&[first, second], &[]);
        assert_eq!(
            errors_of(&compiled),
            [&ModelError::DuplicateClass {
                name: "a.Point".into()
            }]
        );
        assert_eq!(
            compiled.errors[0].site,
            Site::Class(DeclPath {
                file: 1,
                packages: vec![0],
                index: 0
            })
        );
        let model = &compiled.model;
        let point = model.class(model.class_id("Point").expect("Point"));
        assert_eq!(point.id(), ClassId(0));
        assert_eq!(names(point), ["x"]);
    }

    /// Scenario "Pas d'erreur en cascade".
    #[test]
    fn no_cascade() {
        let compiled = partial(
            r#"{ "name": "p", "classes": [
                { "name": "Releve", "superClass": "Inconnue" },
                { "name": "Station", "references": [
                    { "name": "releves", "type": "Releve", "upperBound": -1 } ] } ] }"#,
        );
        assert_eq!(compiled.errors.len(), 1, "{:?}", compiled.errors);
        // A faulty data type: its error only, not one per attribute of that type.
        let compiled = partial(
            r#"{ "name": "p", "dataTypes": [ { "name": "Code", "baseType": "Texte" } ],
                "classes": [ { "name": "A", "attributes": [
                    { "name": "a", "type": "Code" }, { "name": "b", "type": "Code" } ] } ] }"#,
        );
        assert_eq!(compiled.errors.len(), 1, "{:?}", compiled.errors);
        let model = &compiled.model;
        assert!(model.class(ClassId(0)).attributes().is_empty());
        // A second identifier loses its role: the subclass does not report it again.
        let compiled = partial(
            r#"{ "name": "p", "classes": [
                { "name": "A", "attributes": [
                    { "name": "code", "type": "String", "identifier": true },
                    { "name": "nom", "type": "String", "identifier": true } ] },
                { "name": "B", "superClass": "A" } ] }"#,
        );
        assert_eq!(compiled.errors.len(), 1, "{:?}", compiled.errors);
        let model = &compiled.model;
        let code = model.class(ClassId(0)).attribute("code");
        assert_eq!(model.class(ClassId(1)).identifier(), code);
    }

    /// Invalid bounds give way to the default ones; an invalid default value and an invalid
    /// pattern are ignored; a duplicate feature, literal or constraint is left out.
    #[test]
    fn faulty_elements_in_the_partial_model() {
        let compiled = partial(
            r#"{ "name": "p",
                "dataTypes": [ { "name": "Code", "baseType": "String", "pattern": "[A-Z",
                                 "maxLength": 3 } ],
                "enums": [ { "name": "E", "literals": [ { "name": "X" }, { "name": "X" } ] } ],
                "classes": [ { "name": "A",
                    "attributes": [
                        { "name": "n", "type": "Int", "lowerBound": 2, "defaultValue": "deux" },
                        { "name": "n", "type": "String" },
                        { "name": "c", "type": "Code" } ],
                    "references": [ { "name": "r", "type": "A", "lowerBound": 3, "upperBound": 2 } ],
                    "constraints": [
                        { "name": "k", "condition": { "_type_": "IsSet", "path": "n" } },
                        { "name": "k", "condition": { "_type_": "IsSet", "path": "c" } } ] } ] }"#,
        );
        assert_eq!(compiled.errors.len(), 7, "{:#?}", compiled.errors);
        let model = &compiled.model;
        let a = model.class(ClassId(0));
        assert_eq!(names(a), ["n", "c"]);
        let n = model.attribute(a.attribute("n").expect("n"));
        assert!(!n.is_required());
        assert_eq!(n.attr_type(), AttrType::Int);
        assert_eq!(model.default_value(n.id()), None);
        let code = model
            .attribute(a.attribute("c").expect("c"))
            .facets()
            .expect("facets");
        assert_eq!(
            (code.pattern().is_none(), code.max_length()),
            (true, Some(3))
        );
        let r = model.reference(a.reference("r").expect("r"));
        assert_eq!((r.lower_bound(), r.is_many()), (0, false));
        assert_eq!(model.enum_type(EnumId(0)).literals(), ["X"]);
        assert_eq!(model.constraints().len(), 1);
    }

    /// The site and the key of each error: the declaration in cause, by its position, and the
    /// key of the file; in the order of the passes.
    #[test]
    fn sites_of_the_errors() {
        let compiled = partial(
            r#"{ "name": "p",
                "packages": [ { "name": "q", "classes": [
                    { "name": "Q", "superClass": "Inconnue" } ] } ],
                "dataTypes": [ { "name": "Code", "baseType": "Texte" },
                               { "name": "Motif", "baseType": "String", "pattern": "[" },
                               { "name": "Code", "baseType": "String" } ],
                "enums": [ { "name": "E", "literals": [ { "name": "X" }, { "name": "X" } ] } ],
                "classes": [
                    { "name": "A",
                      "attributes": [
                        { "name": "id", "type": "Int", "identifier": true },
                        { "name": "id", "type": "String" },
                        { "name": "t", "type": "Inconnu" },
                        { "name": "m", "type": "String", "upperBound": -1 },
                        { "name": "b", "type": "String", "lowerBound": -1 },
                        { "name": "d", "type": "Int", "defaultValue": "x" },
                        { "name": "id2", "type": "String", "identifier": true } ],
                      "references": [
                        { "name": "s", "type": "S", "containment": false },
                        { "name": "a", "type": "A", "containment": false },
                        { "name": "u", "type": "A", "upperBound": 0 } ],
                      "constraints": [
                        { "name": "k", "condition": { "_type_": "IsSet", "path": "id" } },
                        { "name": "k", "condition": { "_type_": "IsSet", "path": "id" } },
                        { "name": "n", "condition": { "_type_": "And", "conditions": [
                            { "_type_": "IsSet", "path": "id" },
                            { "_type_": "Not", "condition":
                                { "_type_": "CompareAttributes", "path": "id", "op": "EQ",
                                  "other": "inconnu" } } ] } },
                        { "name": "v", "condition": { "_type_": "Compare", "path": "d",
                                                      "op": "LT", "value": "x" } } ] },
                    { "name": "S" },
                    { "name": "A" } ] }"#,
        );
        // The name of the variant of each error.
        let found: Vec<(Site, Option<&str>, String)> = compiled
            .errors
            .iter()
            .map(|error| {
                let debug = format!("{:?}", error.error);
                let kind = debug
                    .split([' ', '{'])
                    .next()
                    .unwrap_or_default()
                    .to_owned();
                (error.site.clone(), error.key, kind)
            })
            .collect();
        let feature = |list, index| Site::Feature {
            class: decl(0),
            list,
            index,
        };
        let attribute = |index| feature(FeatureList::Attributes, index);
        let reference = |index| feature(FeatureList::References, index);
        let condition = |constraint, location: &str| Site::Condition {
            class: decl(0),
            constraint,
            location: location.to_owned(),
        };
        let nested = Site::Class(DeclPath {
            file: 0,
            packages: vec![0, 0],
            index: 0,
        });
        let expected = [
            (Site::Class(decl(2)), "name", "DuplicateClass"),
            (Site::DataType(decl(2)), "name", "DuplicateType"),
            (Site::DataType(decl(0)), "baseType", "DataTypeBase"),
            (Site::DataType(decl(1)), "pattern", "InvalidPattern"),
            (nested, "superClass", "UnknownSuperClass"),
            (attribute(1), "name", "DuplicateFeature"),
            (attribute(2), "type", "UnknownType"),
            (attribute(3), "upperBound", "MultiValuedAttribute"),
            (attribute(4), "lowerBound", "InvalidBounds"),
            (attribute(6), "identifier", "DuplicateIdentifier"),
            (reference(2), "upperBound", "InvalidBounds"),
            (reference(0), "type", "TargetWithoutIdentifier"),
            (reference(1), "type", "IdentifierNotText"),
            (
                Site::Literal {
                    enumeration: decl(0),
                    index: 1,
                },
                "name",
                "DuplicateLiteral",
            ),
            (
                Site::Constraint {
                    class: decl(0),
                    index: 1,
                },
                "name",
                "DuplicateConstraint",
            ),
            (
                condition(2, "condition.conditions[1].condition"),
                "other",
                "Constraint",
            ),
            (condition(3, "condition"), "value", "Constraint"),
            (attribute(5), "defaultValue", "InvalidDefaultValue"),
        ];
        let expected: Vec<(Site, Option<&str>, String)> = expected
            .into_iter()
            .map(|(site, key, kind)| (site, Some(key), kind.to_owned()))
            .collect();
        assert_eq!(found, expected);
    }

    /// A model too large stops the compilation: one error, about the whole model.
    #[test]
    fn too_large() {
        let classes: Vec<String> = (0..=MAX_DECLARATIONS)
            .map(|i| format!(r#"{{ "name": "C{i}" }}"#))
            .collect();
        let compiled = partial(&format!(
            r#"{{ "name": "p", "classes": [ {} ] }}"#,
            classes.join(",")
        ));
        assert_eq!(compiled.errors.len(), 1);
        assert_eq!(compiled.errors[0].site, Site::Model);
        assert!(compiled.model.classes().is_empty());
    }

    /// The steps of a location, and the condition they lead to.
    #[test]
    fn locations_of_the_conditions() {
        assert_eq!(
            location_steps("condition.conditions[1].condition"),
            Some(vec![
                ("condition", None),
                ("conditions", Some(1)),
                ("condition", None)
            ])
        );
        assert_eq!(location_steps("condition.conditions[x]"), None);
    }
}
