//! Messages for the user, given by the errors, warnings and diagnostics of the lower layers
//! without choosing their language: an identifier and parameters, which the presentation
//! renders in the current language from its catalogs.
//!
//! In Java, this is Spring's `MessageSourceResolvable` (a code and its arguments, resolved
//! later by a `MessageSource`); in C++, a virtual `messageKey()` with its arguments. The lower
//! layers know nothing of the catalogs nor of the languages; their `Display` stays the English
//! text of the log.

/// A message to show to the user, in a language chosen by the presentation.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct UserMessage {
    /// The identifier of the message in the catalogs, as `config-unknown-root`, prefixed by its
    /// origin (`config`, `pattern`, `model`, `json`, `data`, `system`, `open`, `source`,
    /// `internal`).
    pub id: &'static str,
    /// The parameters of the message, by name, in the order of the message.
    pub args: Vec<(&'static str, MessageArg)>,
}

/// A parameter of a [`UserMessage`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum MessageArg {
    /// A text shown as it is: a name, a path, a value.
    Text(String),
    /// A number, which also chooses the plural form of the message.
    Count(usize),
    /// A decimal number, written as Rust writes an `f64` (`0.5`): the presentation gives it
    /// the decimal separator of the language.
    Decimal(String),
    /// Names (allowed keys or values), joined by the presentation.
    List(Vec<String>),
    /// A nested message (the error of a part), rendered first.
    Message(Box<UserMessage>),
}

impl UserMessage {
    /// A message without parameters.
    pub fn new(id: &'static str) -> UserMessage {
        UserMessage {
            id,
            args: Vec::new(),
        }
    }

    /// Adds the text parameter `name`. Methods that take and return `self` chain like a Java
    /// builder: `UserMessage::new(id).text("class", class)`.
    pub fn text(mut self, name: &'static str, value: impl ToString) -> UserMessage {
        self.args.push((name, MessageArg::Text(value.to_string())));
        self
    }

    /// Adds the number parameter `name`.
    pub fn count(mut self, name: &'static str, value: usize) -> UserMessage {
        self.args.push((name, MessageArg::Count(value)));
        self
    }

    /// Adds the decimal parameter `name` (a bound of the model, never a value of the data).
    pub fn decimal(mut self, name: &'static str, value: f64) -> UserMessage {
        self.args
            .push((name, MessageArg::Decimal(value.to_string())));
        self
    }

    /// Adds the list parameter `name`.
    pub fn list(mut self, name: &'static str, values: &[impl ToString]) -> UserMessage {
        let values = values.iter().map(ToString::to_string).collect();
        self.args.push((name, MessageArg::List(values)));
        self
    }

    /// Adds the nested message `name`.
    pub fn message(mut self, name: &'static str, message: UserMessage) -> UserMessage {
        self.args
            .push((name, MessageArg::Message(Box::new(message))));
        self
    }

    /// The parameter `name`, if the message has it.
    pub fn arg(&self, name: &str) -> Option<&MessageArg> {
        self.args
            .iter()
            .find(|(arg_name, _)| *arg_name == name)
            .map(|(_, arg)| arg)
    }
}

/// An error, warning or diagnostic that can be shown to the user.
pub trait ToUserMessage {
    /// The message for the user. It may cite what the files give (a wrong value, an unknown
    /// key), unlike `Display`, which goes to the log.
    fn user_message(&self) -> UserMessage;
}

/// The message of an error of the system while reading a file: its kind for the usual ones,
/// else the text of the system (`message`), already in the language of the system on Windows.
/// The file is given by the message around it.
pub fn io_message(kind: std::io::ErrorKind, message: &str) -> UserMessage {
    use std::io::ErrorKind;
    match kind {
        ErrorKind::NotFound => UserMessage::new("system-not-found"),
        ErrorKind::PermissionDenied => UserMessage::new("system-permission-denied"),
        ErrorKind::IsADirectory => UserMessage::new("system-is-a-directory"),
        // A file to create that appeared meanwhile.
        ErrorKind::AlreadyExists => UserMessage::new("system-already-exists"),
        // `read_to_string` on a file that is not UTF-8.
        ErrorKind::InvalidData => UserMessage::new("system-invalid-data"),
        // `ErrorKind` is `#[non_exhaustive]`: a default arm is needed anyway.
        _ => UserMessage::new("system-other").text("message", message),
    }
}

