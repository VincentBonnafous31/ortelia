//! The document of the problems: a document of Ortelia itself, derived from the validation of
//! the document of the application, which a table shows (`"document": "ortelia:problems"`).
//!
//! It holds one object `Problem` per problem of the revision validated, in their order, with the
//! texts of the problem in the current language: its severity, its message, the label of the
//! faulty object, of its properties and of its container. Its model is built into Ortelia
//! (`ortelia:problems`), apart from that of the application. It is read-only: no source, no
//! writing, no validation, no action.
//!
//! The link from a `Problem` to its faulty object is not a reference of the model: it is kept
//! beside the document, as the key of each problem, the structured [`Problem`] of the
//! validation, which names its object. Like a `Map<Problem, Object>` kept beside the objects in
//! Java rather than a field of `Problem`: it holds for any object, with or without identifier,
//! and needs no reference from one document to another.
//!
//! The document is rebuilt anew at each revision validated and at each change of language: the
//! store never reuses an identifier, so a document whose list were replaced each time would grow
//! during the whole session. The new document continues the revisions of the previous one, so
//! that the table that shows it sees a new content.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Instant;

use ortelia_config::{CheckedApp, Labels, SetId};
use ortelia_model::builder::{Builder, DataPath, PathSegment};
use ortelia_model::document::{Document, Target};
use ortelia_model::elements::ElementNames;
use ortelia_model::fragment::Shape;
use ortelia_model::message::UserMessage;
use ortelia_model::metamodel::builtin::problems_model;
use ortelia_model::metamodel::{AttrId, ClassId, Model, RefId};
use ortelia_model::store::{ObjectId, Store};
use ortelia_model::validation::{Problem, ProblemKind, Severity};

use crate::labels::LabelLookup;
use crate::object_label::ObjectLabels;
use crate::texts::{Catalog, Message, TextLanguage};
use crate::units::{self, UnitChoices, UnitsInForce};
use crate::validation::{self, ValidationState};

/// The names of the model of the problems, resolved once.
struct Names {
    root: ClassId,
    problem: ClassId,
    problems: RefId,
    severity: AttrId,
    message: AttrId,
    object: AttrId,
    feature: AttrId,
    location: AttrId,
}

impl Names {
    fn of(model: &Model) -> Names {
        let class = |name: &str| {
            model
                .class_id(name)
                .unwrap_or_else(|| panic!("the model of the problems has the class `{name}`"))
        };
        let (root, problem) = (class("Problems"), class("Problem"));
        let attr = |name: &str| {
            model
                .class(problem)
                .attribute(name)
                .unwrap_or_else(|| panic!("`Problem` has the attribute `{name}`"))
        };
        Names {
            root,
            problem,
            problems: model
                .class(root)
                .reference("problems")
                .expect("`Problems` has the list `problems`"),
            severity: attr("severity"),
            message: attr("message"),
            object: attr("object"),
            feature: attr("feature"),
            location: attr("location"),
        }
    }
}

/// The name of the literal of `severity` in the model of the problems.
fn literal(severity: Severity) -> &'static str {
    match severity {
        Severity::Error => "ERROR",
        Severity::Warning => "WARNING",
        Severity::Info => "INFO",
    }
}

/// The labels that a table of the document of the problems shows, in the language `lang` of the
/// application: the headers of its columns and the texts of the severities, from the catalogs
/// of Ortelia. Looked up by a [`LabelLookup`], like the labels of `app.json`.
pub(crate) fn labels(catalog: &Catalog, language: TextLanguage, lang: &str) -> Labels {
    let names = ElementNames::new(problems_model());
    let labels = [
        ("Problem.severity", Message::ProblemsSeverity),
        ("Problem.message", Message::ProblemsText),
        ("Problem.object", Message::ProblemsObject),
        ("Problem.feature", Message::ProblemsFeature),
        ("Problem.location", Message::ProblemsLocation),
        ("Severity.ERROR", Message::ProblemsError),
        ("Severity.WARNING", Message::ProblemsWarning),
        ("Severity.INFO", Message::ProblemsInfo),
    ];
    Labels::of_elements(
        lang,
        labels.into_iter().map(|(name, message)| {
            let element = names
                .find(name)
                .unwrap_or_else(|_| panic!("the model of the problems has `{name}`"));
            (element, catalog.text(language, &message))
        }),
    )
}

