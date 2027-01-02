//! The hierarchy of the classes read, once all of them are known: the classes of unions above
//! their alternatives, a property declared only once from a class to its super classes, and what
//! had to be loosened for it.
//!
//! The model must accept all that the schema accepts: when a super class receives objects that
//! the schema does not describe by it, its rules are loosened, and listed.

use std::collections::{BTreeMap, HashMap, HashSet};

use super::super::DropReason;
use super::classes::{Classes, Notes, Origin, Property, Type, key_path, wider};
use crate::json::TYPE_KEY;

/// The way to put the objects of two classes in one.
struct Join {
    /// Those of the second one respect what is said of the first one too.
    is_bound: bool,
    /// The classes already joined, which may hold each other.
    seen: HashSet<(usize, usize)>,
    /// A class received a property that it did not have.
    has_grown: bool,
}

impl Join {
    fn new(is_bound: bool) -> Join {
        Join {
            is_bound,
            seen: HashSet::new(),
            has_grown: false,
        }
    }
}

/// What is around each class, once the super classes are known.
struct Tree {
    children: HashMap<usize, Vec<usize>>,
    /// The unions of which a class is a member.
    unions: HashMap<usize, Vec<usize>>,
}

impl Classes<'_> {
    /// Settles the hierarchy. Returns the classes that the root leads to, itself first.
    pub(super) fn settle(&mut self, root: usize) -> Vec<usize> {
        let used = self.used(root);
        self.place_under_unions(&used);
        let tree = Tree {
            children: self.children(&used),
            unions: self.unions_of_members(&used),
        };
        while self.join_conditional(&used) {}
        self.cite_free_types(&used, &tree);
        self.loosen(&used, &tree);
        self.lift_common(&used, &tree);
        // A class that receives a property may have subclasses that declare it.
        while self.declare_once(&used, &tree) {}
        self.cite_needs(&used);
        self.cite_unwritten_types(root, &used);
        self.cite_wider_unions(&used, &tree);
        self.share_same_contents(root);
        self.used(root)
    }

    fn used(&self, root: usize) -> Vec<usize> {
        let mut used = HashSet::from([root]);
        let mut waiting = vec![root];
        while let Some(class) = waiting.pop() {
            let class = &self.all[class];
            let held = class.properties.iter().flat_map(|property| {
                let conditional = property.conditional.iter().copied();
                conditional.chain(property.ty.class())
            });
            let members = class.union.iter().flat_map(|union| &union.members);
            let next = class.parent.into_iter().chain(held);
            waiting.extend(
                next.chain(members.copied())
                    .filter(|&class| used.insert(class)),
            );
        }
        used.remove(&root);
        let mut others: Vec<usize> = used.into_iter().collect();
        others.sort_unstable();
        [root].into_iter().chain(others).collect()
    }

    /// The class, then its super classes.
    pub(super) fn line(&self, class: usize) -> impl Iterator<Item = usize> {
        std::iter::successors(Some(class), |&class| self.all[class].parent)
    }

    /// The classes, each after its super class.
    fn top_first(&self, used: &[usize]) -> Vec<usize> {
        let mut classes = used.to_vec();
        classes.sort_by_key(|&class| self.line(class).count());
        classes
    }

    fn children(&self, used: &[usize]) -> HashMap<usize, Vec<usize>> {
        let mut children: HashMap<usize, Vec<usize>> = HashMap::new();
        for &class in used {
            if let Some(parent) = self.all[class].parent {
                children.entry(parent).or_default().push(class);
            }
        }
        children
    }

    /// Makes the class of each union a super class of its members.
    fn place_under_unions(&mut self, used: &[usize]) {
        let mut unions: Vec<(usize, usize)> = (used.iter())
            .filter_map(|&class| Some((self.all[class].union.as_ref()?.members.len(), class)))
            .collect();
        // The smallest first: a union that holds another one goes above it.
        unions.sort_unstable();
        let mut broken = HashSet::new();
        for (_, class) in unions {
            let union = self.all[class].union.clone().expect("a union");
            for member in union.members {
                let above: Vec<usize> = self.line(class).collect();
                let line: Vec<usize> = self.line(member).collect();
                if line.contains(&class) {
                    continue;
                }
                if above.contains(&member) {
                    // It is one of its own alternatives: no class holds them all.
                    broken.insert(class);
                    break;
                }
                // The highest of its super classes that the union does not have too.
                let highest = line.into_iter().take_while(|class| !above.contains(class));
                let highest = highest.last().expect("the member itself");
                self.all[highest].parent = Some(class);
                self.all[highest].link = union.keyword;
            }
        }
        if broken.is_empty() {
            return;
        }
        for &class in used {
            let class = &mut self.all[class];
            let is_broken = |p: &Property| p.ty.class().is_some_and(|held| broken.contains(&held));
            for property in class
                .properties
                .extract_if(.., |property| is_broken(property))
            {
                (class.notes).drop(&property.path, DropReason::InheritanceCycle);
            }
        }
    }

    /// Gives to the class of each property what its objects have more on some condition. Returns
    /// `true` if there was something to join: a class may have received more of it.
    fn join_conditional(&mut self, used: &[usize]) -> bool {
        let mut has_joined = false;
        for &class in used {
            for place in 0..self.all[class].properties.len() {
                let property = &mut self.all[class].properties[place];
                let conditional = std::mem::take(&mut property.conditional);
                let Some(mut held) = property.ty.class() else {
                    continue;
                };
                for other in conditional {
                    has_joined = true;
                    if let Some(joined) = self.receiving_class(held, other, &mut Join::new(true)) {
                        held = joined;
                    } else {
                        let read = &mut self.all[class];
                        let path = &read.properties[place].path;
                        read.notes.drop(path, DropReason::MixedKinds);
                    }
                }
                if let Type::Class(class) = &mut self.all[class].properties[place].ty {
                    *class = held;
                }
            }
        }
        has_joined
    }

    /// `true` if an object can be of this very class.
    fn is_concrete(&self, class: usize, unions: &HashMap<usize, Vec<usize>>) -> bool {
        let read = &self.all[class];
        read.union.is_none() && (read.is_place || unions.contains_key(&class))
    }

    /// The unions of which each class is a member.
    fn unions_of_members(&self, used: &[usize]) -> HashMap<usize, Vec<usize>> {
        let mut unions: HashMap<usize, Vec<usize>> = HashMap::new();
        for &class in used {
            let members = self.all[class]
                .union
                .iter()
                .flat_map(|union| &union.members);
            for &member in members {
                unions.entry(member).or_default().push(class);
            }
        }
        unions
    }

    pub(super) fn abstract_classes(&self, used: &[usize]) -> HashSet<usize> {
        let unions = self.unions_of_members(used);
        let is_abstract = |class: &usize| !self.is_concrete(*class, &unions);
        used.iter().copied().filter(is_abstract).collect()
    }

    /// Lists the classes whose objects can have a `_type_` that the model does not know.
    fn cite_free_types(&mut self, used: &[usize], tree: &Tree) {
        for &class in used {
            if !self.is_concrete(class, &tree.unions) || self.all[class].hint.origin == Origin::Tag
            {
                continue;
            }
            let has_free_type = self.line(class).any(|class| {
                let read = &self.all[class];
                read.has_free_type || read.union.is_some()
            });
            if has_free_type {
                let read = &mut self.all[class];
                let path = key_path(&read.path, TYPE_KEY);
                read.notes.drop(&path, DropReason::TypeName);
            }
        }
    }

    /// `true` if the objects of `class` and of its subclasses all respect its super class, which
    /// can require of them what it does: `class` extends it, or it is a union that describes
    /// them all.
    fn is_bound(&self, class: usize, tree: &Tree) -> bool {
        if self.all[class].link == "allOf" {
            return true;
        }
        let union = self.all[class].parent.expect("a union");
        let mut waiting = vec![class];
        while let Some(class) = waiting.pop() {
            let unions = tree.unions.get(&class);
            let unions = unions.map(Vec::as_slice).unwrap_or_default();
            let is_elsewhere = self.all[class].is_place && self.all[class].union.is_none();
            if is_elsewhere || unions.iter().any(|&other| other != union) {
                return false;
            }
            waiting.extend(tree.children.get(&class).into_iter().flatten());
        }
        true
    }

    /// [`Classes::is_bound`] for each class from `class` to `above`, one of its super classes.
    fn is_bound_up_to(&self, class: usize, above: usize, tree: &Tree) -> bool {
        let mut line = self.line(class).take_while(|&class| class != above);
        line.all(|class| self.is_bound(class, tree))
    }

    /// Makes optional what a union requires of its alternatives, when these also describe other
    /// objects.
    fn loosen(&mut self, used: &[usize], tree: &Tree) {
        for &class in used {
            if self.is_bound(class, tree) {
                continue;
            }
            for above in self.line(class).skip(1).collect::<Vec<_>>() {
                let above = &mut self.all[above];
                for property in above.properties.iter_mut().filter(|p| p.lower > 0) {
                    property.lower = 0;
                    above.notes.lose(&property.path, "required");
                }
            }
        }
    }

    /// Moves to the class of a union what all its subclasses have, two at least.
    fn lift_common(&mut self, used: &[usize], tree: &Tree) {
        for class in self.top_first(used).into_iter().rev() {
            if self.all[class].union.is_none() {
                continue;
            }
            let children = tree.children.get(&class);
            let children = children.map(Vec::as_slice).unwrap_or_default();
            let Some((&first, others)) = children.split_first() else {
                continue;
            };
            let is_common = |property: &Property| {
                let same = |&class: &usize| {
                    self.all[class]
                        .properties
                        .iter()
                        .any(|p| p.is_same(property))
                };
                let is_known = |class: usize| self.declares(class, &property.key);
                !others.is_empty() && others.iter().all(same) && !self.line(class).any(is_known)
            };
            let common: Vec<Property> = (self.all[first].properties.iter())
                .filter(|property| is_common(property))
                .cloned()
                .collect();
            for &subclass in children {
                let own = &mut self.all[subclass].properties;
                own.retain(|property| !common.iter().any(|lifted| lifted.key == property.key));
            }
            self.all[class].properties.extend(common);
        }
    }

    /// The place of the property `key` among those that `class` declares itself.
    fn place_of(&self, class: usize, key: &str) -> Option<usize> {
        let properties = &self.all[class].properties;
        properties.iter().position(|property| property.key == key)
    }

    fn declares(&self, class: usize, key: &str) -> bool {
        self.place_of(class, key).is_some()
    }

    /// Leaves each property to the highest class that has it: a class cannot declare again what
    /// it inherits. Returns `true` if a class received a property that it did not have.
    fn declare_once(&mut self, used: &[usize], tree: &Tree) -> bool {
        let mut has_grown = false;
        for class in self.top_first(used) {
            let line: Vec<usize> = self.line(class).skip(1).collect();
            let properties = self.all[class].properties.iter();
            let keys: Vec<String> = properties.map(|property| property.key.clone()).collect();
            for key in keys {
                let Some(&above) = line.iter().find(|&&above| self.declares(above, &key)) else {
                    continue;
                };
                let mut join = Join::new(self.is_bound_up_to(class, above, tree));
                self.leave_to(above, class, &key, &mut join);
                has_grown |= join.has_grown;
            }
            let mut above = line;
            above.retain(|&above| self.is_bound_up_to(class, above, tree));
            self.excuse_untyped(class, &above);
        }
        has_grown
    }

    /// Takes the property `key` from `class`: `above` declares it for both.
    fn leave_to(&mut self, above: usize, class: usize, key: &str, join: &mut Join) {
        let link = self.all[class].link;
        let place = self.place_of(class, key).expect("not removed yet");
        let property = self.all[class].properties.remove(place);
        let Some((place, known)) = self.widen(above, &property, join) else {
            // The objects of the other classes keep it.
            let notes = &mut self.all[class].notes;
            notes.drop(&property.path, DropReason::MixedKinds);
            return;
        };
        let settled = &self.all[above].properties[place];
        let is_loosened = !settled.is_same(&known);
        let is_restricted = !settled.is_same(&property);
        // What the subclass requires more.
        let is_required = settled.ty == property.ty && settled.lower < property.lower;
        if is_restricted {
            let rule = if is_required { "required" } else { link };
            self.all[class].notes.lose(&property.path, rule);
        }
        if is_loosened {
            self.all[above].notes.lose(&known.path, link);
        }
    }

    /// Makes the property of `above` that has the key of `other` accept the values of both.
    /// Returns its place and what it was, or `None` if no type accepts them.
    fn widen(
        &mut self,
        above: usize,
        other: &Property,
        join: &mut Join,
    ) -> Option<(usize, Property)> {
        let place = self.place_of(above, &other.key).expect("declared above");
        let known = self.all[above].properties[place].clone();
        if known.is_list() != other.is_list() {
            return None;
        }
        let is_value = known.ty.class().is_none() && other.ty.class().is_none();
        let ty = if join.is_bound && is_value {
            known.ty.clone()
        } else {
            let common = match (known.ty.class(), other.ty.class()) {
                (Some(first), Some(second)) => self.receiving_class(first, second, join),
                _ => None,
            };
            known.ty.join(&other.ty, common)?
        };
        let settled = &mut self.all[above].properties[place];
        settled.upper = wider(known.upper, other.upper);
        settled.is_unique = known.is_unique && (join.is_bound || other.is_unique);
        settled.default = known.default.clone().filter(|text| ty.accepts(text));
        settled.ty = ty;
        Some((place, known))
    }

    /// The class of the objects of both, `first` if it can receive those of `second`.
    fn receiving_class(&mut self, first: usize, second: usize, join: &mut Join) -> Option<usize> {
        if let Some(common) = self.common_class(first, second) {
            return Some(common);
        }
        let is_told = self.all[first].is_told() || self.all[second].is_told();
        if is_told && !self.line(second).any(|class| class == first) {
            return None;
        }
        self.receive(first, second, join);
        Some(first)
    }

    /// Gives to `first` what the objects of `second` have more.
    fn receive(&mut self, first: usize, second: usize, join: &mut Join) {
        if !join.seen.insert((first, second)) {
            return;
        }
        let line: Vec<usize> = self.line(first).collect();
        let others: Vec<usize> = (self.line(second))
            .take_while(|class| !line.contains(class))
            .collect();
        for &other in &others {
            for property in self.all[other].properties.clone() {
                self.receive_property(first, &line, property, join);
            }
        }
        if !join.is_bound {
            let described = self.line(second).flat_map(|c| &self.all[c].properties);
            let keys: HashSet<String> = described.map(|property| property.key.clone()).collect();
            for &class in &line {
                let read = &mut self.all[class];
                let required = read.properties.iter_mut().filter(|p| p.lower > 0);
                for property in required.filter(|property| !keys.contains(&property.key)) {
                    property.lower = 0;
                    read.notes.lose(&property.path, "required");
                }
            }
        }
        // `second` may have no other object.
        for other in others {
            self.excuse_untyped(other, &line);
            let notes = self.all[other].notes.clone();
            self.all[first].notes.extend(notes);
        }
    }

    /// Gives to `first`, whose super classes are in `line` after it, a property of the objects
    /// that it receives.
    fn receive_property(
        &mut self,
        first: usize,
        line: &[usize],
        property: Property,
        join: &mut Join,
    ) {
        let Some(&above) = line.iter().find(|&&c| self.declares(c, &property.key)) else {
            // What it left out itself stays so.
            if !self.is_dropped(first, &property.key) {
                join.has_grown = true;
                let received = &mut self.all[first];
                received.properties.push(Property {
                    lower: 0,
                    path: key_path(&received.path, &property.key),
                    ..property
                });
            }
            return;
        };
        let Some((place, known)) = self.widen(above, &property, join) else {
            let notes = &mut self.all[first].notes;
            notes.drop(&property.path, DropReason::MixedKinds);
            return;
        };
        let settled = &mut self.all[above].properties[place];
        if !join.is_bound {
            settled.lower = known.lower.min(property.lower);
        }
        if !settled.is_same(&known) {
            self.all[above].notes.lose(&known.path, "allOf");
        }
    }

    /// What `class` says of a property without its type is not left out if one of `above`,
    /// which its objects respect too, has this property.
    fn excuse_untyped(&mut self, class: usize, above: &[usize]) {
        let read = &self.all[class];
        let inherited = above.iter().flat_map(|&above| &self.all[above].properties);
        let inherited: HashSet<String> = inherited.map(|p| key_path(&read.path, &p.key)).collect();
        let link = read.link;
        let notes = &mut self.all[class].notes;
        let excused = notes.dropped.extract_if(.., |dropped| {
            dropped.reason == DropReason::Untyped && inherited.contains(&dropped.path)
        });
        for dropped in excused.collect::<Vec<_>>() {
            notes.lose(&dropped.path, link);
        }
    }

    /// The nearest class that is above both, if `_type_` names both in the files: without it, an
    /// object has the class of its place.
    fn common_class(&self, first: usize, second: usize) -> Option<usize> {
        if first == second {
            return Some(first);
        }
        if !self.all[first].is_told() || !self.all[second].is_told() {
            return None;
        }
        let line: Vec<usize> = self.line(second).collect();
        self.line(first).find(|class| line.contains(class))
    }

    /// Lists the `_type_` that the schema requires where the place of an object gives its class:
    /// it is not written there.
    fn cite_unwritten_types(&mut self, root: usize, used: &[usize]) {
        let properties = used.iter().flat_map(|&class| &self.all[class].properties);
        let held: HashSet<usize> = properties.filter_map(|p| p.ty.class()).collect();
        for class in held.into_iter().chain([root]) {
            let read = &mut self.all[class];
            if read.needs_type && read.union.is_none() {
                let path = key_path(&read.path, TYPE_KEY);
                read.notes.lose(&path, "required");
            }
        }
    }

    /// Lists the keys that a class requires without describing them.
    fn cite_needs(&mut self, used: &[usize]) {
        for &class in used {
            let read = &self.all[class];
            let mut notes = Notes::default();
            for key in &read.needs {
                let path = key_path(&read.path, key);
                let inherited = self
                    .line(class)
                    .flat_map(|class| &self.all[class].properties);
                let mut found = inherited.filter(|property| property.key == *key);
                let members = read.union.iter().flat_map(|union| &union.members);
                if let Some(property) = found.next() {
                    if property.lower == 0 {
                        notes.lose(&path, "required");
                    }
                } else if members.clone().any(|&member| self.declares(member, key)) {
                    notes.lose(&path, "required");
                } else if !self.is_dropped(class, key) {
                    notes.drop(&path, DropReason::Untyped);
                }
            }
            self.all[class].notes.extend(notes);
        }
    }

    /// `true` if `key` was already left out of the class, or of a super class.
    fn is_dropped(&self, class: usize, key: &str) -> bool {
        self.line(class).any(|class| {
            let class = &self.all[class];
            let path = key_path(&class.path, key);
            class
                .notes
                .dropped
                .iter()
                .any(|dropped| dropped.path == path)
        })
    }

    /// Lists the unions whose class accepts more than their alternatives.
    fn cite_wider_unions(&mut self, used: &[usize], tree: &Tree) {
        for &class in used {
            if !self.is_concrete(class, &tree.unions) {
                continue;
            }
            for above in self.line(class).skip(1).collect::<Vec<_>>() {
                let above = &mut self.all[above];
                if let Some(union) = &above.union
                    && !union.members.contains(&class)
                {
                    above.notes.lose(&above.path, union.keyword);
                }
            }
        }
    }

    /// Gives a single class to the objects described twice in the same way, under the same key.
    fn share_same_contents(&mut self, root: usize) {
        loop {
            let used = self.used(root);
            let children = self.children(&used);
            let mut known: HashMap<&str, Vec<usize>> = HashMap::new();
            let mut into: BTreeMap<usize, usize> = BTreeMap::new();
            for &class in &used {
                let read = &self.all[class];
                if class == root
                    || read.hint.origin != Origin::Key
                    || read.union.is_some()
                    || children.contains_key(&class)
                {
                    continue;
                }
                let alike = known.entry(&read.hint.name).or_default();
                match alike
                    .iter()
                    .find(|&&first| self.is_same_content(first, class))
                {
                    Some(&first) => {
                        into.insert(class, first);
                    }
                    None => alike.push(class),
                }
            }
            if into.is_empty() {
                return;
            }
            for (&class, &first) in &into {
                let notes = std::mem::take(&mut self.all[class].notes);
                self.all[first].notes.extend(notes);
            }
            for &class in &used {
                for property in &mut self.all[class].properties {
                    if let Type::Class(class) = &mut property.ty {
                        *class = into.get(class).copied().unwrap_or(*class);
                    }
                }
            }
        }
    }

    fn is_same_content(&self, first: usize, second: usize) -> bool {
        let (first, second) = (&self.all[first], &self.all[second]);
        first.parent == second.parent
            && first.properties.len() == second.properties.len()
            && (first.properties.iter().zip(&second.properties)).all(|(a, b)| a.is_same(b))
    }

    /// What the classes do not have, in the order of the schema.
    pub(super) fn notes(&self, used: &[usize]) -> Notes {
        let mut all = Notes::default();
        for &class in used {
            all.extend(self.all[class].notes.clone());
        }
        all
    }
}