/// A line that gives a file and what went wrong with it: an error of the system, or an error
/// of `app.json` (`system-file-line`).
pub fn file_line(file: &std::path::Path, detail: UserMessage) -> UserMessage {
    UserMessage::new("system-file-line")
        .text("file", file.display())
        .message("detail", detail)
}

/// The message of an error that cannot happen for a checked application, but is rendered rather
/// than a panic: a translated frame around its English text.
pub fn internal_message(error: &impl std::fmt::Display) -> UserMessage {
    UserMessage::new("internal-error").text("detail", error)
}

/// One example of each error, warning and problem of validation of this crate that can be shown, for the
/// tests of the catalogs in ortelia-presentation (feature `test-support`). A variant added to an
/// error must get its example here, next to its message in the catalogs.
#[cfg(feature = "test-support")]
pub fn samples() -> Vec<UserMessage> {
    use std::io::ErrorKind;

    use crate::builder::{DataPath, LoadError, LoadErrorKind, PathSegment, Structure};
    use crate::document::IntegrateError;
    use crate::json_error::{JsonError, JsonErrorKind, SyntaxFault};
    use crate::metamodel::{ModelError, ModelLoadError, ModelLoadErrorKind};
    use crate::store::StoreError;
    use crate::validation::{Feature, Problem, ProblemKind};

    let text = |s: &str| s.to_owned();
    let names = |list: &[&str]| list.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    let path = DataPath(vec![
        PathSegment::Name(text("personnes")),
        PathSegment::Index(3),
    ]);
    let mut samples = Vec::new();

    // JSON errors of the configuration files: every fault, and every other kind.
    let json = |kind| JsonError {
        line: 4,
        column: 9,
        kind,
        message: text("sentence of serde"),
    };
    for (fault, _) in SyntaxFault::ALL {
        samples.push(json(JsonErrorKind::Syntax(fault)).user_message());
    }
    for kind in [
        JsonErrorKind::UnknownKey {
            key: text("sourcse"),
            expected: names(&["model", "sources"]),
        },
        JsonErrorKind::UnknownKey {
            key: text("x"),
            expected: Vec::new(),
        },
        JsonErrorKind::MissingKey {
            key: text("target"),
        },
        JsonErrorKind::UnknownValue {
            value: text("xml"),
            expected: names(&["json"]),
        },
        JsonErrorKind::UnknownValue {
            value: text("x"),
            expected: Vec::new(),
        },
        JsonErrorKind::DuplicateKey { key: text("width") },
        JsonErrorKind::WrongType {
            found: text("string \"grande\""),
            expected: text("u32"),
        },
        JsonErrorKind::WrongValue {
            found: text("integer `-1`"),
            expected: text("u32"),
        },
        JsonErrorKind::Other,
    ] {
        samples.push(json(kind).user_message());
    }

    // Model files: located or not, every kind, every error of compilation.
    let model_errors = [
        ModelError::DuplicateClass {
            name: text("Personne"),
        },
        ModelError::DuplicateType {
            name: text("Situation"),
        },
        ModelError::AmbiguousName {
            name: text("Personne"),
            candidates: vec![text("annuaire.Personne"), text("rh.Personne")],
        },
        ModelError::UnknownSuperClass {
            class: text("Personne"),
            super_class: text("Etre"),
        },
        ModelError::InheritanceCycle {
            classes: names(&["A", "B", "A"]),
        },
        ModelError::UnknownType {
            type_name: text("Entier"),
            class: text("Personne"),
            feature: text("age"),
        },
        ModelError::DataTypeBase {
            name: text("CodeCourt"),
            base_type: text("Code"),
        },
        ModelError::DuplicateFeature {
            name: text("nom"),
            class: text("Employe"),
            declared_in: text("Personne"),
        },
        ModelError::IdentifierList {
            class: text("Station"),
            attribute: text("codes"),
        },
        ModelError::ListDefaultValue {
            class: text("Station"),
            attribute: text("tags"),
        },
        ModelError::TwoUnits {
            class: text("Releve"),
            attribute: text("valeur"),
        },
        ModelError::UnitFromClass {
            class: text("Releve"),
            attribute: text("valeur"),
            of: text("Capteurs"),
        },
        ModelError::UnitFromAttribute {
            class: text("Releve"),
            attribute: text("valeur"),
            of: "Capteur".into(),
            path: "unites".into(),
        },
        ModelError::UnitFromNotText {
            class: text("Releve"),
            attribute: text("valeur"),
            of: "Capteur".into(),
            path: "frequence".into(),
        },
        ModelError::InvalidDefaultValue {
            class: text("Personne"),
            attribute: text("nombre_enfants"),
            value: "deux".into(),
            type_name: "Int".into(),
        },
        ModelError::InvalidBounds {
            class: text("Personne"),
            feature: text("nom"),
            lower: 2,
            upper: -1,
        },
        ModelError::DuplicateLiteral {
            enum_name: text("Situation"),
            literal: text("marie"),
        },
        ModelError::DuplicateLiteralText {
            enum_name: text("Situation"),
            text: text("en-couple"),
        },
        ModelError::DuplicateIdentifier {
            class: text("Personne"),
            first: text("nom"),
            second: text("code"),
        },
        ModelError::TargetWithoutIdentifier {
            class: text("Station"),
            reference: text("mesure"),
            target: text("Mesure"),
        },
        ModelError::IdentifierNotText {
            reference: text("Station.capteur"),
            target: text("Capteur"),
            attribute: text("numero"),
        },
        ModelError::TooLarge { what: "classes" },
        ModelError::InvalidPattern {
            data_type: text("Code"),
            pattern: text("[A-Z"),
        },
        ModelError::CoordinateType {
            data_type: text("Latitude"),
        },
        ModelError::CoordinateUnit {
            name: text("Station.latitude"),
        },
        ModelError::Constraint {
            class: text("Feature"),
            constraint: text("bornes"),
            error: Box::new(crate::condition::ConditionError {
                location: text("condition.conditions[1]"),
                kind: crate::condition::ConditionErrorKind::NotAnAttribute { path: text("type") },
            }),
        },
        ModelError::DuplicateConstraint {
            class: text("Attribute"),
            constraint: text("bornes"),
        },
        ModelError::ReservedPackage {
            name: text("ortelia"),
        },
        ModelError::NotImported {
            name: text("Forme"),
            file: text("formes.model.json"),
        },
        ModelError::UnknownBuiltin {
            name: text("ortelia:inconnu"),
        },
    ];
    samples.extend(model_errors.iter().map(ToUserMessage::user_message));
    for kind in [
        ModelLoadErrorKind::Version { found: text("0.0") },
        ModelLoadErrorKind::UnknownBuiltin {
            name: text("ortelia:inconnu"),
        },
        ModelLoadErrorKind::ImportNotFound {
            import: text("rh.model.json"),
        },
        ModelLoadErrorKind::ImportUnreadable {
            import: text("rh.model.json"),
            kind: std::io::ErrorKind::PermissionDenied,
            message: text("Permission denied (os error 13)"),
        },
        ModelLoadErrorKind::ImportCycle {
            files: names(&["a.model.json", "b.model.json", "a.model.json"]),
        },
        ModelLoadErrorKind::ImportNotModelData {
            import: text("rh.model.json"),
        },
        ModelLoadErrorKind::Compile(ModelError::DuplicateClass {
            name: text("Personne"),
        }),
    ] {
        samples.push(
            ModelLoadError {
                file: Some(text("annuaire.model.json")),
                kind,
            }
            .user_message(),
        );
    }

    // Data files.
    let load = |kind, value: Option<&str>| LoadError {
        path: path.clone(),
        kind,
        value: value.map(str::to_owned),
    };
    for (kind, value) in [
        (
            LoadErrorKind::UnknownKey {
                key: text("valuer"),
            },
            None,
        ),
        (
            LoadErrorKind::WrongValueType {
                attribute: text("nombre_enfants"),
                expected: text("Int"),
            },
            Some("deux"),
        ),
        (
            LoadErrorKind::WrongValueType {
                attribute: text("nombre_enfants"),
                expected: text("Int"),
            },
            None,
        ),
        (
            LoadErrorKind::UnknownClass {
                name: text("Robot"),
            },
            None,
        ),
        (
            LoadErrorKind::AmbiguousClass {
                name: text("Capteur"),
                candidates: vec![text("a.Capteur"), text("b.Capteur")],
            },
            None,
        ),
        (
            LoadErrorKind::AbstractClass {
                class: text("Equipement"),
            },
            None,
        ),
        (
            LoadErrorKind::NonConformingClass {
                class: text("Station"),
                expected: text("Equipement"),
            },
            None,
        ),
        (
            LoadErrorKind::ReferenceAlreadySet {
                reference: text("adresse"),
            },
            None,
        ),
        (LoadErrorKind::Syntax { line: 3, column: 7 }, None),
        (
            LoadErrorKind::WrongStructure {
                expected: Structure::ArrayOfObjects,
            },
            None,
        ),
        (
            LoadErrorKind::WrongStructure {
                expected: Structure::Object,
            },
            None,
        ),
        (
            LoadErrorKind::WrongStructure {
                expected: Structure::ClassName,
            },
            None,
        ),
        (
            LoadErrorKind::WrongStructure {
                expected: Structure::Text,
            },
            None,
        ),
        (
            LoadErrorKind::WrongStructure {
                expected: Structure::ArrayOfTexts,
            },
            None,
        ),
        (
            LoadErrorKind::WrongStructure {
                expected: Structure::ArrayOfValues,
            },
            None,
        ),
    ] {
        samples.push(load(kind, value).user_message());
    }
    // Problems of validation: every kind of rule.
    let object = crate::store::ObjectId::sample();
    let feature = Feature::Attribute(crate::metamodel::AttrId::sample());
    for kind in [
        ProblemKind::Required { lower_bound: 1 },
        ProblemKind::Required { lower_bound: 2 },
        ProblemKind::Pattern {
            pattern: text("^[A-Za-z_][A-Za-z0-9_]*$"),
        },
        ProblemKind::Min { min: 0.0 },
        ProblemKind::Max { max: 20.0 },
        ProblemKind::MinLength { min: 2 },
        ProblemKind::MaxLength { max: 4 },
        ProblemKind::TooManyValues { upper_bound: 2 },
        ProblemKind::RepeatedValue,
        ProblemKind::DuplicateIdentifier,
        ProblemKind::IdentifierSeparator,
        ProblemKind::Unresolved {
            target: text("Class"),
            identifier: text("Personnes"),
        },
        ProblemKind::AmbiguousReference {
            target: text("Class"),
            identifier: text("Personne"),
            candidates: vec![text("annuaire.Personne"), text("rh.Personne")],
        },
        ProblemKind::Constraint {
            name: text("bornes"),
            message: None,
            global: false,
            features: std::sync::Arc::from([]),
        },
        ProblemKind::Import(crate::metamodel::ModelLoadErrorKind::ImportNotFound {
            import: text("rh.model.json"),
        }),
    ] {
        samples.push(
            Problem {
                object,
                feature: Some(feature),
                position: 0,
                severity: crate::validation::Severity::Error,
                kind,
            }
            .user_message(),
        );
    }

    // The same bounds, with their unit.
    samples.extend([]);

    // Errors of the conditions: every kind.
    samples.extend(
        crate::condition::samples()
            .iter()
            .map(ToUserMessage::user_message),
    );

    // Errors of the system, and internal errors.
    for kind in [
        ErrorKind::NotFound,
        ErrorKind::PermissionDenied,
        ErrorKind::IsADirectory,
        ErrorKind::AlreadyExists,
        ErrorKind::InvalidData,
        ErrorKind::Interrupted,
    ] {
        samples.push(
            load(
                LoadErrorKind::Io {
                    kind,
                    message: text("os error"),
                },
                None,
            )
            .user_message(),
        );
    }
    samples.push(IntegrateError::EmptyRoot.user_message());
    samples.push(
        StoreError::AbstractClass {
            class: text("Equipement"),
        }
        .user_message(),
    );
    samples.push(
        StoreError::DeadTarget {
            reference: text("type"),
        }
        .user_message(),
    );
    samples
}

#[cfg(test)]
mod tests;
