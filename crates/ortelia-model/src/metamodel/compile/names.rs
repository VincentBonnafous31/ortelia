//! The names declared by the model files, and what a name designates from a file: its own
//! declarations, then those of the files it imports.

use std::collections::HashMap;

use super::layout::base_type_name;
use super::{DeclPath, FileInfo, class_id, enum_id};
use crate::condition::ConditionErrorKind;
use crate::metamodel::file::{ClassDef, DataTypeDef, EnumDef, PackageDef};
use crate::metamodel::{AttrType, BASE_TYPES, BuiltinModel, ClassId, EnumId, Model, ModelError};
use crate::naming::{NameIndex, Resolved, join};

/// What a type name designates, before data types are reduced to their base type.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum TypeEntry {
    Base(AttrType),
    Enum(EnumId),
    /// Index in the list of data types.
    Data(usize),
}

/// The declarations of all the files, flattened (nested packages included), each with its
/// position and its full name (the names of its packages, then its own) in parallel vectors.
#[derive(Default)]
pub(super) struct Declarations<'f> {
    pub(super) classes: Vec<&'f ClassDef>,
    pub(super) class_paths: Vec<DeclPath>,
    pub(super) class_names: Vec<Vec<&'f str>>,
    /// Parallel to `classes`: the model built into Ortelia that declares the class.
    pub(super) class_builtin: Vec<Option<BuiltinModel>>,
    pub(super) enums: Vec<&'f EnumDef>,
    pub(super) enum_paths: Vec<DeclPath>,
    pub(super) enum_names: Vec<Vec<&'f str>>,
    pub(super) data_types: Vec<&'f DataTypeDef>,
    pub(super) data_type_paths: Vec<DeclPath>,
    pub(super) data_type_names: Vec<Vec<&'f str>>,
}

impl<'f> Declarations<'f> {
    /// Collects the declarations of `package`, whose position is `packages` in `file` and whose
    /// full name is `names` (the names of the packages that contain it, then its own).
    pub(super) fn collect(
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
    pub(super) fn type_names(&self, candidates: &[TypeEntry]) -> Vec<String> {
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
    pub(super) fn class_full_names(&self, candidates: &[ClassId]) -> Vec<String> {
        let mut names: Vec<String> = candidates
            .iter()
            .map(|id| join(&self.class_names[id.index()]))
            .collect();
        names.sort();
        names
    }
}

/// The indexes of the names that the files of a same scope see: the classes and the types that
/// they declare, a duplicate left out (it is not in the global indexes either).
struct Scope<'f> {
    classes: NameIndex<'f, ClassId>,
    types: NameIndex<'f, TypeEntry>,
}

/// A name looked up in the scope of a file.
pub(super) enum Lookup<T> {
    One(T),
    /// Several elements of the scope fit: those of the scope.
    Ambiguous(Vec<T>),
    Unknown,
    /// No element of the scope fits, but a single one of all the files: `T`, declared by a file
    /// that this one does not import.
    NotImported(T),
}

/// The scopes of the files: each distinct one indexed once.
pub(super) struct Scopes<'f> {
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
    pub(super) fn condition_class(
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
pub(super) struct Names<'d, 'f> {
    decls: &'d Declarations<'f>,
    info: &'d [FileInfo],
    classes: &'d NameIndex<'f, ClassId>,
    types: &'d NameIndex<'f, TypeEntry>,
    pub(super) scopes: Scopes<'f>,
}

impl<'d, 'f> Names<'d, 'f> {
    /// Builds the index of each distinct scope once: files of the same scope share it.
    pub(super) fn new(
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
    pub(super) fn class(&self, file: usize, name: &str) -> Lookup<ClassId> {
        lookup(self.scopes.of(file).map(|s| &s.classes), self.classes, name)
    }

    /// The class that `name`, written in `file`, designates; else the error to report, that of
    /// `unknown` if no class has this name.
    pub(super) fn resolve_class(
        &self,
        file: usize,
        name: &str,
        unknown: impl FnOnce() -> ModelError,
    ) -> Result<ClassId, ModelError> {
        match self.class(file, name) {
            Lookup::One(class) => Ok(class),
            Lookup::Ambiguous(candidates) => Err(ModelError::AmbiguousName {
                name: name.to_owned(),
                candidates: self.decls.class_full_names(&candidates),
            }),
            Lookup::NotImported(found) => Err(ModelError::NotImported {
                name: name.to_owned(),
                file: self.class_file(found),
            }),
            Lookup::Unknown => Err(unknown()),
        }
    }

    /// Looks up the type name `name` written in `file`.
    pub(super) fn type_entry(&self, file: usize, name: &str) -> Lookup<TypeEntry> {
        lookup(self.scopes.of(file).map(|s| &s.types), self.types, name)
    }

    /// The name of the file that declares the class `id`.
    pub(super) fn class_file(&self, id: ClassId) -> String {
        file_name(self.info, self.decls.class_paths[id.index()].file)
    }

    /// The name of the file that declares the type `entry` (an enum or a data type: a base
    /// type is in every scope).
    pub(super) fn type_file(&self, entry: TypeEntry) -> String {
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
