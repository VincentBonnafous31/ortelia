//! Tests of the module `gen_data`.

use super::*;

fn options(size: u64) -> Options {
    Options {
        size,
        out: PathBuf::new(),
        seed: 7,
        text: 1.0,
        late_type: 0.0,
    }
}

fn generate_bytes(options: &Options) -> Vec<u8> {
    let mut bytes = Vec::new();
    let size = generate(&mut bytes, options).expect("generate");
    assert_eq!(size, bytes.len() as u64);
    bytes
}

#[test]
fn parses_the_options() {
    let args: Vec<String> = [
        "--size",
        "1.5M",
        "--out",
        "a.json",
        "--seed",
        "3",
        "--text",
        "0",
        "--late-type",
        "0.1",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    let parsed = parse_args(&args).expect("parse");
    assert_eq!(
        parsed,
        Options {
            size: 3 << 19,
            out: "a.json".into(),
            seed: 3,
            text: 0.0,
            late_type: 0.1
        }
    );
    assert_eq!(parse_size("200K"), Ok(200 << 10));
    assert_eq!(parse_size("2G"), Ok(2 << 30));
    assert_eq!(parse_size("1000"), Ok(1000));
    assert!(parse_size("dix").is_err());
    assert!(parse_size("inf").is_err());
    assert!(parse_size("1e30G").is_err());
    assert!(parse_size("65G").is_err());
    assert_eq!(parse_size("64G"), Ok(64 << 30));
    assert!(parse_args(&["--size".to_string()]).is_err());
    assert!(parse_args(&["--out".to_string(), "x".to_string()]).is_err());
    let late = ["--size", "1K", "--out", "x", "--late-type", "2"].map(String::from);
    assert!(parse_args(&late).is_err());
}

/// Scenario "Même graine, même fichier".
#[test]
fn same_seed_gives_the_same_file() {
    let first = generate_bytes(&options(200 << 10));
    assert_eq!(first, generate_bytes(&options(200 << 10)));
    let other = Options {
        seed: 8,
        ..options(200 << 10)
    };
    assert_ne!(first, generate_bytes(&other));
}

/// Scenario "Taille demandée atteinte".
#[test]
fn requested_size_is_reached() {
    let target = 1 << 20;
    let bytes = generate_bytes(&options(target));
    let size = bytes.len() as u64;
    assert!(size >= target, "{size}");
    assert!(size < target + target / 10, "{size}");
    serde_json::from_slice::<serde_json::Value>(&bytes).expect("valid JSON");
}

#[test]
fn tiny_size_still_gives_valid_json() {
    for size in [1, 100, 5000] {
        let bytes = generate_bytes(&options(size));
        serde_json::from_slice::<serde_json::Value>(&bytes).expect("valid JSON");
    }
}

/// Scenario "Sans texte long".
#[test]
fn no_long_text_with_text_zero() {
    let bytes = generate_bytes(&Options {
        text: 0.0,
        ..options(1 << 20)
    });
    let text = String::from_utf8(bytes).expect("UTF-8");
    for key in ["\"description\"", "\"compte_rendu\"", "\"texte\""] {
        assert!(!text.contains(key), "{key}");
    }
    let with_text = String::from_utf8(generate_bytes(&options(1 << 20))).expect("UTF-8");
    assert!(with_text.contains("\"description\"") && with_text.contains("\"compte_rendu\""));
}

#[test]
fn late_type_puts_type_after_the_first_attribute() {
    let bytes = generate_bytes(&Options {
        late_type: 1.0,
        ..options(100 << 10)
    });
    let text = String::from_utf8(bytes).expect("UTF-8");
    assert!(
        text.contains(r#"{"numero_serie":"#),
        "equipments start with an attribute"
    );
    assert!(!text.contains(r#"{"_type_":"Releve""#));
    // Footprints, a single reference, keep `_type_` first.
    assert!(text.contains(r#""emprise":{"_type_":"#));
}

/// Scenario "Fichier conforme au modèle": a file with 10 % of late `_type_`, written to
/// disk, loads with the test model.
#[test]
fn generated_file_loads_with_the_test_model() {
    use std::sync::Arc;

    use ortelia_model::builder::DataPath;
    use ortelia_model::fragment::Shape;
    use ortelia_model::metamodel::{Model, ModelFile};

    let dir = tempfile::tempdir().expect("temp dir");
    let out = dir.path().join("reseau.json");
    let options = Options {
        out: out.clone(),
        late_type: 0.1,
        ..options(1 << 20)
    };
    run(&options).expect("generate");

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../test-data/reseau-meteo/reseau.model.json"
    );
    let text = std::fs::read_to_string(path).expect("model");
    let model =
        Arc::new(Model::compile(&[ModelFile::parse(&text).expect("parse")]).expect("compile"));
    let root = model.class_id("Reseau").expect("Reseau");
    let file = File::open(&out).expect("open");
    // A fragment for the root of a network.
    let loaded =
        ortelia_service::json::read_json(file, model, Shape::root(root), DataPath::default())
            .unwrap_or_else(|failure| panic!("{failure}"));
    let fragment = loaded.fragment;
    let store = fragment.store();
    // A generated file conforms to the model: every required attribute has a value, every
    // value respects its facets. A fragment has heads, not a root: each object is validated.
    use ortelia_model::validation::{Edits, validate_object};
    for &head in fragment.heads() {
        for obj in store.descendants(head) {
            let problems = validate_object(store, obj, &Edits::default());
            assert!(problems.is_empty(), "{problems:?}");
        }
    }
    let reseau = store.model().class(root);
    let stations = reseau.reference("stations").expect("stations");
    let zones = reseau.reference("zones").expect("zones");
    assert_eq!(fragment.heads().len(), 1);
    let root = fragment.heads()[0];
    assert!(!store.children(root, stations).is_empty());
    assert!(!store.children(root, zones).is_empty());
}
