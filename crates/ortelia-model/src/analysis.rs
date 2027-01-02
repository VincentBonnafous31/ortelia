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

use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use crate::condition::{
    AmongDef, CompareAttributesDef, CompareDef, CompareOp, ConditionDef, ConditionListDef,
    CycleDef, InDef, InValueDef, InstanceOfDef, IsSetDef, NotDef, UniqueDef,
};
use crate::elements::{Element, ModelElements};
use crate::metamodel::builtin::{self, BuiltinModel};
use crate::metamodel::file::{
    AttributeDef, ClassDef, ConstraintDef, DataTypeDef, EnumDef, ImportDef, LiteralDef, PackageDef,
    ReferenceDef, Severity, UnitFromDef,
};
use crate::metamodel::{
    AttrType, ClassId, CompileError, Coordinate, DeclPath, FeatureList, FileInfo,
    MODEL_FORMAT_VERSION, Model, ModelError, ModelFile, ModelLoadErrorKind, Site, compile,
    location_steps,
};
use crate::store::{ObjectId, Store};
use crate::validation::{Feature, Problem, ProblemKind};
use crate::value::Value;

/// Where the imports of the models of the document lead, when the files they import are loaded
/// in the document too (a source of the imported models): given by the service, which reads
/// the files, to the analysis, which reads none.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ImportLinks {
    /// For each object `Import` reached: the object `Model` of the document it designates, or
    /// the error of its loading. An import without model has no entry.
    pub targets: HashMap<ObjectId, Result<ObjectId, ModelLoadErrorKind>>,
    /// The objects `Model` read from a reserved name, with that name.
    pub builtin: HashMap<ObjectId, BuiltinModel>,
    /// The name of the file of each object `Model` loaded, as the imports wrote it: the
    /// messages cite the file that declares a name not imported.
    pub names: HashMap<ObjectId, String>,
    /// The objects `Model` whose imports the links follow: the models followed by a source of
    /// the imported models, and the models it loaded. Another model of the document, whose
    /// imports nobody followed, sees all the models of the document, as without links.
    pub covered: HashSet<ObjectId>,
}

impl ImportLinks {
    /// Adds the links of `other`, those of another source of the imported models: the objects
    /// of two sources are distinct.
    pub fn extend(&mut self, other: &ImportLinks) {
        self.targets.extend(other.targets.clone());
        self.builtin.extend(&other.builtin);
        self.names.extend(other.names.clone());
        self.covered.extend(&other.covered);
    }
}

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
    classes: Arc<HashMap<ObjectId, ClassId>>,
    /// With links: for each model of the document, the models of the document it sees, itself
    /// included. `None` without links: every model sees every other one.
    visible: Option<HashMap<ObjectId, Vec<ObjectId>>>,
    whole: Option<EditedModel>,
}

/// The models of a document compiled without error, with what tells them from another state of
/// the same document: what the preview of an application follows.
#[derive(Debug, Clone)]
pub struct EditedModel {
    pub model: Arc<Model>,
    /// The objects of the document that declare the elements of `model`.
    pub elements: Arc<ModelElements>,
    /// The models of the document as model files, in the order of the document: two states of
    /// the document that declare the same thing have equal files.
    pub files: Arc<[ModelFile]>,
}

impl Analysis {
    /// The model compiled, when the compilation met no error: no declaration compiled is left
    /// out of it. `None` after an error, even in an import, or without model in the document.
    pub fn whole(&self) -> Option<&EditedModel> {
        self.whole.as_ref()
    }

    /// The class of the partial model compiled from the object `Class` `obj` of the document;
    /// `None` for another object, or one that the conversion left out (a class without name).
    /// By the object, not by its name: a class renamed in a working copy keeps its class.
    pub fn class_of_object(&self, obj: ObjectId) -> Option<ClassId> {
        self.classes.get(&obj).copied()
    }

