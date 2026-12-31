//! Tests of `app.json` read as data of the model `ortelia:app` (specification
//! `configuration-model`): that of the directory and that of the application of design, opened
//! in the application of design beside their models.

use std::fs;

use ortelia_config::{AppFile, LabelItem};

use super::*;
use crate::app::SourceLocation;
use crate::test_apps::{copy_design, copy_directory};

/// A configuration to edit, in a temporary folder.
struct Editor {
    dir: TempDir,
    /// The configuration edited.
    edited: PathBuf,
    /// The model edited, beside it.
    model: PathBuf,
}

fn on_the_directory() -> Editor {
    let dir = TempDir::new().expect("temporary folder");
    let edited = copy_directory(dir.path());
    Editor {
        model: edited.with_file_name("annuaire.model.json"),
        edited,
        dir,
    }
}

fn on_the_design() -> Editor {
    let dir = TempDir::new().expect("temporary folder");
    let edited = copy_design(dir.path());
    Editor {
        model: edited.with_file_name("editor.model.json"),
        edited,
        dir,
    }
}

impl Editor {
    /// Opens the application of design on them, and checks that its sources were read without error and that its own
    /// configuration gave no warning.
    fn open(&self) -> AppContext {
        let context = AppContext::open_design(&self.model, Some(&self.edited))
            .unwrap_or_else(|e| panic!("{e}"));
        assert!(context.warnings().is_empty(), "{:?}", context.warnings());
        for source in context.sources() {
            if let SourceStatus::Failed(error) = &source.status {
                panic!("{error}");
            }
        }
        context
    }

    /// [`Self::open`], and checks that the validation finds no problem.
    fn open_cleanly(&self) -> AppContext {
        let context = self.open();
        let problems = validate(context.document().store());
        assert!(problems.is_empty(), "{problems:#?}");
        context
    }

    /// The text of the configuration edited, once replaced by what `change` makes of it.
    fn rewrite(&self, change: impl Fn(&str) -> String) {
        let text = fs::read_to_string(&self.edited).expect("read");
        let changed = change(&text);
        assert_ne!(changed, text, "nothing changed");
        fs::write(&self.edited, changed).expect("write");
    }
}

/// The place of the source `modele` of the application of design, which it does not declare;
/// ignored by the directory, which has no such source.
fn model_location(editor: &Editor) -> SourceLocation {
    SourceLocation {
        source: "modele".to_owned(),
        file: editor.model.clone(),
    }
}

/// The index of the source `id`.
fn source(context: &AppContext, id: &str) -> usize {
    let mut sources = context.app().sources.iter();
    sources.position(|s| s.id == id).expect(id)
}

/// The text that the source `application` writes.
fn written(context: &AppContext, dir: &TempDir) -> String {
    let path = dir.path().join("written.json");
    context
        .write_source(source(context, "application"), &path)
        .expect("write");
    fs::read_to_string(&path).expect("read")
}

/// The object `Application`.
fn application(context: &AppContext) -> ObjectId {
    let store = context.document().store();
    child(store, context.document().root(), "application")
}

/// The object of the list `reference` of `parent` whose attribute `attr` has the value `value`.
fn named(store: &Store, parent: ObjectId, reference: &str, attr: &str, value: &str) -> ObjectId {
    let model = store.model();
    (children(store, parent, reference).iter().copied())
        .find(|&obj| {
            let class = model.class(store.class_of(obj));
            (class.attribute(attr)).is_some_and(|id| store.get(obj, id) == Value::Str(value))
        })
        .unwrap_or_else(|| panic!("{reference} {value}"))
}

/// The object that the reference `reference` of `obj` designates.
fn target(store: &Store, obj: ObjectId, reference: &str) -> ObjectId {
    match link(store, obj, reference) {
        Some(LinkRef::Object(target)) => target,
        other => panic!("{reference}: {other:?}"),
    }
}

/// The presentation of the class `class` in `app`.
fn presentation(store: &Store, app: ObjectId, class: &str) -> ObjectId {
    (children(store, child(store, app, "presentations"), "items")
        .iter()
        .copied())
    .find(|&p| text(store, target(store, p, "class"), "name") == class)
    .unwrap_or_else(|| panic!("presentation of {class}"))
}

/// The view `id` of the directory, in its split `general` then `principal`.
fn widget(store: &Store, app: ObjectId, id: &str) -> ObjectId {
    let general = child(store, child(store, app, "window"), "content");
    let principal = named(store, general, "children", "id", "principal");
    let view = match id {
        "arbre" => named(store, general, "children", "id", id),
        _ => named(store, principal, "children", "id", id),
    };
    child(store, view, "widget")
}

