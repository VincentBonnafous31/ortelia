//! The second step: the classes, their inheritance, the types and the enums, from what was seen
//! of the whole file.
//!
//! The order matters: the classes are first put together (those that share a subclass, then those
//! of the same shape), so that a type is decided from all the values of a property, and only then
//! are the properties common to all the subclasses moved to their super class.
//!
//! Classes are designated by their index in the file seen. A class put into another keeps its
//! index, which [`Classes::find`] leads to the class it went into (a *union-find*).

use std::collections::{BTreeMap, HashMap, HashSet};
use std::mem;

use ortelia_model::metamodel::file::{ClassDef, EnumDef, LiteralDef, PackageDef};

use super::read::{Seen, SeenClass, SeenFeature, SeenFile, kind};
use super::{
    Doubt, DropReason, Dropped, FileKind, ImportedModel, Unsure, attribute, base_type_names,
    class_name, containment, free_name, is_identifier,
};

pub(super) fn conclude(file: SeenFile) -> ImportedModel {
    let root_class = (file.root != 0).then(|| file.classes[file.root].name.clone());
    let named = file.classes.iter().filter(|class| class.is_named);
    let type_names = named.map(|class| class.name.clone()).collect();
    let mut classes = Classes {
        into: (0..file.classes.len()).collect(),
        classes: file.classes,
        root: file.root,
    };
    let parents = classes.inheritance();
    classes.gather_inherited(&parents);
    classes.join_same_shapes(&parents);
    let mut types = Types::decide(classes, parents);
    if file.bad_root_type {
        let path = crate::json::TYPE_KEY.to_owned();
        let reason = DropReason::TypeName;
        types.dropped.insert(0, Dropped { path, reason });
    }
    ImportedModel {
        package: types.package(),
        kind: FileKind::Data,
        root_class,
        root_name: None,
        list: file.list,
        type_names,
        titles: BTreeMap::new(),
        dropped: types.dropped,
        rules: Vec::new(),
        unsure: types.unsure,
    }
}

/// `true` if values of the kinds `kinds` cannot have a single type.
fn is_mixed(kinds: u16) -> bool {
    let families = [
        kind::BOOL,
        kind::NUMBER,
        kind::ANY_TEXT,
        kind::OBJECT,
        kind::LIST,
    ];
    (families.iter().filter(|&&family| kinds & family != 0)).count() > 1
}

/// Why a key cannot be a property, if it cannot.
fn refusal(key: &str, seen: &Seen) -> Option<DropReason> {
    let holds_values = seen.elements != 0;
    if !is_identifier(key) {
        Some(DropReason::KeyName)
    } else if is_mixed(seen.kinds)
        || is_mixed(seen.elements)
        || holds_values && seen.has(kind::HELD)
    {
        Some(DropReason::MixedKinds)
    } else if seen.elements & kind::LIST != 0 {
        Some(DropReason::NestedLists)
    } else if seen.elements & kind::NULL != 0 {
        Some(DropReason::NullElement)
    } else if seen.has(kind::BAD_TYPE) {
        Some(DropReason::TypeName)
    } else if seen.has(kind::REPEATED) {
        Some(DropReason::Repeated)
    } else if seen.has(kind::CYCLE) {
        Some(DropReason::InheritanceCycle)
    } else {
        None
    }
}

/// The super class of each class that has one.
type Parents = HashMap<usize, usize>;
/// A key: its class, and its position among the keys of this class.
type KeyPlace = (usize, usize);

struct Classes {
    classes: Vec<SeenClass>,
    /// The class into which each one was put: itself if it is still there.
    into: Vec<usize>,
    root: usize,
}

impl Classes {
    fn find(&self, mut class: usize) -> usize {
        while self.into[class] != class {
            class = self.into[class];
        }
        class
    }

    /// The features kept of a class.
    fn kept(&self, class: usize) -> impl Iterator<Item = &SeenFeature> {
        self.classes[class]
            .features
            .iter()
            .filter(|feature| refusal(&feature.key, &feature.seen).is_none())
    }

