//! The metamodel: what the data of an application look like, known only at run time.
//!
//! A model is read from one or more model files ([`file`]), then compiled ([`Model::load`], which
//! names the file in cause in its errors, or [`Model::compile`]) into a form made for fast
//! access:
//! - every class, attribute and reference gets a small identifier, resolved once from its name;
//! - every attribute and reference gets a fixed position in its class, the same in all
//!   subclasses (inherited features come first), so a store can find a value without looking
//!   anything up by name;
//! - a subclass test takes constant time (single inheritance, see [`Model::is_subclass_of`]).

pub mod builtin;
mod compile;
pub mod file;
mod load;

use std::borrow::Cow;
use std::collections::HashMap;
use std::fmt;
use std::sync::{Arc, OnceLock};

use crate::condition::{CheckedCondition, ConditionError};
use crate::json_error::JsonError;
use crate::message::{ToUserMessage, UserMessage};
use crate::naming::{NameIndex, join};
use crate::validation::Feature;
use crate::value::OwnedValue;
use file::Severity;

pub use builtin::BuiltinModel;
pub(crate) use compile::{
    CompileError, DeclPath, FeatureList, FileInfo, Site, compile, location_steps,
};
pub use file::ModelFile;
pub use load::{GraphFile, ImportGraph, ImportOutcome, ReadError, ReadFile, Reader};

/// Identifier of a class in a compiled [`Model`].
///
/// A *newtype*: a `u16` wrapped in its own type, so that a class identifier cannot be mixed up
/// with another small integer, as two C `typedef`s could be.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ClassId(u16);

impl ClassId {
    /// Position of the class in [`Model::classes`].
    pub fn index(self) -> usize {
        usize::from(self.0)
    }
}

/// Identifier of an enum in a compiled [`Model`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EnumId(u16);

/// Identifier of an attribute: the class that declares it, and its position in the layout of
/// that class and of all its subclasses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AttrId {
    owner: ClassId,
    index: u16,
}

impl AttrId {
    /// The class that declares the attribute.
    pub fn owner(self) -> ClassId {
        self.owner
    }

    /// Position of the attribute among the attributes of any class that has it.
    pub fn index(self) -> usize {
        usize::from(self.index)
    }

    /// An identifier for the samples of the messages (feature `test-support`).
    #[cfg(feature = "test-support")]
    pub fn sample() -> AttrId {
        AttrId {
            owner: ClassId(0),
            index: 0,
        }
    }
}

/// Identifier of a reference, containment or not, like [`AttrId`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RefId {
    owner: ClassId,
    index: u16,
}

impl RefId {
    /// The class that declares the reference.
    pub fn owner(self) -> ClassId {
        self.owner
    }

    /// Position of the reference among the references of any class that has it.
    pub fn index(self) -> usize {
        usize::from(self.index)
    }
}

/// How the value of an attribute is stored. A data type is reduced to its base type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AttrType {
    String,
    /// Signed 64-bit integer.
    Int,
    /// 64-bit float.
    Float,
    Boolean,
    /// Civil date, without time or time zone.
    Date,
    /// UTC instant, to the microsecond.
    DateTime,
    Enum(EnumId),
}

/// The names of the base types, available in every model without declaration.
pub const BASE_TYPES: [(&str, AttrType); 6] = [
    ("String", AttrType::String),
    ("Int", AttrType::Int),
    ("Float", AttrType::Float),
    ("Boolean", AttrType::Boolean),
    ("Date", AttrType::Date),
    ("DateTime", AttrType::DateTime),
];

/// The limits that the data type of an attribute puts on its values (a data type derives from a
/// base type only, so there is nothing to merge).
///
/// Shared by `Arc` between the attributes of a same data type (a `std::shared_ptr<const Facets>`).
#[derive(Debug, Clone, Default)]
pub struct Facets {
    /// The pattern of the data type, if any, compiled once: a text must contain a match of it.
    pattern: Option<regex::Regex>,
    min: Option<f64>,
    max: Option<f64>,
    min_length: Option<i64>,
    max_length: Option<i64>,
}

impl Facets {
    /// The pattern, as written in the model.
    pub fn pattern(&self) -> Option<&regex::Regex> {
        self.pattern.as_ref()
    }

    pub fn min(&self) -> Option<f64> {
        self.min
    }

    pub fn max(&self) -> Option<f64> {
        self.max
    }

    /// The smallest number of characters (not bytes) of a text.
    pub fn min_length(&self) -> Option<i64> {
        self.min_length
    }

    /// The largest number of characters (not bytes) of a text.
    pub fn max_length(&self) -> Option<i64> {
        self.max_length
    }

    /// `true` if the data type declares no facet at all.
    fn is_empty(&self) -> bool {
        self.pattern.is_none()
            && self.min.is_none()
            && self.max.is_none()
            && self.min_length.is_none()
            && self.max_length.is_none()
    }
}

/// `Regex` has no `PartialEq`: two facets compare their patterns by their text.
impl PartialEq for Facets {
    fn eq(&self, other: &Facets) -> bool {
        self.pattern.as_ref().map(regex::Regex::as_str)
            == other.pattern.as_ref().map(regex::Regex::as_str)
            && self.min == other.min
            && self.max == other.max
            && self.min_length == other.min_length
            && self.max_length == other.max_length
    }
}

/// An attribute of a compiled class.
#[derive(Debug, Clone)]
pub struct Attribute {
    name: String,
    id: AttrId,
    attr_type: AttrType,
    required: bool,
    unit: Option<String>,
    identifier: bool,
    /// `None` for an attribute of a base type or of an enum, or of a data type without facet.
    facets: Option<Arc<Facets>>,
}

impl Attribute {
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn id(&self) -> AttrId {
        self.id
    }

    pub fn attr_type(&self) -> AttrType {
        self.attr_type
    }

    /// `true` if the attribute must have a value (`lowerBound` 1).
    pub fn is_required(&self) -> bool {
        self.required
    }

    /// The unit of the values (`m`, `kg`…), if the model declares one.
    pub fn unit(&self) -> Option<&str> {
        self.unit.as_deref()
    }

    /// `true` for the identifier attribute of its class (`identifier` in the model file).
    pub fn is_identifier(&self) -> bool {
        self.identifier
    }

    /// The facets of the data type of the attribute; `None` for a base type, an enum, or a data
    /// type that declares no facet.
    pub fn facets(&self) -> Option<&Facets> {
        self.facets.as_deref()
    }
}

/// A reference of a compiled class: a containment reference, or a non-containment one, which
/// designates objects of its target class by their identifier.
#[derive(Debug, Clone)]
pub struct Reference {
    name: String,
    id: RefId,
    target: ClassId,
    many: bool,
    /// The largest number of children; `None` when unbounded.
    upper_bound: Option<usize>,
    /// The smallest number of elements, as the model file declares it.
    lower_bound: usize,
    containment: bool,
    /// `true` if the order of a list matters (the default, as in Ecore).
    ordered: bool,
}

impl Reference {
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn id(&self) -> RefId {
        self.id
    }

    /// The declared type of the children.
    pub fn target(&self) -> ClassId {
        self.target
    }

    /// `true` for a list, `false` for a single reference (zero or one child).
    pub fn is_many(&self) -> bool {
        self.many
    }

    /// The largest number of children the reference holds: 1 for a single reference, the
    /// declared `upperBound` for a list, `None` for an unbounded list.
    pub fn upper_bound(&self) -> Option<usize> {
        self.upper_bound
    }

