//! The default menu bar written in the configuration edited (specification `menu-editor`): the
//! menus and the entries that Ortelia shows without `window.menu`, their actions and their texts,
//! to be changed from there.
//!
//! The bar cites actions and texts, out of the content of the window: no draft could create them.
//! It is written at once in the document, in one transaction.

use ortelia_config::{CheckedAction, CheckedActionKind, CheckedMenuEntry, Shortcut};
use ortelia_model::document::Edit;
use ortelia_model::metamodel::RefId;
use ortelia_model::store::{ObjectId, Position, Store, StoreError};
use ortelia_model::value::Value;

use crate::label_sync::{create_text, language_codes};
use crate::texts::{Catalog, TextLanguage};
use crate::view_config::{
    action_list, attribute, class_named, create_action, create_item, free_name, has_id, reference,
    set_text,
};
use crate::{AppState, configuration, icon_names, menu};

/// Where the bar is written.
struct Target {
    window: ObjectId,
    menu: RefId,
    /// The object of the actions of the configuration, and its list.
    actions: (ObjectId, RefId),
}

/// The target in the configuration edited, if the bar can be written there: that of the window is
/// empty, and the configuration has the objects that hold its actions and its texts.
fn target(store: &Store) -> Option<Target> {
    let application = configuration::application(store)?;
    let held = |name| {
        let list = reference(store, application, name);
        store.children(application, list).first().copied()
    };
    held("labels")?;
    let window = held("window")?;
    let menu = reference(store, window, "menu");
    let actions = action_list(store, application)?;
    let target = Target {
        window,
        menu,
        actions,
    };
    store.children(window, menu).is_empty().then_some(target)
}

/// `true` if the default menu bar can be written, as far as the configuration goes.
pub(crate) fn applies(store: &Store) -> bool {
    target(store).is_some()
}

/// What the copy needs to know, read before the transaction.
struct Copy<'a> {
    catalog: &'a Catalog,
    /// The language of the window of design: that of the identifiers.
    language: TextLanguage,
    /// The codes of the languages of the application edited.
    codes: Vec<String>,
    /// The default actions, which the entries of the default bar designate by their rank.
    defaults: Vec<CheckedAction>,
    /// The object of the actions of the configuration, and its list.
    actions: (ObjectId, RefId),
}