/// Scenarios "Annuaire en données", "Références de l'annuaire", "Liste de canaux reçus", "Même
/// nom pour deux genres", "Classe d'une présentation" and "Éléments des libellés".
#[test]
fn directory_as_data() {
    let _lock = lock();
    let editor = on_the_directory();
    let context = editor.open_cleanly();
    let store = context.document().store();
    let app = application(&context);
    assert_eq!(class_name(store, app), "Application");
    assert_eq!(text(store, app, "name"), "Annuaire des personnes");
    let all_labels = child(store, app, "labels");
    assert_eq!(children(store, all_labels, "languages").len(), 2);
    let presentations = child(store, app, "presentations");
    assert_eq!(children(store, presentations, "items").len(), 3);
    let window = child(store, app, "window");
    assert_eq!(class_name(store, child(store, window, "content")), "Split");

    // The names of the configuration. A channel and an icon have the same name, `personne`.
    let title = named(store, all_labels, "items", "key", "annuaire-titre");
    assert_eq!(target(store, window, "title"), title);
    let channel = named(store, app, "channels", "id", "personne");
    let table = widget(store, app, "personnes");
    assert_eq!(target(store, table, "send"), channel);
    let person = presentation(store, app, "Personne");
    let icons = child(store, app, "icons");
    let icon = named(store, icons, "items", "id", "personne");
    assert_eq!(target(store, child(store, person, "icon"), "default"), icon);
    let form = widget(store, app, "proprietes");
    let reference = |obj: ObjectId, name: &str| {
        let class = store.model().class(store.class_of(obj));
        class.reference(name).expect(name)
    };
    let received = store.links(form, reference(form, "receive"));
    assert_eq!(received, [LinkRef::Object(channel)]);
    let languages = children(store, all_labels, "languages");
    for &label in children(store, all_labels, "items") {
        let texts = children(store, label, "texts");
        let found: Vec<ObjectId> = texts.iter().map(|&t| target(store, t, "lang")).collect();
        assert_eq!(found, languages);
    }

    // The elements of the model.
    let root = target(store, child(store, app, "model"), "root");
    assert_eq!(class_name(store, root), "Class");
    assert_eq!(text(store, root, "name"), "Racine");
    let actions = child(store, app, "actions");
    let add = named(store, actions, "items", "id", "ajouter-personne");
    let owner = target(store, add, "owner");
    assert_eq!(text(store, owner, "name"), "Annuaire");
    let delete = named(store, actions, "items", "id", "supprimer-personne");
    let class = target(store, delete, "class");
    assert_eq!(text(store, class, "name"), "Personne");
    let designated = |element: &str| {
        (children(store, all_labels, "items").iter().copied())
            .filter(|&label| class_name(store, label) == "ElementLabel")
            .find(|&label| store.link_names(label, reference(label, "element")) == [element])
            .map(|label| class_name(store, target(store, label, "element")))
    };
    assert_eq!(designated("Personne"), Some("Class"));
    assert_eq!(designated("Personne.nom"), Some("Attribute"));
    assert_eq!(designated("SituationFamiliale.MARIE"), Some("EnumLiteral"));
}

