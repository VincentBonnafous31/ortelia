//! The texts of the dialog « Créer le modèle » (see `model_import`).

use fluent_bundle::FluentArgs;
use ortelia_service::model_import::{Doubt, DropReason};

/// A text of this dialog.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImportText<'a> {
    Title,
    /// What the file is.
    DataFile {
        file: &'a str,
    },
    SchemaFile {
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
    DataTypes {
        count: usize,
    },
    Dropped,
    LostRules,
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
    DataType {
        name: &'a str,
        base: &'a str,
    },
    DroppedKey {
        key: &'a str,
        reason: DropReason,
    },
    /// `rule` is a keyword of JSON Schema.
    LostRule {
        key: &'a str,
        rule: &'a str,
    },
    UnsureKey {
        key: &'a str,
        doubt: Doubt,
    },
    /// What the configuration will receive.
    LinkDeclared {
        file: &'a str,
    },
    LinkRoot,
    LinkAbstractRoot,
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
            ImportText::DataFile { .. } => "import-model-data-file",
            ImportText::SchemaFile { .. } => "import-model-schema-file",
            ImportText::Package => "import-model-package",
            ImportText::RootClass => "import-model-root-class",
            ImportText::Create => "import-model-create",
            ImportText::NameEmpty => "import-model-name-empty",
            ImportText::NameInvalid => "import-model-name-invalid",
            ImportText::PackageTaken => "import-model-package-taken",
            ImportText::ClassTaken => "import-model-class-taken",
            ImportText::Classes { .. } => "import-model-classes",
            ImportText::Enums { .. } => "import-model-enums",
            ImportText::DataTypes { .. } => "import-model-data-types",
            ImportText::Dropped => "import-model-dropped",
            ImportText::LostRules => "import-model-lost-rules",
            ImportText::Unsure => "import-model-unsure",
            ImportText::Class { .. } => "import-model-class",
            ImportText::Subclass { .. } => "import-model-subclass",
            ImportText::Enum { .. } => "import-model-enum",
            ImportText::DataType { .. } => "import-model-data-type",
            ImportText::DroppedKey { reason, .. } => match reason {
                DropReason::NestedLists => "import-model-dropped-nested-lists",
                DropReason::NullElement => "import-model-dropped-null-element",
                DropReason::MixedKinds => "import-model-dropped-mixed-kinds",
                DropReason::KeyName => "import-model-dropped-key-name",
                DropReason::TypeName => "import-model-dropped-type-name",
                DropReason::Repeated => "import-model-dropped-repeated",
                DropReason::InheritanceCycle => "import-model-dropped-inheritance-cycle",
                DropReason::Untyped => "import-model-dropped-untyped",
                DropReason::FreeKeys => "import-model-dropped-free-keys",
                DropReason::PlaceTypes => "import-model-dropped-place-types",
                DropReason::Reference => "import-model-dropped-reference",
            },
            ImportText::LostRule { .. } => "import-model-lost-rule",
            ImportText::UnsureKey { doubt, .. } => match doubt {
                Doubt::Null => "import-model-unsure-value",
                Doubt::EmptyList => "import-model-unsure-list",
                Doubt::Alternatives => "import-model-unsure-alternatives",
                Doubt::OptionalType => "import-model-unsure-type",
            },
            ImportText::LinkDeclared { .. } => "import-model-link-declared",
            ImportText::LinkRoot => "import-model-link-root",
            ImportText::LinkAbstractRoot => "import-model-link-abstract-root",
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
            ImportText::DataFile { file }
            | ImportText::SchemaFile { file }
            | ImportText::LinkDeclared { file } => {
                args.set("file", file);
            }
            ImportText::Failure { file, detail } => {
                args.set("file", file);
                args.set("detail", detail);
            }
            ImportText::Classes { count }
            | ImportText::Enums { count }
            | ImportText::DataTypes { count } => {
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
            ImportText::DataType { name, base } => {
                args.set("name", name);
                args.set("base", base);
            }
            ImportText::LostRule { key, rule } => {
                args.set("key", key);
                args.set("rule", rule);
            }
            ImportText::DroppedKey { key, .. } | ImportText::UnsureKey { key, .. } => {
                args.set("key", key);
            }
            ImportText::Title
            | ImportText::Package
            | ImportText::RootClass
            | ImportText::Create
            | ImportText::NameEmpty
            | ImportText::NameInvalid
            | ImportText::PackageTaken
            | ImportText::ClassTaken
            | ImportText::Dropped
            | ImportText::LostRules
            | ImportText::Unsure
            | ImportText::LinkRoot
            | ImportText::LinkAbstractRoot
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
            ImportText::DataFile {
                file: "reseau.json",
            },
            ImportText::SchemaFile {
                file: "reseau.schema.json",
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
            ImportText::DataTypes { count: 2 },
            ImportText::Dropped,
            ImportText::LostRules,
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
            ImportText::DataType {
                name: "Code",
                base: "String",
            },
            ImportText::LostRule {
                key: "stations.pas",
                rule: "multipleOf",
            },
            ImportText::LinkDeclared {
                file: "reseau.json",
            },
            ImportText::LinkRoot,
            ImportText::LinkAbstractRoot,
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
        samples.extend(Doubt::ALL.map(|doubt| ImportText::UnsureKey {
            key: "stations.capteurs",
            doubt,
        }));
        samples
    }
}
