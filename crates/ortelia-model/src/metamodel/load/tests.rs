//! Tests of the module `load`.

use super::*;

/// A model file that imports `imports` and declares, in the package `package`, the classes
/// `classes`, each `(name, super class)`.
fn file(imports: &[&str], package: &str, classes: &[(&str, Option<&str>)]) -> String {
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
        r#"{{ "formatVersion": "0.13", "imports": [ {} ],
                "packages": [ {{ "name": "{package}", "classes": [ {} ] }} ] }}"#,
        imports.join(", "),
        classes.join(", ")
    )
}

/// The names of the classes of `model`, in the order of the compilation.
fn classes(model: &Model) -> Vec<&str> {
    model.classes().iter().map(|class| class.name()).collect()
}

/// The single error of a loading that fails.
fn one(result: Result<Model, Vec<ModelLoadError>>) -> ModelLoadError {
    let mut errors = result.expect_err("an error");
    assert_eq!(errors.len(), 1, "{errors:?}");
    errors.remove(0)
}

/// Walks the imports `imports` of a start of key and name `start`, among the texts
/// `files` named by their imports.
fn graph(start: Option<&str>, imports: &[Option<&str>], files: &[(&str, &str)]) -> ImportGraph {
    let mut read = |_: Option<&str>, import: &str| {
        (files.iter())
            .find(|(name, _)| *name == import)
            .map(|(name, text)| ReadFile {
                key: (*name).to_owned(),
                name: (*name).to_owned(),
                text: (*text).to_owned(),
            })
            .ok_or(ReadError::NotFound)
    };
    ImportGraph::walk(start.map(|name| (name, name)), imports, &mut read)
}

/// The names of the files of `graph`.
fn names(graph: &ImportGraph) -> Vec<&str> {
    graph.files.iter().map(|file| file.name.as_str()).collect()
}

/// Scenarios "Imports de proche en proche" and "Fichier importé deux fois" of the source of
/// the imported models: each file once, the imports of a file before it.
#[test]
fn graph_from_file_to_file() {
    let a = file(&["commun"], "a", &[("A", None)]);
    let b = file(&["commun"], "b", &[("B", None)]);
    let commun = file(&[], "commun", &[("C", None)]);
    let files = [("a", a.as_str()), ("b", &b), ("commun", &commun)];
    let graph = graph(Some("edite"), &[Some("a"), Some("b")], &files);
    assert_eq!(names(&graph), ["commun", "a", "b"]);
    assert_eq!(
        graph.start,
        [ImportOutcome::File(1), ImportOutcome::File(2)]
    );
    assert_eq!(graph.files[1].imports, [ImportOutcome::File(0)]);
    assert_eq!(graph.files[2].imports, [ImportOutcome::File(0)]);
    assert!(graph.errors.is_empty());
}

/// A built-in model by its reserved name, and an import without model.
#[test]
fn graph_with_a_builtin_model_and_an_import_without_model() {
    let graph = graph(None, &[Some("ortelia:metamodel"), None], &[]);
    assert_eq!(names(&graph), ["ortelia:metamodel"]);
    assert!(graph.files[0].builtin);
    assert_eq!(
        graph.start,
        [ImportOutcome::File(0), ImportOutcome::Missing]
    );
}

/// Scenarios "Modèle suivi importé par un de ses imports" and "Cycle par le modèle suivi":
/// the start is never loaded; the import that comes back to it closes a cycle.
#[test]
fn graph_back_to_the_start() {
    let a = file(&["edite"], "a", &[("A", None)]);
    // The start is a file the reader finds: the cycle is found by its key, before reading it.
    let edite = file(&["a"], "edite", &[]);
    let graph = graph(Some("edite"), &[Some("a")], &[("a", &a), ("edite", &edite)]);
    assert_eq!(names(&graph), ["a"]);
    assert_eq!(graph.start, [ImportOutcome::File(0)]);
    assert!(matches!(
        &graph.files[0].imports[..],
        [ImportOutcome::Failed(ModelLoadErrorKind::ImportCycle { files })] if files == &["edite", "a", "edite"]
    ));
}