    /// `true` if the model file declares a lower bound of 1 or more.
    pub fn is_required(&self) -> bool {
        self.lower_bound >= 1
    }

    /// The smallest number of elements the reference must hold (`lowerBound`, 0 by default).
    pub fn lower_bound(&self) -> usize {
        self.lower_bound
    }

    /// `true` if the reference contains its objects (the default); `false` if it designates
    /// them, by the value of the identifier attribute of their class.
    pub fn is_containment(&self) -> bool {
        self.containment
    }

    /// `true` if the order of the objects of a list matters (`ordered`, the default): a form
    /// offers to move them. Reading, writing and validation keep the order in every case.
    pub fn is_ordered(&self) -> bool {
        self.ordered
    }
}

/// A compiled class, with its full layout: inherited attributes and references first.
#[derive(Debug, Clone)]
pub struct Class {
    name: String,
    id: ClassId,
    is_abstract: bool,
    /// `true` if the class or one of its ancestors declares `qualified`.
    qualified: bool,
    /// The chain of ancestors, from the root class down to this class (included). The JVMs call
    /// this the *display* of a class: `display[depth(A)] == A` tells whether this class is an A.
    display: Vec<ClassId>,
    has_subclasses: bool,
    attributes: Vec<Attribute>,
    references: Vec<Reference>,
    /// The required attributes, inherited ones included, computed once at compilation.
    required_attributes: Vec<AttrId>,
    /// The identifier attribute, declared or inherited, if any.
    identifier: Option<AttrId>,
}

impl Class {
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn id(&self) -> ClassId {
        self.id
    }

    pub fn is_abstract(&self) -> bool {
        self.is_abstract
    }

    /// `true` if the written name of an object of the class keeps at least the identifier of its
    /// container (`qualified`, declared by the class or inherited).
    pub fn is_qualified(&self) -> bool {
        self.qualified
    }

    /// The super class, if any.
    pub fn super_class(&self) -> Option<ClassId> {
        self.ancestors().next()
    }

    /// The ancestors, nearest first (the super class, then its super class...).
    pub fn ancestors(&self) -> impl Iterator<Item = ClassId> + '_ {
        self.display[..self.depth()].iter().rev().copied()
    }

    /// Number of ancestors: 0 for a class without super class.
    pub fn depth(&self) -> usize {
        self.display.len() - 1
    }

    /// `true` if at least one class inherits from this one.
    pub fn has_subclasses(&self) -> bool {
        self.has_subclasses
    }

    /// All the attributes, inherited ones first, in the order of their positions.
    pub fn attributes(&self) -> &[Attribute] {
        &self.attributes
    }

    /// All the references, containment or not, inherited ones first, in the order of their
    /// positions.
    pub fn references(&self) -> &[Reference] {
        &self.references
    }

    /// The required attributes, declared or inherited, in the order of their positions. Empty
    /// for most classes, so that checking them costs nothing.
    pub fn required_attributes(&self) -> &[AttrId] {
        &self.required_attributes
    }

    /// The identifier attribute, declared or inherited: the value by which a non-containment
    /// reference designates an object of the class.
    pub fn identifier(&self) -> Option<AttrId> {
        self.identifier
    }

    /// Finds an attribute, declared or inherited, by its name. Call it once, not on every access.
    pub fn attribute(&self, name: &str) -> Option<AttrId> {
        // A linear search: classes have few attributes, and comparing a few short strings is
        // as fast as hashing one.
        self.attributes
            .iter()
            .find(|a| a.name == name)
            .map(|a| a.id)
    }

    /// Finds a reference, containment or not, declared or inherited, by its name.
    pub fn reference(&self, name: &str) -> Option<RefId> {
        self.references
            .iter()
            .find(|r| r.name == name)
            .map(|r| r.id)
    }

    /// Finds an attribute, else a reference, declared or inherited, by its name.
    pub fn feature(&self, name: &str) -> Option<Feature> {
        self.attribute(name)
            .map(Feature::Attribute)
            .or_else(|| self.reference(name).map(Feature::Reference))
    }
}

/// A compiled enum.
#[derive(Debug, Clone)]
pub struct EnumType {
    name: String,
    literals: Vec<String>,
    /// The text of each literal in the data files.
    texts: Vec<String>,
    /// The indexes of the literals, in the order of their texts.
    by_text: Vec<u32>,
}

