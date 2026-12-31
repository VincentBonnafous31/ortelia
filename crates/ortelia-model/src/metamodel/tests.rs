//! Tests of the module `metamodel`.

use super::*;
use crate::json_error::JsonErrorKind;

/// Loads the model of root `root` from `files`, named by their imports.
fn load(root: &str, files: &[(&str, &str)]) -> Result<Model, Vec<ModelLoadError>> {
    Model::load_texts(root, files)
}

/// A model file without package that imports `imports`.
fn importing(imports: &[&str]) -> String {
    let imports: Vec<String> = (imports.iter())
        .map(|import| format!(r#"{{ "model": "{import}" }}"#))
        .collect();
    format!(
        r#"{{ "formatVersion": "0.12", "imports": [ {} ] }}"#,
        imports.join(", ")
    )
}

/// `text`, a model file, with the imports `imports`.
fn with_imports(text: &str, imports: &[&str]) -> String {
    let imports: Vec<String> = (imports.iter())
        .map(|import| format!(r#"{{ "model": "{import}" }}"#))
        .collect();
    text.replacen(
        r#""formatVersion": "0.12","#,
        &format!(
            r#""formatVersion": "0.12", "imports": [ {} ],"#,
            imports.join(", ")
        ),
        1,
    )
}

/// The single error of a loading that fails.
fn one(result: Result<Model, Vec<ModelLoadError>>) -> ModelLoadError {
    let mut errors = result.expect_err("an error");
    assert_eq!(errors.len(), 1, "{errors:?}");
    errors.remove(0)
}

const FIRST: &str = r#"{ "formatVersion": "0.12", "packages": [ { "name": "a", "classes": [
        { "name": "Base", "attributes": [ { "name": "code", "type": "String" } ] } ] } ] }"#;

/// Scenario "Erreur de syntaxe".
#[test]
fn syntax_error_names_the_second_file() {
    let second = "{ \"formatVersion\": \"0.6\", \"packages\": [\n  { \"name\": \"b\", \"classes\": [ { \"name\": \"X\"";
    let root = with_imports(FIRST, &["b.model.json"]);
    let error = one(load(
        "a.model.json",
        &[("a.model.json", &root), ("b.model.json", second)],
    ));
    assert_eq!(error.file.as_deref(), Some("b.model.json"));
    let ModelLoadErrorKind::Syntax(JsonError { line, column, .. }) = &error.kind else {
        panic!("{error}");
    };
    assert_eq!(*line, 2);
    assert!(*column > 0);
    let message = error.to_string();
    assert!(
        message.starts_with("b.model.json: line 2, column "),
        "{message}"
    );
}

/// Scenario "Type inconnu dans le second fichier".
#[test]
fn compile_error_names_the_file_of_the_class() {
    let second = r#"{ "formatVersion": "0.12", "imports": [ { "model": "a.model.json" } ],
            "packages": [ { "name": "b", "classes": [
            { "name": "Station", "superClass": "Base",
              "attributes": [ { "name": "altitude", "type": "Entier" } ] } ] } ] }"#;
    let error = one(load(
        "b.model.json",
        &[("a.model.json", FIRST), ("b.model.json", second)],
    ));
    assert_eq!(error.file.as_deref(), Some("b.model.json"));
    assert_eq!(
        error.kind,
        ModelLoadErrorKind::Compile(ModelError::UnknownType {
            type_name: "Entier".into(),
            class: "Station".into(),
            feature: "altitude".into()
        })
    );
    let message = error.to_string();
    for part in ["b.model.json", "Station", "altitude", "Entier"] {
        assert!(message.contains(part), "{part}: {message}");
    }
}