/// Scenario "Import introuvable", a file of another version and an unknown reserved name:
/// each import gives its error, met again without recording it twice.
#[test]
fn graph_errors_of_the_imports() {
    let old = r#"{ "formatVersion": "0.9", "packages": [] }"#;
    let imports = [
        Some("absent"),
        Some("ancien"),
        Some("ancien"),
        Some("ortelia:inconnu"),
    ];
    let graph = graph(Some("edite"), &imports, &[("ancien", old)]);
    assert!(graph.files.is_empty());
    let absent = ModelLoadErrorKind::ImportNotFound {
        import: "absent".into(),
    };
    let version = ModelLoadErrorKind::Version {
        found: "0.9".into(),
    };
    let unknown = ModelLoadErrorKind::UnknownBuiltin {
        name: "ortelia:inconnu".into(),
    };
    assert_eq!(
        graph.start,
        [
            ImportOutcome::Failed(absent),
            ImportOutcome::Failed(version.clone()),
            ImportOutcome::Failed(version),
            ImportOutcome::Failed(unknown),
        ]
    );
    assert_eq!(graph.errors.len(), 3, "{:?}", graph.errors);
}

/// Scenario "Modèle réparti par un import".
#[test]
fn model_split_by_an_import() {
    let base = r#"{ "formatVersion": "0.13", "packages": [ { "name": "base", "classes": [
            { "name": "Base", "attributes": [ { "name": "code", "type": "String" } ] } ] } ] }"#;
    let app = file(&["base.model.json"], "app", &[("Station", Some("Base"))]);
    let model = Model::load_texts(
        "app.model.json",
        &[("app.model.json", &app), ("base.model.json", base)],
    )
    .expect("model");
    assert_eq!(classes(&model), ["Base", "Station"]);
    let station = model.class(model.class_id("Station").expect("Station"));
    assert!(station.attribute("code").is_some());
}

/// Scenario "Import de proche en proche".
#[test]
fn imports_from_file_to_file() {
    let a = file(&["b"], "a", &[("A", None)]);
    let b = file(&["c"], "b", &[("B", None)]);
    let c = file(&[], "c", &[("C", None)]);
    let model = Model::load_texts("a", &[("a", &a), ("b", &b), ("c", &c)]).expect("model");
    assert_eq!(classes(&model), ["C", "B", "A"]);
}

/// Scenarios "Import en losange", "Métamodèle importé deux fois", and an import repeated
/// in a file: each file is compiled once.
#[test]
fn file_loaded_once() {
    let a = file(&["b", "c", "b"], "a", &[("A", None)]);
    let b = file(&["base"], "b", &[("B", Some("Base"))]);
    let c = file(&["base"], "c", &[("C", Some("Base"))]);
    let base = file(&[], "base", &[("Base", None)]);
    let files = [("a", a.as_str()), ("b", &b), ("c", &c), ("base", &base)];
    let model = Model::load_texts("a", &files).expect("model");
    assert_eq!(classes(&model), ["Base", "B", "C", "A"]);

    let twice = file(
        &["ortelia:metamodel", "ortelia:metamodel"],
        "p",
        &[("Chose", None)],
    );
    let model = Model::load_texts("m", &[("m", &twice)]).expect("model");
    assert!(model.metamodel_class("Model").is_some());
    assert_eq!(
        classes(&model)
            .iter()
            .filter(|name| **name == "Model")
            .count(),
        1
    );
}

/// The same file reached by two keys is loaded once: the reader gives its identity.
#[test]
fn identity_by_the_key() {
    let a = file(
        &["base.model.json", "./base.model.json"],
        "a",
        &[("A", None)],
    );
    let base = file(&[], "base", &[("Base", None)]);
    let mut reads = 0;
    let model = Model::load_from("a", &mut |_, import| {
        reads += 1;
        let text = if import == "a" {
            a.clone()
        } else {
            base.clone()
        };
        Ok(ReadFile {
            key: import.trim_start_matches("./").to_owned(),
            name: import.to_owned(),
            text,
        })
    })
    .expect("model");
    assert_eq!(classes(&model), ["Base", "A"]);
    assert_eq!(reads, 3);
}