/// What a build of the document of the problems reads.
pub(crate) struct Sources<'a> {
    pub app: &'a CheckedApp,
    /// The store of the document of the application.
    pub store: &'a Store,
    pub validation: &'a ValidationState,
    /// The current language, a code of `languages`.
    pub language: &'a str,
    /// The units chosen, in which the bounds are given.
    pub units: &'a UnitChoices,
    pub catalog: &'a Catalog,
    pub text_language: TextLanguage,
}

/// The document of the problems, with the key of each of its objects.
#[derive(Debug)]
pub(crate) struct ProblemsDocument {
    document: Document,
    /// The problems of the validation, in their order: the key of each object of `objects`.
    /// Shared with the validation, not copied.
    keys: Arc<Vec<Problem>>,
    /// The objects `Problem`, in the order of `keys`.
    objects: Vec<ObjectId>,
    /// The position in `objects` of each of them, by the index of its identifier; `u32::MAX`
    /// for another object (the root). A table rather than a `HashMap`: the identifiers of a
    /// new store are dense.
    positions: Vec<u32>,
    /// The number of the validation of the application and the language of the content; `None`
    /// before the first build.
    built_for: Option<(u64, String, UnitChoices)>,
    /// The number of builds, for the tests.
    #[cfg(test)]
    pub(crate) builds: usize,
}

impl ProblemsDocument {
    /// An empty document, never built: its list has no problem.
    pub(crate) fn new() -> ProblemsDocument {
        let model = Arc::clone(problems_model());
        let root = Names::of(&model).root;
        ProblemsDocument {
            document: Document::new(model, root).expect("`Problems` is concrete"),
            keys: Arc::default(),
            objects: Vec::new(),
            positions: Vec::new(),
            built_for: None,
            #[cfg(test)]
            builds: 0,
        }
    }

    /// The document, to read it.
    pub(crate) fn document(&self) -> &Document {
        &self.document
    }

    /// `true` if the content is not that of the validation number `validations` in the language
    /// `language` and the units `units`.
    pub(crate) fn is_stale(&self, validations: u64, language: &str, units: &UnitChoices) -> bool {
        (self.built_for.as_ref()).is_none_or(|(built, built_in, built_with)| {
            *built != validations || built_in != language || built_with != units
        })
    }

    /// The key of the object `obj` of this document: the problem it shows; `None` for another
    /// object.
    pub(crate) fn key(&self, obj: ObjectId) -> Option<&Problem> {
        let position = *self.positions.get(obj.index())?;
        self.keys.get(position as usize)
    }

    /// The object of this document that shows the problem `key`, if the validation still gives
    /// it: looked up among the problems of its faulty object, which follow one another.
    pub(crate) fn object_of(
        &self,
        key: &Problem,
        validation: &ValidationState,
    ) -> Option<ObjectId> {
        let range = validation.range_of(key.object);
        let offset = self
            .keys
            .get(range.clone())?
            .iter()
            .position(|p| p == key)?;
        self.objects.get(range.start + offset).copied()
    }

    /// The faulty objects of the problems `objects`, objects of this document, in their order,
    /// each once: what a table of the problems sends.
    pub(crate) fn targets(&self, objects: &[ObjectId]) -> Vec<ObjectId> {
        // The order is kept by the vector; the set makes the check of a double constant, all the
        // problems being selectable at once.
        let mut seen = std::collections::HashSet::new();
        objects
            .iter()
            .filter_map(|&obj| self.key(obj))
            .map(|p| p.object)
            .filter(|&target| seen.insert(target))
            .collect()
    }

    /// A new document for the revision validated by `sources.validation`, in the current
    /// language: one `Problem` per problem, read from a fragment grafted in one transaction. It
    /// continues the revisions of this one.
    pub(crate) fn rebuild(&self, sources: &Sources<'_>) -> ProblemsDocument {
        self.rebuild_with(Arc::clone(sources.validation.shared_problems()), sources)
    }

