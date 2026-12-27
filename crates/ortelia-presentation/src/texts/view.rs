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
    Empty,
    Data,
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
    /// Why a setting is refused.
    NoRoot,
    NoList,
    DataGone,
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
    LostClass,
    LostBanner,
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
            ViewText::Empty => "view-config-empty",
            ViewText::Data => "view-config-data",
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
            ViewText::NoRoot => "view-config-no-root",
            ViewText::NoList => "view-config-no-list",
            ViewText::DataGone => "view-config-data-gone",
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
            ViewText::LostClass => "view-config-lost-class",
            ViewText::LostBanner => "view-config-lost-banner",
            ViewText::LostObjects => "view-config-lost-objects",
            ViewText::LostActions { .. } => "view-config-lost-actions",
        }
    }

    /// Adds the parameter of the text, if it has one.
    pub(super) fn add_args<'s>(&'s self, args: &mut FluentArgs<'s>) {
        let (name, value) = match self {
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
            ViewText::Form,
            ViewText::Empty,
            ViewText::Data,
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
            ViewText::NoRoot,
            ViewText::NoList,
            ViewText::DataGone,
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
            ViewText::LostClass,
            ViewText::LostBanner,
            ViewText::LostObjects,
            ViewText::LostActions {
                actions: "Ajouter une personne",
            },
        ]
    }
}
