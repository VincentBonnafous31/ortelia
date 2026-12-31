//! The sources of the imported models (specification `imported-models`): the set of files
//! loaded, the correspondence of the imports, the computation again, the read-only mode and the
//! log.

use ortelia_model::metamodel::ModelError;
use ortelia_model::store::Position;

use super::*;

/// A workspace that holds an edited model and the models it imports; it imports the metamodel
/// built into Ortelia.
const WORKSPACE: &str = r#"{
  "formatVersion": "0.13",
  "imports": [ { "model": "ortelia:metamodel" } ],
  "packages": [ { "name": "ws", "classes": [
    { "name": "Workspace", "references": [
      { "name": "model", "type": "Model", "lowerBound": 1 },
      { "name": "imported", "type": "ImportedModels", "lowerBound": 1 } ] },
    { "name": "ImportedModels", "references": [
      { "name": "models", "type": "Model", "upperBound": -1 } ] }
  ] } ]
}"#;

const APP: &str = r#"{
  "formatVersion": "0.71", "id": "ws", "name": "WS", "presentations": {}, "icons": {}, "styles": {}, "actions": {}, "labels": { "languages": [{ "code": "fr" }] },
  "model": { "file": "ws.model.json", "root": "Workspace" },
  "sources": [
    { "_type_": "File", "id": "modele", "format": "json", "file": "edite.model.json",
      "target": "/model" },
    { "_type_": "ModelImports", "id": "modeles-importes", "of": "modele",
      "target": "/imported/models" }
  ],
  "window": { "content": { "_type_": "View", "id": "v", "widget": { "_type_": "Empty" } } }
}"#;

/// A model file that imports `imports` and declares, in the package `package`, the class
/// `class`.
pub(super) fn model(imports: &[&str], package: &str, class: &str) -> String {
    model_with(imports, package, class, "")
}

/// A model file that imports `imports` and declares, in the package `package`, the class
/// `class` with the raw JSON `features` (`""`, or `, "references": […]`).
fn model_with(imports: &[&str], package: &str, class: &str, features: &str) -> String {
    let imports: Vec<String> = (imports.iter())
        .map(|import| format!(r#"{{ "model": "{import}" }}"#))
        .collect();
    format!(
        r#"{{ "formatVersion": "0.13", "imports": [ {} ],
            "packages": [ {{ "name": "{package}",
                "classes": [ {{ "name": "{class}" {features} }} ] }} ] }}"#,
        imports.join(", ")
    )
}

/// The workspace whose edited model imports `imports`, with the other model files `files`.
pub(super) fn workspace(imports: &[&str], files: &[(&str, &str)]) -> TempDir {
    workspace_of(&model(imports, "edite", "Edite"), files)
}

/// The names of the files of the models loaded, in the order of the branch.
fn names(context: &AppContext) -> Vec<&str> {
    (context.model_imports()[0].entries.iter())
        .map(|entry| {
            context
                .imported_entry_name(entry.model)
                .expect("a name for each model loaded")
        })
        .collect()
}

/// The objects of the branch of the imported models.
fn branch(context: &AppContext) -> Vec<ObjectId> {
    let store = context.document().store();
    let imported = child(store, store.root().expect("root"), "imported");
    children(store, imported, "models").to_vec()
}

/// The edited model.
fn edited(context: &AppContext) -> ObjectId {
    let store = context.document().store();
    child(store, store.root().expect("root"), "model")
}

/// The objects `Import` of the model `model`.
fn imports_of(context: &AppContext, model: ObjectId) -> Vec<ObjectId> {
    children(context.document().store(), model, "imports").to_vec()
}

/// Where the import `import` leads.
fn link(context: &AppContext, import: ObjectId) -> Option<&Result<ObjectId, ModelLoadErrorKind>> {
    context.model_imports()[0].links.targets.get(&import)
}