    /// A new document of the problems `keys`, problems of `sources.store`.
    fn rebuild_with(&self, keys: Arc<Vec<Problem>>, sources: &Sources<'_>) -> ProblemsDocument {
        let start = Instant::now();
        let model = Arc::clone(problems_model());
        let names = Names::of(&model);
        let fragment = fragment(&model, &names, &keys, sources);
        let mut document = Document::starting_at(model, names.root, self.document.revision())
            .expect("`Problems` is concrete");
        let root = document.root();
        document
            .edit()
            .replace(
                Target::Reference {
                    parent: root,
                    reference: names.problems,
                },
                fragment,
            )
            .expect("the fragment has the shape of the list `problems`");
        let objects = document.store().children(root, names.problems).to_vec();
        let size = objects.iter().map(|obj| obj.index() + 1).max().unwrap_or(0);
        let mut positions = vec![u32::MAX; size];
        for (position, obj) in objects.iter().enumerate() {
            positions[obj.index()] = u32::try_from(position).expect("fewer than 2^32 problems");
        }
        // Counts only: the texts may cite values of the data.
        tracing::debug!(
            problems = objects.len(),
            micros = start.elapsed().as_micros(),
            "document of the problems built"
        );
        ProblemsDocument {
            document,
            keys,
            objects,
            positions,
            built_for: Some((
                sources.validation.validations,
                sources.language.to_owned(),
                sources.units.clone(),
            )),
            #[cfg(test)]
            builds: self.builds + 1,
        }
    }
}

/// The fragment of the list `problems`: one `Problem` per problem of `keys`, with its texts.
fn fragment(
    model: &Arc<Model>,
    names: &Names,
    keys: &[Problem],
    sources: &Sources<'_>,
) -> ortelia_model::fragment::Fragment {
    let store = sources.store;
    let app_model = store.model();
    // Quiet: built again at each revision; the keys of the messages of the constraints are
    // checked when the application opens and changes language.
    let mut lookup = LabelLookup::quiet(&sources.app.labels, app_model, sources.language)
        .with_units(UnitsInForce::new(sources.app, sources.units))
        .with_texts((sources.catalog, sources.text_language));
    // The labels of the faulty objects and of their containers, prepared once per class.
    let mut classes: Vec<ClassId> = keys
        .iter()
        .flat_map(|p| {
            let container = store.container(p.object).map(|(c, _)| store.class_of(c));
            std::iter::once(store.class_of(p.object)).chain(container)
        })
        .collect();
    classes.sort();
    classes.dedup();
    let object_labels =
        ObjectLabels::new(sources.app, app_model, SetId::DEFAULT, classes, &mut lookup);
    // The texts shared by many problems, rendered once: 100 000 missing values give one
    // message, and the persons of one directory one container.
    let mut messages: HashMap<UserMessage, String> = HashMap::new();
    let mut containers: HashMap<ObjectId, String> = HashMap::new();
    let mut last_object: Option<(ObjectId, String)> = None;

    let mut builder = Builder::new(
        Arc::clone(model),
        Shape::of(model, names.problems),
        DataPath(vec![PathSegment::Name("problems".to_owned())]),
    );
    for problem in keys {
        let unit = |from| units::name_in(store, problem.object, from);
        let message = match &problem.kind {
            ProblemKind::Constraint {
                message: Some(_), ..
            } => {
                let (catalog, language) = (sources.catalog, sources.text_language);
                validation::message(catalog, language, &mut lookup, problem, unit)
            }
            _ => messages
                .entry(validation::user_message(&lookup, problem, unit))
                .or_insert_with_key(|message| {
                    sources.catalog.user_text(sources.text_language, message)
                })
                .clone(),
        };
        // The problems of an object follow one another: its label is rendered once.
        let object = match &last_object {
            Some((obj, label)) if *obj == problem.object => label.clone(),
            _ => {
                let label = object_labels.text(store, problem.object);
                last_object = Some((problem.object, label.clone()));
                label
            }
        };
        let location = store.container(problem.object).map(|(container, _)| {
            containers
                .entry(container)
                .or_insert_with(|| object_labels.text(store, container))
                .clone()
        });
        let feature = validation::feature_label(&mut lookup, store, problem);

        assert!(builder.begin_head(names.problem), "`Problem` is concrete");
        builder.set_text(names.severity, literal(problem.severity));
        builder.set_text(names.message, &message);
        builder.set_text(names.object, &object);
        if let Some(feature) = &feature {
            builder.set_text(names.feature, feature);
        }
        if let Some(location) = &location {
            builder.set_text(names.location, location);
        }
        builder.end_object();
    }
    builder
        .finish()
        .expect("every value has the type of its attribute")
        .fragment
}

#[cfg(test)]
pub(crate) mod tests;