/// A duplicate is reported in the file of its second declaration, a duplicate literal in the
/// file of its enum, a data type whose base type is not a base type in its own file.
#[test]
fn other_errors_name_their_file() {
    let duplicate = r#"{ "formatVersion": "0.12", "packages": [ { "name": "a", "classes": [
            { "name": "Base" } ] } ] }"#;
    let error = one(load(
        "b",
        &[("a", FIRST), ("b", &with_imports(duplicate, &["a"]))],
    ));
    assert_eq!(error.file.as_deref(), Some("b"));
    let literal = r#"{ "formatVersion": "0.12", "packages": [ { "name": "b", "enums": [
            { "name": "E", "literals": [ { "name": "X" }, { "name": "X" } ] } ] } ] }"#;
    let error = one(load(
        "a",
        &[("a", &with_imports(FIRST, &["b"])), ("b", literal)],
    ));
    assert_eq!(error.file.as_deref(), Some("b"));
    // A data type derived from a data type of another file: the error is in the file of
    // the derived type, even unused.
    let base = r#"{ "formatVersion": "0.12", "packages": [ { "name": "b", "dataTypes": [
            { "name": "X", "baseType": "String" } ] } ] }"#;
    let derived = r#"{ "formatVersion": "0.12", "packages": [ { "name": "d", "dataTypes": [
            { "name": "W", "baseType": "X" } ] } ] }"#;
    let error = one(load(
        "d",
        &[("b", base), ("d", &with_imports(derived, &["b"]))],
    ));
    assert_eq!(error.file.as_deref(), Some("d"));
    assert_eq!(
        error.kind,
        ModelLoadErrorKind::Compile(ModelError::DataTypeBase {
            name: "W".into(),
            base_type: "X".into()
        })
    );
    // An invalid pattern, in the file of its data type, even unused.
    let pattern = r#"{ "formatVersion": "0.12", "packages": [ { "name": "e", "dataTypes": [
            { "name": "Code", "baseType": "String", "pattern": "[A-Z" } ] } ] }"#;
    let error = one(load(
        "a",
        &[("a", &with_imports(FIRST, &["e"])), ("e", pattern)],
    ));
    assert_eq!(error.file.as_deref(), Some("e"));
    assert!(error.to_string().contains("Code"), "{error}");
}

/// Scenario "Version inconnue".
#[test]
fn unknown_version_is_refused() {
    let text = FIRST.replace("\"0.12\"", "\"0.9\"");
    let error = one(load("a.model.json", &[("a.model.json", &text)]));
    assert_eq!(
        error,
        ModelLoadError {
            file: Some("a.model.json".into()),
            kind: ModelLoadErrorKind::Version {
                found: "0.9".into()
            }
        }
    );
    let message = error.to_string();
    for part in ["a.model.json", "0.12", "0.9"] {
        assert!(message.contains(part), "{part}: {message}");
    }
}

/// A real file of format 0.1 (`$schema`, literals as texts) is refused for its version, not
/// for a key or a form that format 0.1 allowed.
#[test]
fn file_of_format_0_1_is_refused_for_its_version() {
    let text = r#"{ "$schema": "../../schemas/model.schema.json", "formatVersion": "0.1",
            "packages": [ { "name": "p", "enums": [
                { "name": "E", "baseType": "String", "literals": ["A", "B"] } ] } ] }"#;
    let error = one(load("a.model.json", &[("a.model.json", text)]));
    assert_eq!(
        error.kind,
        ModelLoadErrorKind::Version {
            found: "0.1".into()
        }
    );
}

/// Scenario "Clé `$schema` refusée".
#[test]
fn schema_key_is_refused() {
    let with_schema = FIRST.replacen('{', r#"{ "$schema": "../../schemas/model.schema.json","#, 1);
    let error = one(load("a", &[("a", &with_schema)]));
    let ModelLoadErrorKind::Syntax(JsonError { kind, .. }) = &error.kind else {
        panic!("{error}");
    };
    assert!(
        matches!(kind, JsonErrorKind::UnknownKey { key, .. } if key == "$schema"),
        "{kind:?}"
    );
}

/// Scenario "Littéral écrit comme un texte": the form of format 0.1 is refused, with the
/// position of the literal.
#[test]
fn literal_written_as_a_text_is_refused() {
    let text = r#"{ "formatVersion": "0.12", "packages": [ { "name": "p", "enums": [
            { "name": "Qualite", "literals": ["BONNE", "DOUTEUSE"] } ] } ] }"#;
    let error = one(load("a", &[("a", text)]));
    let ModelLoadErrorKind::Syntax(JsonError {
        line, column, kind, ..
    }) = &error.kind
    else {
        panic!("{error}");
    };
    assert_eq!((*line, *column > 0), (2, true));
    // serde describes the object expected by the name of its struct.
    assert_eq!(
        *kind,
        JsonErrorKind::WrongType {
            found: r#"string "BONNE""#.into(),
            expected: "struct LiteralDef".into()
        }
    );
}

