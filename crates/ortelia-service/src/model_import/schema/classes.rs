//! The classes of a schema and the types of their properties.
//!
//! A class is found where the schema describes an object: from the root, each one leads to those
//! of its properties. It is designated by its index, so that it can be named by a property before
//! its own content is read, even by itself.

use std::collections::{HashMap, HashSet, VecDeque};
use std::ptr;

use ortelia_model::metamodel::AttrType;
use ortelia_model::value::base_type_of_text;

use super::super::{
    Doubt, DropReason, Dropped, FileKind, ImportError, LostRule, MAX_ELEMENTS, Unsure,
    can_name_class, class_name, identifier_from, is_identifier,
};
use super::json::Json;
use super::pattern::{Pattern, translate};
use super::resolve::{
    Address, Alternative, Literal, Nodes, Prop, Props, Schema, Without, addresses, kind, rules_of,
    title_of,
};
use crate::json::TYPE_KEY;

/// The rule of a list whose elements are all different.
const UNIQUE: &str = "uniqueItems";

/// Where the name of a class comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(super) enum Origin {
    /// `_type_` gives it in the files: it cannot change.
    Tag,
    Definition,
    /// The key that holds its objects.
    Key,
}

/// The name suggested for a class or a type.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(super) struct Hint {
    pub name: String,
    pub origin: Origin,
}

impl Hint {
    /// From the name of a definition, or else from the key `key`.
    fn new(definition: Option<&str>, key: &str, is_list: bool) -> Hint {
        match definition {
            Some(name) => Hint {
                name: class_name(&identifier_from(name), false),
                origin: Origin::Definition,
            },
            None => Hint {
                name: class_name(key, is_list),
                origin: Origin::Key,
            },
        }
    }
}

/// The restrictions of a data type.
#[derive(Debug, Clone, Default, PartialEq)]
pub(super) struct Facets {
    pub pattern: Option<Pattern>,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub min_length: Option<i64>,
    pub max_length: Option<i64>,
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct EnumText {
    pub text: String,
    pub title: Option<String>,
}

/// The type of a property.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Type {
    Base(&'static str),
    Data {
        hint: Hint,
        base: &'static str,
        facets: Facets,
    },
    Enum {
        hint: Hint,
        literals: Vec<EnumText>,
    },
    /// A containment reference.
    Class(usize),
}

impl Type {
    /// The type that accepts the values of both, if there is one; `common` is the class that
    /// holds the objects of both, if they are objects.
    pub(super) fn join(&self, other: &Type, common: Option<usize>) -> Option<Type> {
        match (self, other) {
            _ if self == other => Some(self.clone()),
            (Type::Class(_), Type::Class(_)) => common.map(Type::Class),
            (
                Type::Enum { hint, literals },
                Type::Enum {
                    literals: others, ..
                },
            ) => {
                let mut literals = literals.clone();
                for other in others {
                    if !literals.iter().any(|known| known.text == other.text) {
                        literals.push(other.clone());
                    }
                }
                let hint = hint.clone();
                Some(Type::Enum { hint, literals })
            }
            _ => match (self.base()?, other.base()?) {
                (first, second) if first == second => Some(Type::Base(first)),
                ("Int" | "Float", "Int" | "Float") => Some(Type::Base("Float")),
                // A date is a text in the file.
                ("String" | "Date" | "DateTime", "String" | "Date" | "DateTime") => {
                    Some(Type::Base("String"))
                }
                _ => None,
            },
        }
    }

    /// The class of the objects held.
    pub(super) fn class(&self) -> Option<usize> {
        match self {
            Type::Class(class) => Some(*class),
            _ => None,
        }
    }

    /// The base type of the values; `None` for objects.
    fn base(&self) -> Option<&'static str> {
        match self {
            Type::Base(base) | Type::Data { base, .. } => Some(base),
            Type::Enum { .. } => Some("String"),
            Type::Class(_) => None,
        }
    }

    /// `true` if `text` is a value of an attribute of this type.
    pub(super) fn accepts(&self, text: &str) -> bool {
        match self {
            Type::Base(base) => *base == "String" || is_text_of(base, text),
            Type::Data { base, facets, .. } => is_text_of(base, text) && facets.accept(text),
            Type::Enum { literals, .. } => literals.iter().any(|literal| literal.text == text),
            Type::Class(_) => false,
        }
    }
}

/// `true` if a data file can write `text` for a value of type `base`.
fn is_text_of(base: &str, text: &str) -> bool {
    match base {
        "Int" => text.parse::<i64>().is_ok(),
        "Float" => text.parse::<f64>().is_ok_and(f64::is_finite),
        "Boolean" => text.parse::<bool>().is_ok(),
        "Date" => base_type_of_text(text) == AttrType::Date,
        "DateTime" => base_type_of_text(text) == AttrType::DateTime,
        _ => true,
    }
}

