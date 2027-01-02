//! The actions of a view in its configuration (specification `view-configuration`): a line for
//! each action that its data propose, then for each other one that it cites, with a box for its
//! toolbar and one for its menu.
//!
//! A box checked cites an action of the application that does what the line says, else Apply
//! creates it, with its text in each language and a shortcut still free.

use std::collections::HashMap;

use ortelia_config::{
    CheckedActionKind, CheckedMenuEntry, CheckedTableView, CheckedView, ExportFormat, SetId,
    Shortcut, ShortcutKey, ViewData,
};
use ortelia_model::document::Edit;
use ortelia_model::metamodel::ClassId;
use ortelia_model::store::{ObjectId, StoreError};

use super::{
    Plan, Scope, ViewKind, action_list, child_with_id, create_action, create_item, free_name,
    has_id, reference, set_text,
};
use crate::AppState;
use crate::actions::{default_text, shortcut_text};
use crate::label_sync::create_text;
use crate::labels::LabelLookup;
use crate::menu_entries::remove_entries;
use crate::texts::{Message, TextLanguage, ViewText};

/// What the action of a line does, by the full names of the model: they stay when it changes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActionKey {
    /// Creates a `class` in the list `reference` of an `owner`.
    Create {
        owner: String,
        reference: String,
        class: String,
    },
    Delete,
    /// Writes the rows in this format.
    Export(ExportFormat),
    /// Another action that the view cites, by its identifier.
    Cited(String),
}

/// Where a view cites an action.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionPlace {
    Toolbar,
    Menu,
}

impl ActionPlace {
    /// The list of entries of the widget, in the model of `app.json`.
    fn list(self) -> &'static str {
        match self {
            ActionPlace::Toolbar => "toolbar",
            ActionPlace::Menu => "contextMenu",
        }
    }
}

/// The box of an action at a place.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActionBox {
    pub place: ActionPlace,
    pub is_checked: bool,
    /// Its name for the accessibility: the action and the place.
    pub name: String,
}

/// An action, with its boxes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActionLine {
    pub key: ActionKey,
    pub label: String,
    /// The action that exists, or that it will be created.
    pub hint: String,
    /// One for each place of the view, in the order of the columns.
    pub boxes: Vec<ActionBox>,
}

/// A box that the user changed.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct BoxChange {
    pub(super) key: ActionKey,
    pub(super) place: ActionPlace,
    pub(super) is_checked: bool,
}

/// The actions of a view, as they are shown.
#[derive(Debug, Default)]
pub(super) struct ActionsAnswer {
    pub(super) lines: Vec<ActionLine>,
    /// The boxes changed that still differ from the configuration.
    pub(super) changes: Vec<BoxChange>,
    pub(super) plan: ActionsPlan,
    pub(super) refused: Option<String>,
}

/// What Apply writes for the actions.
#[derive(Debug, Clone, Default, PartialEq)]
pub(super) struct ActionsPlan {
    created: Vec<NewAction>,
    entries: Vec<EntryChange>,
}

#[derive(Debug, Clone, PartialEq)]
struct NewAction {
    id: String,
    kind: NewKind,
    shortcut: Option<Shortcut>,
    /// Its text in each language; none for that of Ortelia.
    texts: Vec<(String, String)>,
}

/// The classes are named by their full names.
#[derive(Debug, Clone, PartialEq)]
enum NewKind {
    Create {
        owner: String,
        reference: String,
        /// Unless it is the type of the reference.
        class: Option<String>,
    },
    Delete {
        class: Option<String>,
    },
    Export(ExportFormat),
}

#[derive(Debug, Clone, PartialEq)]
struct EntryChange {
    action: String,
    place: ActionPlace,
    is_cited: bool,
}

/// The actions that the view cites, by their indexes.
#[derive(Default)]
struct Cited {
    toolbar: Vec<usize>,
    menu: Vec<usize>,
    set: Option<SetId>,
}

impl Cited {
    fn at(&self, place: ActionPlace) -> &[usize] {
        match place {
            ActionPlace::Toolbar => &self.toolbar,
            ActionPlace::Menu => &self.menu,
        }
    }

