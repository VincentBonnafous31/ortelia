//! What a section of a presentation chooses for each object of a list, by its conditions: an icon
//! or a style. The mechanism is the same: a section per class, looked up once at the creation of
//! the widget, whose conditions are evaluated for the rows asked only, but those that compare an
//! object to its neighbours, evaluated for the whole list once per revision.

use ortelia_config::CheckedCondition;
use ortelia_model::condition::{Evaluator, holds};
use ortelia_model::metamodel::{ClassId, Model};
use ortelia_model::store::{ObjectId, Store};
use ortelia_model::validation::Edits;

/// A section that chooses something by conditions on an object. Like an interface in Java, with
/// an associated type for the result.
pub(crate) trait Section: Clone + PartialEq {
    /// What it chooses; by default, nothing.
    type Choice: Clone + Default + PartialEq;

    /// Its conditions, all of them.
    fn conditions(&self) -> impl Iterator<Item = &CheckedCondition>;

    /// What it chooses for an object; `holds` evaluates a condition for it.
    fn choose(&self, holds: impl FnMut(&CheckedCondition) -> bool) -> Self::Choice;

    /// `true` if what it chooses depends on an object designated by a non-containment reference.
    fn follows_links(&self, model: &Model) -> bool {
        let mut conditions = self.conditions();
        conditions.any(|condition| condition.follows_links(model))
    }
}

/// The section of each class of a widget.
#[derive(Debug, Clone)]
pub(crate) struct ClassSections<S> {
    /// The different sections: the classes that inherit the same one share it, and with it what
    /// its conditions count among the neighbours of an object.
    sections: Vec<S>,
    /// For each class of the model, the place of its section; `None` for a class without a
    /// section, or not among the classes of the widget.
    places: Vec<Option<usize>>,
}

impl<S: Section> ClassSections<S> {
    /// The sections `declared`, one per class.
    pub(crate) fn new<'s>(
        model: &Model,
        declared: impl Iterator<Item = (ClassId, &'s S)>,
    ) -> ClassSections<S>
    where
        S: 's,
    {
        let mut all = ClassSections {
            sections: Vec::new(),
            places: vec![None; model.classes().len()],
        };
        for (class, section) in declared {
            let known = all.sections.iter().position(|other| other == section);
            all.places[class.index()] = Some(known.unwrap_or(all.sections.len()));
            if known.is_none() {
                all.sections.push(section.clone());
            }
        }
        all
    }

    /// The section of the class of `obj`.
    pub(crate) fn of(&self, store: &Store, obj: ObjectId) -> Option<&S> {
        let place = self.places[store.class_of(obj).index()]?;
        Some(&self.sections[place])
    }
}

/// What `section` chooses for `obj`, evaluated now.
pub(crate) fn choice<S: Section>(section: &S, store: &Store, obj: ObjectId) -> S::Choice {
    section.choose(|condition| holds(condition, store, obj, &Edits::default()))
}

/// The same, for one of many objects, whose conditions `evaluator` reads.
pub(crate) fn choice_among<S: Section>(
    section: &S,
    evaluator: &mut Evaluator<'_>,
    obj: ObjectId,
) -> S::Choice {
    section.choose(|condition| evaluator.holds(condition, obj, &Edits::default()))
}

/// The sections of the classes of a list, and what they choose for its objects.
#[derive(Debug, Clone)]
pub(crate) struct ListSections<S: Section> {
    sections: ClassSections<S>,
    /// See [`ListSections::prepare`].
    chosen: Option<ChosenRows<S::Choice>>,
}

impl<S: Section> ListSections<S> {
    pub(crate) fn new(sections: ClassSections<S>) -> ListSections<S> {
        ListSections {
            sections,
            chosen: None,
        }
    }

    /// For the objects `objects` of the list, at a new revision: if a condition compares an
    /// object to its neighbours, keeps what the sections choose for each of them. Evaluated one
    /// by one, each would read the whole list again.
    pub(crate) fn prepare(&mut self, store: &Store, objects: &[ObjectId]) {
        let mut conditions = self.sections.sections.iter().flat_map(Section::conditions);
        self.chosen = (conditions.any(CheckedCondition::reads_neighbours)).then(|| {
            let mut evaluator = Evaluator::new(store);
            let mut chosen = ChosenRows::default();
            for &obj in objects {
                let section = self.sections.of(store, obj);
                let choice = section.map(|section| choice_among(section, &mut evaluator, obj));
                chosen.push(choice.unwrap_or_default());
            }
            chosen
        });
    }

    /// `true` if [`ListSections::prepare`] kept something.
    #[cfg(test)]
    pub(crate) fn is_prepared(&self) -> bool {
        self.chosen.is_some()
    }

    /// The section of `obj`, the object at `position` of the list, and what it chooses.
    pub(crate) fn chosen(
        &self,
        store: &Store,
        obj: ObjectId,
        position: usize,
    ) -> Option<(&S, S::Choice)> {
        let section = self.sections.of(store, obj)?;
        let choice = match &self.chosen {
            Some(chosen) => chosen.at(position).clone(),
            None => choice(section, store, obj),
        };
        Some((section, choice))
    }
}

/// What was chosen for each object of a list. The rows share a few different choices.
#[derive(Debug, Clone, Default)]
struct ChosenRows<C> {
    choices: Vec<C>,
    /// For each object, the index of its choice in `choices`.
    rows: Vec<u32>,
}

impl<C: PartialEq> ChosenRows<C> {
    fn push(&mut self, choice: C) {
        let known = self.choices.iter().position(|c| *c == choice);
        let index = known.unwrap_or_else(|| {
            self.choices.push(choice);
            self.choices.len() - 1
        });
        self.rows.push(index as u32);
    }

    fn at(&self, position: usize) -> &C {
        &self.choices[self.rows[position] as usize]
    }
}
