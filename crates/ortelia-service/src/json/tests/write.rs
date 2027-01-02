//! Tests of the JSON writer (specification `data-saving`): form of the file, values, `_type_`,
//! and a file written then read back to the same objects.

use std::io::{self, Write};

use serde_json::json;

use super::*;
use crate::json::write_json;

/// Writes the heads of `fragment`, read with `shape`, into a text.
fn write_text(fragment: &Fragment, shape: Shape) -> String {
    let mut bytes = Vec::new();
    write_json(&mut bytes, fragment.store(), shape, fragment.heads()).expect("written");
    String::from_utf8(bytes).expect("UTF-8")
}

fn persons_shape() -> Shape {
    let model = directory_model();
    let directory = model.class(model.class_id("Annuaire").expect("Annuaire"));
    Shape::of(&model, directory.reference("personnes").expect("personnes"))
}

fn network_shape() -> Shape {
    let model = network_model();
    Shape::root(model.class_id("Reseau").expect("Reseau"))
}

/// The directory written without change.
fn persons_text() -> String {
    let loaded = load_persons(&test_file("annuaire/personnes.json")).expect("load");
    write_text(&loaded.fragment, persons_shape())
}

/// The object of the file `text` (an array) whose `nom` is `name`, as a JSON value.
fn person<'a>(
    file: &'a serde_json::Value,
    name: &str,
) -> &'a serde_json::Map<String, serde_json::Value> {
    file.as_array()
        .expect("an array")
        .iter()
        .filter_map(|v| v.as_object())
        .find(|o| o.get("nom").and_then(|n| n.as_str()) == Some(name))
        .unwrap_or_else(|| panic!("no {name}"))
}

/// Scenario "Personne écrite": keys in the order of the model, one per line, without the
/// attributes that have no value.
#[test]
fn person_written() {
    let text = persons_text();
    let file: serde_json::Value = serde_json::from_str(&text).expect("JSON");
    // `serde_json::Map` keeps the order of the file only with `preserve_order`: the order is
    // read from the text.
    assert!(!person(&file, "Martin").contains_key("notes"));
    let start = text.find("\"nom\": \"Martin\"").expect("Martin");
    let end = start + text[start..].find('}').expect("end of Martin");
    let keys: Vec<&str> = text[start..end]
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.trim().split('"').nth(1).expect("a key"))
        .collect();
    assert_eq!(
        keys,
        [
            "nom",
            "prenom",
            "date_naissance",
            "nombre_enfants",
            "taille",
            "contact_autorise",
            "situation",
            "inscription"
        ]
    );
    // Indented by two spaces: the array, then the keys of its objects; a newline at the end.
    assert!(
        text.starts_with("[\n  {\n    \"nom\": \"Dupont\",\n"),
        "{text}"
    );
    assert!(text.ends_with("}\n]\n"), "{text}");
}

/// Scenario "Texte accentué".
#[test]
fn accented_text() {
    let text = persons_text();
    assert!(text.contains("Référente"));
    assert!(!text.contains(r"\u"));
}

/// Scenario "Valeurs de Dupont".
#[test]
fn values_of_dupont() {
    let text = persons_text();
    for expected in [
        "\"date_naissance\": \"1985-03-12\"",
        "\"nombre_enfants\": 2",
        "\"taille\": 1.68",
        "\"contact_autorise\": true",
        "\"situation\": \"MARIE\"",
        "\"inscription\": \"2024-01-15T09:30:00Z\"",
    ] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
}

/// Scenario "Liste polymorphe": `_type_` first for the equipments, none for the persons.
#[test]
fn polymorphic_list() {
    let fragment = load(&test_file("reseau-meteo/reseau-exemple.json")).expect("load");
    let text = write_text(&fragment, network_shape());
    let types: Vec<&str> = text.lines().filter(|l| l.contains("\"_type_\"")).collect();
    assert!(!types.is_empty());
    // Each `_type_` is the first key of its object: the line before opens the object.
    let lines: Vec<&str> = text.lines().collect();
    for (i, line) in lines.iter().enumerate() {
        if line.contains("\"_type_\"") {
            assert!(lines[i - 1].trim_end().ends_with('{'), "{}", lines[i - 1]);
        }
    }
    assert!(text.contains("\"_type_\": \"Thermometre\""));
    assert!(!persons_text().contains("_type_"));
}

/// Scenario "Annuaire relu".
#[test]
fn directory_read_back() {
    let loaded = load_persons(&test_file("annuaire/personnes.json")).expect("load");
    let text = write_text(&loaded.fragment, persons_shape());
    let again = load_persons(&text).expect("read back");
    assert_eq!(dump(&again.fragment), dump(&loaded.fragment));
}