    fn all(&self) -> impl Iterator<Item = usize> {
        self.toolbar.iter().chain(&self.menu).copied()
    }
}

/// A line before its boxes.
enum Proposal {
    /// What the data propose, and the action of the application that does it.
    Proposed {
        kind: CheckedActionKind,
        action: Option<usize>,
        /// No other line creates an object of the same class.
        is_alone: bool,
    },
    /// Another action that the view cites.
    Cited(usize),
}

impl Proposal {
    fn action(&self) -> Option<usize> {
        match self {
            Proposal::Proposed { action, .. } => *action,
            Proposal::Cited(action) => Some(*action),
        }
    }
}

/// `ajouter` and `BaseType` give `ajouter-base-type`.
fn action_stem(verb: &str, object: Option<&str>) -> String {
    let mut stem = verb.to_owned();
    let mut after_lower = true;
    for c in object.unwrap_or_default().chars() {
        if stem.len() == verb.len() || (c.is_uppercase() && after_lower) {
            stem.push('-');
        }
        after_lower = !c.is_uppercase();
        stem.extend(c.to_lowercase());
    }
    stem
}

impl Scope<'_> {
    fn cited(&self) -> Cited {
        match self.checked_view() {
            Some(CheckedView::Table(table)) => Cited {
                toolbar: CheckedMenuEntry::actions(&table.toolbar),
                menu: CheckedMenuEntry::actions(&table.context_menu),
                set: Some(table.set),
            },
            Some(CheckedView::Tree(tree)) => Cited {
                toolbar: Vec::new(),
                menu: CheckedMenuEntry::actions(&tree.context_menu),
                set: Some(tree.set),
            },
            _ => Cited::default(),
        }
    }

    fn checked_view(&self) -> Option<&CheckedView> {
        let mut views = self.checked.views().into_iter();
        views.find(|view| view.id() == self.view.id)
    }

    /// The view, if it is a table.
    pub(super) fn checked_table(&self) -> Option<&CheckedTableView> {
        match self.checked_view()? {
            CheckedView::Table(table) => Some(table),
            _ => None,
        }
    }

    /// The actions of a table or of a tree that shows `data`; none for the others. `lost`: those
    /// that its new data take away.
    pub(super) fn actions(
        &self,
        kind: ViewKind,
        is_new_kind: bool,
        data: Option<&ViewData>,
        lost: &[usize],
    ) -> ActionsAnswer {
        let toolbar = (ActionPlace::Toolbar, self.text(ViewText::Toolbar));
        let menu = (ActionPlace::Menu, self.text(ViewText::Menu));
        let places = match kind {
            ViewKind::Table => vec![toolbar, menu],
            ViewKind::Tree => vec![menu],
            ViewKind::Form | ViewKind::Chart | ViewKind::Empty => return ActionsAnswer::default(),
        };
        let mut cited = if is_new_kind {
            Cited::default()
        } else {
            self.cited()
        };
        cited.toolbar.retain(|index| !lost.contains(index));
        cited.menu.retain(|index| !lost.contains(index));

        let proposals = self.proposals(data, &cited);
        // The identifier of the action of each line, `None` for one to create.
        let mut ids: Vec<Option<String>> = (proposals.iter())
            .map(|proposal| Some(self.checked.actions[proposal.action()?].id.clone()))
            .collect();
        let new_hint = self.text(ViewText::NewAction);
        let mut answer = ActionsAnswer::default();
        // The line, the place and the state of each box changed.
        let mut changes: Vec<(usize, ActionPlace, bool)> = Vec::new();
        for (number, proposal) in proposals.iter().enumerate() {
            let key = self.action_key(proposal);
            let label = self.action_label(proposal, &self.app.language);
            let mut boxes = Vec::new();
            for (place, place_name) in &places {
                let place = *place;
                let is_cited = (proposal.action()).is_some_and(|i| cited.at(place).contains(&i));
                let mut drafts = self.draft.actions.iter();
                let change = drafts.find(|c| c.key == key && c.place == place);
                let is_checked = change.map_or(is_cited, |change| change.is_checked);
                if is_checked != is_cited {
                    changes.push((number, place, is_checked));
                    answer.changes.push(BoxChange {
                        key: key.clone(),
                        place,
                        is_checked,
                    });
                }
                boxes.push(ActionBox {
                    place,
                    is_checked,
                    name: self.text(ViewText::ActionBox {
                        action: &label,
                        place: place_name,
                    }),
                });
            }
            let hint = match &ids[number] {
                Some(action) => self.text(ViewText::ExistingAction { action }),
                None => new_hint.clone(),
            };
            answer.lines.push(ActionLine {
                key,
                label,
                hint,
                boxes,
            });
        }

        // The actions that the view will cite: those of the application, then those to create.
        let shown = |number: usize| answer.lines[number].boxes.iter().any(|b| b.is_checked);
        let shown: Vec<usize> = (0..proposals.len())
            .filter(|&number| shown(number))
            .collect();
        let kept: Vec<usize> = (shown.iter())
            .filter_map(|&number| proposals[number].action())
            .collect();
        answer.refused = self.checked.repeated_shortcut(&kept).map(|shortcut| {
            let shortcut = &shortcut_text(shortcut, self.catalog, self.language);
            self.text(ViewText::SameShortcut { shortcut })
        });
        let mut shortcuts: Vec<Shortcut> = (kept.iter())
            .filter_map(|&index| self.checked.actions[index].shortcut)
            .collect();
        for number in shown {
            if ids[number].is_none()
                && let Some(action) =
                    self.new_action(&proposals[number], &answer.plan.created, &shortcuts)
            {
                shortcuts.extend(action.shortcut);
                ids[number] = Some(action.id.clone());
                answer.plan.created.push(action);
            }
        }
        answer.plan.entries = (changes.into_iter())
            .filter_map(|(number, place, is_cited)| {
                Some(EntryChange {
                    action: ids[number].clone()?,
                    place,
                    is_cited,
                })
            })
            .collect();
        answer
    }

    /// The lines: what the data propose, then the other actions cited.
    fn proposals(&self, data: Option<&ViewData>, cited: &Cited) -> Vec<Proposal> {
        let model = self.app.context.model();
        let set = cited.set.unwrap_or(SetId::DEFAULT);
        let all_cited: Vec<usize> = cited.all().collect();
        let proposed = data
            .map(|data| (self.checked).proposed_actions(model, data, set, &all_cited))
            .unwrap_or_default();
        let created = |kind| match kind {
            CheckedActionKind::Create { class, .. } => Some(class),
            _ => None,
        };
        let mut lines_of: HashMap<ClassId, usize> = HashMap::new();
        for class in proposed.iter().filter_map(|p| created(p.kind)) {
            *lines_of.entry(class).or_default() += 1;
        }
        let mut proposals: Vec<Proposal> = (proposed.iter())
            .map(|proposed| Proposal::Proposed {
                kind: proposed.kind,
                action: proposed.action,
                is_alone: created(proposed.kind).is_none_or(|class| lines_of[&class] == 1),
            })
            .collect();
        for index in all_cited {
            if !proposals.iter().any(|p| p.action() == Some(index)) {
                proposals.push(Proposal::Cited(index));
            }
        }
        proposals
    }

    fn action_key(&self, proposal: &Proposal) -> ActionKey {
        let model = self.app.context.model();
        match proposal {
            Proposal::Proposed {
                kind:
                    CheckedActionKind::Create {
                        owner,
                        reference,
                        class,
                    },
                ..
            } => ActionKey::Create {
                owner: model.full_name(*owner),
                reference: model.reference(*reference).name().to_owned(),
                class: model.full_name(*class),
            },
            Proposal::Proposed {
                kind: CheckedActionKind::Export(format),
                ..
            } => ActionKey::Export(*format),
            Proposal::Proposed { .. } => ActionKey::Delete,
            Proposal::Cited(index) => ActionKey::Cited(self.checked.actions[*index].id.clone()),
        }
    }

    /// The text of a line in the language `lang` of the application. Two creations of the same
    /// class are told apart by their lists.
    fn action_label(&self, proposal: &Proposal, lang: &str) -> String {
        let lookup = LabelLookup::quiet(&self.checked.labels, self.app.context.model(), lang);
        let text = |text| {
            let language = TextLanguage::of(lang);
            self.catalog.text(language, &Message::View(text))
        };
        match proposal {
            Proposal::Proposed {
                kind:
                    CheckedActionKind::Create {
                        owner,
                        reference,
                        class,
                    },
                is_alone,
                ..
            } => {
                let name = &lookup.class(*class);
                if *is_alone {
                    return text(ViewText::Add { name });
                }
                text(ViewText::AddIn {
                    name,
                    owner: &lookup.class(*owner),
                    list: &lookup.reference_or_name(*owner, *reference),
                })
            }
            Proposal::Proposed { kind, .. } => match default_text(*kind) {
                // Created without a text of its own.
                Some(message) => (self.catalog).text(TextLanguage::of(lang), &message),
                None => text(ViewText::Delete),
            },
            // Its label is known: an entry cites it.
            Proposal::Cited(index) => self.app.actions[*index].label.clone(),
        }
    }

    /// The action to create for `proposal`, after `created`. `shortcuts`: those that the view
    /// uses already.
    fn new_action(
        &self,
        proposal: &Proposal,
        created: &[NewAction],
        shortcuts: &[Shortcut],
    ) -> Option<NewAction> {
        let Proposal::Proposed { kind, .. } = proposal else {
            return None;
        };
        let model = self.app.context.model();
        let class_name = |class| model.class(class).name();
        let (verb, object, shortcut, kind) = match *kind {
            CheckedActionKind::Create {
                owner,
                reference,
                class,
            } => {
                let list = model.reference(reference);
                let kind = NewKind::Create {
                    owner: model.full_name(owner),
                    reference: list.name().to_owned(),
                    class: (list.target() != class).then(|| model.full_name(class)),
                };
                let shortcut = self.creation_shortcut(shortcuts);
                (ViewText::AddPrefix, Some(class_name(class)), shortcut, kind)
            }
            CheckedActionKind::Delete { class } => {
                let kind = NewKind::Delete {
                    class: class.map(|class| model.full_name(class)),
                };
                let shortcut = self.deletion_shortcut(shortcuts);
                (
                    ViewText::DeletePrefix,
                    class.map(class_name),
                    shortcut,
                    kind,
                )
            }
            CheckedActionKind::Export(format) => {
                let object = Some(format.extension());
                (
                    ViewText::ExportPrefix,
                    object,
                    None,
                    NewKind::Export(format),
                )
            }
            _ => return None,
        };
        let stem = action_stem(&self.text(verb), object);
        // An export has the text of Ortelia, in every language.
        let languages = match kind {
            NewKind::Export(_) => &[][..],
            _ => &self.file.labels.languages[..],
        };
        let is_taken = |id: &str| {
            self.checked.actions.iter().any(|action| action.id == id)
                || created.iter().any(|action| action.id == id)
        };
        Some(NewAction {
            id: free_name(&stem, is_taken),
            kind,
            shortcut,
            texts: (languages.iter())
                .map(|language| {
                    let text = self.action_label(proposal, &language.code);
                    (language.code.clone(), text)
                })
                .collect(),
        })
    }

    /// Ctrl+N, else Ctrl+Shift+N, unless an action of the application uses it, the default menu
    /// bar included: a tree often proposes the creations of several tables.
    fn creation_shortcut(&self, shortcuts: &[Shortcut]) -> Option<Shortcut> {
        let is_used = |wanted: &Shortcut| {
            let mut actions = self.app.actions.iter();
            shortcuts.contains(wanted) || actions.any(|a| a.def.shortcut == Some(*wanted))
        };
        [false, true]
            .map(|shift| Shortcut {
                ctrl: true,
                shift,
                alt: false,
                key: ShortcutKey::Letter('N'),
            })
            .into_iter()
            .find(|shortcut| !is_used(shortcut))
    }

    /// Delete, unless the view or an action of the window uses it: each table has its own.
    fn deletion_shortcut(&self, shortcuts: &[Shortcut]) -> Option<Shortcut> {
        let delete = Shortcut {
            ctrl: false,
            shift: false,
            alt: false,
            key: ShortcutKey::Delete,
        };
        let of_window = (self.app.actions.iter())
            .any(|a| a.def.shortcut == Some(delete) && !a.def.kind.needs_widget());
        (!of_window && !shortcuts.contains(&delete)).then_some(delete)
    }
}

