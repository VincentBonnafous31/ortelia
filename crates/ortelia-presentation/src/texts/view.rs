//! The texts of the configuration of a view in its place (specification `view-configuration`):
//! apart from the other messages, which they are part of by [`Message::View`].

use fluent_bundle::FluentArgs;

/// A text of the configuration of a view, with its parameter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewText<'a> {
    /// The button of the band of a view, by the side it shows.
    Show,
    Hide,
    Kind,
    Table,
    Tree,
    Form,
    Chart,
    Empty,
    Data,
    /// The list `data` of the object selected, of the class `class`.
    DataOfSelected {
        class: &'a str,
        data: &'a str,
    },
    File,
    /// The source that fills the data of the view.
    Source {
        source: &'a str,
    },
    NewFile,
    ExistingFile,
    NoFile,
    NoFileChosen,
    Selection,
    Apart,
    Unchanged,
    Shared {
        views: &'a str,
    },
    Id,
    /// The identifiers proposed for a tree and for a form.
    TreePrefix,
    FormPrefix,
    All,
    /// The actions of a view: the columns of their boxes, then the name of a box.
    Actions,
    Toolbar,
    Menu,
    ActionBox {
        action: &'a str,
        place: &'a str,
    },
    /// The label of an action proposed, or created: `owner` and `list` tell apart two creations.
    Add {
        name: &'a str,
    },
    AddIn {
        name: &'a str,
        owner: &'a str,
        list: &'a str,
    },
    Delete,
    /// The beginning of the identifier of an action created.
    AddPrefix,
    DeletePrefix,
    ExportPrefix,
    ExistingAction {
        action: &'a str,
    },
    NewAction,
    SameShortcut {
        shortcut: &'a str,
    },
    /// The buttons of a view, and why the following of the selection cannot be chosen.
    Buttons,
    FollowRefused,
    /// Why a setting is refused.
    NoRoot,
    NoList,
    NoChart,
    DataGone,
    DataNotReceived,
    FileNameEmpty,
    FileNameInvalid,
    FileExists {
        file: &'a str,
    },
    FileCited {
        file: &'a str,
    },
    FileMissing,
    SelectionGone,
    IdEmpty,
    IdTaken {
        id: &'a str,
    },
    /// What applying takes away from the view: some of the names below, then the labels of actions.
    Lost {
        items: &'a str,
    },
    LostToolbar,
    LostMenu,
    LostPresentations,
    LostProblems,
    LostLevels,
    LostFollow,
    LostButtons,
    LostClass,
    LostBanner,
    LostSeries,
    LostThresholds,
    LostObjects,
    LostActions {
        actions: &'a str,
    },
}