fn test_file(path: &str) -> String {
    let full = format!("{}/../../test-data/{path}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&full).unwrap_or_else(|e| panic!("{full}: {e}"))
}

/// Scenario "Deux fichiers illisibles": every file imported is read, none compiled.
#[test]
fn two_unreadable_files() {
    let first = "{ \"formatVersion\": \"0.6\", \"packages\": [\n  { \"name\": \"a\", \"classes\": [ { \"name\": \"X\"";
    // The second declares a type unknown: it would fail the compilation.
    let second = r#"{ "formatVersion": "0.12", "packages": [ { "name": "b", "classes": [
            { "name": "Y", "attributes": [ { "name": "y", "type": "Entier" } ] } ] } ] }"#;
    let third = r#"{ "formatVersion": "0.12", "packages": [ { "name": "c", "classes": [
            { "name": "Z", "atributes": [] } ] } ] }"#;
    let root = importing(&["a", "b", "c"]);
    let files = [
        ("r", root.as_str()),
        ("a", first),
        ("b", second),
        ("c", third),
    ];
    let errors = load("r", &files).expect_err("unreadable");
    assert_eq!(errors.len(), 2, "{errors:?}");
    assert_eq!(errors[0].file.as_deref(), Some("a"));
    assert!(
        matches!(
            errors[0].kind,
            ModelLoadErrorKind::Syntax(JsonError { line: 2, .. })
        ),
        "{errors:?}"
    );
    assert_eq!(errors[1].file.as_deref(), Some("c"));
    assert!(errors[1].to_string().contains("atributes"), "{}", errors[1]);
}

/// Scenario "Erreurs de compilation de plusieurs fichiers".
#[test]
fn compile_errors_of_several_files() {
    let file = |package: &str, type_name: &str| {
        format!(
            r#"{{ "formatVersion": "0.12", "packages": [ {{ "name": "{package}", "classes": [
                {{ "name": "{package}X", "attributes": [ {{ "name": "x", "type": "{type_name}" }} ] }} ] }} ] }}"#
        )
    };
    let root = with_imports(&file("b", "Reel"), &["a"]);
    let errors =
        load("b", &[("a", &file("a", "Entier")), ("b", &root)]).expect_err("unknown types");
    // The file imported first.
    let files: Vec<Option<&str>> = errors.iter().map(|e| e.file.as_deref()).collect();
    assert_eq!(files, [Some("a"), Some("b")]);
    assert!(errors[0].to_string().contains("Entier"));
    assert!(errors[1].to_string().contains("Reel"));
}

/// Scenario "Métamodèle intégré compilé": its text is the file built into Ortelia.
#[test]
fn builtin_metamodel_compiles() {
    let builtin = BuiltinModel::by_name("ortelia:metamodel").expect("builtin");
    assert_eq!(builtin, BuiltinModel::Metamodel);
    assert_eq!(
        builtin.text(),
        test_file("../crates/ortelia-model/builtin/metamodel.model.json")
    );
    let model = load("ortelia:metamodel", &[]).expect("metamodel");
    let class = model.class_id("Model").expect("Model");
    assert_eq!(model.metamodel_class("Model"), Some(class));
    assert_eq!(BuiltinModel::by_name("ortelia:inconnu"), None);
}

/// Scenarios "Modèle compilé", "Conditions partagées" and "Aucun nom partagé avec le
/// métamodèle" (`configuration-model`).
#[test]
fn builtin_configuration_model_compiles() {
    assert_eq!(
        BuiltinModel::by_name("ortelia:app"),
        Some(BuiltinModel::App)
    );
    let model = load("ortelia:app", &[]).expect("ortelia:app");
    let id = |name: &str| model.class_id(name).expect(name);
    assert_eq!(
        model.full_name(id("Application")),
        "ortelia.app.Application"
    );
    let condition = model.metamodel_class("Condition").expect("Condition");
    for (class, name) in [
        ("Element", "visible"),
        ("IconRule", "when"),
        ("Decoration", "when"),
        ("TreeChild", "when"),
        ("Selectable", "when"),
    ] {
        let id = model.class(id(class)).reference(name).expect(name);
        let reference = model.reference(id);
        assert_eq!(reference.target(), condition, "{class}.{name}");
        assert!(reference.is_containment(), "{class}.{name}");
    }
    // Its classes are not those of the metamodel.
    assert_eq!(model.metamodel_class("Application"), None);
    let class = |model: &Model| model.builtin_class(BuiltinModel::App, "Application");
    assert_eq!(class(&model), Some(id("Application")));
    // Nor those of a file of the user with the same names.
    let own = r#"{ "formatVersion": "0.12", "packages": [ { "name": "app",
            "classes": [ { "name": "Application" } ] } ] }"#;
    let own = load("m.model.json", &[("m.model.json", own)]).expect("model");
    assert!(own.class_id("Application").is_some());
    assert_eq!(class(&own), None);
    let mut names: Vec<&str> = (model.classes().iter().map(Class::name))
        .chain(model.enums().map(|(_, e)| e.name()))
        .collect();
    let count = names.len();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), count, "a name shared with the metamodel");
}