/// Scenario "Métamodèle importé": the metamodel is loaded from its reserved name, and the
/// import of the edited model leads to it.
#[test]
fn metamodel_imported() {
    let _lock = lock();
    let dir = workspace(&["ortelia:metamodel"], &[]);
    let context = open(&dir);
    assert_eq!(names(&context), ["ortelia:metamodel"]);
    let models = branch(&context);
    assert_eq!(models.len(), 1);
    let state = &context.model_imports()[0];
    assert_eq!(state.entries[0].model, models[0]);
    assert!(state.links.builtin.contains_key(&models[0]));
    let import = imports_of(&context, edited(&context))[0];
    assert_eq!(link(&context, import), Some(&Ok(models[0])));
    // The imported metamodel holds its packages: `ortelia`, with the class `Model`.
    let store = context.document().store();
    let package = children(store, models[0], "packages")[0];
    assert_eq!(text(store, package, "name"), "ortelia");
    assert_eq!(
        context.imported_entry_name(models[0]),
        Some("ortelia:metamodel")
    );
    assert_eq!(context.imported_entry_name(edited(&context)), None);
    // Its paths start from no folder, unlike those of the edited model.
    assert_eq!(context.folder_of(package), None);
    assert_eq!(context.folder_of(edited(&context)), Some(dir.path()));
}

/// Scenarios "Imports de proche en proche" and "Fichier importé deux fois".
#[test]
fn imports_from_file_to_file() {
    let _lock = lock();
    let rh = model(&["commun.model.json"], "rh", "Personne");
    let commun = model(&[], "commun", "Adresse");
    let dir = workspace(
        &["rh.model.json"],
        &[("rh.model.json", &rh), ("commun.model.json", &commun)],
    );
    let context = open(&dir);
    // The files imported before those that import them, as the compilation takes them; each
    // named as its import writes it, not by its path.
    assert_eq!(names(&context), ["commun.model.json", "rh.model.json"]);
    // The import of `rh` leads to the model of `commun`.
    let models = branch(&context);
    let import = imports_of(&context, models[1])[0];
    assert_eq!(link(&context, import), Some(&Ok(models[0])));

    let a = model(&["commun.model.json"], "a", "A");
    let b = model(&["commun.model.json"], "b", "B");
    let dir = workspace(
        &["a.model.json", "b.model.json"],
        &[
            ("a.model.json", &a),
            ("b.model.json", &b),
            ("commun.model.json", &commun),
        ],
    );
    let context = open(&dir);
    assert_eq!(branch(&context).len(), 3);
}

/// Scenarios "Modèle suivi importé par un de ses imports" and "Cycle par le modèle suivi".
#[test]
fn model_followed_imported_by_its_import() {
    let _lock = lock();
    let a = model(&["edite.model.json"], "a", "A");
    let dir = workspace(&["a.model.json"], &[("a.model.json", &a)]);
    let context = open(&dir);
    let models = branch(&context);
    assert_eq!(models.len(), 1);
    let import = imports_of(&context, models[0])[0];
    assert!(
        matches!(
            link(&context, import),
            Some(Err(ModelLoadErrorKind::ImportCycle { .. }))
        ),
        "{:?}",
        link(&context, import)
    );
}

/// Scenarios "Modèle sans import" and "Import introuvable".
#[test]
fn no_import_and_import_not_found() {
    let _lock = lock();
    let context = open(&workspace(&[], &[]));
    assert!(branch(&context).is_empty());

    let context = open(&workspace(&["absent.model.json"], &[]));
    assert!(branch(&context).is_empty());
    let import = imports_of(&context, edited(&context))[0];
    assert!(
        matches!(
            link(&context, import),
            Some(Err(ModelLoadErrorKind::ImportNotFound { .. }))
        ),
        "{:?}",
        link(&context, import)
    );
}