impl Facets {
    fn accept(&self, text: &str) -> bool {
        let length = i64::try_from(text.chars().count()).unwrap_or(i64::MAX);
        let number = text.parse::<f64>();
        (self.pattern.as_ref()).is_none_or(|pattern| pattern.accepts(text))
            && self.min_length.is_none_or(|min| length >= min)
            && self.max_length.is_none_or(|max| length <= max)
            && (self.min).is_none_or(|min| number.as_ref().is_ok_and(|n| *n >= min))
            && (self.max).is_none_or(|max| number.as_ref().is_ok_and(|n| *n <= max))
    }
}

#[derive(Debug, Clone)]
pub(super) struct Property {
    pub key: String,
    /// That of its values, or of its objects.
    pub ty: Type,
    /// The values of its list are all different.
    pub is_unique: bool,
    /// The classes that its objects respect too on some condition: what they have more is not
    /// yet in that of `ty`.
    pub conditional: Vec<usize>,
    /// The objects have this many values at least, and at most (-1 for no limit); a list, always
    /// more than one at most.
    pub lower: i32,
    pub upper: i32,
    /// As a file writes it.
    pub default: Option<String>,
    pub title: Option<String>,
    pub path: String,
}

impl Property {
    /// `true` if a file writes it as a list.
    pub(super) fn is_list(&self) -> bool {
        self.upper != 1
    }

    /// `true` if `other` says the same thing: what a super class can declare for both.
    pub(super) fn is_same(&self, other: &Property) -> bool {
        self.key == other.key
            && self.ty == other.ty
            && self.is_unique == other.is_unique
            && (self.lower, self.upper) == (other.lower, other.upper)
            && self.default == other.default
    }
}

/// The upper bound that accepts as many values as both.
pub(super) fn wider(first: i32, second: i32) -> i32 {
    if first == -1 || second == -1 {
        -1
    } else {
        first.max(second)
    }
}

/// What the model does not have, or not exactly.
#[derive(Debug, Clone, Default)]
pub(super) struct Notes {
    pub dropped: Vec<Dropped>,
    pub rules: Vec<LostRule>,
    pub unsure: Vec<Unsure>,
}

impl Notes {
    pub(super) fn drop(&mut self, path: &str, reason: DropReason) {
        let path = shown_path(path);
        let dropped = Dropped { path, reason };
        if !self.dropped.contains(&dropped) {
            self.dropped.push(dropped);
        }
    }

    pub(super) fn lose(&mut self, path: &str, rule: &'static str) {
        let path = shown_path(path);
        if !(self.rules.iter()).any(|known| known.rule == rule && known.path == path) {
            self.rules.push(LostRule { path, rule });
        }
    }

    /// Adds those of `other` that are not there yet.
    pub(super) fn extend(&mut self, other: Notes) {
        let Notes {
            dropped,
            rules,
            unsure,
        } = other;
        for Dropped { path, reason } in dropped {
            self.drop(&path, reason);
        }
        for LostRule { path, rule } in rules {
            self.lose(&path, rule);
        }
        for Unsure { path, doubt } in unsure {
            self.doubt(&path, doubt);
        }
    }

    fn doubt(&mut self, path: &str, doubt: Doubt) {
        let unsure = Unsure {
            path: shown_path(path),
            doubt,
        };
        if !self.unsure.contains(&unsure) {
            self.unsure.push(unsure);
        }
    }
}

/// The path of a property, or `/` for the root itself.
fn shown_path(path: &str) -> String {
    if path.is_empty() { "/" } else { path }.to_owned()
}

pub(super) fn key_path(path: &str, key: &str) -> String {
    if path.is_empty() {
        key.to_owned()
    } else {
        format!("{path}.{key}")
    }
}

/// The alternatives of a class that stands for them.
#[derive(Debug, Clone)]
pub(super) struct Union {
    pub keyword: &'static str,
    pub members: Vec<usize>,
}

pub(super) struct Class<'s> {
    /// The nodes of its objects; several when `_type_` gives the same name to several contents.
    variants: Vec<Nodes<'s>>,
    pub hint: Hint,
    /// The class whose property led here.
    pub owner: Option<usize>,
    pub path: String,
    pub title: Option<String>,
    pub parent: Option<usize>,
    /// The keyword that gives its super class: `allOf`, or that of a union.
    pub link: &'static str,
    /// It stands for alternatives: known before they are read.
    is_union: bool,
    /// It is in the list of the classes to read.
    is_waiting: bool,
    /// Its properties in the count of all.
    size: usize,
    pub union: Option<Union>,
    /// A property holds its objects, or the root is one.
    pub is_place: bool,
    /// `_type_` is described, but its value is not fixed.
    pub has_free_type: bool,
    /// `_type_` is required.
    pub needs_type: bool,
    pub properties: Vec<Property>,
    /// The keys required that the class does not describe.
    pub needs: Vec<String>,
    pub notes: Notes,
}

/// A property being typed.
struct Place<'a> {
    owner: usize,
    key: &'a str,
    path: &'a str,
}

/// The type of a value, and what goes with it.
struct Typed {
    ty: Type,
    is_nullable: bool,
    items: Items,
    default: Option<String>,
    title: Option<String>,
}

/// The number of values, and whether they are all different.
struct Items {
    min: i32,
    /// -1 for no limit.
    max: i32,
    is_unique: bool,
}