impl Copy<'_> {
    /// Writes `entries` at the end of the list `list` of `holder`.
    fn write(
        &self,
        edit: &mut Edit<'_>,
        (holder, list): (ObjectId, RefId),
        entries: &[CheckedMenuEntry],
    ) -> Result<(), StoreError> {
        let create = |edit: &mut Edit<'_>, name: &str| {
            let class = class_named(edit.store(), name);
            edit.create_child(holder, list, Position::End, class)
        };
        for entry in entries {
            match entry {
                CheckedMenuEntry::Menu { label, entries } => {
                    let created = create(edit, "Menu")?;
                    let text = self.menu_text(edit, label)?;
                    edit.set_link(created, reference(edit.store(), created, "label"), text)?;
                    let list = reference(edit.store(), created, "entries");
                    self.write(edit, (created, list), entries)?;
                }
                CheckedMenuEntry::Item(rank) => {
                    let action = self.action(edit, &self.defaults[*rank])?;
                    create_item(edit, (holder, list), Some(action))?;
                }
                CheckedMenuEntry::Separator => {
                    create(edit, "MenuSeparator")?;
                }
                CheckedMenuEntry::Languages => {
                    create(edit, "Languages")?;
                }
                CheckedMenuEntry::UnitMenus => {
                    create(edit, "UnitMenus")?;
                }
            }
        }
        Ok(())
    }

    /// The text of the default menu `label`, in each language of the application.
    fn menu_text(&self, edit: &mut Edit<'_>, label: &str) -> Result<Option<ObjectId>, StoreError> {
        let message = menu::default_menu_text(label);
        let texts: Vec<(String, String)> = (self.codes.iter())
            .map(|code| {
                let text = self.catalog.text(TextLanguage::of(code), &message);
                (code.clone(), text)
            })
            .collect();
        let stem = format!("menu-{}", slug(&self.catalog.text(self.language, &message)));
        create_text(edit, &stem, &texts)
    }

    /// The action of the configuration that does what `default` does, the one of the same shortcut
    /// first; without shortcut, it receives that of `default`, which the bar gave until now. It is
    /// created if there is none: without label, as the default one, whose text Ortelia gives in
    /// each language.
    fn action(&self, edit: &mut Edit<'_>, default: &CheckedAction) -> Result<ObjectId, StoreError> {
        let name = match default.kind {
            CheckedActionKind::SaveAll => "SaveAll",
            CheckedActionKind::Quit => "Quit",
            CheckedActionKind::ToggleDesign => "ToggleDesign",
            _ => unreachable!("an action that the default menu bar does not have"),
        };
        if let Some(action) = self.existing_action(edit.store(), name, default.shortcut) {
            let lacks = shortcut_of(edit.store(), action).is_empty();
            if let Some(shortcut) = default.shortcut.filter(|_| lacks) {
                set_text(edit, action, "shortcut", &shortcut.to_string())?;
            }
            return Ok(action);
        }
        let message = crate::actions::default_text(default.kind)
            .expect("an action of the window has a text of Ortelia");
        let store = edit.store();
        let (holder, list) = self.actions;
        let stem = slug(&self.catalog.text(self.language, &message));
        let id = free_name(&stem, |id| {
            (store.children(holder, list).iter()).any(|&obj| has_id(store, obj, id))
        });
        create_action(edit, self.actions, name, &id, default.shortcut)
    }

    /// The action of the class `name` that has `shortcut`, else the first one of this class.
    fn existing_action(
        &self,
        store: &Store,
        name: &str,
        shortcut: Option<Shortcut>,
    ) -> Option<ObjectId> {
        let class = class_named(store, name);
        let shortcut = shortcut.map_or(String::new(), |shortcut| shortcut.to_string());
        let (holder, list) = self.actions;
        let same =
            || (store.children(holder, list).iter()).filter(|&&obj| store.class_of(obj) == class);
        same()
            .find(|&&obj| shortcut_of(store, obj) == shortcut)
            .or_else(|| same().next())
            .copied()
    }
}

/// The shortcut declared by `action`, empty without one.
fn shortcut_of(store: &Store, action: ObjectId) -> &str {
    match store.get(action, attribute(store, action, "shortcut")) {
        Value::Str(text) => text,
        _ => "",
    }
}

/// `text` in an identifier: `Mode design` gives `mode-design`.
fn slug(text: &str) -> String {
    icon_names::words(text).join("-")
}

impl AppState {
    /// Writes the default menu bar in the configuration edited ([`crate::Intent::WriteMenuBar`]):
    /// nothing over a dialog, in a source in read-only mode, over a bar already there, or while a
    /// form has changes, which would be given up.
    pub(crate) fn write_menu_bar(&mut self) {
        if self.dialog_shown() {
            return;
        }
        let language = self.text_language;
        let Some(app) = self.app.as_mut().filter(|app| !app.form_modified()) else {
            return;
        };
        let store = app.context.document().store();
        let Some(target) = target(store) else {
            return;
        };
        if app.context.is_read_only(target.window) {
            return;
        }
        let mut defaults = Vec::new();
        let entries = menu::default_bar(&mut defaults);
        let copy = Copy {
            catalog: &self.catalog,
            language,
            codes: language_codes(store),
            defaults,
            actions: target.actions,
        };
        let bar = (target.window, target.menu);
        match copy.write(&mut app.context.document_mut().edit(), bar, &entries) {
            Ok(()) => tracing::info!("default menu bar written"),
            Err(error) => tracing::error!(%error, "default menu bar not wholly written"),
        }
    }
}