impl EnumType {
    fn new(name: String, literals: Vec<String>, texts: Vec<String>) -> EnumType {
        let mut by_text: Vec<u32> = (0..).take(texts.len()).collect();
        by_text.sort_by_key(|&index| &texts[index as usize]);
        EnumType {
            name,
            literals,
            texts,
            by_text,
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    /// The names of the literals, in their declaration order.
    pub fn literals(&self) -> &[String] {
        &self.literals
    }

    /// Finds the index of a literal by its name.
    pub fn literal(&self, name: &str) -> Option<u32> {
        // Asked for the names of a configuration, not for each value of a file.
        let index = self.literals.iter().position(|l| l == name)?;
        u32::try_from(index).ok()
    }

    /// The text of the literal of index `index` in the data files: its name, unless it declares
    /// another one.
    pub fn text(&self, index: u32) -> Option<&str> {
        let index = usize::try_from(index).ok()?;
        self.texts.get(index).map(String::as_str)
    }

    /// Finds the index of a literal by its text in the data files.
    pub fn literal_of_text(&self, text: &str) -> Option<u32> {
        let text_of = |index: &u32| self.texts[*index as usize].as_str();
        let place = (self.by_text).binary_search_by(|index| text_of(index).cmp(text));
        Some(self.by_text[place.ok()?])
    }
}

/// A constraint of a class, checked against it at compilation: what its objects, and those of
/// its subclasses, must respect.
#[derive(Debug, Clone)]
pub struct Constraint {
    name: String,
    /// The class that declares the constraint.
    class: ClassId,
    severity: Severity,
    message: Option<String>,
    /// The properties the condition reads on the object, in the order of the class; shared by
    /// the problems of the constraint (an `Arc`, a shared array without copy).
    features: Arc<[Feature]>,
    condition: CheckedCondition,
    /// `true` if the condition contains a `Unique`, which reads the neighbours of the object:
    /// the working copy of a form alone cannot tell it.
    global: bool,
}

impl Constraint {
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The class that declares the constraint.
    pub fn class(&self) -> ClassId {
        self.class
    }

    /// The severity declared, `Error` when the file gives none.
    pub fn severity(&self) -> Severity {
        self.severity
    }

    /// The key of the label that gives the message, if the file gives one.
    pub fn message(&self) -> Option<&str> {
        self.message.as_deref()
    }

    /// The properties of the class that the condition reads on the object: the first segment of
    /// each of its paths, each once, in the order of the class (attributes, then references).
    /// Empty: a condition that reads nothing of the object, whose problem is on the object only.
    pub fn features(&self) -> &Arc<[Feature]> {
        &self.features
    }

    pub fn condition(&self) -> &CheckedCondition {
        &self.condition
    }

    /// `true` if the condition reads the neighbours of the object (a `Unique`).
    pub fn is_global(&self) -> bool {
        self.global
    }
}

/// A compiled model. Immutable once compiled: it is shared with `Arc<Model>`. The default value is
/// the empty model.
#[derive(Debug, Clone, Default)]
pub struct Model {
    classes: Vec<Class>,
    enums: Vec<EnumType>,
    /// The classes by their full names and the suffixes of them (see [`crate::naming`]).
    class_names: NameIndex<'static, ClassId>,
    /// Indexed by [`ClassId`]: the full name of each class, in segments (its packages, then its
    /// name).
    class_full_names: Vec<Box<[String]>>,
    /// The enums by their full names and the suffixes of them.
    enum_names: NameIndex<'static, EnumId>,
    /// Indexed like the enums: the full name of each one, in segments.
    enum_full_names: Vec<Box<[String]>>,
    /// The constraints of all the classes, in the order of the classes, then of their
    /// declaration.
    constraints: Vec<Constraint>,
    /// Indexed by [`ClassId`]: the indices in `constraints` of those that apply to the class,
    /// those of its super classes first (from the root of the hierarchy down), like a table of
    /// virtual methods prepared once per class.
    constraints_of: Vec<Vec<usize>>,
    /// Indexed by [`ClassId`]: `true` for a class whose objects a non-containment reference may
    /// designate (its target class or a subclass of it).
    designable: Vec<bool>,
    /// `true` if a class has a non-containment reference.
    has_links: bool,
    /// The default values, by attribute. A table rather than a field of [`Attribute`]: an
    /// inherited attribute is copied into the layout of each subclass, with the same identifier,
    /// so one entry serves them all (like a `HashMap<Integer, Object>` in Java).
    defaults: HashMap<AttrId, OwnedValue>,
    /// Indexed by [`ClassId`]: the model built into Ortelia that declares the class, if any.
    builtin_of: Vec<Option<BuiltinModel>>,
    /// What the walk of the analysis needs of this model, computed at its first use (see
    /// [`crate::analysis::models_of`]): like a lazily initialised field in Java.
    model_walk: OnceLock<crate::analysis::ModelWalk>,
}

impl Model {
    /// Compiles the model described by one or more model files already read, without checking
    /// their version. For tests and tools; an application reads its model with
    /// [`Model::load_from`].
    /// The compilation goes on after an error: every error, in the order of the passes.
    pub fn compile(files: &[ModelFile]) -> Result<Model, Vec<ModelError>> {
        let compiled = compile::compile(files, &[]);
        if compiled.errors.is_empty() {
            Ok(compiled.model)
        } else {
            Err(compiled
                .errors
                .into_iter()
                .map(|error| error.error)
                .collect())
        }
    }

    /// The model of an application that declares none: no class, no type.
    pub fn empty() -> Model {
        compile::compile(&[], &[]).model
    }

    /// What the walk of the analysis needs of this model: computed once, at its first use.
    pub(crate) fn model_walk(&self) -> &crate::analysis::ModelWalk {
        self.model_walk
            .get_or_init(|| crate::analysis::ModelWalk::of(self))
    }

    /// Finds a class of the metamodel built into Ortelia by its name: never a class of another
    /// file, even of the same name or built into Ortelia too (`ortelia:app`). The class `Model` of an application whose model cites
    /// `ortelia:metamodel` is the one the models of Ortelia are objects of.
    pub fn metamodel_class(&self, name: &str) -> Option<ClassId> {
        self.builtin_class(BuiltinModel::Metamodel, name)
    }

    /// Finds a class of `model`, built into Ortelia, by its name, as [`Model::metamodel_class`]
    /// does.
    pub fn builtin_class(&self, model: BuiltinModel, name: &str) -> Option<ClassId> {
        self.classes
            .iter()
            .find(|class| self.builtin_of[class.id.index()] == Some(model) && class.name == name)
            .map(|class| class.id)
    }

    /// `true` if some class has a non-containment reference: otherwise, nothing has to be
    /// resolved, and no deletion has links to update.
    pub fn has_links(&self) -> bool {
        self.has_links
    }

    /// `true` if a non-containment reference may designate an object of `class`.
    pub fn is_designable(&self, class: ClassId) -> bool {
        self.designable[class.index()]
    }

    /// Finds a class by its name, resolved by the rule of qualified names (see
    /// [`crate::naming`]): its full name (`annuaire.Personne`), or a suffix of it that fits no
    /// other class (`Personne`).
    pub fn find_class(&self, name: &str) -> Result<ClassId, NameError> {
        self.class_names.find(name, |id| self.full_name(id))
    }

    /// Finds a class by its name, as [`Model::find_class`]: `None` for an unknown or ambiguous
    /// name.
    pub fn class_id(&self, name: &str) -> Option<ClassId> {
        self.find_class(name).ok()
    }

    /// The full name of a class: the names of its packages, then its own (`annuaire.Personne`).
    pub fn full_name(&self, class: ClassId) -> String {
        join(&self.class_full_names[class.index()])
    }

    /// The full name of a class, in segments.
    pub(crate) fn class_segments(&self, class: ClassId) -> Vec<&str> {
        let segments = &self.class_full_names[class.index()];
        segments.iter().map(String::as_str).collect()
    }

    /// The name that designates a class among the classes of the model, as a file writes it: the
    /// shortest suffix of its full name that fits no other class (`Personne`, or
    /// `rh.Personne` when another package has a class `Personne`).
    pub fn class_name(&self, class: ClassId) -> Cow<'_, str> {
        self.class_names
            .written(&self.class_full_names[class.index()], class, 1)
    }

    pub fn class(&self, id: ClassId) -> &Class {
        &self.classes[id.index()]
    }

    pub fn classes(&self) -> &[Class] {
        &self.classes
    }

    /// Every constraint of the model, in the order of the classes, then of their declaration.
    pub fn constraints(&self) -> &[Constraint] {
        &self.constraints
    }

    /// The constraints that apply to the objects of `class`: those of its super classes first,
    /// from the root of the hierarchy down, then its own, each in the order of its declaration.
    pub fn constraints_of(&self, class: ClassId) -> impl Iterator<Item = &Constraint> + '_ {
        self.constraints_of[class.index()]
            .iter()
            .map(|&index| &self.constraints[index])
    }

    /// The default value of an attribute, read and checked with the model: the value given to it
    /// when the user creates an object. `None` if the attribute declares none.
    pub fn default_value(&self, attr: AttrId) -> Option<&OwnedValue> {
        self.defaults.get(&attr)
    }