    /// The class of the partial model compiled from each object `Class` of the document that the
    /// conversion kept (see [`Analysis::class_of_object`]).
    pub fn classes(&self) -> &Arc<HashMap<ObjectId, ClassId>> {
        &self.classes
    }

    /// The number of problems of the compilation.
    pub fn problem_count(&self) -> usize {
        self.problems.values().map(Vec::len).sum()
    }

    /// `true` if `target` may be designated from `from`: one of the two is in no model of
    /// Ortelia, or the model of `target` is one that the model of `from` sees (itself, or a
    /// model its imports designate). Always without links, and from a model they do not cover. The cost is the depth of the two
    /// objects.
    pub fn visible(&self, store: &Store, from: ObjectId, target: ObjectId) -> bool {
        self.visible_from(store, from).sees(store, target)
    }

    /// The models that the model of `from` sees, found once to test many targets
    /// ([`VisibleModels::sees`]).
    pub fn visible_from(&self, store: &Store, from: ObjectId) -> VisibleModels<'_> {
        let models = (self.visible.as_ref())
            .zip(model_of(store, from))
            .and_then(|(visible, from)| visible.get(&from));
        VisibleModels(models.map(Vec::as_slice))
    }
}

/// The models that one model sees ([`Analysis::visible_from`]); all of them when `None`.
#[derive(Debug, Clone, Copy)]
pub struct VisibleModels<'a>(Option<&'a [ObjectId]>);

impl VisibleModels<'_> {
    /// `true` if `target` may be designated: it is in no model of Ortelia, or in a model seen.
    pub fn sees(&self, store: &Store, target: ObjectId) -> bool {
        let Some(models) = self.0 else {
            return true;
        };
        model_of(store, target).is_none_or(|target| models.contains(&target))
    }
}

/// The model of Ortelia that holds `obj`, or is it: its first container, from itself, of the
/// class `Model` of the metamodel built into Ortelia or of a subclass.
fn model_of(store: &Store, obj: ObjectId) -> Option<ObjectId> {
    let model = store.model();
    let model_class = model.model_walk().model_class?;
    let mut current = obj;
    loop {
        if model.is_subclass_of(store.class_of(current), model_class) {
            return Some(current);
        }
        current = store.container(current)?.0;
    }
}

/// Analyses the models of Ortelia held by the document of `store`: compiles them together, and
/// attaches each error to its object. Nothing to do for a document without such a model. Each
/// model of the document sees every model of the document: see [`analyze_with`].
pub fn analyze(store: &Store) -> Analysis {
    analyze_with(store, None)
}