/// Scenarios "Import ajouté dans l'éditeur", "Import retiré" and "Autre transaction": the set
/// is computed again only when an import changes.
#[test]
fn import_added_then_removed() {
    let _lock = lock();
    let dir = workspace(&[], &[]);
    let mut context = open(&dir);
    let edited = edited(&context);
    let model = context.model.clone();
    let class = model.class(context.document().store().class_of(edited));
    let imports = class.reference("imports").expect("imports");
    let import_class = model.reference(imports).target();
    let attr = model.class(import_class).attribute("model").expect("model");

    // Another transaction: nothing is computed again.
    let package = children(context.document().store(), edited, "packages")[0];
    let name = (model.class(context.document().store().class_of(package)))
        .attribute("name")
        .expect("name");
    context
        .document_mut()
        .edit()
        .set(package, name, Value::Str("autre"))
        .expect("set");
    assert!(!context.refresh_model_imports());

    let import = {
        let mut edit = context.document_mut().edit();
        let import = edit
            .create_child(edited, imports, Position::End, import_class)
            .expect("import");
        edit.set(import, attr, Value::Str("ortelia:metamodel"))
            .expect("set");
        import
    };
    assert!(context.refresh_model_imports());
    assert_eq!(names(&context), ["ortelia:metamodel"]);
    let metamodel = branch(&context)[0];
    // Computed already: the same object.
    assert!(!context.refresh_model_imports());
    assert_eq!(branch(&context), [metamodel]);

    context
        .document_mut()
        .edit()
        .delete(import)
        .expect("delete");
    assert!(context.refresh_model_imports());
    assert!(branch(&context).is_empty());
    assert!(!context.document().store().is_alive(metamodel));
}

/// Scenario "Modèle neuf": without a location, a relative import does not load.
#[test]
fn new_model_loads_only_the_reserved_names() {
    let _lock = lock();
    let rh = model(&[], "rh", "Personne");
    let dir = workspace(&["rh.model.json"], &[("rh.model.json", &rh)]);
    let mut context = open(&dir);
    assert_eq!(branch(&context).len(), 1);
    context.reset_source(0);
    assert!(branch(&context).is_empty());

    let edited = edited(&context);
    let model = context.model.clone();
    let imports = (model.class(context.document().store().class_of(edited)))
        .reference("imports")
        .expect("imports");
    let import_class = model.reference(imports).target();
    let attr = model.class(import_class).attribute("model").expect("model");
    {
        let mut edit = context.document_mut().edit();
        for text in ["rh.model.json", "ortelia:metamodel"] {
            let import = edit
                .create_child(edited, imports, Position::End, import_class)
                .expect("import");
            edit.set(import, attr, Value::Str(text)).expect("set");
        }
    }
    assert!(context.refresh_model_imports());
    assert_eq!(names(&context), ["ortelia:metamodel"]);
}

/// Scenarios "Enregistrer avec des modèles importés" and "Champ d'un modèle importé": the
/// imported models are read-only, never modified nor written.
#[test]
fn imported_models_are_read_only() {
    let _lock = lock();
    let rh = model(&[], "rh", "Personne");
    let dir = workspace(&["rh.model.json"], &[("rh.model.json", &rh)]);
    let mut context = open(&dir);
    let imported = branch(&context)[0];
    let package = children(context.document().store(), imported, "packages")[0];
    assert!(context.is_read_only(imported));
    assert!(context.is_read_only(package));
    assert!(!context.can_delete(imported));
    assert!(!context.is_read_only(edited(&context)));
    let store = context.document().store();
    let holder = child(store, store.root().expect("root"), "imported");
    let models = store
        .model()
        .class(store.class_of(holder))
        .reference("models");
    assert!(!context.can_create_in(holder, models.expect("models")));

    // Only the edited model is modified, and written.
    let edited = edited(&context);
    let package = children(context.document().store(), edited, "packages")[0];
    let model = context.model.clone();
    let name = (model.class(context.document().store().class_of(package)))
        .attribute("name")
        .expect("name");
    context
        .document_mut()
        .edit()
        .set(package, name, Value::Str("autre"))
        .expect("set");
    context.refresh_model_imports();
    assert_eq!(context.modified_sources(), [0]);
    let before = std::fs::read_to_string(dir.path().join("rh.model.json")).expect("rh");
    context.save(0).expect("save");
    let after = std::fs::read_to_string(dir.path().join("rh.model.json")).expect("rh");
    assert_eq!(before, after);
    assert!(context.modified_sources().is_empty());
}