/// Scenarios "Fichier importé absent" and "Nom réservé inconnu importé", and a root that
/// designates nothing.
#[test]
fn import_not_found() {
    let app = file(&["absent.model.json"], "app", &[]);
    let error = one(Model::load_texts(
        "app.model.json",
        &[("app.model.json", &app)],
    ));
    assert_eq!(
        error,
        ModelLoadError {
            file: Some("app.model.json".into()),
            kind: ModelLoadErrorKind::ImportNotFound {
                import: "absent.model.json".into()
            }
        }
    );
    let message = error.to_string();
    assert!(
        message.contains("app.model.json") && message.contains("absent.model.json"),
        "{message}"
    );

    let app = file(&["ortelia:inconnu"], "app", &[]);
    let error = one(Model::load_texts(
        "app.model.json",
        &[("app.model.json", &app)],
    ));
    assert_eq!(error.file.as_deref(), Some("app.model.json"));
    assert_eq!(
        error.kind,
        ModelLoadErrorKind::UnknownBuiltin {
            name: "ortelia:inconnu".into()
        }
    );

    let error = one(Model::load_texts("absent.model.json", &[]));
    assert_eq!(error.file, None);
    assert!(error.to_string().contains("absent.model.json"), "{error}");
}

/// A file that the reader cannot read: the message of the system.
#[test]
fn import_unreadable() {
    let app = file(&["secret.model.json"], "app", &[]);
    let error = one(Model::load_from("app", &mut |_, import| {
        if import == "app" {
            Ok(ReadFile {
                key: "app".into(),
                name: "app".into(),
                text: app.clone(),
            })
        } else {
            Err(ReadError::Unreadable {
                kind: std::io::ErrorKind::PermissionDenied,
                message: "Permission denied".into(),
            })
        }
    }));
    assert_eq!(
        error.kind,
        ModelLoadErrorKind::ImportUnreadable {
            import: "secret.model.json".into(),
            kind: std::io::ErrorKind::PermissionDenied,
            message: "Permission denied".into()
        }
    );
}

/// Scenarios "Deux fichiers qui s'importent" and "Fichier qui s'importe lui-même".
#[test]
fn cycle_of_imports() {
    let a = file(&["b.model.json"], "a", &[]);
    let b = file(&["a.model.json"], "b", &[]);
    let error = one(Model::load_texts(
        "a.model.json",
        &[("a.model.json", &a), ("b.model.json", &b)],
    ));
    assert_eq!(error.file.as_deref(), Some("b.model.json"));
    assert_eq!(
        error.kind,
        ModelLoadErrorKind::ImportCycle {
            files: vec![
                "a.model.json".into(),
                "b.model.json".into(),
                "a.model.json".into()
            ]
        }
    );
    assert!(
        error
            .to_string()
            .contains("a.model.json -> b.model.json -> a.model.json"),
        "{error}"
    );

    let a = file(&["a.model.json"], "a", &[]);
    let error = one(Model::load_texts("a.model.json", &[("a.model.json", &a)]));
    assert_eq!(
        error.kind,
        ModelLoadErrorKind::ImportCycle {
            files: vec!["a.model.json".into(), "a.model.json".into()]
        }
    );
}