    /// The default values of the attributes of `class`, inherited ones first, in the order of
    /// [`Class::attributes`].
    pub fn defaults_of(&self, class: ClassId) -> impl Iterator<Item = (AttrId, &OwnedValue)> + '_ {
        self.classes[class.index()]
            .attributes()
            .iter()
            .filter_map(|attribute| {
                let id = attribute.id();
                self.defaults.get(&id).map(|value| (id, value))
            })
    }

    /// Every enum of the model, with its identifier, in the order of their declarations.
    pub fn enums(&self) -> impl ExactSizeIterator<Item = (EnumId, &EnumType)> + '_ {
        (self.enums.iter().enumerate()).map(|(index, e)| {
            let id = u16::try_from(index).expect("the compilation refuses more enums");
            (EnumId(id), e)
        })
    }

    pub fn enum_type(&self, id: EnumId) -> &EnumType {
        &self.enums[usize::from(id.0)]
    }

    /// Finds an enum by its name, resolved by the rule of qualified names among the enums, as
    /// [`Model::find_class`] among the classes.
    pub fn find_enum(&self, name: &str) -> Result<EnumId, NameError> {
        self.enum_names.find(name, |id| self.enum_full_name(id))
    }

    /// Finds an enum by its name, as [`Model::find_enum`]: `None` for an unknown or ambiguous
    /// name.
    pub fn enum_id(&self, name: &str) -> Option<EnumId> {
        self.find_enum(name).ok()
    }

    /// The full name of an enum: the names of its packages, then its own.
    pub fn enum_full_name(&self, id: EnumId) -> String {
        join(&self.enum_full_names[usize::from(id.0)])
    }

    /// The full name of an enum, in segments.
    pub(crate) fn enum_segments(&self, id: EnumId) -> Vec<&str> {
        let segments = &self.enum_full_names[usize::from(id.0)];
        segments.iter().map(String::as_str).collect()
    }

    /// The name that designates an enum among the enums of the model: the shortest suffix of its
    /// full name that fits no other enum.
    pub fn enum_name(&self, id: EnumId) -> Cow<'_, str> {
        self.enum_names
            .written(&self.enum_full_names[usize::from(id.0)], id, 1)
    }

    pub fn attribute(&self, id: AttrId) -> &Attribute {
        // The declaring class has the attribute at its position, like all its subclasses.
        &self.class(id.owner).attributes[id.index()]
    }

    pub fn reference(&self, id: RefId) -> &Reference {
        &self.class(id.owner).references[id.index()]
    }

    /// The classes of the objects that a reference to `target` accepts: `target` and its
    /// subclasses, the abstract ones left out, in the order of the model.
    pub fn concrete_classes_of(&self, target: ClassId) -> impl Iterator<Item = &Class> {
        (self.classes().iter())
            .filter(move |c| !c.is_abstract() && self.is_subclass_of(c.id(), target))
    }

    /// `true` if `class` is `ancestor` or one of its subclasses, in constant time.
    ///
    /// In single inheritance, the ancestor of `class` at the depth of `ancestor` is unique: it is
    /// the JVM subtype test for primary super classes.
    pub fn is_subclass_of(&self, class: ClassId, ancestor: ClassId) -> bool {
        let depth = self.class(ancestor).depth();
        self.class(class).display.get(depth) == Some(&ancestor)
    }

    /// The name of a type, for messages: a base type name or the name of the enum.
    pub fn type_name(&self, attr_type: AttrType) -> &str {
        match attr_type {
            AttrType::Enum(id) => self.enum_type(id).name(),
            base => BASE_TYPES
                .iter()
                .find(|(_, t)| *t == base)
                .map(|(name, _)| *name)
                .unwrap_or("?"),
        }
    }
}

/// Why a name designates no class or no enum of a model.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NameError {
    /// No class (or enum) has this name.
    Unknown,
    /// Several do: their full names, sorted.
    Ambiguous(Vec<String>),
}

/// The version of the model file format that this code reads.
pub const MODEL_FORMAT_VERSION: &str = "0.10";

/// `true` if `packages` or a package nested in them is named like the package reserved to the
/// metamodel built into Ortelia.
fn declares_reserved_package(packages: &[file::PackageDef]) -> bool {
    packages.iter().any(|package| {
        package.name == builtin::RESERVED_PACKAGE || declares_reserved_package(&package.packages)
    })
}

/// An error that prevents a model from loading, with the file in cause.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelLoadError {
    /// `None` for an error about the whole model ([`ModelError::TooLarge`]).
    pub file: Option<String>,
    pub kind: ModelLoadErrorKind,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModelLoadErrorKind {
    /// The file is not valid JSON, or does not follow the format (unknown key, missing key,
    /// value of the wrong type).
    Syntax(JsonError),
    /// The file declares another version of the format than [`MODEL_FORMAT_VERSION`].
    Version { found: String },
    /// The model does not compile.
    Compile(ModelError),
    /// An import, or the root of `app.json`, begins with `ortelia:` but designates no model
    /// built into Ortelia.
    UnknownBuiltin { name: String },
    /// An import, or the root of `app.json`, designates no file.
    ImportNotFound { import: String },
    /// The file that an import, or the root of `app.json`, designates cannot be read: the kind
    /// of the error of the system and its text.
    ImportUnreadable {
        import: String,
        kind: std::io::ErrorKind,
        message: String,
    },
    /// A file imports itself, directly or not: `files` lists the cycle, from the file imported
    /// again to the file that imports it, then that file again.
    ImportCycle { files: Vec<String> },
    /// The file that an import designates is a model file, but cannot be read as data of the
    /// metamodel built into Ortelia (a source of the imported models).
    ImportNotModelData { import: String },
}

impl fmt::Display for ModelLoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(file) = &self.file {
            write!(f, "{file}: ")?;
        }
        match &self.kind {
            ModelLoadErrorKind::Syntax(error) => write!(f, "{error}"),
            ModelLoadErrorKind::Version { found } => write!(
                f,
                "unsupported formatVersion `{found}` (expected `{MODEL_FORMAT_VERSION}`)"
            ),
            ModelLoadErrorKind::Compile(error) => write!(f, "{error}"),
            ModelLoadErrorKind::UnknownBuiltin { name } => {
                write!(f, "`{name}` is no model built into Ortelia")
            }
            ModelLoadErrorKind::ImportNotFound { import } => {
                write!(f, "import `{import}`: file not found")
            }
            ModelLoadErrorKind::ImportUnreadable {
                import, message, ..
            } => {
                write!(f, "import `{import}`: {message}")
            }
            ModelLoadErrorKind::ImportCycle { files } => {
                write!(f, "cycle of imports: {}", files.join(" -> "))
            }
            ModelLoadErrorKind::ImportNotModelData { import } => {
                write!(
                    f,
                    "import `{import}`: not readable as data of the metamodel"
                )
            }
        }
    }
}

impl std::error::Error for ModelLoadError {}

impl ToUserMessage for ModelLoadError {
    fn user_message(&self) -> UserMessage {
        let detail = self.kind.user_message();
        match &self.file {
            Some(file) => UserMessage::new("model-file")
                .text("file", file)
                .message("detail", detail),
            None => detail,
        }
    }
}

/// The message of the error, without the file in cause: on its own for an import in error of a
/// model analysed in a document, whose problem is on the import.
impl ToUserMessage for ModelLoadErrorKind {
    fn user_message(&self) -> UserMessage {
        match self {
            ModelLoadErrorKind::Syntax(error) => error.user_message(),
            ModelLoadErrorKind::Version { found } => UserMessage::new("model-version")
                .text("found", found)
                .text("expected", MODEL_FORMAT_VERSION),
            ModelLoadErrorKind::Compile(error) => error.user_message(),
            ModelLoadErrorKind::UnknownBuiltin { name } => {
                UserMessage::new("model-unknown-builtin").text("name", name)
            }
            ModelLoadErrorKind::ImportNotFound { import } => {
                UserMessage::new("model-import-not-found").text("import", import)
            }
            ModelLoadErrorKind::ImportUnreadable {
                import,
                kind,
                message,
            } => UserMessage::new("model-import-unreadable")
                .text("import", import)
                .message("detail", crate::message::io_message(*kind, message)),
            ModelLoadErrorKind::ImportCycle { files } => {
                UserMessage::new("model-import-cycle").text("files", files.join(" -> "))
            }
            ModelLoadErrorKind::ImportNotModelData { import } => {
                UserMessage::new("model-import-not-model-data").text("import", import)
            }
        }
    }
}