/// Scenario "Recalcul journalisé": the source, the counts, never a value of the data.
#[test]
fn computation_logged() {
    let _lock = lock();
    let dir = workspace(&["ortelia:metamodel", "absent.model.json"], &[]);
    let buffer = SharedBuffer::default();
    let writer = buffer.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(move || writer.clone())
        .with_ansi(false)
        .finish();
    let _context = tracing::subscriber::with_default(subscriber, || open(&dir));
    let log = String::from_utf8(buffer.0.lock().expect("log").clone()).expect("UTF-8");
    for part in [
        "imported models loaded",
        "source=modeles-importes",
        "read=1",
        "removed=0",
        "kept=0",
        "failed=1",
        "imported model failed",
        "absent.model.json",
    ] {
        assert!(log.contains(part), "{part}:\n{log}");
    }
    // The name of the class of the edited model, a value of its data.
    assert!(!log.contains("Edite"), "{log}");
}

// --- The analysis with the links (specification `model-analysis`) ---

/// The analysis of the document of `context` with the links of its imported models.
fn analysis(context: &AppContext) -> ortelia_model::analysis::Analysis {
    ortelia_model::analysis::analyze_with(context.document().store(), context.import_links())
}

/// The edited model whose class `Edite` has the attribute `features`, raw JSON.
fn edited_with(imports: &[&str], features: &str) -> String {
    model_with(imports, "edite", "Edite", &format!(", {features}"))
}

/// The workspace whose edited model is `edited`, with the other model files `files`.
fn workspace_of(edited: &str, files: &[(&str, &str)]) -> TempDir {
    let mut all = vec![
        ("app.json", APP),
        ("ws.model.json", WORKSPACE),
        ("edite.model.json", edited),
    ];
    all.extend_from_slice(files);
    folder(&all)
}

/// The compilation errors of the analysis, with their kinds, of the objects of `context`.
fn compile_errors(analysis: &ortelia_model::analysis::Analysis) -> Vec<&ModelError> {
    (analysis.problems.values().flatten())
        .filter_map(|problem| match &problem.kind {
            ProblemKind::Compile(error) => Some(error),
            _ => None,
        })
        .collect()
}

/// Scenarios "Type d'un import d'un import" and "Type d'un import direct".
#[test]
fn types_of_the_imports() {
    let _lock = lock();
    let rh = model(&["commun.model.json"], "rh", "Personne");
    let commun = model(&[], "commun", "Adresse");
    let files = [
        ("rh.model.json", rh.as_str()),
        ("commun.model.json", &commun),
    ];
    let edited = edited_with(
        &["rh.model.json"],
        r#""references": [ { "name": "p", "type": "Personne" }, { "name": "a", "type": "Adresse" } ]"#,
    );
    let context = open(&workspace_of(&edited, &files));
    let analysis = analysis(&context);
    let errors = compile_errors(&analysis);
    assert_eq!(errors.len(), 1, "{errors:?}");
    let ModelError::NotImported { name, file } = errors[0] else {
        panic!("{errors:?}")
    };
    assert_eq!(name, "Adresse");
    assert!(file.ends_with("commun.model.json"), "{file}");
}