    /// Adds a feature to a class, which may already have its key.
    fn add_feature(&mut self, class: usize, feature: SeenFeature) {
        let features = &mut self.classes[class].features;
        match features.iter_mut().find(|known| known.key == feature.key) {
            Some(known) => {
                known.seen.merge(feature.seen);
                known.place = known.place.or(feature.place);
            }
            None => features.push(feature),
        }
    }

    /// Puts the class `from` into `class`.
    fn join(&mut self, class: usize, from: usize) {
        self.into[from] = class;
        self.classes[class].has_objects |= self.classes[from].has_objects;
        for feature in mem::take(&mut self.classes[from].features) {
            self.add_feature(class, feature);
        }
    }

    /// The classes that the objects of the file use: from the root, those of the keys kept, and
    /// their super classes.
    fn used(&self, parents: &Parents) -> Vec<usize> {
        let mut used = HashSet::new();
        let mut waiting = vec![self.root];
        while let Some(class) = waiting.pop() {
            if !used.insert(class) {
                continue;
            }
            waiting.extend(parents.get(&class));
            // A list of simple values has no class.
            let holders = self
                .kept(class)
                .filter(|feature| feature.seen.elements == 0);
            for feature in holders {
                let held = feature.place.iter().chain(&feature.seen.named);
                waiting.extend(held.map(|&class| self.find(class)));
            }
        }
        let mut used: Vec<usize> = used.into_iter().collect();
        used.sort_unstable();
        used
    }

    /// The super classes: a class named by `_type_` inherits from the class of each key that
    /// holds its objects. As a class has a single super class, the classes of two such keys are
    /// joined, or made to inherit one from the other when `_type_` names both.
    fn inheritance(&mut self) -> Parents {
        // Super classes added between two classes that `_type_` names.
        let mut added: Vec<(usize, usize)> = Vec::new();
        loop {
            let mut above: HashMap<usize, Vec<usize>> = HashMap::new();
            // With the key behind each link, to leave it out of a cycle.
            let mut links: Vec<(usize, usize, Option<KeyPlace>)> = Vec::new();
            for class in 0..self.classes.len() {
                for (index, feature) in self.classes[class].features.iter().enumerate() {
                    if refusal(&feature.key, &feature.seen).is_some() {
                        continue;
                    }
                    let Some(place) = feature.place.map(|place| self.find(place)) else {
                        continue;
                    };
                    for &named in &feature.seen.named {
                        links.push((self.find(named), place, Some((class, index))));
                    }
                }
            }
            links.extend(
                added
                    .iter()
                    .map(|&(class, parent)| (self.find(class), self.find(parent), None)),
            );
            let mut has_cycle = false;
            for (class, parent, key) in links {
                if class == parent || above.get(&class).is_some_and(|all| all.contains(&parent)) {
                    continue;
                }
                if reaches(&above, parent, class) {
                    // Only the keys make cycles: a link is added between unrelated classes.
                    if let Some((class, index)) = key {
                        self.classes[class].features[index].seen.kinds |= kind::CYCLE;
                        has_cycle = true;
                    }
                    continue;
                }
                above.entry(class).or_default().push(parent);
            }
            if !has_cycle && !self.settle_parents(&above, &mut added) {
                // The parents of a class now all inherit from the nearest of them.
                return above
                    .iter()
                    .filter_map(|(&class, all)| {
                        let nearest = all.iter().copied().find(|&near| {
                            all.iter()
                                .all(|&other| other == near || reaches(&above, near, other))
                        })?;
                        Some((class, nearest))
                    })
                    .collect();
            }
        }
    }

    /// Relates the parents of a class that has several unrelated ones. `false` if there was
    /// nothing to do.
    fn settle_parents(
        &mut self,
        above: &HashMap<usize, Vec<usize>>,
        added: &mut Vec<(usize, usize)>,
    ) -> bool {
        let mut changed = false;
        let mut classes: Vec<&usize> = above.keys().collect();
        classes.sort_unstable();
        for class in classes {
            let mut all = above[class].clone();
            all.sort_unstable();
            // The classes that only a key names have no super class: they are unrelated.
            let (named, free): (Vec<usize>, Vec<usize>) = all
                .into_iter()
                .partition(|&parent| self.classes[parent].is_named);
            for pair in free.windows(2) {
                let (first, second) = (self.find(pair[0]), self.find(pair[1]));
                if first != second {
                    self.join(first.min(second), first.max(second));
                    changed = true;
                }
            }
            if changed {
                continue;
            }
            if let (Some(&named), Some(&free)) = (named.first(), free.first())
                && !reaches(above, named, free)
            {
                self.join(named, free);
                return true;
            }
            for (index, &first) in named.iter().enumerate() {
                for &second in &named[index + 1..] {
                    if !reaches(above, first, second) && !reaches(above, second, first) {
                        added.push((second, first));
                        return true;
                    }
                }
            }
        }
        changed
    }