// --- What Apply writes ---

/// The objects of the classes that an action to create names, in the model edited.
pub(super) type ClassObjects = HashMap<String, ObjectId>;

impl ActionsPlan {
    /// The full names of the classes that the actions to create designate.
    pub(super) fn classes(&self) -> impl Iterator<Item = &String> {
        self.created.iter().flat_map(|action| {
            let (owner, class) = match &action.kind {
                NewKind::Create { owner, class, .. } => (Some(owner), class.as_ref()),
                NewKind::Delete { class } => (None, class.as_ref()),
                NewKind::Export(_) => (None, None),
            };
            owner.into_iter().chain(class)
        })
    }

    /// Creates the actions, then changes the entries of `widget`.
    pub(super) fn write(
        &self,
        edit: &mut Edit<'_>,
        application: ObjectId,
        widget: ObjectId,
        classes: &ClassObjects,
    ) -> Result<(), StoreError> {
        for action in &self.created {
            action.write(edit, application, classes)?;
        }
        for entry in &self.entries {
            let list = reference(edit.store(), widget, entry.place.list());
            if !entry.is_cited {
                remove_entries(edit, widget, list, &|store, action| {
                    has_id(store, action, &entry.action)
                })?;
                continue;
            }
            let store = edit.store();
            let action = action_list(store, application)
                .and_then(|(holder, items)| child_with_id(store, holder, items, &entry.action));
            create_item(edit, (widget, list), action)?;
        }
        Ok(())
    }
}