/// Scenarios "Version d'un fichier importé" and "Deux fichiers importés illisibles": the
/// imports of a file that cannot be read are not followed.
#[test]
fn errors_of_reading_of_imported_files() {
    let app = file(&["base.model.json"], "app", &[]);
    let base = file(&[], "base", &[]).replace("\"0.13\"", "\"0.9\"");
    let error = one(Model::load_texts(
        "app.model.json",
        &[("app.model.json", &app), ("base.model.json", &base)],
    ));
    assert_eq!(error.file.as_deref(), Some("base.model.json"));
    assert_eq!(
        error.kind,
        ModelLoadErrorKind::Version {
            found: "0.9".into()
        }
    );

    let app = file(&["b.model.json", "c.model.json"], "app", &[]);
    let b = "{ \"formatVersion\": \"0.13\", \"imports\": [ { \"model\": \"absent\" } ],\n \"packages\": [ { \"name\": \"b\", \"classes\": [ { \"name\": \"X\"";
    let c = r#"{ "formatVersion": "0.13", "packages": [ { "name": "c", "classes": [
            { "name": "Z", "atributes": [] } ] } ] }"#;
    let files = [
        ("app.model.json", app.as_str()),
        ("b.model.json", b),
        ("c.model.json", c),
    ];
    let errors = Model::load_texts("app.model.json", &files).expect_err("unreadable");
    assert_eq!(errors.len(), 2, "{errors:?}");
    assert_eq!(errors[0].file.as_deref(), Some("b.model.json"));
    assert!(
        matches!(
            errors[0].kind,
            ModelLoadErrorKind::Syntax(JsonError { line: 2, .. })
        ),
        "{errors:?}"
    );
    assert_eq!(errors[1].file.as_deref(), Some("c.model.json"));
    assert!(errors[1].to_string().contains("atributes"), "{}", errors[1]);
}

/// Scenario "Package `ortelia` déclaré par une application", in an imported file.
#[test]
fn reserved_package_in_an_imported_file() {
    let app = file(&["b"], "app", &[]);
    let b = file(&[], "ortelia", &[]);
    let error = one(Model::load_texts("app", &[("app", &app), ("b", &b)]));
    assert_eq!(error.file.as_deref(), Some("b"));
    assert_eq!(
        error.kind,
        ModelLoadErrorKind::Compile(ModelError::ReservedPackage {
            name: "ortelia".into()
        })
    );
}

/// A model file that imports `imports` and declares, in the package `package`, the class
/// `class` with a single reference `r` of type `target`.
fn referring(imports: &[&str], package: &str, class: &str, target: &str) -> String {
    file(imports, package, &[(class, None)]).replace(
        &format!(r#"{{ "name": "{class}" }}"#),
        &format!(
            r#"{{ "name": "{class}", "references": [ {{ "name": "r", "type": "{target}" }} ] }}"#
        ),
    )
}

/// The class targeted by the reference `r` of the class `class`.
fn target_of(model: &Model, class: &str) -> String {
    let class = model.class(model.find_class(class).expect("class"));
    let reference = model.reference(class.reference("r").expect("r"));
    model.full_name(reference.target())
}

/// Scenario "Homonyme d'un modèle non importé".
#[test]
fn homonym_of_a_model_not_imported() {
    let app = file(&["rh.model.json", "annuaire.model.json"], "app", &[]);
    let rh = referring(&[], "rh", "Personne", "Personne");
    let annuaire = file(&[], "annuaire", &[("Personne", None)]);
    let files = [
        ("app.model.json", app.as_str()),
        ("rh.model.json", &rh),
        ("annuaire.model.json", &annuaire),
    ];
    let model = Model::load_texts("app.model.json", &files).expect("model");
    assert_eq!(target_of(&model, "rh.Personne"), "rh.Personne");
}

/// Scenario "Homonymes tous deux importés".
#[test]
fn homonyms_both_imported() {
    let app = referring(
        &["rh.model.json", "annuaire.model.json"],
        "app",
        "Service",
        "Personne",
    );
    let rh = file(&[], "rh", &[("Personne", None)]);
    let annuaire = file(&[], "annuaire", &[("Personne", None)]);
    let files = [
        ("app.model.json", app.as_str()),
        ("rh.model.json", &rh),
        ("annuaire.model.json", &annuaire),
    ];
    let error = one(Model::load_texts("app.model.json", &files));
    assert_eq!(error.file.as_deref(), Some("app.model.json"));
    assert_eq!(
        error.kind,
        ModelLoadErrorKind::Compile(ModelError::AmbiguousName {
            name: "Personne".into(),
            candidates: vec!["annuaire.Personne".into(), "rh.Personne".into()]
        })
    );
}

/// Scenario "Import d'un import non transitif".
#[test]
fn import_of_an_import_is_not_transitive() {
    let a = file(&["b.model.json"], "a", &[("Carre", Some("Forme"))]);
    let b = file(&["c.model.json"], "b", &[]);
    let c = file(&[], "c", &[("Forme", None)]);
    let files = [
        ("a.model.json", a.as_str()),
        ("b.model.json", &b),
        ("c.model.json", &c),
    ];
    let error = one(Model::load_texts("a.model.json", &files));
    assert_eq!(error.file.as_deref(), Some("a.model.json"));
    assert_eq!(
        error.kind,
        ModelLoadErrorKind::Compile(ModelError::NotImported {
            name: "Forme".into(),
            file: "c.model.json".into()
        })
    );
    let message = error.to_string();
    assert!(
        message.contains("Forme") && message.contains("c.model.json"),
        "{message}"
    );
    // The type of an attribute, too.
    let a = r#"{ "formatVersion": "0.13", "imports": [ { "model": "b.model.json" } ],
            "packages": [ { "name": "a", "classes": [ { "name": "A",
                "attributes": [ { "name": "x", "type": "Code" } ] } ] } ] }"#;
    let c = r#"{ "formatVersion": "0.13", "packages": [ { "name": "c",
            "dataTypes": [ { "name": "Code", "baseType": "String" } ] } ] }"#;
    let files = [
        ("a.model.json", a),
        ("b.model.json", &b),
        ("c.model.json", c),
    ];
    let error = one(Model::load_texts("a.model.json", &files));
    assert_eq!(
        error.kind,
        ModelLoadErrorKind::Compile(ModelError::NotImported {
            name: "Code".into(),
            file: "c.model.json".into()
        })
    );
}