    /// Gives to the super class what a subclass also has: a class cannot declare again a property
    /// that it inherits.
    fn gather_inherited(&mut self, parents: &Parents) {
        for class in by_depth(self.used(parents), parents) {
            let above: Vec<usize> = ancestors(parents, class).collect();
            if above.is_empty() {
                continue;
            }
            for feature in mem::take(&mut self.classes[class].features) {
                let owner = above.iter().copied().find(|&parent| {
                    let features = &self.classes[parent].features;
                    features.iter().any(|known| known.key == feature.key)
                });
                self.add_feature(owner.unwrap_or(class), feature);
            }
        }
    }

    /// Joins the classes without `_type_` that have the same keys, two at least, unless a key
    /// would then hold values of different kinds, or is left out of one of them: each key left
    /// out is listed where it is.
    fn join_same_shapes(&mut self, parents: &Parents) {
        let super_classes: HashSet<usize> = parents.values().copied().collect();
        let mut shapes: HashMap<Vec<Box<str>>, usize> = HashMap::new();
        for class in self.used(parents) {
            let seen = &self.classes[class];
            if class == self.root
                || seen.is_named
                || seen.features.len() < 2
                || super_classes.contains(&class)
            {
                continue;
            }
            let mut keys: Vec<Box<str>> = seen.features.iter().map(|f| f.key.clone()).collect();
            keys.sort_unstable();
            let first = *shapes.entry(keys).or_insert(class);
            if first != class && self.can_join(first, class) {
                self.join(first, class);
            }
        }
    }

    fn can_join(&self, first: usize, second: usize) -> bool {
        self.classes[first].features.iter().all(|feature| {
            let others = &self.classes[second].features;
            let Some(other) = others.iter().find(|other| other.key == feature.key) else {
                return false;
            };
            let mut both = feature.seen.clone();
            both.merge(other.seen.clone());
            refusal(&feature.key, &both).is_none()
        })
    }
}

/// `true` if `class` inherits from `target`, directly or not.
fn reaches(above: &HashMap<usize, Vec<usize>>, class: usize, target: usize) -> bool {
    let mut seen = HashSet::new();
    let mut waiting = vec![class];
    while let Some(class) = waiting.pop() {
        if class == target {
            return true;
        }
        if seen.insert(class) {
            waiting.extend(above.get(&class).into_iter().flatten());
        }
    }
    false
}

fn ancestors(parents: &Parents, class: usize) -> impl Iterator<Item = usize> {
    std::iter::successors(parents.get(&class).copied(), |class| {
        parents.get(class).copied()
    })
}

/// The classes, each after its super class.
fn by_depth(mut classes: Vec<usize>, parents: &Parents) -> Vec<usize> {
    classes.sort_by_key(|&class| ancestors(parents, class).count());
    classes
}

/// The type decided for a property.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Type {
    Base(&'static str),
    /// An enum, by index.
    Enum(usize),
    /// A containment reference to a class, by index.
    Class(usize),
}

/// The literals of one or more attributes of the same key.
struct EnumSeen {
    key: Box<str>,
    /// The first of its attributes has several values: its key is a plural.
    is_list: bool,
    /// The class of its first attribute.
    class: usize,
    literals: Vec<Box<str>>,
}

#[derive(PartialEq)]
struct Property {
    name: Box<str>,
    ty: Type,
    /// It has any number of values, or of objects.
    is_list: bool,
}

/// The classes used, with the types of their properties.
struct Types {
    classes: Classes,
    parents: Parents,
    used: Vec<usize>,
    properties: HashMap<usize, Vec<Property>>,
    enums: Vec<EnumSeen>,
    dropped: Vec<Dropped>,
    unsure: Vec<Unsure>,
}

