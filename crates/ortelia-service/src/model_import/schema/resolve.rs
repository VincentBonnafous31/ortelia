//! What the nodes of a schema say, their references followed: the kinds of values they allow, the
//! texts of an enum, the properties of an object, the alternatives of a union.
//!
//! A value must often respect several nodes at once: a node, the members of its `allOf`, the
//! target of its `$ref`. They are handled as a list, [`Nodes`]. Nothing here decides on the
//! model: see [`super::classes`].

use std::collections::{HashMap, HashSet};
use std::ptr;

use super::json::Json;
use crate::json::TYPE_KEY;

/// The nodes that a same value must all respect.
pub(super) type Nodes<'s> = Vec<&'s Json>;

/// The place of a node in memory: what identifies it, however it is reached.
pub(super) type Address = *const Json;

pub(super) fn addresses(nodes: &[&Json]) -> Vec<Address> {
    nodes.iter().map(|&node| ptr::from_ref(node)).collect()
}

/// `true` if both lists hold the same nodes in the same order.
fn are_same(first: &[&Json], second: &[&Json]) -> bool {
    first.len() == second.len() && first.iter().zip(second).all(|(a, b)| ptr::eq(*a, *b))
}

/// The kinds of values that a node allows, as bits.
pub(super) mod kind {
    pub const NULL: u8 = 1;
    pub const BOOL: u8 = 2;
    pub const INT: u8 = 4;
    pub const FLOAT: u8 = 8;
    pub const TEXT: u8 = 16;
    pub const OBJECT: u8 = 32;
    pub const LIST: u8 = 64;
    pub const NUMBER: u8 = INT | FLOAT;
    /// Nothing is said of the value.
    pub const ANY: u8 = 127;
}

/// The keywords that list alternatives.
pub(super) const UNIONS: [&str; 2] = ["oneOf", "anyOf"];

/// The rules on a value that no model expresses.
const RULES: [&str; 12] = [
    "multipleOf",
    "uniqueItems",
    "contains",
    "not",
    "if",
    "dependencies",
    "dependentRequired",
    "dependentSchemas",
    "propertyNames",
    "minProperties",
    "maxProperties",
    "unevaluatedItems",
];

/// The other keywords by which a node says more than the reference it holds.
const CONTENT: [&str; 18] = [
    "enum",
    "const",
    "properties",
    "required",
    "items",
    "prefixItems",
    "minItems",
    "maxItems",
    "format",
    "pattern",
    "minLength",
    "maxLength",
    "minimum",
    "maximum",
    "exclusiveMinimum",
    "exclusiveMaximum",
    "then",
    "else",
];

/// Those that describe the values of keys without a name.
const FREE_KEYS: [&str; 2] = ["additionalProperties", "unevaluatedProperties"];

/// Those that describe the items of a list.
const ITEMS: [&str; 2] = ["items", "prefixItems"];

/// How deep references, `allOf` and alternatives are followed: beyond, they go round in circles.
const MAX_DEPTH: usize = 100;
/// The nodes looked at before giving up on a schema that names itself again and again.
const MAX_STEPS: usize = 1_000_000;

/// The keywords by which the kinds of a node depend on those of others.
const KIND_LINKS: [&str; 4] = ["$ref", "allOf", "oneOf", "anyOf"];

/// Where a `$ref` leads.
#[derive(Debug, Clone, Copy)]
pub(super) struct Target<'s> {
    pub node: &'s Json,
    /// The name of the definition.
    pub name: Option<&'s str>,
}

/// Some nodes with the members of their `allOf`, their references apart.
#[derive(Debug, Default)]
pub(super) struct Gathered<'s> {
    pub parts: Vec<&'s Json>,
    pub refs: Vec<Target<'s>>,
    /// A reference to another file, or to nothing.
    pub is_broken: bool,
}

/// A text allowed.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Literal<'s> {
    pub text: &'s str,
    pub title: Option<&'s str>,
}

/// An alternative that `_type_` tells from the others.
#[derive(Debug, Clone)]
pub(super) struct Alternative<'s> {
    pub tag: &'s str,
    pub nodes: Nodes<'s>,
    /// `_type_` is required.
    pub is_certain: bool,
}