impl NewAction {
    fn write(
        &self,
        edit: &mut Edit<'_>,
        application: ObjectId,
        classes: &ClassObjects,
    ) -> Result<(), StoreError> {
        // The object `actions` is mandatory: without it, the configuration has an error.
        let Some(actions) = action_list(edit.store(), application) else {
            return Ok(());
        };
        let name = match self.kind {
            NewKind::Create { .. } => "Create",
            NewKind::Delete { .. } => "Delete",
            NewKind::Export(ExportFormat::Csv { .. }) => "ExportCsv",
            NewKind::Export(ExportFormat::Json) => "ExportJson",
            NewKind::Export(ExportFormat::Xml) => "ExportXml",
        };
        let action = create_action(edit, actions, name, &self.id, self.shortcut)?;
        if !self.texts.is_empty() {
            let text = create_text(edit, &format!("action-{}", self.id), &self.texts)?;
            let label = reference(edit.store(), action, "label");
            edit.set_link(action, label, text)?;
        }
        let designate = |edit: &mut Edit<'_>, name: &str, class: Option<&String>| {
            let link = reference(edit.store(), action, name);
            let class = class.and_then(|class| classes.get(class).copied());
            edit.set_link(action, link, class)
        };
        match &self.kind {
            NewKind::Create {
                owner,
                reference,
                class,
            } => {
                designate(edit, "owner", Some(owner))?;
                designate(edit, "class", class.as_ref())?;
                set_text(edit, action, "reference", reference)
            }
            NewKind::Delete { class } => designate(edit, "class", class.as_ref()),
            NewKind::Export(_) => Ok(()),
        }
    }
}

impl AppState {
    /// The objects of the classes that `plan` designates, in this application, that of the window
    /// of design; `None` if one is missing.
    pub(super) fn class_objects(&self, plan: &Plan) -> Option<ClassObjects> {
        let mut found = ClassObjects::new();
        if plan.classes().next().is_none() {
            return Some(found);
        }
        let edited = self.app.as_ref()?.validation.analysis()?;
        for name in plan.classes() {
            let wanted = edited.model.class_id(name)?;
            let (&obj, _) = (edited.classes.iter()).find(|&(_, &class)| class == wanted)?;
            found.insert(name.clone(), obj);
        }
        Some(found)
    }
}
