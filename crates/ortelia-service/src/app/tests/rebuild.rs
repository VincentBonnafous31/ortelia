//! Tests of the application rebuilt with the model edited in the application of design (design
//! D211 of the preview, specification `model-preview`): the directory, whose `app.json` cites
//! only the list of the persons.

use ortelia_model::analysis::{EditedModel, analyze_with};
use ortelia_model::elements::{ElementMap, ModelElements};
use ortelia_model::store::Position;

use super::*;
use crate::app::Rebuilt;

/// A directory whose `app.json` names no attribute, with the persons of `examples/`.
fn plain_directory() -> TempDir {
    let sources = [("personnes", "personnes.json", "/annuaire/personnes")];
    folder(&[
        (
            "app.json",
            &app_json("annuaire.model.json", "Racine", &sources),
        ),
        (
            "annuaire.model.json",
            &example("annuaire/annuaire.model.json"),
        ),
        ("personnes.json", &example("annuaire/personnes.json")),
    ])
}

/// The application, the application of design opened on its model, and the elements of the
/// model that the application follows.
struct Design {
    app: AppContext,
    editor: AppContext,
    elements: ModelElements,
}

impl Design {
    fn open(dir: &TempDir) -> Design {
        let app = open(dir);
        let editor =
            AppContext::open_design(app.model_file().expect("file"), None).expect("design");
        let edited = edited(&editor);
        let elements = ModelElements::by_names(app.model(), (&edited.model, &edited.elements));
        Design {
            app,
            editor,
            elements,
        }
    }

    /// The object of the editor of class `class` named `name`, the first in the order of the
    /// document.
    fn element(&self, class: &str, name: &str) -> ObjectId {
        let store = self.editor.document().store();
        store
            .descendants(self.editor.document().root())
            .into_iter()
            .find(|&obj| class_name(store, obj) == class && text(store, obj, "name") == name)
            .unwrap_or_else(|| panic!("{class} {name}"))
    }

    fn rename(&mut self, class: &str, name: &str, new_name: &str) {
        let obj = self.element(class, name);
        let store = self.editor.document().store();
        let attr = store.model().class(store.class_of(obj)).attribute("name");
        let mut edit = self.editor.document_mut().edit();
        edit.set(obj, attr.expect("name"), Value::Str(new_name))
            .expect("set");
    }

    fn delete(&mut self, class: &str, name: &str) {
        let obj = self.element(class, name);
        self.editor
            .document_mut()
            .edit()
            .delete(obj)
            .expect("delete");
    }

    /// The application `from` rebuilt with the model as it is in the editor.
    fn rebuild_from(&self, from: &AppContext, elements: &ModelElements) -> Rebuilt {
        let edited = edited(&self.editor);
        let map = ElementMap::new((from.model(), elements), (&edited.model, &edited.elements));
        let revision = from.document().revision() + 1;
        from.rebuild(&edited.model, &map, revision)
            .expect("app.json is valid")
    }

    fn rebuild(&self) -> Rebuilt {
        self.rebuild_from(&self.app, &self.elements)
    }
}

/// The model of the application of design, without error.
fn edited(editor: &AppContext) -> EditedModel {
    let analysis = analyze_with(editor.document().store(), editor.import_links());
    analysis.whole().expect("a model without error").clone()
}

/// The person `name` of `context`.
fn person(context: &AppContext, name: &str) -> ObjectId {
    let store = context.document().store();
    let directory = child(store, context.document().root(), "annuaire");
    *(children(store, directory, "personnes").iter())
        .find(|&&p| text(store, p, "nom") == name)
        .unwrap_or_else(|| panic!("no {name}"))
}

fn set_first_name(context: &mut AppContext, name: &str, value: &str) {
    let obj = person(context, name);
    let store = context.document().store();
    let attr = store.model().class(store.class_of(obj)).attribute("prenom");
    let mut edit = context.document_mut().edit();
    edit.set(obj, attr.expect("prenom"), Value::Str(value))
        .expect("set");
}

/// The same model: the same objects, values and state, in another document.
#[test]
fn rebuilt_with_the_same_model() {
    let _lock = lock();
    let dir = plain_directory();
    let design = Design::open(&dir);
    let rebuilt = design.rebuild();
    assert_eq!(persons(&rebuilt.context), persons(&design.app));
    assert_eq!(rebuilt.lost, 0);
    assert!(rebuilt.context.modified_sources().is_empty());
    let dupont = person(&design.app, "Dupont");
    let image = rebuilt.objects.get(dupont).expect("kept");
    assert_eq!(image, person(&rebuilt.context, "Dupont"));
    let source = &rebuilt.context.sources()[0];
    assert_eq!(source.location, design.app.sources()[0].location);
}