/// Scenario "Réseau météo relu": every depth, every class.
#[test]
fn network_read_back() {
    let fragment = load(&test_file("reseau-meteo/reseau-exemple.json")).expect("load");
    let text = write_text(&fragment, network_shape());
    let again = load(&text).expect("read back");
    assert_eq!(dump(&again), dump(&fragment));
    // Writing the file read back gives the same text: the form is stable.
    assert_eq!(write_text(&again, network_shape()), text);
}

/// A sink that keeps what it receives, and counts the calls to `write`.
#[derive(Default)]
struct CountingSink {
    bytes: Vec<u8>,
    writes: usize,
}

impl Write for CountingSink {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.writes += 1;
        self.bytes.extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// Scenario "Écriture vers un flux": the file arrives in pieces, as the walk goes, and is the
/// same as the one written into a buffer.
#[test]
fn written_to_a_stream() {
    let loaded = load_persons(&test_file("annuaire/personnes.json")).expect("load");
    let mut sink = CountingSink::default();
    write_json(
        &mut sink,
        loaded.fragment.store(),
        persons_shape(),
        loaded.fragment.heads(),
    )
    .expect("written");
    assert!(sink.writes > 1);
    assert_eq!(
        String::from_utf8(sink.bytes).expect("UTF-8"),
        persons_text()
    );
}

/// A single reference without object is refused rather than written `null`, which the reader
/// would refuse.
#[test]
fn single_reference_without_object_refused() {
    let loaded = load_persons(&test_file("annuaire/personnes.json")).expect("load");
    let mut bytes = Vec::new();
    let error =
        write_json(&mut bytes, loaded.fragment.store(), network_shape(), &[]).expect_err("refused");
    assert_eq!(error.kind(), io::ErrorKind::InvalidData);
}

/// Scenario "Liste non ordonnée": three objects of a list declared `"ordered": false` are read,
/// then written in the same order.
#[test]
fn unordered_list_keeps_its_order() {
    let file = ModelFile::parse(
        r#"{ "formatVersion": "0.14", "packages": [ { "name": "p", "classes": [
            { "name": "Texte", "references": [
                { "name": "mots", "type": "Mot", "upperBound": -1, "ordered": false } ] },
            { "name": "Mot", "attributes": [ { "name": "valeur", "type": "String" } ] } ] } ] }"#,
    )
    .expect("parse");
    let model = Arc::new(Model::compile(&[file]).expect("compile"));
    let text = model.class(model.class_id("Texte").expect("Texte"));
    let shape = Shape::of(&model, text.reference("mots").expect("mots"));
    let json = r#"[ { "valeur": "c" }, { "valeur": "a" }, { "valeur": "b" } ]"#;
    let loaded = read_json(json.as_bytes(), model, shape, DataPath::default()).expect("read");
    let written: serde_json::Value =
        serde_json::from_str(&write_text(&loaded.fragment, shape)).expect("JSON");
    let words: Vec<&str> = written
        .as_array()
        .expect("an array")
        .iter()
        .map(|word| word["valeur"].as_str().expect("valeur"))
        .collect();
    assert_eq!(words, ["c", "a", "b"]);
}