/// A list of alternatives, by the node and the keyword that hold it.
pub(super) type UnionPlace = (Address, &'static str);

/// A property of an object.
#[derive(Debug, Clone)]
pub(super) struct Prop<'s> {
    pub key: &'s str,
    /// The nodes of its value; several lists when alternatives describe it differently, of which
    /// an empty one if an alternative says nothing of it.
    pub variants: Vec<Nodes<'s>>,
    /// The nodes that its value must respect too if something else is true.
    pub conditional: Vec<Nodes<'s>>,
    pub is_required: bool,
}

/// What nodes say of an object.
#[derive(Debug, Clone, Default)]
pub(super) struct Props<'s> {
    pub list: Vec<Prop<'s>>,
    places: HashMap<&'s str, usize>,
    /// The keys required without being described here.
    pub needs: Vec<&'s str>,
    /// The values of other keys are described: the keys are data.
    pub has_free_keys: bool,
    pub is_broken: bool,
    /// Alternatives without `_type_` were put together.
    pub is_merged: bool,
    pub rules: Vec<&'static str>,
    /// The nodes lead back to one whose properties are being gathered: its position among them.
    circular: Option<usize>,
}

impl<'s> Props<'s> {
    pub(super) fn get(&self, key: &str) -> Option<&Prop<'s>> {
        self.places.get(key).map(|&place| &self.list[place])
    }

    fn push(&mut self, prop: Prop<'s>) {
        self.places.insert(prop.key, self.list.len());
        self.list.push(prop);
    }

    /// Adds a property that the object must respect too.
    fn add(&mut self, prop: Prop<'s>) {
        let Some(&place) = self.places.get(prop.key) else {
            self.push(prop);
            return;
        };
        let known = &mut self.list[place];
        known.is_required |= prop.is_required;
        known.conditional.extend(prop.conditional);
        // More combinations only loosen the type: the first ones are enough.
        if known.variants.len() * prop.variants.len() > 16 {
            return;
        }
        let both = known.variants.iter().flat_map(|first| {
            prop.variants.iter().map(move |second| {
                let mut nodes = first.clone();
                let others = second.iter().copied();
                nodes.extend(others.filter(|node| !first.iter().any(|f| ptr::eq(*f, *node))));
                nodes
            })
        });
        known.variants = both.collect();
    }

    /// Adds what the object must respect only if something else is true.
    fn add_branches(&mut self, branches: Vec<Props<'s>>) {
        let either = Props::either(branches);
        for mut prop in either.list {
            if let Some(&place) = self.places.get(prop.key) {
                let known = &mut self.list[place].conditional;
                known.extend(prop.variants.into_iter().chain(prop.conditional));
                continue;
            }
            if !prop.variants.iter().any(Vec::is_empty) {
                // Else nothing is said of it.
                prop.variants.push(Vec::new());
            }
            self.push(Prop {
                is_required: false,
                ..prop
            });
        }
        self.has_free_keys |= either.has_free_keys;
        self.is_broken |= either.is_broken;
        self.is_merged |= either.is_merged;
        self.add_rules(either.rules);
    }

    /// What the object must respect too.
    fn add_all(&mut self, other: Props<'s>) {
        for prop in other.list {
            self.add(prop);
        }
        self.needs.extend(other.needs);
        self.has_free_keys |= other.has_free_keys;
        self.is_broken |= other.is_broken;
        self.is_merged |= other.is_merged;
        self.add_circular(other.circular);
        self.add_rules(other.rules);
    }

    fn add_circular(&mut self, position: Option<usize>) {
        self.circular = self.circular.into_iter().chain(position).min();
    }

    fn add_rules(&mut self, rules: impl IntoIterator<Item = &'static str>) {
        for rule in rules {
            if !self.rules.contains(&rule) {
                self.rules.push(rule);
            }
        }
    }

    fn demands(&self, key: &str) -> bool {
        self.get(key).is_some_and(|prop| prop.is_required) || self.needs.contains(&key)
    }

    /// The object has one of these contents: the properties of all of them, of which only those
    /// that each one requires are required.
    pub(super) fn either(all: Vec<Props<'s>>) -> Props<'s> {
        let mut either = Props::default();
        for props in &all {
            for prop in &props.list {
                let Some(&place) = either.places.get(prop.key) else {
                    let is_required = all.iter().all(|props| props.demands(prop.key));
                    either.push(Prop {
                        is_required,
                        ..prop.clone()
                    });
                    continue;
                };
                let known = &mut either.list[place];
                known.conditional.extend(prop.conditional.iter().cloned());
                let known = &mut known.variants;
                for nodes in &prop.variants {
                    if !known.iter().any(|known| are_same(known, nodes)) {
                        known.push(nodes.clone());
                    }
                }
            }
            either.has_free_keys |= props.has_free_keys;
            either.is_broken |= props.is_broken;
            either.is_merged |= props.is_merged;
            either.add_rules(props.rules.iter().copied());
        }
        for prop in &mut either.list {
            if all.iter().any(|props| props.get(prop.key).is_none())
                && !prop.variants.iter().any(Vec::is_empty)
            {
                prop.variants.push(Vec::new());
            }
        }
        if let Some((first, others)) = all.split_first() {
            let needs = first.needs.iter().copied();
            either.needs = needs
                .filter(|&key| either.get(key).is_none() && others.iter().all(|o| o.demands(key)))
                .collect();
        }
        either
    }
}