/// Scenario "Libellé d'un attribut": the name written keeps that of the class.
#[test]
fn label_of_an_attribute_written() {
    let _lock = lock();
    let editor = on_the_directory();
    let text = written(&editor.open_cleanly(), &editor.dir);
    for element in ["Personne.nom", "Personne"] {
        let key = format!(r#""element": "{element}""#);
        assert_eq!(text.matches(&key).count(), 1, "{element}");
    }
}

/// Scenario "Application de design en données".
#[test]
fn design_application_as_data() {
    let _lock = lock();
    let context = on_the_design().open_cleanly();
    let store = context.document().store();
    let app = application(&context);
    assert_eq!(children(store, app, "presentationSets").len(), 8);
    assert_eq!(children(store, app, "choosers").len(), 19);
}

/// Scenario "Canal inconnu": the name is kept, and reported by the validation.
#[test]
fn unknown_channel() {
    let _lock = lock();
    let editor = on_the_directory();
    editor.rewrite(|text| {
        let table = text.find(r#""_type_": "Table""#).expect("table");
        let (before, after) = text.split_at(table);
        before.to_owned() + &after.replacen(r#""send": "personne""#, r#""send": "client""#, 1)
    });
    let context = editor.open();
    let store = context.document().store();
    let table = widget(store, application(&context), "personnes");
    assert_eq!(
        link(store, table, "send"),
        Some(LinkRef::Unresolved("client"))
    );
    let problems = validate(store);
    assert_eq!(problems.len(), 1, "{problems:#?}");
    assert_eq!(problems[0].object, table);
    assert!(
        matches!(&problems[0].kind, ProblemKind::Unresolved { identifier, .. }
        if identifier == "client")
    );
    assert!(written(&context, &editor.dir).contains(r#""send": "client""#));
}

/// The declarations of a configuration.
fn declarations(text: &str) -> AppFile {
    AppFile::parse(text).unwrap_or_else(|e| panic!("{e}"))
}

/// Scenarios "Aller-retour des deux configurations", "Écriture stable" and "Application réécrite
/// ouverte" (its texts are compared by `ortelia-presentation`).
#[test]
fn round_trip_of_the_two_configurations() {
    let _lock = lock();
    for editor in [on_the_directory(), on_the_design()] {
        let original = fs::read_to_string(&editor.edited).expect("read");
        let first = written(&editor.open_cleanly(), &editor.dir);
        // The same declarations, names included: the objects, their classes, their values and
        // their targets, in the same order.
        assert_eq!(declarations(&first), declarations(&original));

        fs::write(&editor.edited, &first).expect("write");
        let second = written(&editor.open_cleanly(), &editor.dir);
        assert_eq!(second, first);

        // The application opened from the file rewritten.
        let context = AppContext::open_with(&editor.edited, &[model_location(&editor)])
            .unwrap_or_else(|e| panic!("{e}"));
        assert!(context.warnings().is_empty(), "{:?}", context.warnings());
    }
}

/// Scenarios "Arbre sans enfant" and "Clé absente gardée absente".
#[test]
fn empty_section_and_absent_key_kept() {
    let _lock = lock();
    let editor = on_the_directory();
    editor.rewrite(|text| {
        let person = text.find(
            r#""class": "Personne",
      "label""#,
        );
        let (before, after) = text.split_at(person.expect("presentation of Personne"));
        before.to_owned()
            + &after.replacen(
                r#""class": "Personne","#,
                r#""class": "Personne", "tree": { "children": [] },"#,
                1,
            )
    });
    let text = written(&editor.open_cleanly(), &editor.dir);
    let file = declarations(&text);
    let person = file
        .presentations
        .items
        .iter()
        .find(|p| p.class == "Personne");
    let tree = person.expect("Personne").tree.as_ref().expect("a tree");
    assert!(tree.children.is_empty());
    let packed: String = text.split_whitespace().collect();
    assert!(packed.contains(r#""tree":{}"#), "{text}");
    // The sort by `nom` then by `prenom`, declared without `order`.
    assert!(
        packed.contains(r#""sort":[{"path":"nom"},{"path":"prenom"}]"#),
        "{text}"
    );
}

/// Scenario "Classe renommée": both sources are modified, and the configuration written names
/// the class by its new name, alone and before its attributes. Scenario "Colonne et attribut
/// renommé": the paths are texts, which a renaming does not change.
#[test]
fn renamed_class_and_attribute() {
    let _lock = lock();
    let editor = on_the_directory();
    let mut context = editor.open_cleanly();
    let store = context.document().store();
    let model = child(store, context.document().root(), "model");
    let package = child(store, model, "packages");
    let person = named(store, package, "classes", "name", "Personne");
    let nom = named(store, person, "attributes", "name", "nom");
    let name = |store: &Store, obj: ObjectId| {
        let class = store.model().class(store.class_of(obj));
        class.attribute("name").expect("name")
    };
    let (class_name, attribute_name) = (name(store, person), name(store, nom));
    {
        let mut edit = context.document_mut().edit();
        edit.set(person, class_name, Value::Str("Individu"))
            .expect("name");
        edit.set(nom, attribute_name, Value::Str("patronyme"))
            .expect("name");
    }
    let indexes = [source(&context, "modele"), source(&context, "application")];
    assert_eq!(context.modified_sources(), indexes);
    for index in indexes {
        context.save(index).expect("save");
    }
    let file = declarations(&fs::read_to_string(&editor.edited).expect("read"));
    let person = file
        .presentations
        .items
        .iter()
        .find(|p| p.class == "Individu");
    let elements: Vec<&str> = file.labels.items.iter().map(LabelItem::name).collect();
    for element in ["Individu", "Individu.patronyme", "Individu.prenom"] {
        assert!(elements.contains(&element), "{element}: {elements:?}");
    }
    assert!(elements.iter().all(|e| !e.starts_with("Personne")));
    let table = person.expect("Individu").table.as_ref().expect("table");
    assert_eq!(table.columns[0].path.as_deref(), Some("nom"));
}

/// Scenario "Fichier de configuration disparu" (`configuration-editor`): the error names it.
#[test]
fn configuration_file_gone() {
    let _lock = lock();
    let editor = on_the_directory();
    fs::remove_file(&editor.edited).expect("remove");
    let error = AppContext::open_design(&editor.model, Some(&editor.edited)).expect_err("gone");
    let OpenError::Io { file, .. } = &error else {
        panic!("{error}")
    };
    assert_eq!(file, &editor.edited);
}

/// Scenarios "Éditeur sans configuration" (`configuration-editor`) and "Modèle seul"
/// (`model-editor`).
#[test]
fn model_without_configuration() {
    let _lock = lock();
    let editor = on_the_directory();
    let context = AppContext::open_design(&editor.model, None).unwrap_or_else(|e| panic!("{e}"));
    let index = source(&context, "application");
    assert_eq!(context.sources()[index].location, None);
    let store = context.document().store();
    let root = context.document().root();
    let reference = store
        .model()
        .class(store.class_of(root))
        .reference("application");
    assert!(
        store
            .children(root, reference.expect("application"))
            .is_empty()
    );
    assert!(validate(store).is_empty());
    for (other, state) in context.sources().iter().enumerate() {
        assert!(matches!(state.status, SourceStatus::Loaded { .. }));
        assert_eq!(state.location.is_some(), other != index, "{}", state.id);
    }
}