/// An error that prevents a model from compiling.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModelError {
    /// Two classes have the same full name (`name`).
    DuplicateClass { name: String },
    /// Two enums or data types have the same full name (`name`).
    DuplicateType { name: String },
    /// A super class, the type of an attribute or of a reference, or the base type of a data
    /// type is a name that fits several classes or types: `candidates`, their full names, sorted.
    AmbiguousName {
        name: String,
        candidates: Vec<String>,
    },
    /// A super class is not in the model.
    UnknownSuperClass { class: String, super_class: String },
    /// A class inherits from itself, directly or not. `classes` lists the cycle.
    InheritanceCycle { classes: Vec<String> },
    /// The type of an attribute, or of a reference, is not in the model.
    UnknownType {
        type_name: String,
        class: String,
        feature: String,
    },
    /// The base type of a data type is not a base type: a data type, an enum, or an unknown
    /// name.
    DataTypeBase { name: String, base_type: String },
    /// A class declares an attribute or a reference whose name it already has, declared in
    /// `declared_in` (the class itself or one of its ancestors).
    DuplicateFeature {
        name: String,
        class: String,
        declared_in: String,
    },
    /// An attribute has an upper bound other than 1.
    MultiValuedAttribute { class: String, attribute: String },
    /// The default value of an attribute cannot be read as a value of its type, cannot be kept
    /// by a store (a non-finite number, an instant finer than the microsecond), or breaks a facet
    /// of its data type. `type_name` is the type as the file writes it.
    // `Box<str>` rather than `String` for the last two (16 bytes instead of 24, without the
    // capacity): with four `String`s, the error would be too large to return cheaply (Clippy's
    // `result_large_err`).
    InvalidDefaultValue {
        class: String,
        attribute: String,
        value: Box<str>,
        type_name: Box<str>,
    },
    /// The bounds of an attribute or of a reference are inconsistent: a lower bound other than
    /// 0 or 1 for an attribute, a negative lower bound, an upper bound of 0 or below -1, or a
    /// lower bound above a limited upper bound.
    InvalidBounds {
        class: String,
        feature: String,
        lower: i32,
        upper: i32,
    },
    /// An enum declares the same literal twice.
    DuplicateLiteral { enum_name: String, literal: String },
    /// Two literals of an enum have the same text in the data files.
    DuplicateLiteralText { enum_name: String, text: String },
    /// A class has two identifier attributes, declared or inherited.
    DuplicateIdentifier {
        class: String,
        first: String,
        second: String,
    },
    /// The target class of a non-containment reference has no identifier attribute.
    TargetWithoutIdentifier {
        class: String,
        reference: String,
        target: String,
    },
    /// The identifier attribute of the target class of a non-containment reference is not
    /// stored as a text.
    IdentifierNotText {
        // `Class.reference`, in one text: four texts would make the error too large to return
        // by value (clippy `result_large_err`).
        reference: String,
        target: String,
        attribute: String,
    },
    /// More classes, enums, attributes or references than the identifiers can number.
    TooLarge { what: &'static str },
    /// The pattern of a data type is not a valid regular expression.
    InvalidPattern { data_type: String, pattern: String },
    /// The condition of a constraint does not check against its class. Boxed: the error of the
    /// condition would make the error too large to return by value (clippy `result_large_err`).
    Constraint {
        class: String,
        constraint: String,
        error: Box<ConditionError>,
    },
    /// Two constraints that apply to a class, its own or inherited, have the same name.
    DuplicateConstraint { class: String, constraint: String },
    /// A model file of an application declares a package of the name reserved to the metamodel
    /// built into Ortelia (`ortelia`).
    ReservedPackage { name: String },
    /// A super class, the type of an attribute or of a reference, or the class of a condition
    /// names an element that only a file that this one does not import declares: `file`.
    NotImported { name: String, file: String },
    /// An import of a model analysed in a document names no model built into Ortelia, though
    /// its name has the reserved prefix (`ortelia:inconnu`).
    UnknownBuiltin { name: String },
}

impl fmt::Display for ModelError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ModelError::DuplicateClass { name } => write!(f, "class `{name}` is declared twice"),
            ModelError::DuplicateType { name } => write!(f, "type `{name}` is declared twice"),
            ModelError::AmbiguousName { name, candidates } => write!(
                f,
                "name `{name}` is ambiguous: it fits {}",
                quoted_list(candidates)
            ),
            ModelError::UnknownSuperClass { class, super_class } => {
                write!(f, "class `{class}`: unknown super class `{super_class}`")
            }
            ModelError::InheritanceCycle { classes } => {
                write!(f, "inheritance cycle: {}", classes.join(" -> "))
            }
            ModelError::UnknownType {
                type_name,
                class,
                feature,
            } => {
                write!(f, "`{class}.{feature}`: unknown type `{type_name}`")
            }
            ModelError::DataTypeBase { name, base_type } => write!(
                f,
                "data type `{name}`: its base type `{base_type}` is not a base type (String, Int, Float, Boolean, Date or DateTime)"
            ),
            ModelError::DuplicateFeature {
                name,
                class,
                declared_in,
            } => write!(
                f,
                "class `{class}`: `{name}` is already declared in class `{declared_in}`"
            ),
            ModelError::MultiValuedAttribute { class, attribute } => write!(
                f,
                "`{class}.{attribute}`: multi-valued attributes are not supported yet"
            ),
            // The default value is a text of the model, not a value of the user's data.
            ModelError::InvalidDefaultValue {
                class,
                attribute,
                value,
                type_name,
            } => write!(
                f,
                "`{class}.{attribute}`: default value `{value}` is not a value of type `{type_name}`"
            ),
            ModelError::InvalidBounds {
                class,
                feature,
                lower,
                upper,
            } => write!(
                f,
                "`{class}.{feature}`: invalid bounds (lowerBound {lower}, upperBound {upper})"
            ),
            ModelError::DuplicateLiteral { enum_name, literal } => {
                write!(
                    f,
                    "enum `{enum_name}`: literal `{literal}` is declared twice"
                )
            }
            ModelError::DuplicateLiteralText { enum_name, text } => {
                write!(
                    f,
                    "enum `{enum_name}`: two literals have the text `{text}` in the data files"
                )
            }
            ModelError::DuplicateIdentifier {
                class,
                first,
                second,
            } => write!(
                f,
                "class `{class}`: two identifier attributes, `{first}` and `{second}`"
            ),
            ModelError::TargetWithoutIdentifier {
                class,
                reference,
                target,
            } => write!(
                f,
                "`{class}.{reference}`: target class `{target}` has no identifier attribute"
            ),
            ModelError::IdentifierNotText {
                reference,
                target,
                attribute,
            } => write!(
                f,
                "`{reference}`: identifier `{target}.{attribute}` is not a text"
            ),
            ModelError::TooLarge { what } => write!(f, "too many {what} in the model"),
            ModelError::InvalidPattern { data_type, pattern } => write!(
                f,
                "data type `{data_type}`: `{pattern}` is not a valid regular expression"
            ),
            ModelError::Constraint {
                class,
                constraint,
                error,
            } => write!(f, "class `{class}`: constraint `{constraint}`: {error}"),
            ModelError::DuplicateConstraint { class, constraint } => write!(
                f,
                "class `{class}`: two constraints are named `{constraint}`"
            ),
            ModelError::ReservedPackage { name } => write!(
                f,
                "package `{name}` is reserved to the metamodel built into Ortelia"
            ),
            ModelError::NotImported { name, file } => write!(
                f,
                "`{name}` is declared in `{file}`, which this file does not import"
            ),
            ModelError::UnknownBuiltin { name } => {
                write!(f, "`{name}` is no model built into Ortelia")
            }
        }
    }
}

impl std::error::Error for ModelError {}

pub(crate) use crate::naming::quoted_list;