/// Scenarios "Import introuvable dans l'éditeur", "Fichier importé d'une autre version" and
/// "Import d'un modèle intégré inconnu", with the links.
#[test]
fn imports_in_error() {
    let _lock = lock();
    let old = r#"{ "formatVersion": "0.9", "packages": [] }"#;
    let text = edited_with(
        &["absent.model.json", "ancien.model.json", "ortelia:inconnu"],
        r#""attributes": []"#,
    );
    let context = open(&workspace_of(&text, &[("ancien.model.json", old)]));
    let analysis = analysis(&context);
    let imports = imports_of(&context, edited(&context));
    let kind = |import: ObjectId| {
        let problems = &analysis.problems[&import];
        assert_eq!(problems.len(), 1, "{problems:?}");
        let ProblemKind::Import(kind) = &problems[0].kind else {
            panic!("{problems:?}")
        };
        let store = context.document().store();
        let Some(Feature::Attribute(attr)) = problems[0].feature else {
            panic!("{problems:?}")
        };
        assert_eq!(store.model().attribute(attr).name(), "model");
        kind.clone()
    };
    assert!(matches!(
        kind(imports[0]),
        ModelLoadErrorKind::ImportNotFound { .. }
    ));
    assert_eq!(
        kind(imports[1]),
        ModelLoadErrorKind::Version {
            found: "0.9".into()
        }
    );
    assert!(matches!(
        kind(imports[2]),
        ModelLoadErrorKind::UnknownBuiltin { .. }
    ));
}

/// Scenarios "Modèle de l'éditeur analysé avec le métamodèle importé" and "Métamodèle compilé
/// une fois": the class `Model` of the partial model is compiled from the object of the
/// document read from `ortelia:metamodel`.
#[test]
fn metamodel_compiled_once() {
    let _lock = lock();
    let edited = edited_with(
        &["ortelia:metamodel"],
        r#""references": [ { "name": "model", "type": "Model" } ]"#,
    );
    let context = open(&workspace_of(&edited, &[]));
    let analysis = analysis(&context);
    assert!(
        compile_errors(&analysis).is_empty(),
        "{:?}",
        analysis.problems
    );
    let partial = analysis.model.as_ref().expect("partial model");
    let model_class = partial.metamodel_class("Model").expect("Model");
    // The object `Class` named `Model` in the imported metamodel.
    let store = context.document().store();
    let metamodel = branch(&context)[0];
    let package = children(store, metamodel, "packages")[0];
    let object = (children(store, package, "classes").iter())
        .copied()
        .find(|&class| text(store, class, "name") == "Model")
        .expect("class Model");
    assert_eq!(analysis.class_of_object(object), Some(model_class));
    // The reference of the edited model has it for type.
    let edite = partial.class_id("Edite").expect("Edite");
    let reference = partial.class(edite).reference("model").expect("model");
    assert_eq!(partial.reference(reference).target(), model_class);
}

/// `Analysis::visible`: a target of a model imported directly, not of an import of an import;
/// an object outside the models always; everything without links.
#[test]
fn visible_targets() {
    let _lock = lock();
    let rh = model(&["commun.model.json"], "rh", "Personne");
    let commun = model(&[], "commun", "Adresse");
    let files = [
        ("rh.model.json", rh.as_str()),
        ("commun.model.json", &commun),
    ];
    let context = open(&workspace(&["rh.model.json"], &files));
    let analysis = analysis(&context);
    let store = context.document().store();
    let class_of = |model: ObjectId| {
        let package = children(store, model, "packages")[0];
        children(store, package, "classes")[0]
    };
    let models = branch(&context);
    let (commun, rh) = (class_of(models[0]), class_of(models[1]));
    let edited = edited(&context);
    let own = class_of(edited);
    assert!(analysis.visible(store, own, own));
    assert!(analysis.visible(store, own, rh));
    assert!(!analysis.visible(store, own, commun));
    // `rh` imports `commun`, not the edited model.
    assert!(analysis.visible(store, rh, commun));
    assert!(!analysis.visible(store, rh, own));
    // The root is in no model.
    let root = store.root().expect("root");
    assert!(analysis.visible(store, own, root));
    assert!(analysis.visible(store, root, commun));
    // Without links, everything.
    let all = ortelia_model::analysis::analyze(store);
    assert!(all.visible(store, own, commun));
}