/// Scenarios "Données non enregistrées gardées" and "Ajout sans effet sur les données".
#[test]
fn attribute_added() {
    let _lock = lock();
    let dir = plain_directory();
    let mut design = Design::open(&dir);
    let class = design.element("Class", "Personne");
    {
        let model = design.editor.model().clone();
        let (holder, child) = (
            model.class(model.class_id("Class").expect("Class")),
            model.class_id("Attribute").expect("Attribute"),
        );
        let target = design.element("BaseType", "String");
        let reference = holder.reference("attributes").expect("attributes");
        let def = model.class(child);
        let mut edit = design.editor.document_mut().edit();
        let obj = edit
            .create_child(class, reference, Position::End, child)
            .expect("attribute");
        edit.set(
            obj,
            def.attribute("name").expect("name"),
            Value::Str("surnom"),
        )
        .expect("name");
        edit.set_link(obj, def.reference("type").expect("type"), Some(target))
            .expect("type");
    }
    let rebuilt = design.rebuild();
    assert!(rebuilt.context.modified_sources().is_empty());
    let dupont = person(&rebuilt.context, "Dupont");
    let store = rebuilt.context.document().store();
    let added = store
        .model()
        .class(store.class_of(dupont))
        .attribute("surnom");
    assert_eq!(store.get(dupont, added.expect("surnom")), Value::Unset);

    set_first_name(&mut design.app, "Dupont", "Anne");
    let rebuilt = design.rebuild();
    let dupont = person(&rebuilt.context, "Dupont");
    let store = rebuilt.context.document().store();
    assert_eq!(text(store, dupont, "prenom"), "Anne");
    assert_eq!(rebuilt.context.modified_sources(), [0]);
    assert!(!rebuilt.context.is_source_rewritten(0));
}

/// Scenario "Renommage puis retour", from the preview itself: the values follow the attribute,
/// its source is modified, then not any more.
#[test]
fn attribute_renamed_then_back() {
    let _lock = lock();
    let dir = plain_directory();
    let mut design = Design::open(&dir);
    design.rename("Attribute", "prenom", "petit_nom");
    let renamed = design.rebuild();
    assert_eq!(renamed.lost, 0);
    assert_eq!(renamed.context.modified_sources(), [0]);
    assert!(renamed.context.is_source_rewritten(0));
    let dupont = person(&renamed.context, "Dupont");
    let store = renamed.context.document().store();
    assert_eq!(text(store, dupont, "petit_nom"), "Marie");

    let elements = edited(&design.editor).elements;
    design.rename("Attribute", "petit_nom", "prenom");
    let back = design.rebuild_from(&renamed.context, &elements);
    assert!(back.context.modified_sources().is_empty());
    assert_eq!(persons(&back.context), persons(&design.app));
}

/// A renaming saved: the file has the form of the new model, and going back to the former name
/// modifies the source.
#[test]
fn renaming_saved() {
    let _lock = lock();
    let dir = plain_directory();
    let mut design = Design::open(&dir);
    design.rename("Attribute", "prenom", "petit_nom");
    let mut renamed = design.rebuild().context;
    renamed.save(0).expect("saved");
    assert!(renamed.modified_sources().is_empty());
    let written = std::fs::read_to_string(dir.path().join("personnes.json")).expect("read");
    assert!(written.contains("\"petit_nom\": \"Marie\""));

    let elements = edited(&design.editor).elements;
    design.rename("Attribute", "petit_nom", "prenom");
    let back = design.rebuild_from(&renamed, &elements);
    assert_eq!(back.context.modified_sources(), [0]);
}

/// Data modified after a renaming, which is then undone: modified by the user.
#[test]
fn edited_then_back() {
    let _lock = lock();
    let dir = plain_directory();
    let mut design = Design::open(&dir);
    design.rename("Attribute", "taille", "stature");
    let mut renamed = design.rebuild().context;
    set_first_name(&mut renamed, "Dupont", "Anne");
    let elements = edited(&design.editor).elements;
    design.rename("Attribute", "stature", "taille");
    let back = design.rebuild_from(&renamed, &elements).context;
    assert!(back.is_source_edited_since(0, 0));
    assert_eq!(
        text(back.document().store(), person(&back, "Dupont"), "prenom"),
        "Anne"
    );
}

