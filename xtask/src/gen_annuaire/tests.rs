//! Tests of the module `gen_annuaire`.

use super::*;

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

fn generate_folder(count: u64, seed: u64) -> tempfile::TempDir {
    let dir = tempfile::tempdir().expect("temp dir");
    let options = Options {
        count,
        out: dir.path().join("annuaire"),
        seed,
    };
    run(&options).expect("generate");
    dir
}

fn persons(folder: &Path) -> Vec<serde_json::Value> {
    let text = fs::read_to_string(persons_file(folder)).expect("read");
    match serde_json::from_str(&text).expect("valid JSON") {
        serde_json::Value::Array(persons) => persons,
        other => panic!("not an array: {other}"),
    }
}

#[test]
fn parses_the_options() {
    let parsed = parse_args(&args(&[
        "--model", "annuaire", "--count", "1000", "--out", "dir", "--seed", "3",
    ]))
    .expect("parse");
    assert_eq!(
        parsed,
        Options {
            count: 1000,
            out: PathBuf::from("dir"),
            seed: 3
        }
    );
    let error = parse_args(&args(&["--model", "annuaire", "--out", "dir"])).unwrap_err();
    assert!(error.contains("--count"), "{error}");
    let error = parse_args(&args(&["--model", "x", "--count", "1", "--out", "d"])).unwrap_err();
    assert!(error.contains("unknown model"), "{error}");
    let error = parse_args(&args(&["--model", "annuaire", "--size", "1M"])).unwrap_err();
    assert!(error.contains("--size"), "{error}");
}

/// Scenario "Application ouverte".
#[test]
fn generated_application_opens() {
    use ortelia_service::app::{AppContext, SourceStatus};

    let dir = generate_folder(1000, 1);
    let folder = dir.path().join("annuaire");
    let context =
        AppContext::open(&folder.join("app.json")).unwrap_or_else(|error| panic!("{error}"));
    assert!(context.warnings().is_empty(), "{:?}", context.warnings());
    for source in context.sources() {
        if let SourceStatus::Failed(error) = &source.status {
            panic!("{error}");
        }
    }
    let document = context.document();
    // A generated directory conforms to the model: every person has a name.
    let problems = ortelia_model::validation::validate(document.store());
    assert!(problems.is_empty(), "{problems:?}");
    let store = document.store();
    let model = store.model();
    let racine = model.class(model.class_id("Racine").expect("Racine"));
    let annuaire = racine.reference("annuaire").expect("annuaire");
    let annuaire_class = model.class(model.class_id("Annuaire").expect("Annuaire"));
    let personnes = annuaire_class.reference("personnes").expect("personnes");
    let annuaire = store.children(document.root(), annuaire)[0];
    assert_eq!(store.children(annuaire, personnes).len(), 1000);
}

/// Scenario "Même graine, mêmes fichiers".
#[test]
fn same_seed_gives_the_same_file() {
    let first = generate_folder(500, 7);
    let second = generate_folder(500, 7);
    let read = |dir: &tempfile::TempDir| {
        fs::read(persons_file(&dir.path().join("annuaire"))).expect("read")
    };
    assert_eq!(read(&first), read(&second));
    let other = generate_folder(500, 8);
    assert_ne!(read(&first), read(&other));
}

/// Scenario "Noms variés".
#[test]
fn names_are_varied() {
    let dir = generate_folder(1000, 1);
    let persons = persons(&dir.path().join("annuaire"));
    assert_eq!(persons.len(), 1000);
    let names: Vec<&str> = persons
        .iter()
        .flat_map(|p| [p.get("nom"), p.get("prenom")])
        .flatten()
        .filter_map(|v| v.as_str())
        .collect();
    assert!(names.iter().any(|n| !n.is_ascii()), "no accent");
    // A capital after the first letter (`de La Tour`, `MacDonald`).
    assert!(
        names
            .iter()
            .any(|n| n.chars().skip(1).any(char::is_uppercase)),
        "no capital inside a name"
    );
    assert!(persons.iter().any(|p| p.get("situation").is_none()));
    assert!(persons.iter().all(|p| p.get("nom").is_some()));
}

/// The application and the model are those of `test-data/annuaire`.
#[test]
fn app_and_model_are_copied() {
    let dir = generate_folder(1, 1);
    let folder = dir.path().join("annuaire");
    assert_eq!(
        fs::read_to_string(folder.join("app.json")).unwrap(),
        APP_JSON
    );
    assert_eq!(
        fs::read_to_string(folder.join("annuaire.model.json")).unwrap(),
        MODEL_JSON
    );
}

/// Scenario "Icônes recopiées": the icons are those of `test-data/annuaire`, all of them.
#[test]
fn icons_are_copied() {
    let dir = generate_folder(10, 1);
    let folder = dir.path().join("annuaire");
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("../test-data/annuaire");
    let mut names: Vec<String> = fs::read_dir(source.join("icons"))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    assert_eq!(names, ["annuaire.svg", "personne.svg"]);
    for name in names {
        let path = format!("icons/{name}");
        assert_eq!(
            fs::read(folder.join(&path)).unwrap(),
            fs::read(source.join(&path)).unwrap(),
            "{path}"
        );
    }
}