/// Scenario "Même classe dans deux modèles indépendants".
#[test]
fn same_class_in_two_independent_models() {
    let app = file(&["a.model.json", "b.model.json"], "app", &[]);
    let a = file(&[], "commun", &[("Point", None)]);
    let b = file(&[], "commun", &[("Point", None)]);
    let files = [
        ("app.model.json", app.as_str()),
        ("a.model.json", &a),
        ("b.model.json", &b),
    ];
    let error = one(Model::load_texts("app.model.json", &files));
    assert_eq!(
        error.kind,
        ModelLoadErrorKind::Compile(ModelError::DuplicateClass {
            name: "commun.Point".into()
        })
    );
}

/// Scenario "Classe d'une condition hors du périmètre": the class of an `InstanceOf` of a
/// constraint is looked up in the scope of the file of the constraint.
#[test]
fn class_of_a_condition_out_of_the_scope() {
    let app = file(&["b.model.json", "c.model.json"], "app", &[]);
    let b = r#"{ "formatVersion": "0.13", "packages": [ { "name": "b", "classes": [
            { "name": "Figure", "constraints": [ { "name": "rond",
                "condition": { "_type_": "InstanceOf", "class": "Cercle" } } ] } ] } ] }"#;
    let c = file(&[], "c", &[("Cercle", None)]);
    let files = [
        ("app.model.json", app.as_str()),
        ("b.model.json", b),
        ("c.model.json", &c),
    ];
    let error = one(Model::load_texts("app.model.json", &files));
    assert_eq!(error.file.as_deref(), Some("b.model.json"));
    let ModelLoadErrorKind::Compile(ModelError::Constraint { error, .. }) = &error.kind else {
        panic!("{error}");
    };
    assert_eq!(
        error.kind,
        crate::condition::ConditionErrorKind::NotImported {
            class: "Cercle".into(),
            file: "c.model.json".into()
        }
    );
    // Imported, the class is found.
    let b = b.replace(
        r#""formatVersion": "0.13","#,
        r#""formatVersion": "0.13", "imports": [ { "model": "c.model.json" } ],"#,
    );
    let files = [
        ("app.model.json", app.as_str()),
        ("b.model.json", &b),
        ("c.model.json", &c),
    ];
    Model::load_texts("app.model.json", &files).expect("model");
}
