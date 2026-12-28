//! The applications of `examples/`, which show Ortelia to its users: they open, without a warning
//! or a problem. Only this guard, the smoke test and the check of the schemas read them, so that
//! they change freely; the other tests read the applications of `test-data/`.

use ortelia_model::metamodel::Model;

use super::*;

/// The files of `examples/` whose name ends with `suffix`, one folder deep.
fn files(suffix: &str) -> Vec<PathBuf> {
    let entries = |folder: &Path| -> Vec<PathBuf> {
        std::fs::read_dir(folder)
            .unwrap_or_else(|e| panic!("{}: {e}", folder.display()))
            .map(|entry| entry.expect("entry").path())
            .collect()
    };
    let examples = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
    let mut files: Vec<PathBuf> = entries(&examples)
        .iter()
        .filter(|path| path.is_dir())
        .flat_map(|folder| entries(folder))
        .filter(|path| path.to_string_lossy().ends_with(suffix))
        .collect();
    files.sort();
    assert!(!files.is_empty(), "no example with a file {suffix}");
    files
}

#[test]
fn examples_open_without_a_problem() {
    let _guard = lock();
    for app in files("app.json") {
        let name = app.display();
        let context = AppContext::open(&app).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert!(
            context.warnings().is_empty(),
            "{name}: {:?}",
            context.warnings()
        );
        for source in context.sources() {
            let loaded = matches!(source.status, SourceStatus::Loaded { .. });
            assert!(loaded, "{name}: {:?}", source.status);
        }
        let problems = validate(context.document().store());
        assert!(problems.is_empty(), "{name}: {problems:?}");
    }
}

#[test]
fn models_of_the_examples_compile() {
    for file in files(".model.json") {
        let text = std::fs::read_to_string(&file).expect("model file");
        Model::load_texts("example.model.json", &[("example.model.json", &text)])
            .unwrap_or_else(|e| panic!("{}: {e:?}", file.display()));
    }
}