/// Analyses the models of Ortelia held by the document of `store`, as [`analyze`] does. With
/// `links`, where the imports lead (the models imported, loaded in the document), each model of
/// the document sees only itself and the models its imports designate, as at the opening of an
/// application; an import whose model could not be loaded has a problem; a model read from a
/// reserved name is compiled as that built-in model, which is not added again.
pub fn analyze_with(store: &Store, links: Option<&ImportLinks>) -> Analysis {
    let models = models_of(store);
    if models.is_empty() {
        return Analysis::default();
    }
    let reader = Reader::new(store);
    let (documents, origins): (Vec<ModelFile>, Vec<Origins>) =
        models.iter().map(|&model| reader.model_file(model)).unzip();
    let mut problems: HashMap<ObjectId, Vec<Problem>> = HashMap::new();
    let mut add = |object: ObjectId, feature: Option<Feature>, kind: ProblemKind| {
        problems.entry(object).or_default().push(Problem {
            object,
            feature,
            position: 0,
            severity: Severity::Error,
            kind,
        });
    };
    let imports = BuiltinImports::of(store, &models, &documents, &origins, links, &mut add);
    // For each model of the document that the links cover: the models of the document it
    // sees, itself and those its imports designate, by their indices; `None` for the others.
    let seen: Vec<Option<Vec<usize>>> = (models.iter().enumerate())
        .map(|(index, model)| {
            links
                .filter(|links| links.covered.contains(model))
                .map(|_| {
                    std::iter::once(index)
                        .chain(imports.documents_of[index].iter().copied())
                        .collect()
                })
        })
        .collect();
    let visible = links.map(|_| {
        (models.iter().zip(&seen))
            .filter_map(|(&model, seen)| {
                let seen = seen.as_ref()?;
                Some((model, seen.iter().map(|&d| models[d]).collect()))
            })
            .collect()
    });
    // The built-in models imported first, then the models of the document.
    let builtin_count = imports.models.len();
    let mut files = Vec::with_capacity(builtin_count + documents.len());
    let mut info = Vec::with_capacity(builtin_count + documents.len());
    for model in &imports.models {
        files.push(model.file().clone());
        info.push(FileInfo {
            name: model.name().to_owned(),
            builtin: Some(*model),
            // Itself and the built-in models it imports, as any model file.
            scope: Some(
                std::iter::once(*model)
                    .chain(model.imports())
                    .filter_map(|seen| imports.models.iter().position(|&m| m == seen))
                    .collect(),
            ),
        });
    }
    // Without links, a model of the document sees the models of the document, which may be the
    // files it imports (the analysis does not follow those); with links, itself and the models
    // its imports designate. And the built-in models it imports, outside the document.
    let all_documents: Vec<usize> = (builtin_count..builtin_count + documents.len()).collect();
    // The classes of the built-in models outside the document, compiled first: they have no
    // object in the document.
    let builtin_classes: usize = imports.models.iter().map(|m| class_count(m.file())).sum();
    for (index, file) in documents.into_iter().enumerate() {
        let model = models[index];
        let mut scope = match &seen[index] {
            None => all_documents.clone(),
            Some(seen) => seen.iter().map(|d| builtin_count + d).collect(),
        };
        scope.extend(&imports.of_document[index]);
        let builtin = links.and_then(|links| links.builtin.get(&model));
        let name = match builtin {
            Some(builtin) => builtin.name().to_owned(),
            None => (links.and_then(|links| links.names.get(&model)))
                .cloned()
                .unwrap_or_default(),
        };
        files.push(file);
        info.push(FileInfo {
            name,
            builtin: builtin.copied(),
            scope: Some(scope),
        });
    }
    let compiled = compile(&files, &info);
    let compiled_whole = compiled.errors.is_empty();
    for error in compiled.errors {
        let (object, feature) = locate(store, &origins, builtin_count, &error);
        add(object, feature, ProblemKind::Compile(error.error));
    }
    // The compilation numbers the classes in the order of their declarations: file by file,
    // and in each package its classes, then those of its nested packages.
    let (class_origins, enum_origins) = declarations(&origins);
    // The classes of the built-in models, compiled first, have no object in the document.
    let compiled_classes = &compiled.model.classes()[builtin_classes..];
    let classes = (class_origins.iter().map(|class| class.object))
        .zip(compiled_classes.iter().map(|class| class.id()))
        .collect();
    let model = Arc::new(compiled.model);
    // An import that leads nowhere is an error too, though the compilation does not see it.
    let whole = (compiled_whole && problems.is_empty()).then(|| EditedModel {
        elements: Arc::new(elements_of(&model, &class_origins, &enum_origins)),
        model: Arc::clone(&model),
        files: files.split_off(builtin_count).into(),
    });
    Analysis {
        model: Some(model),
        problems,
        classes: Arc::new(classes),
        visible,
        whole,
    }
}

/// The declarations of the classes and of the enums of `origins`, in the order in which the
/// compilation numbers them: file by file, and in each package its own, then those of its
/// nested packages.
fn declarations(origins: &[Origins]) -> (Vec<&ClassOrigin>, Vec<&EnumOrigin>) {
    fn collect<'o>(
        origin: &'o PackageOrigin,
        classes: &mut Vec<&'o ClassOrigin>,
        enums: &mut Vec<&'o EnumOrigin>,
    ) {
        classes.extend(&origin.classes);
        enums.extend(&origin.enums);
        for nested in &origin.packages {
            collect(nested, classes, enums);
        }
    }
    let (mut classes, mut enums) = (Vec::new(), Vec::new());
    for origin in origins.iter().flat_map(|file| &file.packages) {
        collect(origin, &mut classes, &mut enums);
    }
    (classes, enums)
}