/// Scenario "Modèle importé par une application"; the metamodel, imported by the two
/// files, is compiled once.
#[test]
fn configuration_model_imported() {
    let text = r#"{ "formatVersion": "0.12",
            "imports": [ { "model": "ortelia:metamodel" }, { "model": "ortelia:app" } ],
            "packages": [ { "name": "essai", "classes": [
                { "name": "Racine", "references": [
                    { "name": "application", "type": "Application" },
                    { "name": "model", "type": "Model" } ] } ] } ] }"#;
    let model = load("a", &[("a", text)]).expect("model");
    let named = |name: &str| model.classes().iter().filter(|c| c.name() == name).count();
    assert_eq!([named("Application"), named("Model")], [1, 1]);
    let racine = model.class(model.class_id("Racine").expect("Racine"));
    let target = |name: &str| {
        let reference = racine.reference(name).expect(name);
        Some(model.reference(reference).target())
    };
    assert_eq!(target("application"), model.class_id("Application"));
    assert_eq!(target("model"), model.metamodel_class("Model"));
}

/// Scenario "Modèle intégré compilé" (problems-view): the model of the document of the
/// problems, which no application cites.
#[test]
fn builtin_problems_model_compiles() {
    let model = builtin::problems_model();
    let root = model.class(model.class_id("Problems").expect("Problems"));
    let problems = model.reference(root.reference("problems").expect("problems"));
    assert!(problems.is_many() && problems.is_containment());
    let problem = model.class_id("Problem").expect("Problem");
    assert_eq!(problems.target(), problem);
    let names: Vec<&str> = model
        .class(problem)
        .attributes()
        .iter()
        .map(Attribute::name)
        .collect();
    assert_eq!(
        names,
        ["severity", "message", "object", "feature", "location"]
    );
    let severity = model.enum_type(model.enum_id("Severity").expect("Severity"));
    assert_eq!(severity.literals(), ["ERROR", "WARNING", "INFO"]);
    // Compiled once, then shared.
    assert!(Arc::ptr_eq(model, builtin::problems_model()));
    // An application cannot cite it.
    assert_eq!(BuiltinModel::by_name("ortelia:problems"), None);
}

/// Scenario "Classes de l'éditeur avec le métamodèle intégré".
#[test]
fn editor_classes_with_the_builtin_metamodel() {
    let editor = test_file("../crates/ortelia-service/builtin/design/editor.model.json");
    let model = load("editor.model.json", &[("editor.model.json", &editor)]).expect("editor");
    let id = |name: &str| model.class_id(name).expect(name);
    let target = |class: &str, reference: &str| {
        let class = model.class(id(class));
        model
            .reference(class.reference(reference).expect(reference))
            .target()
    };
    assert_eq!(
        Some(target("Workspace", "model")),
        model.metamodel_class("Model")
    );
    assert_eq!(
        Some(target("BaseTypes", "types")),
        model.metamodel_class("BaseType")
    );
    // The classes of the editor are not those of the metamodel.
    assert_eq!(model.metamodel_class("Workspace"), None);
}

/// Scenario "Classe homonyme d'un autre fichier".
#[test]
fn homonym_class_of_another_file() {
    let text = r#"{ "formatVersion": "0.12", "packages": [ { "name": "donnees", "classes": [
            { "name": "Model" } ] } ] }"#;
    let model = load("a", &[("a", text)]).expect("model");
    assert!(model.class_id("Model").is_some());
    assert_eq!(model.metamodel_class("Model"), None);
}

/// Scenario "Package `ortelia` déclaré par une application", nested.
#[test]
fn reserved_package() {
    let text = r#"{ "formatVersion": "0.12", "packages": [ { "name": "a", "packages": [
            { "name": "ortelia" } ] } ] }"#;
    let error = one(load("a.model.json", &[("a.model.json", text)]));
    assert_eq!(
        error,
        ModelLoadError {
            file: Some("a.model.json".into()),
            kind: ModelLoadErrorKind::Compile(ModelError::ReservedPackage {
                name: "ortelia".into()
            })
        }
    );
    let message = error.to_string();
    assert!(
        message.contains("a.model.json") && message.contains("ortelia"),
        "{message}"
    );
}

/// Scenario "Copie du métamodèle citée par son chemin": imported by its path.
#[test]
fn copy_of_the_metamodel_cited_by_its_path() {
    let copy = test_file("../crates/ortelia-model/builtin/metamodel.model.json");
    let root = importing(&["copie/metamodel.model.json"]);
    let files = [("a", root.as_str()), ("copie/metamodel.model.json", &copy)];
    let errors = load("a", &files).expect_err("reserved");
    assert_eq!(errors.len(), 1, "{errors:?}");
    let message = errors[0].to_string();
    assert!(
        message.contains("copie/metamodel.model.json") && message.contains("`ortelia`"),
        "{message}"
    );
}