impl ViewText<'_> {
    pub(super) fn id(&self) -> &'static str {
        match self {
            ViewText::Show => "view-config-show",
            ViewText::Hide => "view-config-hide",
            ViewText::Kind => "view-config-kind",
            ViewText::Table => "view-config-table",
            ViewText::Tree => "view-config-tree",
            ViewText::Form => "view-config-form",
            ViewText::Chart => "view-config-chart",
            ViewText::Empty => "view-config-empty",
            ViewText::Data => "view-config-data",
            ViewText::DataOfSelected { .. } => "view-config-data-of-selected",
            ViewText::File => "view-config-file",
            ViewText::Source { .. } => "view-config-source",
            ViewText::NewFile => "view-config-new-file",
            ViewText::ExistingFile => "view-config-existing-file",
            ViewText::NoFile => "view-config-no-file",
            ViewText::NoFileChosen => "view-config-no-file-chosen",
            ViewText::Selection => "view-config-selection",
            ViewText::Apart => "view-config-apart",
            ViewText::Unchanged => "view-config-unchanged",
            ViewText::Shared { .. } => "view-config-shared",
            ViewText::Id => "view-config-id",
            ViewText::TreePrefix => "view-config-tree-prefix",
            ViewText::FormPrefix => "view-config-form-prefix",
            ViewText::All => "view-config-all",
            ViewText::Actions => "view-config-actions",
            ViewText::Toolbar => "view-config-toolbar",
            ViewText::Menu => "view-config-menu",
            ViewText::ActionBox { .. } => "view-config-action-box",
            ViewText::Add { .. } => "view-config-add",
            ViewText::AddIn { .. } => "view-config-add-in",
            ViewText::Delete => "view-config-delete",
            ViewText::AddPrefix => "view-config-add-prefix",
            ViewText::DeletePrefix => "view-config-delete-prefix",
            ViewText::ExportPrefix => "view-config-export-prefix",
            ViewText::ExistingAction { .. } => "view-config-existing-action",
            ViewText::NewAction => "view-config-new-action",
            ViewText::SameShortcut { .. } => "view-config-same-shortcut",
            ViewText::Buttons => "view-config-buttons",
            ViewText::FollowRefused => "view-config-follow-refused",
            ViewText::NoRoot => "view-config-no-root",
            ViewText::NoList => "view-config-no-list",
            ViewText::NoChart => "view-config-no-chart",
            ViewText::DataGone => "view-config-data-gone",
            ViewText::DataNotReceived => "view-config-data-not-received",
            ViewText::FileNameEmpty => "view-config-file-name-empty",
            ViewText::FileNameInvalid => "view-config-file-name-invalid",
            ViewText::FileExists { .. } => "view-config-file-exists",
            ViewText::FileCited { .. } => "view-config-file-cited",
            ViewText::FileMissing => "view-config-file-missing",
            ViewText::SelectionGone => "view-config-selection-gone",
            ViewText::IdEmpty => "view-config-id-empty",
            ViewText::IdTaken { .. } => "view-config-id-taken",
            ViewText::Lost { .. } => "view-config-lost",
            ViewText::LostToolbar => "view-config-lost-toolbar",
            ViewText::LostMenu => "view-config-lost-menu",
            ViewText::LostPresentations => "view-config-lost-presentations",
            ViewText::LostProblems => "view-config-lost-problems",
            ViewText::LostLevels => "view-config-lost-levels",
            ViewText::LostFollow => "view-config-lost-follow",
            ViewText::LostButtons => "view-config-lost-buttons",
            ViewText::LostClass => "view-config-lost-class",
            ViewText::LostBanner => "view-config-lost-banner",
            ViewText::LostSeries => "view-config-lost-series",
            ViewText::LostThresholds => "view-config-lost-thresholds",
            ViewText::LostObjects => "view-config-lost-objects",
            ViewText::LostActions { .. } => "view-config-lost-actions",
        }
    }

    /// Adds the parameters of the text, if it has some.
    pub(super) fn add_args<'s>(&'s self, args: &mut FluentArgs<'s>) {
        let (name, value) = match self {
            ViewText::ActionBox { action, place } => {
                args.set("place", *place);
                ("action", *action)
            }
            ViewText::DataOfSelected { class, data } => {
                args.set("data", *data);
                ("class", *class)
            }
            ViewText::Add { name } => ("name", *name),
            ViewText::AddIn { name, owner, list } => {
                args.set("owner", *owner);
                args.set("list", *list);
                ("name", *name)
            }
            ViewText::ExistingAction { action } => ("action", *action),
            ViewText::SameShortcut { shortcut } => ("shortcut", *shortcut),
            ViewText::Source { source } => ("source", *source),
            ViewText::Shared { views } => ("views", *views),
            ViewText::FileExists { file } => ("file", *file),
            ViewText::FileCited { file } => ("file", *file),
            ViewText::IdTaken { id } => ("id", *id),
            ViewText::Lost { items } => ("items", *items),
            ViewText::LostActions { actions } => ("actions", *actions),
            _ => return,
        };
        args.set(name, value);
    }

    /// An example of each text.
    #[cfg(test)]
    pub(super) fn samples() -> Vec<ViewText<'static>> {
        vec![
            ViewText::Show,
            ViewText::Hide,
            ViewText::Kind,
            ViewText::Table,
            ViewText::Tree,
            ViewText::Chart,
            ViewText::Form,
            ViewText::Empty,
            ViewText::Data,
            ViewText::DataOfSelected {
                class: "Capteur",
                data: "/mesures (Mesure)",
            },
            ViewText::File,
            ViewText::Source {
                source: "personnes",
            },
            ViewText::NewFile,
            ViewText::ExistingFile,
            ViewText::NoFile,
            ViewText::NoFileChosen,
            ViewText::Selection,
            ViewText::Apart,
            ViewText::Unchanged,
            ViewText::Shared {
                views: "arbre, proprietes",
            },
            ViewText::Id,
            ViewText::TreePrefix,
            ViewText::FormPrefix,
            ViewText::All,
            ViewText::Actions,
            ViewText::Toolbar,
            ViewText::Menu,
            ViewText::ActionBox {
                action: "Supprimer",
                place: "Bandeau",
            },
            ViewText::Add { name: "Personne" },
            ViewText::AddIn {
                name: "Personne",
                owner: "Annuaire",
                list: "Personnes",
            },
            ViewText::Delete,
            ViewText::AddPrefix,
            ViewText::DeletePrefix,
            ViewText::ExportPrefix,
            ViewText::ExistingAction {
                action: "ajouter-personne",
            },
            ViewText::NewAction,
            ViewText::SameShortcut { shortcut: "Ctrl+N" },
            ViewText::Buttons,
            ViewText::FollowRefused,
            ViewText::NoRoot,
            ViewText::NoList,
            ViewText::NoChart,
            ViewText::DataGone,
            ViewText::DataNotReceived,
            ViewText::FileNameEmpty,
            ViewText::FileNameInvalid,
            ViewText::FileExists {
                file: "personnes.json",
            },
            ViewText::FileCited {
                file: "personnes.json",
            },
            ViewText::FileMissing,
            ViewText::SelectionGone,
            ViewText::IdEmpty,
            ViewText::IdTaken { id: "principal" },
            ViewText::Lost {
                items: "bandeau d'actions, menu contextuel",
            },
            ViewText::LostToolbar,
            ViewText::LostMenu,
            ViewText::LostPresentations,
            ViewText::LostProblems,
            ViewText::LostLevels,
            ViewText::LostFollow,
            ViewText::LostButtons,
            ViewText::LostClass,
            ViewText::LostBanner,
            ViewText::LostSeries,
            ViewText::LostThresholds,
            ViewText::LostObjects,
            ViewText::LostActions {
                actions: "Ajouter une personne",
            },
        ]
    }
}