/// A workspace with a second model, `other` (source `autre`, `autre.model.json`), beside the
/// edited one; `followed`: a second source of the imported models follows it, in
/// `/imported2/models`.
fn two_models(other: &str, followed: bool, files: &[(&str, &str)]) -> TempDir {
    let workspace = WORKSPACE.replace(
        r#"{ "name": "imported", "type": "ImportedModels", "lowerBound": 1 } ] },"#,
        r#"{ "name": "imported", "type": "ImportedModels", "lowerBound": 1 },
      { "name": "other", "type": "Model" },
      { "name": "imported2", "type": "ImportedModels" } ] },"#,
    );
    let second = if followed {
        r#",
    { "_type_": "ModelImports", "id": "autres-importes", "of": "autre",
      "target": "/imported2/models" }"#
    } else {
        ""
    };
    let app = APP.replace(
        r#""target": "/imported/models" }"#,
        &format!(
            r#""target": "/imported/models" }},
    {{ "_type_": "File", "id": "autre", "format": "json", "file": "autre.model.json",
      "target": "/other" }}{second}"#
        ),
    );
    let edited = edited_with(
        &["rh.model.json"],
        r#""references": [ { "name": "p", "type": "Personne" } ]"#,
    );
    let mut all = vec![
        ("app.json", app.as_str()),
        ("ws.model.json", workspace.as_str()),
        ("edite.model.json", edited.as_str()),
        ("autre.model.json", other),
    ];
    all.extend_from_slice(files);
    folder(&all)
}

/// A model whose imports no source follows sees all the models of the document, as without
/// links: the second model imports `rh`, loaded for the edited model, and its type `Personne`
/// is no error.
#[test]
fn model_whose_imports_nobody_follows() {
    let _lock = lock();
    let rh = model(&[], "rh", "Personne");
    let other = model_with(
        &["rh.model.json"],
        "autre",
        "Autre",
        r#", "references": [ { "name": "q", "type": "Personne" } ]"#,
    );
    let dir = two_models(&other, false, &[("rh.model.json", &rh)]);
    let context = open(&dir);
    assert!(context.warnings().is_empty(), "{:?}", context.warnings());
    assert_eq!(
        compile_errors(&analysis(&context)),
        Vec::<&ModelError>::new()
    );
}

/// The links of two sources of the imported models are joined: each model sees its own
/// imports, `Personne` for the edited model and `Adresse` for the second one.
#[test]
fn links_of_two_sources_joined() {
    let _lock = lock();
    let rh = model(&[], "rh", "Personne");
    let commun = model(&[], "commun", "Adresse");
    let other = model_with(
        &["commun.model.json"],
        "autre",
        "Autre",
        r#", "references": [ { "name": "q", "type": "Adresse" } ]"#,
    );
    let dir = two_models(
        &other,
        true,
        &[("rh.model.json", &rh), ("commun.model.json", &commun)],
    );
    let context = open(&dir);
    assert!(context.warnings().is_empty(), "{:?}", context.warnings());
    assert_eq!(context.model_imports().len(), 2);
    assert_eq!(
        compile_errors(&analysis(&context)),
        Vec::<&ModelError>::new()
    );
    // The edited model does not see `commun`, loaded for the second one only.
    let edited = edited_with(
        &["rh.model.json"],
        r#""references": [ { "name": "p", "type": "Adresse" } ]"#,
    );
    std::fs::write(dir.path().join("edite.model.json"), edited).expect("write");
    let context = open(&dir);
    let analysis = analysis(&context);
    let errors = compile_errors(&analysis);
    assert!(
        matches!(errors.as_slice(), [ModelError::NotImported { .. }]),
        "{errors:?}"
    );
}