impl Types {
    fn decide(classes: Classes, parents: Parents) -> Types {
        let used = classes.used(&parents);
        let mut types = Types {
            used,
            classes,
            parents,
            properties: HashMap::new(),
            enums: Vec::new(),
            dropped: Vec::new(),
            unsure: Vec::new(),
        };
        for class in types.used.clone() {
            let mut properties = Vec::new();
            for feature in mem::take(&mut types.classes.classes[class].features) {
                let path = feature.path.clone();
                if let Some(reason) = refusal(&feature.key, &feature.seen) {
                    types.dropped.push(Dropped { path, reason });
                    continue;
                }
                if !feature.seen.has(!kind::NULL) {
                    let doubt = Doubt::Null;
                    types.unsure.push(Unsure { path, doubt });
                } else if feature.seen.has(kind::LIST)
                    && !feature.seen.has(kind::HELD)
                    && feature.seen.elements == 0
                {
                    let doubt = Doubt::EmptyList;
                    types.unsure.push(Unsure { path, doubt });
                }
                let ty = types.type_of(class, &feature);
                properties.push(Property {
                    is_list: feature.seen.has(kind::LIST),
                    name: feature.key,
                    ty,
                });
            }
            types.properties.insert(class, properties);
        }
        types.join_enums();
        types.lift_common();
        types
    }

    fn type_of(&mut self, class: usize, feature: &SeenFeature) -> Type {
        let seen = &feature.seen;
        let is_list = seen.has(kind::LIST);
        if seen.elements == 0 && seen.has(kind::OBJECT | kind::LIST) {
            let place = feature.place.expect("a key that holds objects has a class");
            return Type::Class(self.classes.find(place));
        }
        let kinds = if is_list { seen.elements } else { seen.kinds };
        let has = |wanted| kinds & wanted != 0;
        let texts = kinds & kind::ANY_TEXT;
        if texts == kind::LITERAL {
            self.enums.push(EnumSeen {
                key: feature.key.clone(),
                is_list,
                class,
                literals: seen.literals.clone(),
            });
            return Type::Enum(self.enums.len() - 1);
        }
        Type::Base(if has(kind::BOOL) {
            "Boolean"
        } else if has(kind::FLOAT) {
            "Float"
        } else if has(kind::INT) {
            "Int"
        } else if texts == kind::DATE {
            "Date"
        } else if texts == kind::DATE_TIME {
            "DateTime"
        } else {
            "String"
        })
    }

    /// Joins the enums of the same key that have a literal in common.
    fn join_enums(&mut self) {
        let mut into: Vec<usize> = Vec::new();
        let mut kept: Vec<EnumSeen> = Vec::new();
        let mut by_key: HashMap<Box<str>, Vec<usize>> = HashMap::new();
        for found in mem::take(&mut self.enums) {
            let same_key = by_key.entry(found.key.clone()).or_default();
            let shares = |&index: &usize| {
                (kept[index].literals.iter()).any(|literal| found.literals.contains(literal))
            };
            let sharing: Vec<usize> = same_key.iter().copied().filter(shares).collect();
            let Some((&first, others)) = sharing.split_first() else {
                same_key.push(kept.len());
                into.push(kept.len());
                kept.push(found);
                continue;
            };
            add_literals(&mut kept[first].literals, found.literals);
            // The new one links enums kept so far: they go into the first, and stay empty.
            for &other in others {
                let literals = mem::take(&mut kept[other].literals);
                add_literals(&mut kept[first].literals, literals);
                for target in into.iter_mut().filter(|target| **target == other) {
                    *target = first;
                }
            }
            into.push(first);
        }
        for property in self.properties.values_mut().flatten() {
            if let Type::Enum(index) = &mut property.ty {
                *index = into[*index];
            }
        }
        self.enums = kept;
    }