impl Items {
    /// `true` for those of a list: [`Classes::items`] never gives it a maximum of 1.
    fn is_list(&self) -> bool {
        self.max != 1
    }

    /// Those of a value alone.
    const ONE: Items = Items {
        min: 0,
        max: 1,
        is_unique: false,
    };
}

pub(super) struct Classes<'s> {
    pub schema: Schema<'s>,
    pub all: Vec<Class<'s>>,
    by_nodes: HashMap<Vec<Address>, usize>,
    by_tag: HashMap<&'s str, usize>,
    /// The classes to read, or to read again.
    waiting: VecDeque<usize>,
    /// The patterns met, translated; `None` for one without equivalent.
    patterns: HashMap<&'s str, Option<Pattern>>,
    /// The properties of all the classes read.
    count: usize,
}

/// The root found: its class, and the name of the reference that holds the objects of a list.
pub(super) struct Root {
    pub class: usize,
    pub list: Option<String>,
}

impl<'s> Classes<'s> {
    pub(super) fn new(schema: Schema<'s>) -> Classes<'s> {
        Classes {
            schema,
            all: Vec::new(),
            by_nodes: HashMap::new(),
            by_tag: HashMap::new(),
            waiting: VecDeque::new(),
            patterns: HashMap::new(),
            count: 0,
        }
    }

    /// Reads the classes from the root of the schema. `list` names the reference that holds the
    /// objects of a schema that describes a list.
    pub(super) fn read(&mut self, root: &'s Json, list: &str) -> Result<Root, ImportError> {
        let (nodes, name) = self.schema.follow(vec![root]);
        let kinds = self.schema.kinds_of(&nodes);
        let root = if kinds == kind::LIST {
            self.root_of_list(nodes, list)
        } else if kinds & !kind::NULL == kind::OBJECT {
            let place = Place {
                owner: 0,
                key: "",
                path: "",
            };
            let class = self.class_of(nodes, name, false, &place);
            let class = class.map_err(|_| ImportError::NoObject(FileKind::Schema))?;
            self.all[class].owner = None;
            self.all[class].is_place = true;
            Ok(Root { class, list: None })
        } else {
            Err(ImportError::NoObject(FileKind::Schema))
        }?;
        while let Some(class) = self.waiting.pop_front() {
            self.all[class].is_waiting = false;
            self.read_class(class);
            if self.count > MAX_ELEMENTS || self.schema.is_exhausted() {
                return Err(ImportError::TooManyKeys(FileKind::Schema));
            }
        }
        Ok(root)
    }

    fn root_of_list(&mut self, nodes: Nodes<'s>, list: &str) -> Result<Root, ImportError> {
        self.all.push(Class {
            is_place: true,
            ..Class::new(Vec::new(), Hint::new(None, "", false), None, "")
        });
        let place = Place {
            owner: 0,
            key: list,
            path: list,
        };
        let mut notes = Notes::default();
        let typed = (self.type_of(nodes, &place, &mut notes).ok())
            .filter(|typed| typed.ty.class().is_some())
            .ok_or(ImportError::NoObject(FileKind::Schema))?;
        // The list is the whole file, never absent.
        let property = Property {
            key: list.to_owned(),
            ty: typed.ty,
            is_unique: typed.items.is_unique,
            conditional: Vec::new(),
            lower: typed.items.min,
            upper: typed.items.max,
            default: None,
            title: typed.title,
            path: list.to_owned(),
        };
        self.all[0].properties.push(property);
        self.all[0].notes = notes;
        Ok(Root {
            class: 0,
            list: Some(list.to_owned()),
        })
    }

    fn read_later(&mut self, class: usize) {
        if !self.all[class].is_waiting {
            self.all[class].is_waiting = true;
            self.waiting.push_back(class);
        }
    }

    /// The class of the objects that `nodes` describe; `name` is that of their definition.
    fn class_of(
        &mut self,
        nodes: Nodes<'s>,
        name: Option<&str>,
        is_list: bool,
        place: &Place<'_>,
    ) -> Result<usize, DropReason> {
        let address = addresses(&nodes);
        if let Some(&class) = self.by_nodes.get(&address) {
            return Ok(class);
        }
        let union = self.schema.tagged_union(&nodes);
        if let Some((_, alternatives)) = &union
            && !alternatives.iter().all(|a| can_name_class(a.tag))
        {
            return Err(DropReason::TypeName);
        }
        // Without alternatives to tell apart, an object of this very class.
        let props = (union.is_none()).then(|| self.schema.props(&nodes, Without::default()));
        let tag = props.as_ref().and_then(|props| self.schema.tag(props));
        let needs_type = tag.is_some_and(|(_, is_required)| is_required);
        let tag = tag.map(|(tag, _)| tag);
        if tag.is_some_and(|tag| !can_name_class(tag)) {
            return Err(DropReason::TypeName);
        }
        if let Some(&class) = tag.and_then(|tag| self.by_tag.get(tag)) {
            // A single class can have this name: it takes both contents.
            self.all[class].needs_type |= needs_type;
            self.all[class].variants.push(nodes);
            self.read_later(class);
            self.by_nodes.insert(address, class);
            return Ok(class);
        }
        if let Some(props) = &props {
            self.check_described(&nodes, props)?;
        }
        let class = self.all.len();
        let title = nodes.iter().find_map(|node| title_of(node));
        let hint = match tag {
            Some(tag) => Hint {
                name: tag.to_owned(),
                origin: Origin::Tag,
            },
            None => Hint::new(name, place.key, is_list),
        };
        self.all.push(Class {
            title: title.map(str::to_owned),
            is_union: union.is_some(),
            needs_type,
            ..Class::new(vec![nodes], hint, Some(place.owner), place.path)
        });
        self.by_nodes.insert(address, class);
        if let Some(tag) = tag {
            self.by_tag.insert(tag, class);
        }
        self.read_later(class);
        Ok(class)
    }

    /// The class of the objects of several others, which alternatives give to a same property.
    /// `None` if `_type_` tells only some of these objects apart.
    fn merged_class(
        &mut self,
        classes: &[usize],
        is_list: bool,
        place: &Place<'_>,
    ) -> Option<usize> {
        let (&first, others) = classes.split_first()?;
        if others.iter().all(|&class| class == first) {
            return Some(first);
        }
        let is_union = self.all[first].is_told();
        if (others.iter()).any(|&class| self.all[class].is_told() != is_union) {
            return None;
        }
        let mut variants: Vec<(Vec<Address>, Nodes<'s>)> = Vec::new();
        for &class in classes {
            for nodes in &self.all[class].variants {
                let address = addresses(nodes);
                if !variants.iter().any(|(known, _)| *known == address) {
                    variants.push((address, nodes.clone()));
                }
            }
        }
        // The same class whatever the order in which its variants come.
        let mut address: Vec<Vec<Address>> = variants.iter().map(|(a, _)| a.clone()).collect();
        address.sort_unstable();
        let address = address.join(&ptr::null());
        if let Some(&class) = self.by_nodes.get(&address) {
            return Some(class);
        }
        let class = self.all.len();
        let variants = variants.into_iter().map(|(_, nodes)| nodes).collect();
        let hint = Hint::new(None, place.key, is_list);
        self.all.push(Class {
            is_place: true,
            is_union,
            ..Class::new(variants, hint, Some(place.owner), place.path)
        });
        self.by_nodes.insert(address, class);
        self.read_later(class);
        Some(class)
    }

    /// Refuses an object of which nothing is said, or only the values of any key.
    fn check_described(&mut self, nodes: &[&'s Json], props: &Props<'s>) -> Result<(), DropReason> {
        let parts = self.schema.all_parts(nodes);
        // An object always empty has a class: it says all of it.
        let is_closed = |part: &&Json| part.get("additionalProperties") == Some(&Json::Bool(false));
        if !props.list.is_empty() || !props.has_free_keys && parts.iter().any(is_closed) {
            Ok(())
        } else if props.is_broken {
            Err(DropReason::Reference)
        } else {
            Err(DropReason::FreeKeys)
        }
    }

    /// Reads, or reads again, the content of a class.
    fn read_class(&mut self, class: usize) {
        let variants = self.all[class].variants.clone();
        let path = self.all[class].path.clone();
        let mut notes = Notes::default();
        let mut without = Without::default();
        let mut parent = None;
        let mut union = None;
        let props = if let [nodes] = variants.as_slice() {
            if let Some((place, alternatives)) = self.schema.tagged_union(nodes) {
                without.union = Some(place);
                let members = self.members(class, alternatives, &path, &mut notes);
                let keyword = place.1;
                union = Some(Union { keyword, members });
            }
            if let Some((above, address)) = self.super_class(class, nodes, &mut notes) {
                parent = Some(above);
                without.parent = Some(address);
            }
            self.schema.props(nodes, without)
        } else if self.all[class].is_union {
            let (props, merged) = self.merged_union(class, &variants, &path, &mut notes);
            union = Some(merged);
            props
        } else {
            let all: Vec<Props<'s>> = (variants.iter())
                .map(|nodes| self.schema.props(nodes, Without::default()))
                .collect();
            let keys = |props: &Props<'s>| -> HashSet<(&'s str, bool)> {
                let list = props.list.iter();
                list.map(|prop| (prop.key, prop.is_required)).collect()
            };
            let are_alike = all.windows(2).all(|pair| keys(&pair[0]) == keys(&pair[1]));
            let mut props = Props::either(all);
            props.is_merged |= !are_alike;
            props
        };
        if props.has_free_keys {
            notes.drop(&path, DropReason::FreeKeys);
        }
        if props.is_broken {
            notes.drop(&path, DropReason::Reference);
        }
        if props.is_merged {
            notes.doubt(&path, Doubt::Alternatives);
        }
        for rule in &props.rules {
            notes.lose(&path, rule);
        }
        // It may have been read before, with fewer variants.
        self.count -= self.all[class].size;
        self.all[class].size = props.list.len();
        self.count += props.list.len();
        let is_told = self.all[class].is_told();
        let mut has_free_type = false;
        let mut properties = Vec::new();
        for prop in props.list {
            if prop.key == TYPE_KEY {
                has_free_type = !is_told;
            } else if self.count <= MAX_ELEMENTS {
                let mut own = Notes::default();
                let property = self.property(class, &path, prop, &mut own);
                notes.dropped.extend(own.dropped);
                // Those of a property left out say nothing more.
                if let Some(property) = property {
                    properties.push(property);
                    notes.rules.extend(own.rules);
                }
            }
        }
        let needs = props.needs.into_iter().filter(|key| *key != TYPE_KEY);
        let read = &mut self.all[class];
        read.needs = needs.map(str::to_owned).collect();
        read.properties = properties;
        read.has_free_type = has_free_type;
        read.parent = parent;
        read.union = union;
        read.notes = notes;
    }

    /// The classes of the alternatives of `class`.
    fn members(
        &mut self,
        class: usize,
        alternatives: Vec<Alternative<'s>>,
        path: &str,
        notes: &mut Notes,
    ) -> Vec<usize> {
        let mut members = Vec::new();
        for alternative in alternatives {
            if !alternative.is_certain {
                notes.doubt(path, Doubt::OptionalType);
            }
            let place = Place {
                owner: class,
                key: alternative.tag,
                path,
            };
            // Refused only for a reason that the class of the union had too.
            if let Ok(member) = self.class_of(alternative.nodes, None, false, &place)
                && !members.contains(&member)
            {
                members.push(member);
            }
        }
        members
    }

    /// Several unions, or objects that `_type_` names, for a same property: all their
    /// alternatives together.
    fn merged_union(
        &mut self,
        class: usize,
        variants: &[Nodes<'s>],
        path: &str,
        notes: &mut Notes,
    ) -> (Props<'s>, Union) {
        let mut keyword = None;
        let mut lists: Vec<Vec<usize>> = Vec::new();
        let mut all = Vec::new();
        for nodes in variants {
            let alternatives = match self.schema.tagged_union(nodes) {
                Some((place, alternatives)) => {
                    keyword = keyword.or(Some(place.1));
                    let without = Without {
                        union: Some(place),
                        ..Without::default()
                    };
                    all.push(self.schema.props(nodes, without));
                    alternatives
                }
                None => {
                    all.push(Props::default());
                    let props = self.schema.props(nodes, Without::default());
                    let tag = self.schema.tag(&props).into_iter();
                    tag.map(|(tag, is_certain)| Alternative {
                        tag,
                        nodes: nodes.clone(),
                        is_certain,
                    })
                    .collect()
                }
            };
            let mut members = self.members(class, alternatives, path, notes);
            members.sort_unstable();
            lists.push(members);
        }
        let keyword = keyword.unwrap_or("anyOf");
        if lists.windows(2).any(|pair| pair[0] != pair[1]) {
            // Each place accepts the alternatives of the others.
            notes.lose(path, keyword);
        }
        let mut members = lists.concat();
        members.sort_unstable();
        members.dedup();
        (Props::either(all), Union { keyword, members })
    }

    /// The class of the first definition of an object that the nodes extend, with the address of
    /// this definition.
    fn super_class(
        &mut self,
        class: usize,
        nodes: &[&'s Json],
        notes: &mut Notes,
    ) -> Option<(usize, Address)> {
        let refs = self.schema.gather(nodes).refs;
        let is_object = |node| self.schema.kinds(node) & !kind::NULL == kind::OBJECT;
        let target = refs.into_iter().find(|target| is_object(target.node))?;
        let address = ptr::from_ref(target.node);
        let (nodes, name) = self.schema.follow(vec![target.node]);
        let path = self.all[class].path.clone();
        let place = Place {
            owner: class,
            key: "",
            path: &path,
        };
        let above = self.class_of(nodes, name.or(target.name), false, &place);
        let above = above.ok()?;
        if self.is_above(class, above) {
            // They would extend each other: the properties are copied instead.
            notes.lose(&path, "allOf");
            return None;
        }
        // Now, for a class read later that would close the circle.
        self.all[class].parent = Some(above);
        Some((above, address))
    }

    /// `true` if `above` is `class`, or one of its super classes.
    fn is_above(&self, above: usize, class: usize) -> bool {
        self.line(class).any(|class| class == above)
    }

    fn property(
        &mut self,
        class: usize,
        class_path: &str,
        prop: Prop<'s>,
        notes: &mut Notes,
    ) -> Option<Property> {
        let path = key_path(class_path, prop.key);
        if !is_identifier(prop.key) {
            notes.drop(&path, DropReason::KeyName);
            return None;
        }
        let place = Place {
            owner: class,
            key: prop.key,
            path: &path,
        };
        let mut all: Vec<Typed> = Vec::new();
        for nodes in prop.variants {
            // Nothing is said of the value, or none is allowed: the key is not there.
            if nodes.is_empty() || self.schema.kinds_of(&nodes) == 0 {
                continue;
            }
            match self.type_of(nodes, &place, notes) {
                Ok(typed) => all.push(typed),
                Err(reason) => {
                    notes.drop(&path, reason);
                    return None;
                }
            }
        }
        // A single class for all the objects.
        let classes: Option<Vec<usize>> = all.iter().map(|typed| typed.ty.class()).collect();
        let are_lists = all.first().is_some_and(|typed| typed.items.is_list());
        let common = classes.and_then(|classes| self.merged_class(&classes, are_lists, &place));
        let mut all = all.into_iter();
        let mut typed = all.next()?;
        for other in all {
            let Some(joined) = typed.join(other, common) else {
                notes.drop(&path, DropReason::MixedKinds);
                return None;
            };
            typed = joined;
        }
        let is_list = typed.items.is_list();
        let is_required = prop.is_required && !typed.is_nullable;
        if prop.is_required && (typed.is_nullable || is_list && typed.items.min == 0) {
            // An empty list or an absent value is not written.
            notes.lose(&path, "required");
        }
        if is_list && !is_required && typed.items.min > 0 {
            notes.lose(&path, "minItems");
        }
        let mut conditional = Vec::new();
        for nodes in prop.conditional {
            if typed.ty.class().is_none() || nodes.is_empty() {
                // A value is described enough without it.
                continue;
            }
            // Its rules are those of the condition, which is listed.
            match self.type_of(nodes, &place, &mut Notes::default()) {
                Ok(other) => match other.ty {
                    Type::Class(class) if other.items.is_list() == is_list => {
                        conditional.push(class)
                    }
                    // Another kind of value contradicts the property: no file has it.
                    _ => {}
                },
                Err(DropReason::Untyped) => {}
                Err(reason) => notes.drop(&path, reason),
            }
        }
        Some(Property {
            conditional,
            key: prop.key.to_owned(),
            lower: match (is_required, is_list) {
                (false, _) => 0,
                (true, false) => 1,
                (true, true) => typed.items.min,
            },
            upper: typed.items.max,
            is_unique: typed.items.is_unique,
            ty: typed.ty,
            default: typed.default,
            title: typed.title,
            path,
        })
    }

    fn type_of(
        &mut self,
        own: Nodes<'s>,
        place: &Place<'_>,
        notes: &mut Notes,
    ) -> Result<Typed, DropReason> {
        let kinds = self.schema.kinds_of(&own);
        let (nodes, name) = self.schema.follow(own.clone());
        // Without its reference, a value would seem free of what it says.
        let is_broken = self.schema.is_broken(&nodes);
        let single = kinds & !kind::NULL;
        if is_broken && single != kind::OBJECT {
            return Err(DropReason::Reference);
        }
        let is_list = single == kind::LIST;
        let (ty, items) = match single {
            // Nothing is said, or only `null`.
            _ if kinds == kind::ANY || single == 0 => return Err(DropReason::Untyped),
            kind::LIST => {
                let ty = self.type_of_items(&nodes, place, notes)?;
                let items = self.items(&nodes, &ty, place.path, notes);
                (ty, items)
            }
            _ => {
                let ty = self.single_type(single, nodes.clone(), name, false, place, notes)?;
                (ty, Items::ONE)
            }
        };
        let parts = if ty.class().is_none() || is_list {
            self.schema.all_parts(&own)
        } else {
            Vec::new()
        };
        let mut defaults = (own.iter().chain(&parts)).filter_map(|node| node.get("default"));
        let default = if is_list {
            // An empty list is an absent one.
            if defaults.any(|value| !matches!(value, Json::List(values) if values.is_empty())) {
                notes.lose(place.path, "default");
            }
            None
        } else {
            (defaults.find_map(default_text)).filter(|text| ty.accepts(text))
        };
        // The title of a definition is that of a type, not of each property that has it.
        let own = self.schema.gather(&own).parts;
        let title = own.into_iter().find_map(title_of);
        Ok(Typed {
            ty,
            is_nullable: kinds & kind::NULL != 0,
            items,
            default,
            title: title.map(str::to_owned),
        })
    }

    /// The type of a value, or of an element of a list, whose single kind is `single`; `name` is that
    /// of its definition.
    fn single_type(
        &mut self,
        single: u8,
        nodes: Nodes<'s>,
        name: Option<&str>,
        is_list: bool,
        place: &Place<'_>,
        notes: &mut Notes,
    ) -> Result<Type, DropReason> {
        let hint = || Hint::new(name, place.key, is_list);
        let base = match single {
            kind::OBJECT => {
                let class = self.class_of(nodes, name, is_list, place)?;
                self.all[class].is_place = true;
                return Ok(Type::Class(class));
            }
            kind::BOOL => "Boolean",
            kind::INT => "Int",
            kind::FLOAT | kind::NUMBER => "Float",
            kind::TEXT => match self.schema.texts(&nodes).filter(|t| !t.is_empty()) {
                Some(texts) => {
                    let literals = self.literals(&texts, &nodes, place.path, notes);
                    let hint = hint();
                    return Ok(Type::Enum { hint, literals });
                }
                None => "String",
            },
            _ => return Err(DropReason::MixedKinds),
        };
        Ok(self.value_type(base, &nodes, hint(), place.path, notes))
    }

    /// The literals of an enum, of which the other rules of the value may refuse some.
    fn literals(
        &mut self,
        texts: &[Literal<'s>],
        nodes: &[&'s Json],
        path: &str,
        notes: &mut Notes,
    ) -> Vec<EnumText> {
        let parts = self.schema.all_parts(nodes);
        for rule in parts.iter().flat_map(|part| rules_of(part)) {
            notes.lose(path, rule);
        }
        for ((_, keyword), alternatives) in self.schema.unions(&parts) {
            if self.schema.texts_of_all(&alternatives).is_none() {
                notes.lose(path, keyword);
            }
        }
        let facets = facets("String", &parts, &mut self.patterns, |rule| {
            notes.lose(path, rule);
        });
        let mut literals: Vec<EnumText> = Vec::new();
        for literal in texts {
            let is_known = literals.iter().any(|known| known.text == literal.text);
            if !is_known && facets.accept(literal.text) {
                literals.push(EnumText {
                    text: literal.text.to_owned(),
                    title: literal.title.map(str::to_owned),
                });
            }
        }
        literals
    }

    /// The bounds of a list of elements of type `ty`, and whether they are all different: what the
    /// schema says, unless the model would be stricter.
    fn items(&mut self, nodes: &[&'s Json], ty: &Type, path: &str, notes: &mut Notes) -> Items {
        let parts = self.schema.all_parts(nodes);
        // Two texts can give the same instant.
        let can_be_unique = ty.base().is_some_and(|base| base != "DateTime");
        let rules: Vec<&str> = parts.iter().flat_map(|part| rules_of(part)).collect();
        let is_unique = can_be_unique && rules.contains(&UNIQUE);
        let bound = |part: &&Json, key| Some(part.get(key)?.number()? as i32);
        let min = parts.iter().filter_map(|part| bound(part, "minItems"));
        let max = parts.iter().filter_map(|part| bound(part, "maxItems"));
        let (min, max) = (min.max().unwrap_or(0).max(0), max.min());
        let unions = self.schema.unions(&parts).into_iter();
        let unions = unions.map(|((_, keyword), _)| keyword);
        for rule in rules.into_iter().chain(unions) {
            if !(is_unique && rule == UNIQUE) {
                notes.lose(path, rule);
            }
        }
        let max = match max {
            None => -1,
            // An upper bound of 1 would mean a single value, not a list.
            Some(max) if max < 2 || max < min => {
                notes.lose(path, "maxItems");
                -1
            }
            Some(max) => max,
        };
        Items {
            min,
            max,
            is_unique,
        }
    }

    /// The type of the elements of a list.
    fn type_of_items(
        &mut self,
        nodes: &[&'s Json],
        place: &Place<'_>,
        notes: &mut Notes,
    ) -> Result<Type, DropReason> {
        let parts = self.schema.all_parts(nodes);
        let mut items = Vec::new();
        for part in &parts {
            let described = part.get("items");
            if part.get("prefixItems").is_some() || matches!(described, Some(Json::List(_))) {
                return Err(DropReason::PlaceTypes);
            }
            items.extend(described.filter(|node| node.is_object()));
        }
        if self.schema.has_other_items(&parts) {
            return Err(DropReason::MixedKinds);
        }
        let kinds = self.schema.kinds_of(&items);
        let (nodes, name) = self.schema.follow(items);
        let single = kinds & !kind::NULL;
        if kinds != kind::OBJECT && self.schema.is_broken(&nodes) {
            return Err(DropReason::Reference);
        }
        match single {
            _ if kinds == kind::ANY => Err(DropReason::Untyped),
            kind::LIST => Err(DropReason::NestedLists),
            kind::OBJECT if single != kinds => Err(DropReason::MixedKinds),
            _ => {
                let ty = self.single_type(single, nodes, name, true, place, notes)?;
                // An element is never absent.
                match single == kinds {
                    true => Ok(ty),
                    false => Err(DropReason::NullElement),
                }
            }
        }
    }

    /// The type of a value of type `base` that is not a text among others.
    fn value_type(
        &mut self,
        base: &'static str,
        nodes: &[&'s Json],
        hint: Hint,
        path: &str,
        notes: &mut Notes,
    ) -> Type {
        let parts = self.schema.all_parts(nodes);
        for part in &parts {
            for rule in rules_of(part) {
                notes.lose(path, rule);
            }
            for rule in ["enum", "const"] {
                if part.get(rule).is_some() {
                    notes.lose(path, rule);
                }
            }
        }
        // Each alternative restricts the value in its way: no restriction accepts them all.
        for ((_, keyword), _) in self.schema.unions(&parts) {
            notes.lose(path, keyword);
        }
        let format = parts.iter().find_map(|part| part.get("format")?.text());
        let base = match (base, format) {
            ("String", Some("date")) => "Date",
            ("String", Some("date-time")) => "DateTime",
            _ => base,
        };
        let facets = facets(base, &parts, &mut self.patterns, |rule| {
            notes.lose(path, rule);
        });
        if facets == Facets::default() {
            Type::Base(base)
        } else {
            Type::Data { hint, base, facets }
        }
    }
}

impl<'s> Class<'s> {
    fn new(variants: Vec<Nodes<'s>>, hint: Hint, owner: Option<usize>, path: &str) -> Class<'s> {
        Class {
            variants,
            hint,
            owner,
            path: path.to_owned(),
            title: None,
            parent: None,
            link: "allOf",
            is_union: false,
            is_waiting: false,
            size: 0,
            union: None,
            is_place: false,
            has_free_type: false,
            needs_type: false,
            properties: Vec::new(),
            needs: Vec::new(),
            notes: Notes::default(),
        }
    }

    /// `true` if `_type_` names the class of its objects in the files.
    pub(super) fn is_told(&self) -> bool {
        self.is_union || self.hint.origin == Origin::Tag
    }
}

impl Typed {
    /// The type of both; `common` is the class of the objects of both, if they are objects.
    fn join(self, other: Typed, common: Option<usize>) -> Option<Typed> {
        if self.items.is_list() != other.items.is_list() {
            return None;
        }
        Some(Typed {
            ty: self.ty.join(&other.ty, common)?,
            is_nullable: self.is_nullable || other.is_nullable,
            items: Items {
                min: self.items.min.min(other.items.min),
                max: wider(self.items.max, other.items.max),
                is_unique: self.items.is_unique && other.items.is_unique,
            },
            default: self
                .default
                .filter(|text| other.default.as_ref() == Some(text)),
            title: self.title.or(other.title),
        })
    }
}

/// A default value as a data file writes it.
fn default_text(value: &Json) -> Option<String> {
    match value {
        Json::Text(text) => Some(text.clone()),
        Json::Bool(value) => Some(value.to_string()),
        Json::Number(number) => Some(number.to_string()),
        Json::Null | Json::List(_) | Json::Object(_) => None,
    }
}

/// The restrictions on a value of type `base`; `patterns` keeps those translated, and `lose`
/// receives the rules that a data type does not express.
fn facets<'s>(
    base: &str,
    parts: &[&'s Json],
    patterns: &mut HashMap<&'s str, Option<Pattern>>,
    mut lose: impl FnMut(&'static str),
) -> Facets {
    let mut facets = Facets::default();
    let is_text = base == "String";
    let is_number = matches!(base, "Int" | "Float");
    let highest = |known: Option<f64>, new: f64| Some(known.map_or(new, |known| known.max(new)));
    let lowest = |known: Option<f64>, new: f64| Some(known.map_or(new, |known| known.min(new)));
    for part in parts {
        let number = |key| part.get(key).and_then(Json::number);
        if let Some(pattern) = part.get("pattern").and_then(Json::text) {
            let is_first = is_text && facets.pattern.is_none();
            if is_first {
                let translated = patterns.entry(pattern);
                facets.pattern = translated.or_insert_with(|| translate(pattern)).clone();
            }
            let is_kept = is_first && facets.pattern.is_some();
            if !is_kept && (is_text || is_date(base)) {
                lose("pattern");
            }
        }
        for (key, is_min) in [("minLength", true), ("maxLength", false)] {
            let Some(length) = number(key).filter(|&length| !is_min || length > 0.0) else {
                continue;
            };
            let length = (length as i64).max(0);
            if is_date(base) {
                lose(key);
            } else if is_text && is_min {
                facets.min_length = facets.min_length.max(Some(length));
            } else if is_text {
                let known = facets.max_length.unwrap_or(length);
                facets.max_length = Some(known.min(length));
            }
        }
        if !is_number {
            continue;
        }
        let is_int = base == "Int";
        let exclusive = |key: &'static str, inclusive: Option<f64>| match part.get(key)? {
            // In draft-04, a flag on the other bound.
            Json::Bool(true) => inclusive,
            value => value.number(),
        };
        let (min, max) = (number("minimum"), number("maximum"));
        let above = exclusive("exclusiveMinimum", min);
        let below = exclusive("exclusiveMaximum", max);
        if let Some(min) = min {
            facets.min = highest(facets.min, if is_int { min.ceil() } else { min });
        }
        if let Some(max) = max {
            facets.max = lowest(facets.max, if is_int { max.floor() } else { max });
        }
        match above {
            Some(above) if is_int => facets.min = highest(facets.min, above.floor() + 1.0),
            Some(_) => lose("exclusiveMinimum"),
            None => {}
        }
        match below {
            Some(below) if is_int => facets.max = lowest(facets.max, below.ceil() - 1.0),
            Some(_) => lose("exclusiveMaximum"),
            None => {}
        }
    }
    // Bounds that no value respects: no model has them.
    if (facets.min.zip(facets.max)).is_some_and(|(min, max)| min > max) {
        lose("minimum");
        (facets.min, facets.max) = (None, None);
    }
    if (facets.min_length.zip(facets.max_length)).is_some_and(|(min, max)| min > max) {
        lose("minLength");
        (facets.min_length, facets.max_length) = (None, None);
    }
    facets
}

fn is_date(base: &str) -> bool {
    matches!(base, "Date" | "DateTime")
}
