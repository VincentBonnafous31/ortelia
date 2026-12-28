//! The texts of the dialog « Créer le modèle » (see `model_import`).

use fluent_bundle::FluentArgs;
use ortelia_service::model_import::DropReason;

/// A text of this dialog.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImportText<'a> {
    Title,
    File {
        file: &'a str,
    },
    Package,
    RootClass,
    Create,
    /// Why a name is refused.
    NameEmpty,
    NameInvalid,
    PackageTaken,
    ClassTaken,
    /// The titles of the parts of what was found.
    Classes {
        count: usize,
    },
    Enums {
        count: usize,
    },
    Dropped,
    Unsure,
    /// Their lines; `count` is that of the properties of the class itself.
    Class {
        name: &'a str,
        count: usize,
    },
    Subclass {
        name: &'a str,
        parent: &'a str,
        count: usize,
    },
    Enum {
        name: &'a str,
        literals: &'a str,
    },
    DroppedKey {
        key: &'a str,
        reason: DropReason,
    },
    UnsureList {
        key: &'a str,
    },
    UnsureValue {
        key: &'a str,
    },
    /// Whether the application will read the file.
    LinkDeclared {
        file: &'a str,
    },
    LinkNoModel,
    LinkKept,
    LinkIncomplete,
    LinkOwnFile,
    LinkSameClass {
        name: &'a str,
    },
    /// A file from which nothing was deduced.
    Failure {
        file: &'a str,
        detail: &'a str,
    },
}

impl ImportText<'_> {
    pub(super) fn id(&self) -> &'static str {
        match self {
            ImportText::Title => "import-model-title",
            ImportText::File { .. } => "import-model-file",
            ImportText::Package => "import-model-package",
            ImportText::RootClass => "import-model-root-class",
            ImportText::Create => "import-model-create",
            ImportText::NameEmpty => "import-model-name-empty",
            ImportText::NameInvalid => "import-model-name-invalid",
            ImportText::PackageTaken => "import-model-package-taken",
            ImportText::ClassTaken => "import-model-class-taken",
            ImportText::Classes { .. } => "import-model-classes",
            ImportText::Enums { .. } => "import-model-enums",
            ImportText::Dropped => "import-model-dropped",
            ImportText::Unsure => "import-model-unsure",
            ImportText::Class { .. } => "import-model-class",
            ImportText::Subclass { .. } => "import-model-subclass",
            ImportText::Enum { .. } => "import-model-enum",
            ImportText::DroppedKey { reason, .. } => match reason {
                DropReason::SimpleValues => "import-model-dropped-simple-values",
                DropReason::MixedKinds => "import-model-dropped-mixed-kinds",
                DropReason::KeyName => "import-model-dropped-key-name",
                DropReason::TypeName => "import-model-dropped-type-name",
                DropReason::Repeated => "import-model-dropped-repeated",
                DropReason::InheritanceCycle => "import-model-dropped-inheritance-cycle",
            },
            ImportText::UnsureList { .. } => "import-model-unsure-list",
            ImportText::UnsureValue { .. } => "import-model-unsure-value",
            ImportText::LinkDeclared { .. } => "import-model-link-declared",
            ImportText::LinkNoModel => "import-model-link-no-model",
            ImportText::LinkKept => "import-model-link-kept",
            ImportText::LinkIncomplete => "import-model-link-incomplete",
            ImportText::LinkOwnFile => "import-model-link-own-file",
            ImportText::LinkSameClass { .. } => "import-model-link-same-class",
            ImportText::Failure { .. } => "import-model-failure",
        }
    }

    /// Adds the parameters of the text, if it has some.
    pub(super) fn add_args<'s>(&'s self, args: &mut FluentArgs<'s>) {
        match *self {
            ImportText::File { file } | ImportText::LinkDeclared { file } => {
                args.set("file", file);
            }
            ImportText::Failure { file, detail } => {
                args.set("file", file);
                args.set("detail", detail);
            }
            ImportText::Classes { count } | ImportText::Enums { count } => {
                args.set("count", count);
            }
            ImportText::LinkSameClass { name } => args.set("name", name),
            ImportText::Class { name, count } => {
                args.set("name", name);
                args.set("count", count);
            }
            ImportText::Subclass {
                name,
                parent,
                count,
            } => {
                args.set("name", name);
                args.set("parent", parent);
                args.set("count", count);
            }
            ImportText::Enum { name, literals } => {
                args.set("name", name);
                args.set("literals", literals);
            }
            ImportText::DroppedKey { key, .. }
            | ImportText::UnsureList { key }
            | ImportText::UnsureValue { key } => args.set("key", key),
            ImportText::Title
            | ImportText::Package
            | ImportText::RootClass
            | ImportText::Create
            | ImportText::NameEmpty
            | ImportText::NameInvalid
            | ImportText::PackageTaken
            | ImportText::ClassTaken
            | ImportText::Dropped
            | ImportText::Unsure
            | ImportText::LinkNoModel
            | ImportText::LinkKept
            | ImportText::LinkIncomplete
            | ImportText::LinkOwnFile => {}
        }
    }

    /// An example of each text.
    #[cfg(test)]
    pub(super) fn samples() -> Vec<ImportText<'static>> {
        let mut samples = vec![
            ImportText::Title,
            ImportText::File {
                file: "reseau.json",
            },
            ImportText::Package,
            ImportText::RootClass,
            ImportText::Create,
            ImportText::NameEmpty,
            ImportText::NameInvalid,
            ImportText::PackageTaken,
            ImportText::ClassTaken,
            ImportText::Classes { count: 2 },
            ImportText::Enums { count: 2 },
            ImportText::Dropped,
            ImportText::Unsure,
            ImportText::Class {
                name: "Station",
                count: 2,
            },
            ImportText::Subclass {
                name: "Anemometre",
                parent: "Capteur",
                count: 2,
            },
            ImportText::Enum {
                name: "Etat",
                literals: "ACTIF, PANNE",
            },
            ImportText::UnsureList {
                key: "stations.capteurs",
            },
            ImportText::UnsureValue {
                key: "stations.note",
            },
            ImportText::LinkDeclared {
                file: "reseau.json",
            },
            ImportText::LinkNoModel,
            ImportText::LinkKept,
            ImportText::LinkIncomplete,
            ImportText::LinkOwnFile,
            ImportText::LinkSameClass {
                name: "Thermometre",
            },
            ImportText::Failure {
                file: "reseau.json",
                detail: "illisible",
            },
        ];
        samples.extend(DropReason::ALL.map(|reason| ImportText::DroppedKey {
            key: "stations.tags",
            reason,
        }));
        samples
    }
}