    /// Moves to a super class the properties that all its subclasses have, two at least, with
    /// the same type.
    fn lift_common(&mut self) {
        let mut children: HashMap<usize, Vec<usize>> = HashMap::new();
        for &class in &self.used {
            if let Some(&parent) = self.parents.get(&class) {
                children.entry(parent).or_default().push(class);
            }
        }
        let deepest_first = by_depth(self.used.clone(), &self.parents).into_iter().rev();
        for class in deepest_first {
            let Some(subclasses) = children.get(&class).filter(|all| all.len() > 1) else {
                continue;
            };
            let has = |subclass: &usize, property: &Property| {
                self.properties[subclass].contains(property)
            };
            let common: HashSet<Box<str>> = self.properties[&subclasses[0]]
                .iter()
                .filter(|property| subclasses.iter().all(|subclass| has(subclass, property)))
                .map(|property| property.name.clone())
                .collect();
            for (index, subclass) in subclasses.iter().enumerate() {
                let own = self.properties.get_mut(subclass).expect("a class used");
                let (lifted, kept) = mem::take(own)
                    .into_iter()
                    .partition(|property| common.contains(&property.name));
                *own = kept;
                if index == 0 {
                    let own = self.properties.get_mut(&class).expect("a class used");
                    own.extend::<Vec<Property>>(lifted);
                }
            }
        }
    }

    /// The package, without its name.
    fn package(&self) -> PackageDef {
        let names = self.class_names();
        let mut taken = base_type_names();
        taken.extend(names.values().cloned());

        // An enum whose literals went into another one is no longer used.
        let mut enum_names: HashMap<usize, String> = HashMap::new();
        let mut enums = Vec::new();
        let mut keys: HashSet<&str> = HashSet::new();
        for (index, seen) in self.enums.iter().enumerate() {
            if seen.literals.is_empty() {
                continue;
            }
            let mut name = class_name(&seen.key, seen.is_list);
            if !keys.insert(&seen.key) {
                name.push_str(&names[&seen.class]);
            }
            let name = free_name(name, &mut taken);
            enum_names.insert(index, name.clone());
            let literals = seen.literals.iter().map(|literal| LiteralDef {
                name: literal.to_string(),
                literal: None,
            });
            enums.push(EnumDef {
                name,
                literals: literals.collect(),
            });
        }

        let supers: HashSet<usize> = (self.used.iter())
            .filter_map(|class| self.parents.get(class).copied())
            .collect();
        let others = self
            .used
            .iter()
            .filter(|&&class| class != self.classes.root);
        let classes = [&self.classes.root].into_iter().chain(others).map(|class| {
            let mut def = ClassDef {
                name: names[class].clone(),
                super_class: self.parents.get(class).map(|parent| names[parent].clone()),
                is_abstract: supers.contains(class) && !self.classes.classes[*class].has_objects,
                qualified: false,
                attributes: Vec::new(),
                references: Vec::new(),
                constraints: Vec::new(),
            };
            for property in &self.properties[class] {
                let name = property.name.to_string();
                let upper = if property.is_list { -1 } else { 1 };
                let type_name = match property.ty {
                    Type::Base(base) => base.to_owned(),
                    Type::Enum(index) => enum_names[&index].clone(),
                    Type::Class(class) => {
                        let type_name = names[&class].clone();
                        def.references.push(containment(name, type_name, upper));
                        continue;
                    }
                };
                def.attributes.push(attribute(name, type_name, upper));
            }
            def
        });
        PackageDef {
            name: String::new(),
            packages: Vec::new(),
            classes: classes.collect(),
            enums,
            data_types: Vec::new(),
        }
    }

    /// The names of the classes used: that of a base type gets a number.
    fn class_names(&self) -> HashMap<usize, String> {
        let name = |class: usize| self.classes.classes[class].name.clone();
        let mut taken = base_type_names();
        let (reserved, free): (Vec<usize>, Vec<usize>) = (self.used.iter())
            .partition(|&&class| taken.contains(&self.classes.classes[class].name));
        let mut names: HashMap<usize, String> =
            free.into_iter().map(|class| (class, name(class))).collect();
        taken.extend(names.values().cloned());
        for class in reserved {
            names.insert(class, free_name(name(class), &mut taken));
        }
        names
    }
}

fn add_literals(all: &mut Vec<Box<str>>, literals: Vec<Box<str>>) {
    for literal in literals {
        if !all.contains(&literal) {
            all.push(literal);
        }
    }
}