/// The object of each declaration compiled, from the declarations of the document (see
/// [`declarations`]): the compilation, without error, kept every one, in their order, after
/// those of the built-in models outside the document.
fn elements_of(model: &Model, classes: &[&ClassOrigin], enums: &[&EnumOrigin]) -> ModelElements {
    let builtin_classes = model.classes().len() - classes.len();
    let mut elements = ModelElements::default();
    for (class, origin) in model.classes()[builtin_classes..].iter().zip(classes) {
        elements.insert(Element::Class(class.id()), origin.object);
        // The layout of a class ends with its own features, in the order of its declaration.
        let own = (class.attributes().iter()).filter(|a| a.id().owner() == class.id());
        for (attribute, &object) in own.zip(&origin.attributes) {
            elements.insert(Element::Attribute(attribute.id()), object);
        }
        let own = (class.references().iter()).filter(|r| r.id().owner() == class.id());
        for (reference, &object) in own.zip(&origin.references) {
            elements.insert(Element::Reference(reference.id()), object);
        }
    }
    let builtin_enums = model.enums().len() - enums.len();
    for ((id, _), origin) in model.enums().skip(builtin_enums).zip(enums) {
        elements.insert(Element::Enum(id), origin.object);
        for (index, &literal) in (0..).zip(&origin.literals) {
            elements.insert(Element::Literal(id, index), literal);
        }
    }
    elements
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

/// Where the imports of the models of the document lead.
struct BuiltinImports {
    /// The built-in models imported that are not in the document, and those they import: each
    /// one once, after those it imports.
    models: Vec<BuiltinModel>,
    /// Indexed like the models of the document: the indices in `models` of those it imports.
    of_document: Vec<Vec<usize>>,
    /// Indexed like the models of the document: the indices of the models of the document that
    /// its imports designate, by the links.
    documents_of: Vec<Vec<usize>>,
}

impl BuiltinImports {
    /// The imports of `documents`, the models `models` of the document: an import that the
    /// links lead to a model of the document designates it; one whose model could not be
    /// loaded is reported by `add` on its object; otherwise, an import of a reserved name
    /// designates the built-in model, and one that is no built-in model is reported. An import
    /// of a file without links is not followed: the analysis reads nothing.
    fn of(
        store: &Store,
        models: &[ObjectId],
        documents: &[ModelFile],
        origins: &[Origins],
        links: Option<&ImportLinks>,
        add: &mut impl FnMut(ObjectId, Option<Feature>, ProblemKind),
    ) -> BuiltinImports {
        let mut imports = BuiltinImports {
            models: Vec::new(),
            of_document: Vec::with_capacity(documents.len()),
            documents_of: Vec::with_capacity(documents.len()),
        };
        let feature = |object: ObjectId| {
            let class = store.model().class(store.class_of(object));
            class.feature("model")
        };
        for (file, origin) in documents.iter().zip(origins) {
            let mut seen = Vec::new();
            let mut designated = Vec::new();
            for (import, &object) in file.imports.iter().zip(&origin.imports) {
                match links.and_then(|links| links.targets.get(&object)) {
                    Some(Ok(target)) => {
                        // A model of the document; one that the walk left out falls back on
                        // the reserved name, below.
                        if let Some(index) = models.iter().position(|m| m == target) {
                            designated.push(index);
                            continue;
                        }
                    }
                    Some(Err(kind)) => {
                        add(object, feature(object), ProblemKind::Import(kind.clone()));
                        continue;
                    }
                    None => {}
                }
                if !import.model.starts_with(builtin::PREFIX) {
                    continue;
                }
                let Some(model) = BuiltinModel::by_name(&import.model) else {
                    let error = ModelError::UnknownBuiltin {
                        name: import.model.clone(),
                    };
                    add(object, feature(object), ProblemKind::Compile(error));
                    continue;
                };
                seen.push(imports.add_builtin(model));
            }
            imports.of_document.push(seen);
            imports.documents_of.push(designated);
        }
        imports
    }

    /// The index of `model` in `models`, added after the built-in models it imports if it is
    /// not there yet.
    fn add_builtin(&mut self, model: BuiltinModel) -> usize {
        if let Some(index) = self.models.iter().position(|&m| m == model) {
            return index;
        }
        for imported in model.imports() {
            self.add_builtin(imported);
        }
        self.models.push(model);
        self.models.len() - 1
    }
}

/// The number of classes `file` declares, its nested packages included: the compilation
/// numbers the classes file by file, in the order of their declarations.
fn class_count(file: &ModelFile) -> usize {
    fn in_package(package: &PackageDef) -> usize {
        package.classes.len() + package.packages.iter().map(in_package).sum::<usize>()
    }
    file.packages.iter().map(in_package).sum()
}

/// The object and the feature of the document that an error is about. The files of the
/// compilation are the `builtin_count` built-in models, then the models of the document.
fn locate(
    store: &Store,
    origins: &[Origins],
    builtin_count: usize,
    error: &CompileError,
) -> (ObjectId, Option<Feature>) {
    // An error about the whole compilation, or in a built-in model, goes to the first model.
    let Some(file) = error
        .site
        .file()
        .and_then(|file| file.checked_sub(builtin_count))
    else {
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
    /// The objects of the imports kept, in the order of `ModelFile::imports`.
    imports: Vec<ObjectId>,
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
            Site::UnitFrom { class: path, index } => {
                let attr = class(path).attributes[*index];
                // It was read from this object.
                Reader::new(store).child(attr, "unitFrom").unwrap_or(attr)
            }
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
        // An import without model is left out: the validation reports the value missing.
        let (imports, import_origins) = self.list(model, "imports", |import| {
            Some(ImportDef {
                model: self.text(import, "model")?,
            })
        });
        let file = ModelFile {
            // Not checked by the compilation; a model without one is reported by the validation.
            format_version: self
                .text(model, "formatVersion")
                .unwrap_or_else(|| MODEL_FORMAT_VERSION.to_owned()),
            imports,
            packages,
        };
        let origins = Origins {
            model,
            imports: import_origins,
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
            qualified: self.boolean(class, "qualified").unwrap_or(false),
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
            unique: self.boolean(attr, "unique").unwrap_or(false),
            default_value: self.text(attr, "defaultValue"),
            unit: self.text(attr, "unit"),
            // Without class or path, left out: the validation reports the value missing.
            unit_from: self.child(attr, "unitFrom").and_then(|from| {
                Some(UnitFromDef {
                    of: self.link(from, "of")?,
                    path: self.text(from, "path")?,
                })
            }),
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
                literal: self.text(literal, "literal"),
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
            unit: self.text(data_type, "unit"),
            coordinate: self.literal(data_type, "coordinate").and_then(coordinate),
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

    /// The name that a single non-containment reference designates, as a file writes it: the
    /// written name of its target, or the text an unresolved reference keeps. The written name
    /// fits no other object that the reference may designate, and so no other declaration of
    /// the compilation.
    fn link(&self, obj: ObjectId, name: &str) -> Option<String> {
        let class = self.store.model().class(self.store.class_of(obj));
        let reference = class.reference(name)?;
        self.store
            .link_names(obj, reference)
            .into_iter()
            .next()
            .map(Cow::into_owned)
    }
}

fn coordinate(literal: &str) -> Option<Coordinate> {
    match literal {
        "latitude" => Some(Coordinate::Latitude),
        "longitude" => Some(Coordinate::Longitude),
        _ => None,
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