/// An attribute deleted: its values are counted, and found again from the same context.
#[test]
fn attribute_deleted() {
    let _lock = lock();
    let dir = plain_directory();
    let mut design = Design::open(&dir);
    let expected = persons(&design.app);
    design.delete("Attribute", "prenom");
    let without = design.rebuild();
    assert!(without.lost > 0);
    assert_eq!(without.context.modified_sources(), [0]);
    // The context converted is unchanged.
    assert_eq!(persons(&design.app), expected);
    assert!(design.app.modified_sources().is_empty());
}

/// Scenario "Nom cité par `app.json`", in the service: every name that the model no longer has.
#[test]
fn name_cited_by_app_json() {
    let _lock = lock();
    let dir = plain_directory();
    let mut design = Design::open(&dir);
    design.rename("Reference", "personnes", "membres");
    let edited = edited(&design.editor);
    let map = ElementMap::new(
        (design.app.model(), &design.elements),
        (&edited.model, &edited.elements),
    );
    let errors = (design.app.rebuild(&edited.model, &map, 9)).expect_err("`personnes` cited");
    assert!(!errors.is_empty());
    assert!(errors.iter().all(|e| e.to_string().contains("personnes")));
}

/// A source that failed keeps its error, and is never modified.
#[test]
fn source_failed() {
    let _lock = lock();
    let dir = plain_directory();
    std::fs::write(dir.path().join("personnes.json"), "{").expect("write");
    let mut design = Design::open(&dir);
    design.rename("Attribute", "prenom", "petit_nom");
    let rebuilt = design.rebuild().context;
    assert!(matches!(
        rebuilt.sources()[0].status,
        SourceStatus::Failed(_)
    ));
    assert!(rebuilt.modified_sources().is_empty());
}

/// A source in read-only mode is converted, and never modified.
#[test]
fn read_only_source() {
    let _lock = lock();
    let dir = plain_directory();
    let app = dir.path().join("app.json");
    let text_of_app = std::fs::read_to_string(&app).expect("read");
    let read_only = text_of_app.replace("\"format\"", "\"readOnly\": true, \"format\"");
    std::fs::write(&app, read_only).expect("write");
    let mut design = Design::open(&dir);
    design.rename("Attribute", "prenom", "petit_nom");
    let rebuilt = design.rebuild().context;
    assert!(rebuilt.sources()[0].read_only);
    assert!(rebuilt.modified_sources().is_empty());
    let dupont = person(&rebuilt, "Dupont");
    assert_eq!(
        text(rebuilt.document().store(), dupont, "petit_nom"),
        "Marie"
    );
}

/// The object that holds the branch deleted by the user: it does not come back, and the source
/// stays modified.
#[test]
fn holder_deleted() {
    let _lock = lock();
    let dir = plain_directory();
    let mut design = Design::open(&dir);
    let root = design.app.document().root();
    let directory = child(design.app.document().store(), root, "annuaire");
    (design.app.document_mut().edit())
        .delete(directory)
        .expect("delete");
    design.rename("Attribute", "prenom", "petit_nom");
    let rebuilt = design.rebuild().context;
    assert!(!rebuilt.holder_alive(0));
    assert_eq!(rebuilt.modified_sources(), [0]);
    let store = rebuilt.document().store();
    assert!(children(store, rebuilt.document().root(), "annuaire").is_empty());
}

/// The application of design itself, rebuilt: its imported models are loaded again, with their
/// links.
#[test]
fn imported_models_loaded_again() {
    let _lock = lock();
    let dir = plain_directory();
    let editor =
        AppContext::open_design(&dir.path().join("annuaire.model.json"), None).expect("design");
    let none = ModelElements::default();
    let map = ElementMap::new((editor.model(), &none), (editor.model(), &none));
    let rebuilt = editor.rebuild(editor.model(), &map, 100).expect("valid");
    let (before, after) = (
        &editor.model_imports()[0],
        &rebuilt.context.model_imports()[0],
    );
    assert_eq!(before.entries.len(), after.entries.len());
    assert_eq!(before.links.targets.len(), after.links.targets.len());
    assert_eq!(edited(&rebuilt.context).files, edited(&editor).files);
    assert!(rebuilt.context.modified_sources().is_empty());
}