/// Scenarios "Littéral lu par son texte" (`data-loading`) and "Littéral écrit par son texte"
/// (`data-saving`).
#[test]
fn text_of_a_literal() {
    let file = ModelFile::parse(
        r#"{ "formatVersion": "0.14", "packages": [ { "name": "p",
            "classes": [ { "name": "Tache", "attributes": [ { "name": "etat", "type": "Etat" } ] } ],
            "enums": [ { "name": "Etat", "literals": [
                { "name": "clos" }, { "name": "en_cours", "literal": "en-cours" } ] } ] } ] }"#,
    )
    .expect("parse");
    let model = Arc::new(Model::compile(&[file]).expect("compile"));
    let root = model.class_id("Tache").expect("Tache");
    let read = |json: &str| {
        let shape = Shape::root(root);
        read_json(json.as_bytes(), model.clone(), shape, DataPath::default())
    };
    for literal in ["en-cours", "clos"] {
        let loaded = read(&format!(r#"{{ "etat": "{literal}" }}"#)).expect("load");
        let written = write_text(&loaded.fragment, Shape::root(root));
        assert!(
            written.contains(&format!(r#""etat": "{literal}""#)),
            "{written}"
        );
    }
    // The name is not the text of the files.
    let error = only_error(read(r#"{ "etat": "en_cours" }"#));
    assert!(matches!(error.kind, LoadErrorKind::WrongValueType { .. }));
}

/// A model whose packages `a` and `b` each declare a class `Capteur`, both subclasses of the
/// abstract `Item` held by the `Racine` of the package `base`.
fn homonyms_model() -> Arc<Model> {
    let file = ModelFile::parse(
        r#"{ "formatVersion": "0.14", "packages": [
            { "name": "base", "classes": [
                { "name": "Racine", "references": [
                    { "name": "items", "type": "Item", "upperBound": -1 } ] },
                { "name": "Item", "abstract": true,
                  "attributes": [ { "name": "code", "type": "String" } ] } ] },
            { "name": "a", "classes": [ { "name": "Capteur", "superClass": "Item" } ] },
            { "name": "b", "classes": [ { "name": "Capteur", "superClass": "Item" } ] } ] }"#,
    )
    .expect("parse");
    Arc::new(Model::compile(&[file]).expect("compile"))
}

/// Reads `json` as the root of [`homonyms_model`].
fn load_homonyms(json: &str) -> Result<Loaded, LoadFailure> {
    let model = homonyms_model();
    let root = model.class_id("Racine").expect("Racine");
    read_json(
        json.as_bytes(),
        model,
        Shape::root(root),
        DataPath::default(),
    )
}

/// Scenarios "`_type_` qualifié" (`data-loading`) and "Classe homonyme" (`data-saving`): the
/// object of class `b.Capteur` is read by its qualified name, and written so.
#[test]
fn qualified_type_read_and_written() {
    let json = r#"{ "items": [ { "_type_": "b.Capteur", "code": "1" },
                               { "_type_": "a.Capteur", "code": "2" } ] }"#;
    let loaded = load_homonyms(json).expect("load");
    let store = loaded.fragment.store();
    let model = store.model();
    let items = store.children(
        loaded.fragment.heads()[0],
        model
            .class(model.class_id("Racine").expect("Racine"))
            .reference("items")
            .expect("items"),
    );
    let class = |obj| model.full_name(store.class_of(obj));
    assert_eq!(
        [class(items[0]), class(items[1])],
        ["b.Capteur", "a.Capteur"]
    );
    let root = model.class_id("Racine").expect("Racine");
    let text = write_text(&loaded.fragment, Shape::root(root));
    assert!(text.contains(r#""_type_": "b.Capteur""#), "{text}");
    assert!(text.contains(r#""_type_": "a.Capteur""#), "{text}");
}

/// Scenario "`_type_` ambigu" (`data-loading`): refused, with the two full names.
#[test]
fn ambiguous_type_refused() {
    let Err(failure) = load_homonyms(r#"{ "items": [ { "_type_": "Capteur" } ] }"#) else {
        panic!("the load succeeded");
    };
    let error = &failure.errors[0];
    assert_eq!(
        error.kind,
        LoadErrorKind::AmbiguousClass {
            name: "Capteur".into(),
            candidates: vec!["a.Capteur".into(), "b.Capteur".into()],
        }
    );
    // The name read is given to the user, never to the log.
    let message = format!("{:?}", error.user_message());
    for part in ["Capteur", "a.Capteur", "b.Capteur"] {
        assert!(message.contains(part), "{message}");
    }
    assert!(error.to_string().contains("`a.Capteur`, `b.Capteur`"));
}

/// Scenarios "Listes relues", "Une seule valeur" and "Liste vide", with a list of each type.
#[test]
fn lists_written() {
    let station = json!({ "nom": "Brest", "tags": ["cote", "vent", "cote"], "seuils": [1.5, 2.0],
        "codes": [3], "options": [false], "revisions": ["2026-01-12"],
        "pannes": ["2026-01-12T10:00:00Z"], "niveaux": ["orange vif", "JAUNE"] });
    let fragment = load_lists(&station.to_string()).expect("load");
    let model = fragment.store().model();
    let shape = Shape::root(model.class_id("Reseau").expect("Reseau"));
    let text = write_text(&fragment, shape);
    let file: serde_json::Value = serde_json::from_str(&text).expect("JSON");
    assert_eq!(file, json!({ "stations": [station] }));
    let again = load_lists(&file["stations"][0].to_string()).expect("read back");
    assert_eq!(dump(&again), dump(&fragment));

    let fragment = load_lists(r#"{ "nom": "Ouessant", "tags": [] }"#).expect("load");
    assert!(!write_text(&fragment, shape).contains("tags"));
}