/// What to leave out of the properties of a class: its super class gives it.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Without {
    /// The target of a reference.
    pub parent: Option<Address>,
    pub union: Option<UnionPlace>,
}

pub(super) struct Schema<'s> {
    root: &'s Json,
    /// The address that the schema gives itself.
    id: Option<&'s str>,
    /// Up to draft-07, the keywords beside a `$ref` do not count.
    refs_stand_alone: bool,
    /// The target of each reference written in the schema; `None` if it is not in it.
    targets: HashMap<&'s str, Option<Target<'s>>>,
    /// Those of every object of the schema.
    kinds: HashMap<Address, u8>,
    /// The nodes whose properties are being gathered.
    open: Vec<Address>,
    /// The unions whose alternatives are being told apart.
    open_unions: Vec<Address>,
    depth: usize,
    steps: usize,
}

impl<'s> Schema<'s> {
    pub(super) fn new(root: &'s Json) -> Schema<'s> {
        let text = |key| root.get(key).and_then(Json::text);
        let mut schema = Schema {
            root,
            // `id` in draft-04.
            id: text("$id")
                .or_else(|| text("id"))
                .map(|id| id.trim_end_matches('#'))
                .filter(|id| !id.is_empty()),
            refs_stand_alone: text("$schema").is_some_and(|schema| schema.contains("draft-0")),
            targets: HashMap::new(),
            kinds: HashMap::new(),
            open: Vec::new(),
            open_unions: Vec::new(),
            depth: 0,
            steps: 0,
        };
        let nodes = schema.find_targets();
        schema.find_all_kinds(nodes);
        schema
    }

    /// `true` if the schema was not read whole.
    pub(super) fn is_exhausted(&self) -> bool {
        self.steps > MAX_STEPS
    }

    /// The node that `reference` designates, if it is in this schema.
    fn resolve(&self, reference: &str) -> Option<Target<'s>> {
        let inside = match self.id {
            Some(id) => reference.strip_prefix(id).unwrap_or(reference),
            None => reference,
        };
        let pointer = match inside.strip_prefix('#') {
            Some(pointer) => pointer,
            // The schema by its own address.
            None if inside.is_empty() => inside,
            None => return None,
        };
        let mut target = Target {
            node: self.root,
            name: None,
        };
        if pointer.is_empty() {
            return Some(target);
        }
        for segment in pointer.strip_prefix('/')?.split('/') {
            let key = percent_decoded(segment)
                .replace("~1", "/")
                .replace("~0", "~");
            match target.node {
                Json::List(items) => target.node = items.get(key.parse::<usize>().ok()?)?,
                node => {
                    let (key, node) = node.entry(&key)?;
                    target.node = node;
                    target.name = (key != "items").then_some(key.as_str());
                }
            }
        }
        Some(target)
    }

