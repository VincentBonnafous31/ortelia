//! The models of an application reached by the imports of its root model file (specification
//! `model-imports`, and `app-config` for `model.file`).

use super::*;

/// An `app.json` whose root model file is `model` and whose root is `root`, with an empty
/// window.
fn app_with_root(model: &str, root: &str) -> String {
    format!(
        r#"{{ "formatVersion": "0.64", "id": "test", "name": "Test", "presentations": {{}}, "icons": {{}}, "styles": {{}}, "actions": {{}}, "labels": {{ "languages": [{{ "code": "fr" }}] }},
             "model": {{ "file": "{model}", "root": "{root}" }},
             "sources": [],
             "window": {{ "content": {{ "_type_": "View", "id": "v",
                 "widget": {{ "_type_": "Empty" }} }} }} }}"#
    )
}

/// A model file that imports `imports` and declares, in the package `package`, the classes
/// `classes`, each `(name, super class)`.
fn model_file(imports: &[&str], package: &str, classes: &[(&str, Option<&str>)]) -> String {
    let imports: Vec<String> = (imports.iter())
        .map(|import| format!(r#"{{ "model": "{import}" }}"#))
        .collect();
    let classes: Vec<String> = (classes.iter())
        .map(|(name, super_class)| match super_class {
            Some(parent) => format!(r#"{{ "name": "{name}", "superClass": "{parent}" }}"#),
            None => format!(r#"{{ "name": "{name}" }}"#),
        })
        .collect();
    format!(
        r#"{{ "formatVersion": "0.10", "imports": [ {} ],
            "packages": [ {{ "name": "{package}", "classes": [ {} ] }} ] }}"#,
        imports.join(", "),
        classes.join(", ")
    )
}

/// The application of `app.json` in `dir`, opened.
fn open(dir: &Path) -> AppContext {
    AppContext::open(&dir.join("app.json")).unwrap_or_else(|error| panic!("{error}"))
}

/// Writes `files`, `(path, content)`, under `dir`, creating their folders.
fn write(dir: &Path, files: &[(&str, &str)]) {
    for (path, content) in files {
        let path = dir.join(path);
        std::fs::create_dir_all(path.parent().expect("folder")).expect("folders");
        std::fs::write(path, content).expect("write");
    }
}

/// Scenario "Import dans un autre dossier": an import is relative to the folder of the file
/// that imports it, the root to the folder of `app.json`.
#[test]
fn import_in_another_folder() {
    let _lock = lock();
    let dir = TempDir::new().expect("temporary folder");
    write(
        dir.path(),
        &[
            ("app/app.json", &app_with_root("app.model.json", "Station")),
            (
                "app/app.model.json",
                &model_file(
                    &["../commun/base.model.json"],
                    "app",
                    &[("Station", Some("Base"))],
                ),
            ),
            (
                "commun/base.model.json",
                &model_file(&[], "commun", &[("Base", None)]),
            ),
        ],
    );
    let context = open(&dir.path().join("app"));
    let model = context.document().store().model();
    let station = model.class(model.class_id("Station").expect("Station"));
    assert_eq!(station.super_class(), model.class_id("Base"));
}

/// Scenario "Même fichier par deux chemins": one file, loaded once.
#[test]
fn same_file_by_two_paths() {
    let _lock = lock();
    let dir = TempDir::new().expect("temporary folder");
    write(
        dir.path(),
        &[
            ("app.json", &app_with_root("a.model.json", "A")),
            (
                "a.model.json",
                &model_file(
                    &["base.model.json", "b.model.json"],
                    "a",
                    &[("A", Some("Base"))],
                ),
            ),
            (
                "b.model.json",
                &model_file(&["./base.model.json"], "b", &[("B", Some("Base"))]),
            ),
            (
                "base.model.json",
                &model_file(&[], "base", &[("Base", None)]),
            ),
        ],
    );
    let context = open(dir.path());
    let model = context.document().store().model();
    let names: Vec<&str> = model.classes().iter().map(|class| class.name()).collect();
    assert_eq!(names, ["Base", "B", "A"]);
}

/// Scenario "Métamodèle comme modèle racine".
#[test]
fn metamodel_as_the_root_model() {
    let _lock = lock();
    let dir = folder(&[("app.json", &app_with_root("ortelia:metamodel", "Model"))]);
    let context = open(dir.path());
    let model = context.document().store().model();
    assert!(model.metamodel_class("Model").is_some());
    assert_eq!(model.class_id("Workspace"), None);
}

/// Scenario "Métamodèle cité deux fois" (`app-config`): the root and the file it imports both
/// import the metamodel, compiled once.
#[test]
fn metamodel_cited_twice() {
    let _lock = lock();
    let dir = folder(&[
        ("app.json", &app_with_root("a.model.json", "A")),
        (
            "a.model.json",
            &model_file(&["ortelia:metamodel", "b.model.json"], "a", &[("A", None)]),
        ),
        (
            "b.model.json",
            &model_file(&["ortelia:metamodel"], "b", &[("B", None)]),
        ),
    ]);
    let context = open(dir.path());
    let model = context.document().store().model();
    let models = (model.classes().iter())
        .filter(|class| class.name() == "Model")
        .count();
    assert_eq!(models, 1);
}

/// Scenario "Classe d'un modèle importé indirectement" (`qualified-names`): the names of
/// `app.json` see every model loaded, here the root class.
#[test]
fn class_of_a_model_imported_indirectly() {
    let _lock = lock();
    let dir = folder(&[
        ("app.json", &app_with_root("app.model.json", "Forme")),
        (
            "app.model.json",
            &model_file(&["a.model.json"], "app", &[("Racine", None)]),
        ),
        ("a.model.json", &model_file(&["b.model.json"], "a", &[])),
        ("b.model.json", &model_file(&[], "b", &[("Forme", None)])),
    ]);
    let context = open(dir.path());
    let model = context.document().store().model();
    assert_eq!(context.app().root, model.class_id("Forme"));
}

/// An import that designates no file: the error names the file that imports and the import.
#[test]
fn import_not_found_at_opening() {
    let _lock = lock();
    let dir = folder(&[
        ("app.json", &app_with_root("a.model.json", "A")),
        (
            "a.model.json",
            &model_file(&["absent.model.json"], "a", &[("A", None)]),
        ),
    ]);
    let error = open_error(&dir);
    let OpenError::Model(errors) = &error else {
        panic!("{error}");
    };
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(
        errors[0]
            .file
            .as_deref()
            .is_some_and(|file| file.ends_with("a.model.json"))
    );
    assert_eq!(
        errors[0].kind,
        ModelLoadErrorKind::ImportNotFound {
            import: "absent.model.json".into()
        }
    );
}