impl ToUserMessage for ModelError {
    fn user_message(&self) -> UserMessage {
        match self {
            ModelError::DuplicateClass { name } => {
                UserMessage::new("model-duplicate-class").text("name", name)
            }
            ModelError::DuplicateType { name } => {
                UserMessage::new("model-duplicate-type").text("name", name)
            }
            ModelError::AmbiguousName { name, candidates } => {
                UserMessage::new("model-ambiguous-name")
                    .text("name", name)
                    .list("candidates", candidates)
            }
            ModelError::UnknownSuperClass { class, super_class } => {
                UserMessage::new("model-unknown-super-class")
                    .text("class", class)
                    .text("super_class", super_class)
            }
            ModelError::InheritanceCycle { classes } => {
                UserMessage::new("model-inheritance-cycle").text("classes", classes.join(" -> "))
            }
            ModelError::UnknownType {
                type_name,
                class,
                feature,
            } => UserMessage::new("model-unknown-type")
                .text("type_name", type_name)
                .text("class", class)
                .text("feature", feature),
            ModelError::DataTypeBase { name, base_type } => {
                UserMessage::new("model-data-type-base")
                    .text("name", name)
                    .text("base_type", base_type)
            }
            ModelError::DuplicateFeature {
                name,
                class,
                declared_in,
            } => UserMessage::new("model-duplicate-feature")
                .text("name", name)
                .text("class", class)
                .text("declared_in", declared_in),
            ModelError::MultiValuedAttribute { class, attribute } => {
                UserMessage::new("model-multi-valued-attribute")
                    .text("class", class)
                    .text("attribute", attribute)
            }
            ModelError::InvalidDefaultValue {
                class,
                attribute,
                value,
                type_name,
            } => UserMessage::new("model-invalid-default-value")
                .text("class", class)
                .text("attribute", attribute)
                .text("value", value)
                .text("type_name", type_name),
            // The bounds may be negative: texts rather than counts.
            ModelError::InvalidBounds {
                class,
                feature,
                lower,
                upper,
            } => UserMessage::new("model-invalid-bounds")
                .text("class", class)
                .text("feature", feature)
                .text("lower", lower)
                .text("upper", upper),
            ModelError::DuplicateLiteral { enum_name, literal } => {
                UserMessage::new("model-duplicate-literal")
                    .text("enum_name", enum_name)
                    .text("literal", literal)
            }
            ModelError::DuplicateLiteralText { enum_name, text } => {
                UserMessage::new("model-duplicate-literal-text")
                    .text("enum_name", enum_name)
                    .text("text", text)
            }
            ModelError::DuplicateIdentifier {
                class,
                first,
                second,
            } => UserMessage::new("model-duplicate-identifier")
                .text("class", class)
                .text("first", first)
                .text("second", second),
            ModelError::TargetWithoutIdentifier {
                class,
                reference,
                target,
            } => UserMessage::new("model-target-without-identifier")
                .text("class", class)
                .text("reference", reference)
                .text("target", target),
            ModelError::IdentifierNotText {
                reference,
                target,
                attribute,
            } => UserMessage::new("model-identifier-not-text")
                .text("reference", reference)
                .text("target", target)
                .text("attribute", attribute),
            // `what` is `classes`, `enums`, `attributes` or `references`: the catalogs select
            // their word on it.
            ModelError::TooLarge { what } => UserMessage::new("model-too-large").text("what", what),
            ModelError::InvalidPattern { data_type, pattern } => {
                UserMessage::new("model-invalid-pattern")
                    .text("data_type", data_type)
                    .text("pattern", pattern)
            }
            ModelError::Constraint {
                class,
                constraint,
                error,
            } => UserMessage::new("model-constraint")
                .text("class", class)
                .text("constraint", constraint)
                .text("location", &error.location)
                .message("detail", error.kind.user_message()),
            ModelError::DuplicateConstraint { class, constraint } => {
                UserMessage::new("model-duplicate-constraint")
                    .text("class", class)
                    .text("constraint", constraint)
            }
            ModelError::ReservedPackage { name } => {
                UserMessage::new("model-reserved-package").text("name", name)
            }
            ModelError::NotImported { name, file } => UserMessage::new("model-not-imported")
                .text("name", name)
                .text("file", file),
            ModelError::UnknownBuiltin { name } => {
                UserMessage::new("model-unknown-builtin").text("name", name)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::json_error::JsonErrorKind;

    /// Loads the model of root `root` from `files`, named by their imports.
    fn load(root: &str, files: &[(&str, &str)]) -> Result<Model, Vec<ModelLoadError>> {
        Model::load_texts(root, files)
    }

    /// A model file without package that imports `imports`.
    fn importing(imports: &[&str]) -> String {
        let imports: Vec<String> = (imports.iter())
            .map(|import| format!(r#"{{ "model": "{import}" }}"#))
            .collect();
        format!(
            r#"{{ "formatVersion": "0.10", "imports": [ {} ] }}"#,
            imports.join(", ")
        )
    }

    /// `text`, a model file, with the imports `imports`.
    fn with_imports(text: &str, imports: &[&str]) -> String {
        let imports: Vec<String> = (imports.iter())
            .map(|import| format!(r#"{{ "model": "{import}" }}"#))
            .collect();
        text.replacen(
            r#""formatVersion": "0.10","#,
            &format!(
                r#""formatVersion": "0.10", "imports": [ {} ],"#,
                imports.join(", ")
            ),
            1,
        )
    }

    /// The single error of a loading that fails.
    fn one(result: Result<Model, Vec<ModelLoadError>>) -> ModelLoadError {
        let mut errors = result.expect_err("an error");
        assert_eq!(errors.len(), 1, "{errors:?}");
        errors.remove(0)
    }

    const FIRST: &str = r#"{ "formatVersion": "0.10", "packages": [ { "name": "a", "classes": [
        { "name": "Base", "attributes": [ { "name": "code", "type": "String" } ] } ] } ] }"#;

    /// Scenario "Erreur de syntaxe".
    #[test]
    fn syntax_error_names_the_second_file() {
        let second = "{ \"formatVersion\": \"0.6\", \"packages\": [\n  { \"name\": \"b\", \"classes\": [ { \"name\": \"X\"";
        let root = with_imports(FIRST, &["b.model.json"]);
        let error = one(load(
            "a.model.json",
            &[("a.model.json", &root), ("b.model.json", second)],
        ));
        assert_eq!(error.file.as_deref(), Some("b.model.json"));
        let ModelLoadErrorKind::Syntax(JsonError { line, column, .. }) = &error.kind else {
            panic!("{error}");
        };
        assert_eq!(*line, 2);
        assert!(*column > 0);
        let message = error.to_string();
        assert!(
            message.starts_with("b.model.json: line 2, column "),
            "{message}"
        );
    }

    /// Scenario "Type inconnu dans le second fichier".
    #[test]
    fn compile_error_names_the_file_of_the_class() {
        let second = r#"{ "formatVersion": "0.10", "imports": [ { "model": "a.model.json" } ],
            "packages": [ { "name": "b", "classes": [
            { "name": "Station", "superClass": "Base",
              "attributes": [ { "name": "altitude", "type": "Entier" } ] } ] } ] }"#;
        let error = one(load(
            "b.model.json",
            &[("a.model.json", FIRST), ("b.model.json", second)],
        ));
        assert_eq!(error.file.as_deref(), Some("b.model.json"));
        assert_eq!(
            error.kind,
            ModelLoadErrorKind::Compile(ModelError::UnknownType {
                type_name: "Entier".into(),
                class: "Station".into(),
                feature: "altitude".into()
            })
        );
        let message = error.to_string();
        for part in ["b.model.json", "Station", "altitude", "Entier"] {
            assert!(message.contains(part), "{part}: {message}");
        }
    }

    /// A duplicate is reported in the file of its second declaration, a duplicate literal in the
    /// file of its enum, a data type whose base type is not a base type in its own file.
    #[test]
    fn other_errors_name_their_file() {
        let duplicate = r#"{ "formatVersion": "0.10", "packages": [ { "name": "a", "classes": [
            { "name": "Base" } ] } ] }"#;
        let error = one(load(
            "b",
            &[("a", FIRST), ("b", &with_imports(duplicate, &["a"]))],
        ));
        assert_eq!(error.file.as_deref(), Some("b"));
        let literal = r#"{ "formatVersion": "0.10", "packages": [ { "name": "b", "enums": [
            { "name": "E", "literals": [ { "name": "X" }, { "name": "X" } ] } ] } ] }"#;
        let error = one(load(
            "a",
            &[("a", &with_imports(FIRST, &["b"])), ("b", literal)],
        ));
        assert_eq!(error.file.as_deref(), Some("b"));
        // A data type derived from a data type of another file: the error is in the file of
        // the derived type, even unused.
        let base = r#"{ "formatVersion": "0.10", "packages": [ { "name": "b", "dataTypes": [
            { "name": "X", "baseType": "String" } ] } ] }"#;
        let derived = r#"{ "formatVersion": "0.10", "packages": [ { "name": "d", "dataTypes": [
            { "name": "W", "baseType": "X" } ] } ] }"#;
        let error = one(load(
            "d",
            &[("b", base), ("d", &with_imports(derived, &["b"]))],
        ));
        assert_eq!(error.file.as_deref(), Some("d"));
        assert_eq!(
            error.kind,
            ModelLoadErrorKind::Compile(ModelError::DataTypeBase {
                name: "W".into(),
                base_type: "X".into()
            })
        );
        // An invalid pattern, in the file of its data type, even unused.
        let pattern = r#"{ "formatVersion": "0.10", "packages": [ { "name": "e", "dataTypes": [
            { "name": "Code", "baseType": "String", "pattern": "[A-Z" } ] } ] }"#;
        let error = one(load(
            "a",
            &[("a", &with_imports(FIRST, &["e"])), ("e", pattern)],
        ));
        assert_eq!(error.file.as_deref(), Some("e"));
        assert!(error.to_string().contains("Code"), "{error}");
    }

    /// Scenario "Version inconnue".
    #[test]
    fn unknown_version_is_refused() {
        let text = FIRST.replace("\"0.10\"", "\"0.9\"");
        let error = one(load("a.model.json", &[("a.model.json", &text)]));
        assert_eq!(
            error,
            ModelLoadError {
                file: Some("a.model.json".into()),
                kind: ModelLoadErrorKind::Version {
                    found: "0.9".into()
                }
            }
        );
        let message = error.to_string();
        for part in ["a.model.json", "0.10", "0.9"] {
            assert!(message.contains(part), "{part}: {message}");
        }
    }

    /// A real file of format 0.1 (`$schema`, literals as texts) is refused for its version, not
    /// for a key or a form that format 0.1 allowed.
    #[test]
    fn file_of_format_0_1_is_refused_for_its_version() {
        let text = r#"{ "$schema": "../../schemas/model.schema.json", "formatVersion": "0.1",
            "packages": [ { "name": "p", "enums": [
                { "name": "E", "baseType": "String", "literals": ["A", "B"] } ] } ] }"#;
        let error = one(load("a.model.json", &[("a.model.json", text)]));
        assert_eq!(
            error.kind,
            ModelLoadErrorKind::Version {
                found: "0.1".into()
            }
        );
    }

    /// Scenario "Clé `$schema` refusée".
    #[test]
    fn schema_key_is_refused() {
        let with_schema =
            FIRST.replacen('{', r#"{ "$schema": "../../schemas/model.schema.json","#, 1);
        let error = one(load("a", &[("a", &with_schema)]));
        let ModelLoadErrorKind::Syntax(JsonError { kind, .. }) = &error.kind else {
            panic!("{error}");
        };
        assert!(
            matches!(kind, JsonErrorKind::UnknownKey { key, .. } if key == "$schema"),
            "{kind:?}"
        );
    }

    /// Scenario "Littéral écrit comme un texte": the form of format 0.1 is refused, with the
    /// position of the literal.
    #[test]
    fn literal_written_as_a_text_is_refused() {
        let text = r#"{ "formatVersion": "0.10", "packages": [ { "name": "p", "enums": [
            { "name": "Qualite", "literals": ["BONNE", "DOUTEUSE"] } ] } ] }"#;
        let error = one(load("a", &[("a", text)]));
        let ModelLoadErrorKind::Syntax(JsonError {
            line, column, kind, ..
        }) = &error.kind
        else {
            panic!("{error}");
        };
        assert_eq!((*line, *column > 0), (2, true));
        // serde describes the object expected by the name of its struct.
        assert_eq!(
            *kind,
            JsonErrorKind::WrongType {
                found: r#"string "BONNE""#.into(),
                expected: "struct LiteralDef".into()
            }
        );
    }

    fn test_file(path: &str) -> String {
        let full = format!("{}/../../test-data/{path}", env!("CARGO_MANIFEST_DIR"));
        std::fs::read_to_string(&full).unwrap_or_else(|e| panic!("{full}: {e}"))
    }

    /// Scenario "Deux fichiers illisibles": every file imported is read, none compiled.
    #[test]
    fn two_unreadable_files() {
        let first = "{ \"formatVersion\": \"0.6\", \"packages\": [\n  { \"name\": \"a\", \"classes\": [ { \"name\": \"X\"";
        // The second declares a type unknown: it would fail the compilation.
        let second = r#"{ "formatVersion": "0.10", "packages": [ { "name": "b", "classes": [
            { "name": "Y", "attributes": [ { "name": "y", "type": "Entier" } ] } ] } ] }"#;
        let third = r#"{ "formatVersion": "0.10", "packages": [ { "name": "c", "classes": [
            { "name": "Z", "atributes": [] } ] } ] }"#;
        let root = importing(&["a", "b", "c"]);
        let files = [
            ("r", root.as_str()),
            ("a", first),
            ("b", second),
            ("c", third),
        ];
        let errors = load("r", &files).expect_err("unreadable");
        assert_eq!(errors.len(), 2, "{errors:?}");
        assert_eq!(errors[0].file.as_deref(), Some("a"));
        assert!(
            matches!(
                errors[0].kind,
                ModelLoadErrorKind::Syntax(JsonError { line: 2, .. })
            ),
            "{errors:?}"
        );
        assert_eq!(errors[1].file.as_deref(), Some("c"));
        assert!(errors[1].to_string().contains("atributes"), "{}", errors[1]);
    }

    /// Scenario "Erreurs de compilation de plusieurs fichiers".
    #[test]
    fn compile_errors_of_several_files() {
        let file = |package: &str, type_name: &str| {
            format!(
                r#"{{ "formatVersion": "0.10", "packages": [ {{ "name": "{package}", "classes": [
                {{ "name": "{package}X", "attributes": [ {{ "name": "x", "type": "{type_name}" }} ] }} ] }} ] }}"#
            )
        };
        let root = with_imports(&file("b", "Reel"), &["a"]);
        let errors =
            load("b", &[("a", &file("a", "Entier")), ("b", &root)]).expect_err("unknown types");
        // The file imported first.
        let files: Vec<Option<&str>> = errors.iter().map(|e| e.file.as_deref()).collect();
        assert_eq!(files, [Some("a"), Some("b")]);
        assert!(errors[0].to_string().contains("Entier"));
        assert!(errors[1].to_string().contains("Reel"));
    }

    /// Scenario "Métamodèle intégré compilé": its text is the file built into Ortelia.
    #[test]
    fn builtin_metamodel_compiles() {
        let builtin = BuiltinModel::by_name("ortelia:metamodel").expect("builtin");
        assert_eq!(builtin, BuiltinModel::Metamodel);
        assert_eq!(
            builtin.text(),
            test_file("../crates/ortelia-model/builtin/metamodel.model.json")
        );
        let model = load("ortelia:metamodel", &[]).expect("metamodel");
        let class = model.class_id("Model").expect("Model");
        assert_eq!(model.metamodel_class("Model"), Some(class));
        assert_eq!(BuiltinModel::by_name("ortelia:inconnu"), None);
    }

    /// Scenarios "Modèle compilé", "Conditions partagées" and "Aucun nom partagé avec le
    /// métamodèle" (`configuration-model`).
    #[test]
    fn builtin_configuration_model_compiles() {
        assert_eq!(
            BuiltinModel::by_name("ortelia:app"),
            Some(BuiltinModel::App)
        );
        let model = load("ortelia:app", &[]).expect("ortelia:app");
        let id = |name: &str| model.class_id(name).expect(name);
        assert_eq!(
            model.full_name(id("Application")),
            "ortelia.app.Application"
        );
        let condition = model.metamodel_class("Condition").expect("Condition");
        for (class, name) in [
            ("Element", "visible"),
            ("IconRule", "when"),
            ("Decoration", "when"),
            ("TreeChild", "when"),
            ("Selectable", "when"),
        ] {
            let id = model.class(id(class)).reference(name).expect(name);
            let reference = model.reference(id);
            assert_eq!(reference.target(), condition, "{class}.{name}");
            assert!(reference.is_containment(), "{class}.{name}");
        }
        // Its classes are not those of the metamodel.
        assert_eq!(model.metamodel_class("Application"), None);
        let class = |model: &Model| model.builtin_class(BuiltinModel::App, "Application");
        assert_eq!(class(&model), Some(id("Application")));
        // Nor those of a file of the user with the same names.
        let own = r#"{ "formatVersion": "0.10", "packages": [ { "name": "app",
            "classes": [ { "name": "Application" } ] } ] }"#;
        let own = load("m.model.json", &[("m.model.json", own)]).expect("model");
        assert!(own.class_id("Application").is_some());
        assert_eq!(class(&own), None);
        let mut names: Vec<&str> = (model.classes().iter().map(Class::name))
            .chain(model.enums().map(|(_, e)| e.name()))
            .collect();
        let count = names.len();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), count, "a name shared with the metamodel");
    }

    /// Scenario "Modèle importé par une application"; the metamodel, imported by the two
    /// files, is compiled once.
    #[test]
    fn configuration_model_imported() {
        let text = r#"{ "formatVersion": "0.10",
            "imports": [ { "model": "ortelia:metamodel" }, { "model": "ortelia:app" } ],
            "packages": [ { "name": "essai", "classes": [
                { "name": "Racine", "references": [
                    { "name": "application", "type": "Application" },
                    { "name": "model", "type": "Model" } ] } ] } ] }"#;
        let model = load("a", &[("a", text)]).expect("model");
        let named = |name: &str| model.classes().iter().filter(|c| c.name() == name).count();
        assert_eq!([named("Application"), named("Model")], [1, 1]);
        let racine = model.class(model.class_id("Racine").expect("Racine"));
        let target = |name: &str| {
            let reference = racine.reference(name).expect(name);
            Some(model.reference(reference).target())
        };
        assert_eq!(target("application"), model.class_id("Application"));
        assert_eq!(target("model"), model.metamodel_class("Model"));
    }

    /// Scenario "Modèle intégré compilé" (problems-view): the model of the document of the
    /// problems, which no application cites.
    #[test]
    fn builtin_problems_model_compiles() {
        let model = builtin::problems_model();
        let root = model.class(model.class_id("Problems").expect("Problems"));
        let problems = model.reference(root.reference("problems").expect("problems"));
        assert!(problems.is_many() && problems.is_containment());
        let problem = model.class_id("Problem").expect("Problem");
        assert_eq!(problems.target(), problem);
        let names: Vec<&str> = model
            .class(problem)
            .attributes()
            .iter()
            .map(Attribute::name)
            .collect();
        assert_eq!(
            names,
            ["severity", "message", "object", "feature", "location"]
        );
        let severity = model.enum_type(model.enum_id("Severity").expect("Severity"));
        assert_eq!(severity.literals(), ["ERROR", "WARNING", "INFO"]);
        // Compiled once, then shared.
        assert!(Arc::ptr_eq(model, builtin::problems_model()));
        // An application cannot cite it.
        assert_eq!(BuiltinModel::by_name("ortelia:problems"), None);
    }

    /// Scenario "Classes de l'éditeur avec le métamodèle intégré".
    #[test]
    fn editor_classes_with_the_builtin_metamodel() {
        let editor = test_file("../crates/ortelia-service/builtin/design/editor.model.json");
        let model = load("editor.model.json", &[("editor.model.json", &editor)]).expect("editor");
        let id = |name: &str| model.class_id(name).expect(name);
        let target = |class: &str, reference: &str| {
            let class = model.class(id(class));
            model
                .reference(class.reference(reference).expect(reference))
                .target()
        };
        assert_eq!(
            Some(target("Workspace", "model")),
            model.metamodel_class("Model")
        );
        assert_eq!(
            Some(target("BaseTypes", "types")),
            model.metamodel_class("BaseType")
        );
        // The classes of the editor are not those of the metamodel.
        assert_eq!(model.metamodel_class("Workspace"), None);
    }

    /// Scenario "Classe homonyme d'un autre fichier".
    #[test]
    fn homonym_class_of_another_file() {
        let text = r#"{ "formatVersion": "0.10", "packages": [ { "name": "donnees", "classes": [
            { "name": "Model" } ] } ] }"#;
        let model = load("a", &[("a", text)]).expect("model");
        assert!(model.class_id("Model").is_some());
        assert_eq!(model.metamodel_class("Model"), None);
    }

    /// Scenario "Package `ortelia` déclaré par une application", nested.
    #[test]
    fn reserved_package() {
        let text = r#"{ "formatVersion": "0.10", "packages": [ { "name": "a", "packages": [
            { "name": "ortelia" } ] } ] }"#;
        let error = one(load("a.model.json", &[("a.model.json", text)]));
        assert_eq!(
            error,
            ModelLoadError {
                file: Some("a.model.json".into()),
                kind: ModelLoadErrorKind::Compile(ModelError::ReservedPackage {
                    name: "ortelia".into()
                })
            }
        );
        let message = error.to_string();
        assert!(
            message.contains("a.model.json") && message.contains("ortelia"),
            "{message}"
        );
    }

    /// Scenario "Copie du métamodèle citée par son chemin": imported by its path.
    #[test]
    fn copy_of_the_metamodel_cited_by_its_path() {
        let copy = test_file("../crates/ortelia-model/builtin/metamodel.model.json");
        let root = importing(&["copie/metamodel.model.json"]);
        let files = [("a", root.as_str()), ("copie/metamodel.model.json", &copy)];
        let errors = load("a", &files).expect_err("reserved");
        assert_eq!(errors.len(), 1, "{errors:?}");
        let message = errors[0].to_string();
        assert!(
            message.contains("copie/metamodel.model.json") && message.contains("`ortelia`"),
            "{message}"
        );
    }
}