    /// Finds the target of every reference. Returns the objects of the schema, each one before
    /// what it contains.
    fn find_targets(&mut self) -> Vec<&'s Json> {
        let mut nodes = Vec::new();
        let mut waiting = vec![self.root];
        while let Some(node) = waiting.pop() {
            waiting.extend(node.items());
            waiting.extend(node.entries().iter().map(|(_, node)| node));
            if node.is_object() {
                nodes.push(node);
            }
            if let Some(reference) = node.get("$ref").and_then(Json::text)
                && !self.targets.contains_key(reference)
            {
                self.targets.insert(reference, self.resolve(reference));
            }
        }
        nodes
    }

    fn target_of(&self, node: &'s Json) -> Option<Option<Target<'s>>> {
        let reference = node.get("$ref")?.text();
        Some(reference.and_then(|text| *self.targets.get(text)?))
    }

    /// The alternatives of `keyword`, but `null`.
    fn alternatives(&self, node: &'s Json, keyword: &str) -> Vec<&'s Json> {
        (node.items_of(keyword).iter())
            .filter(|alternative| self.kinds(alternative) != kind::NULL)
            .collect()
    }

    /// The unions that these nodes hold themselves: two alternatives at least.
    pub(super) fn unions(&self, parts: &[&'s Json]) -> Vec<(UnionPlace, Vec<&'s Json>)> {
        let mut unions = Vec::new();
        for &part in parts {
            for keyword in UNIONS {
                let alternatives = self.alternatives(part, keyword);
                if alternatives.len() > 1 {
                    unions.push(((ptr::from_ref(part), keyword), alternatives));
                }
            }
        }
        unions
    }

    pub(super) fn gather(&mut self, nodes: &[&'s Json]) -> Gathered<'s> {
        let mut found = Gathered::default();
        let mut waiting: Nodes<'s> = nodes.iter().rev().copied().collect();
        while let Some(node) = waiting.pop() {
            self.steps += 1;
            if let Some(target) = self.target_of(node) {
                match target {
                    Some(target) => found.refs.push(target),
                    None => found.is_broken = true,
                }
                if self.refs_stand_alone {
                    continue;
                }
            }
            if !node.is_object() {
                continue;
            }
            found.parts.push(node);
            for keyword in UNIONS {
                // A single alternative is no alternative.
                if let [only] = self.alternatives(node, keyword).as_slice() {
                    waiting.push(only);
                }
            }
            waiting.extend(node.items_of("allOf").iter().rev());
        }
        found
    }

    /// `true` if the nodes, or one of their alternatives, refer to another file or to nothing.
    pub(super) fn is_broken(&mut self, nodes: &[&'s Json]) -> bool {
        let gathered = self.gather(nodes);
        let unions = self.unions(&gathered.parts);
        let mut alternatives = unions.into_iter().flat_map(|(_, all)| all);
        gathered.is_broken || alternatives.any(|node| self.gather(&[node]).is_broken)
    }

    /// `true` if the alternatives or the conditions of a list describe its items in their way.
    pub(super) fn has_other_items(&mut self, parts: &[&'s Json]) -> bool {
        let mut seen: HashSet<Address> = HashSet::new();
        let mut parts = parts.to_vec();
        loop {
            let unions = self.unions(&parts).into_iter().flat_map(|(_, all)| all);
            let mut nodes: Nodes<'s> = unions.collect();
            nodes.extend(parts.iter().flat_map(|part| conditional(part)));
            nodes.retain(|&node| seen.insert(ptr::from_ref(node)));
            if nodes.is_empty() {
                return false;
            }
            parts = self.all_parts(&nodes);
            let mut keywords = parts.iter().flat_map(|part| ITEMS.map(|key| part.get(key)));
            if keywords.any(|items| items.is_some()) {
                return true;
            }
        }
    }

    /// The nodes with all that their references lead to.
    pub(super) fn all_parts(&mut self, nodes: &[&'s Json]) -> Vec<&'s Json> {
        let mut seen: HashSet<Address> = HashSet::new();
        let mut parts = Vec::new();
        let mut waiting: Nodes<'s> = nodes.to_vec();
        while !waiting.is_empty() {
            let gathered = self.gather(&waiting);
            parts.extend(gathered.parts);
            waiting = (gathered.refs.into_iter())
                .map(|target| target.node)
                .filter(|&node| seen.insert(ptr::from_ref(node)))
                .collect();
        }
        parts
    }

    /// The definition that the nodes only designate, with its name; the nodes themselves if they
    /// say more.
    pub(super) fn follow(&mut self, mut nodes: Nodes<'s>) -> (Nodes<'s>, Option<&'s str>) {
        let mut name = None;
        for _ in 0..MAX_DEPTH {
            let mut gathered = self.gather(&nodes);
            let target = gathered.refs.pop();
            let Some(target) = target.filter(|_| gathered.refs.is_empty() && !gathered.is_broken)
            else {
                return (nodes, name);
            };
            let kinds = self.kinds(target.node);
            for part in gathered.parts {
                // `"type": "object"` beside a reference to an object says nothing more.
                let narrows = part.get("type").is_some_and(|t| kinds & !types(t) != 0);
                if narrows || self.has_content(part) {
                    return (nodes, name);
                }
            }
            nodes = vec![target.node];
            name = target.name.or(name);
        }
        // A reference that only leads to itself.
        (Vec::new(), None)
    }

    fn has_content(&self, part: &'s Json) -> bool {
        CONTENT.iter().any(|keyword| part.get(keyword).is_some())
            || rules_of(part).next().is_some()
            || describes_free_keys(part)
            || !self.unions(&[part]).is_empty()
    }

    /// The kinds of values that a node allows.
    pub(super) fn kinds(&self, node: &'s Json) -> u8 {
        if *node == Json::Bool(false) {
            return 0;
        }
        let known = self.kinds.get(&ptr::from_ref(node));
        known.copied().unwrap_or(kind::ANY)
    }

    /// Finds the kinds of every node. They depend on each other, sometimes in circles: each node
    /// starts from any kind, and all are found again until nothing changes, so that the order of
    /// the nodes does not matter.
    fn find_all_kinds(&mut self, mut nodes: Vec<&'s Json>) {
        for _ in 0..MAX_DEPTH {
            let mut has_changed = false;
            // What a node contains comes before it.
            for &node in nodes.iter().rev() {
                let kinds = self.find_kinds(node);
                let former = self.kinds.insert(ptr::from_ref(node), kinds);
                has_changed |= former.unwrap_or(kind::ANY) != kinds;
            }
            if !has_changed {
                break;
            }
            // The others keep the kinds found at first.
            nodes.retain(|node| KIND_LINKS.iter().any(|key| node.get(key).is_some()));
        }
    }

    fn find_kinds(&self, node: &'s Json) -> u8 {
        let mut kinds = kind::ANY;
        if let Some(target) = self.target_of(node) {
            if let Some(target) = target {
                kinds &= self.kinds(target.node);
            }
            if self.refs_stand_alone {
                return kinds;
            }
        }
        if let Some(names) = node.get("type") {
            kinds &= types(names);
        }
        if let Some(values) = node.get("enum") {
            kinds &= values.items().iter().fold(0, |all, v| all | kind_of(v));
        }
        if let Some(value) = node.get("const") {
            kinds &= kind_of(value);
        }
        for member in node.items_of("allOf") {
            kinds &= self.kinds(member);
        }
        for keyword in UNIONS {
            let all = node.items_of(keyword);
            if !all.is_empty() {
                kinds &= all.iter().fold(0, |any, node| any | self.kinds(node));
            }
        }
        // Without a type, what is described tells the kind.
        let has = |keyword| node.get(keyword).is_some();
        if kinds != kind::ANY {
            kinds
        } else if has("properties") || has("patternProperties") || describes_free_keys(node) {
            kind::OBJECT
        } else if ITEMS.into_iter().any(has) {
            kind::LIST
        } else {
            kinds
        }
    }

    pub(super) fn kinds_of(&self, nodes: &[&'s Json]) -> u8 {
        let kinds = nodes.iter().map(|&node| self.kinds(node));
        kinds.fold(kind::ANY, |all, kinds| all & kinds)
    }

    /// The texts that a value can be, if the nodes list them.
    pub(super) fn texts(&mut self, nodes: &[&'s Json]) -> Option<Vec<Literal<'s>>> {
        let mut found: Option<Vec<Literal<'s>>> = None;
        for &node in nodes {
            if let Some(texts) = self.texts_of(node) {
                found = Some(restricted(found, texts));
            }
        }
        found
    }

    fn texts_of(&mut self, node: &'s Json) -> Option<Vec<Literal<'s>>> {
        if self.depth >= MAX_DEPTH || self.is_exhausted() {
            return None;
        }
        self.depth += 1;
        self.steps += 1;
        let texts = self.find_texts(node);
        self.depth -= 1;
        texts
    }

    fn find_texts(&mut self, node: &'s Json) -> Option<Vec<Literal<'s>>> {
        let mut found = None;
        if let Some(target) = self.target_of(node) {
            found = target.and_then(|target| self.texts_of(target.node));
            if self.refs_stand_alone {
                return found;
            }
        }
        let plain = |text| Literal { text, title: None };
        if let Some(text) = node.get("const").and_then(Json::text) {
            found = Some(restricted(found, vec![plain(text)]));
        }
        if let Some(values) = node.get("enum") {
            let values = values.items().iter().filter(|value| **value != Json::Null);
            let texts: Option<Vec<_>> = values.map(|value| value.text().map(plain)).collect();
            if let Some(texts) = texts.filter(|texts| !texts.is_empty()) {
                found = Some(restricted(found, texts));
            }
        }
        for member in node.items_of("allOf") {
            if let Some(texts) = self.texts_of(member) {
                found = Some(restricted(found, texts));
            }
        }
        for keyword in UNIONS {
            let alternatives = self.alternatives(node, keyword);
            if let Some(texts) = self.texts_of_all(&alternatives) {
                found = Some(restricted(found, texts));
            }
        }
        found
    }

    /// The texts of all the alternatives, if each one lists its own.
    pub(super) fn texts_of_all(&mut self, nodes: &[&'s Json]) -> Option<Vec<Literal<'s>>> {
        let mut all: Vec<Literal<'s>> = Vec::new();
        for &node in nodes {
            let mut texts = self.texts_of(node)?;
            if let [only] = texts.as_mut_slice() {
                only.title = title_of(node).or(only.title);
            }
            for literal in texts {
                if !all.iter().any(|known| known.text == literal.text) {
                    all.push(literal);
                }
            }
        }
        (!all.is_empty()).then_some(all)
    }

    /// The properties that the nodes describe.
    pub(super) fn props(&mut self, nodes: &[&'s Json], without: Without) -> Props<'s> {
        let mut props = Props::default();
        let own = addresses(nodes);
        let position = self.open.len();
        // A definition that extends itself says nothing more of itself.
        props.circular = self.open.iter().position(|open| own.contains(open));
        if props.circular.is_some() || self.depth >= MAX_DEPTH || self.is_exhausted() {
            return props;
        }
        self.depth += 1;
        self.open.extend(own);
        let gathered = self.gather(nodes);
        props.is_broken = gathered.is_broken;
        for &part in &gathered.parts {
            for (key, node) in part.entries_of("properties") {
                props.add(Prop {
                    key,
                    variants: vec![vec![node]],
                    conditional: Vec::new(),
                    is_required: false,
                });
            }
            let required = part.items_of("required").iter();
            props.needs.extend(required.filter_map(Json::text));
            props.has_free_keys |= describes_free_keys(part);
            props.add_rules(rules_of(part));
        }
        for target in gathered.refs {
            if without.parent != Some(ptr::from_ref(target.node)) {
                let inherited = self.props(&[target.node], Without::default());
                props.add_all(inherited);
            }
        }
        for (place, alternatives) in self.unions(&gathered.parts) {
            if without.union != Some(place) {
                self.add_alternatives(&mut props, place.1, &alternatives, position);
            }
        }
        let branches = gathered.parts.iter().flat_map(|part| conditional(part));
        let branches: Vec<Props<'s>> = branches
            .map(|node| self.props(&[node], Without::default()))
            .collect();
        props.add_branches(branches);
        let needs = std::mem::take(&mut props.needs);
        for key in needs {
            match props.places.get(key) {
                Some(&place) => props.list[place].is_required = true,
                None if props.needs.contains(&key) => {}
                None => props.needs.push(key),
            }
        }
        props.circular = props.circular.filter(|&hit| hit < position);
        self.open.truncate(position);
        self.depth -= 1;
        props
    }

    /// Adds what the alternatives of a node say. `position` is that of the node among those
    /// whose properties are being gathered.
    fn add_alternatives(
        &mut self,
        props: &mut Props<'s>,
        keyword: &'static str,
        alternatives: &[&'s Json],
        position: usize,
    ) {
        let all: Vec<Props<'s>> = (alternatives.iter())
            .map(|&node| self.props(&[node], Without::default()))
            .collect();
        let circular = all.iter().filter_map(|alternative| alternative.circular);
        if let Some(hit) = circular.min().filter(|&hit| hit < position) {
            // The object is itself one of them, through a super class that lists its subclasses:
            // the others say nothing of it.
            props.add_circular(Some(hit));
            return;
        }
        if all.iter().all(|alternative| alternative.list.is_empty()) {
            // They only tell which keys go together.
            props.add_rules([keyword]);
            for alternative in all {
                props.is_broken |= alternative.is_broken;
                props.has_free_keys |= alternative.has_free_keys;
                props.add_rules(alternative.rules);
            }
            return;
        }
        let mut either = Props::either(all);
        either.is_merged = true;
        props.add_all(either);
    }

    /// The text that `_type_` always has in the objects that `props` describes, and `true` if it
    /// is required.
    pub(super) fn tag(&mut self, props: &Props<'s>) -> Option<(&'s str, bool)> {
        let prop = props.get(TYPE_KEY)?;
        let mut tag = None;
        for nodes in &prop.variants {
            let texts = self.texts(nodes)?;
            let [only] = texts.as_slice() else {
                return None;
            };
            if tag.is_some_and(|tag| tag != only.text) {
                return None;
            }
            tag = Some(only.text);
        }
        Some((tag?, prop.is_required))
    }

    /// The union of the nodes whose alternatives `_type_` tells apart.
    pub(super) fn tagged_union(
        &mut self,
        nodes: &[&'s Json],
    ) -> Option<(UnionPlace, Vec<Alternative<'s>>)> {
        let gathered = self.gather(nodes);
        let unions = self.unions(&gathered.parts);
        unions.into_iter().find_map(|(place, alternatives)| {
            let tagged = self.tagged(nodes, &alternatives);
            Some((place, tagged.filter(|tagged| !tagged.is_empty())?))
        })
    }

    /// The alternatives of a union that `nodes` hold, those of the unions among them included;
    /// `None` if `_type_` does not tell them all apart.
    fn tagged(
        &mut self,
        nodes: &[&'s Json],
        alternatives: &[&'s Json],
    ) -> Option<Vec<Alternative<'s>>> {
        if self.depth >= MAX_DEPTH || self.is_exhausted() {
            return None;
        }
        let position = self.open_unions.len();
        self.open_unions.extend(addresses(nodes));
        self.depth += 1;
        let tagged = self.find_tagged(alternatives);
        self.depth -= 1;
        self.open_unions.truncate(position);
        tagged
    }

    fn find_tagged(&mut self, alternatives: &[&'s Json]) -> Option<Vec<Alternative<'s>>> {
        let mut found = Vec::new();
        for &node in alternatives {
            let (nodes, _) = self.follow(vec![node]);
            if (addresses(&nodes).iter()).any(|open| self.open_unions.contains(open)) {
                // The union itself, among its own alternatives.
                continue;
            }
            if let Some(inner) = self.lone_union(&nodes) {
                found.extend(self.tagged(&nodes, &inner)?);
                continue;
            }
            let props = self.props(&nodes, Without::default());
            let (tag, is_certain) = self.tag(&props)?;
            found.push(Alternative {
                tag,
                nodes,
                is_certain,
            });
        }
        Some(found)
    }

    /// The alternatives of nodes that hold nothing else.
    fn lone_union(&mut self, nodes: &[&'s Json]) -> Option<Vec<&'s Json>> {
        let gathered = self.gather(nodes);
        let has_more = |part: &&Json| {
            CONTENT.iter().any(|keyword| part.get(keyword).is_some()) || describes_free_keys(part)
        };
        if !gathered.refs.is_empty() || gathered.is_broken || gathered.parts.iter().any(has_more) {
            return None;
        }
        let mut unions = self.unions(&gathered.parts);
        let (_, alternatives) = unions.pop()?;
        unions.is_empty().then_some(alternatives)
    }
}

/// The title of a node, for the label of what it describes.
pub(super) fn title_of(node: &Json) -> Option<&str> {
    let title = node.get("title")?.text()?.trim();
    (!title.is_empty()).then_some(title)
}

/// The rules of a node that no model expresses.
pub(super) fn rules_of(node: &Json) -> impl Iterator<Item = &'static str> {
    RULES.into_iter().filter(|rule| match node.get(rule) {
        None | Some(Json::Bool(_) | Json::Null) => node.get(rule).is_some_and(Json::is_true),
        Some(Json::Object(entries)) => !entries.is_empty(),
        Some(value) => value.number() != Some(0.0),
    })
}

/// `true` if a node describes the values of keys that it does not name.
fn describes_free_keys(node: &Json) -> bool {
    let is_described = |value: &Json| !value.entries().is_empty();
    FREE_KEYS
        .iter()
        .any(|key| node.get(key).is_some_and(is_described))
        || (node.entries_of("patternProperties").iter()).any(|(_, v)| *v != Json::Bool(false))
}

/// The nodes that an object respects only if something else is true.
fn conditional(node: &Json) -> impl Iterator<Item = &Json> {
    let branches = ["then", "else"].into_iter().filter_map(|key| node.get(key));
    let dependent = ["dependencies", "dependentSchemas"].into_iter();
    let dependent = dependent.flat_map(|key| node.entries_of(key).iter().map(|(_, node)| node));
    branches.chain(dependent.filter(|node| node.is_object()))
}

/// Those of the texts found so far that are in `texts` too; `texts` if none was.
fn restricted<'s>(found: Option<Vec<Literal<'s>>>, texts: Vec<Literal<'s>>) -> Vec<Literal<'s>> {
    match found {
        None => texts,
        Some(mut found) => {
            found.retain(|literal| texts.iter().any(|other| other.text == literal.text));
            found
        }
    }
}

/// The kinds that `type` names: any, for a name that JSON Schema does not have.
fn types(value: &Json) -> u8 {
    let one = |name: &Json| match name.text() {
        Some("null") => kind::NULL,
        Some("boolean") => kind::BOOL,
        Some("integer") => kind::INT,
        Some("number") => kind::NUMBER,
        Some("string") => kind::TEXT,
        Some("object") => kind::OBJECT,
        Some("array") => kind::LIST,
        _ => kind::ANY,
    };
    match value {
        Json::List(names) => names.iter().fold(0, |all, name| all | one(name)),
        name => one(name),
    }
}

fn kind_of(value: &Json) -> u8 {
    match value {
        Json::Null => kind::NULL,
        Json::Bool(_) => kind::BOOL,
        // `1` is both: only `type` says that no other number is a decimal.
        Json::Number(_) => kind::NUMBER,
        Json::Text(_) => kind::TEXT,
        Json::List(_) => kind::LIST,
        Json::Object(_) => kind::OBJECT,
    }
}

/// The text of a segment of an address: `%C3%A9` gives `é`.
fn percent_decoded(segment: &str) -> String {
    let mut bytes = Vec::with_capacity(segment.len());
    let mut rest = segment.as_bytes();
    while let Some((&first, after)) = rest.split_first() {
        let code = after
            .get(..2)
            .filter(|_| first == b'%')
            .and_then(|digits| std::str::from_utf8(digits).ok())
            .and_then(|digits| u8::from_str_radix(digits, 16).ok());
        bytes.push(code.unwrap_or(first));
        rest = if code.is_some() { &after[2..] } else { after };
    }
    String::from_utf8_lossy(&bytes).into_owned()
}
