//! Tests of the deduction of a model (specification `json-model-deduction`).

use std::fmt::Write as _;
use std::path::PathBuf;
use std::sync::Arc;

use ortelia_model::builder::DataPath;
use ortelia_model::fragment::{Fragment, Shape};
use ortelia_model::metamodel::file::{ClassDef, EnumDef};
use ortelia_model::metamodel::{MODEL_FORMAT_VERSION, Model, ModelFile, RefId};

use super::*;
use crate::app::tests::{SharedBuffer, lock};
use crate::json::read_json;

pub(super) fn test_file(path: &str) -> PathBuf {
    PathBuf::from(format!(
        "{}/../../test-data/{path}",
        env!("CARGO_MANIFEST_DIR")
    ))
}

fn import(json: &str) -> ImportedModel {
    import_text(json.as_bytes(), "fichier").expect("a model")
}

pub(super) fn compile(imported: &ImportedModel) -> Arc<Model> {
    let file = ModelFile {
        format_version: MODEL_FORMAT_VERSION.to_owned(),
        imports: Vec::new(),
        packages: vec![imported.package("essai", "Racine")],
    };
    Arc::new(Model::compile(&[file]).unwrap_or_else(|errors| panic!("{errors:#?}")))
}

/// Reads the file again with its model: the objects, without error.
pub(super) fn read_again(imported: &ImportedModel, json: &[u8]) -> Fragment {
    read_with(compile(imported), imported, json)
}

/// [`read_again`] with the model already compiled.
pub(super) fn read_with(model: Arc<Model>, imported: &ImportedModel, json: &[u8]) -> Fragment {
    let root = imported.root_class.as_deref().unwrap_or("Racine");
    let root = model.class_id(root).expect("the root");
    let shape = match &imported.list {
        None => Shape::root(root),
        Some(list) => {
            let list: RefId = model.class(root).reference(list).expect("the list");
            Shape::of(&model, list)
        }
    };
    match read_json(json, model, shape, DataPath::default()) {
        Ok(loaded) => loaded.fragment,
        Err(failure) => panic!(
            "{:#?}\n{:#?}\n{}",
            failure.errors,
            imported.package,
            String::from_utf8_lossy(json)
        ),
    }
}

/// Imports a text that a model can express whole, and checks that the model reads it.
fn import_all(json: &str) -> ImportedModel {
    let imported = import(json);
    assert_eq!(imported.dropped, []);
    read_again(&imported, json.as_bytes());
    imported
}

pub(super) fn class<'m>(imported: &'m ImportedModel, name: &str) -> &'m ClassDef {
    let mut classes = imported.package.classes.iter();
    classes
        .find(|class| class.name == name)
        .unwrap_or_else(|| panic!("no class {name}"))
}

/// The names of the classes, without the root.
pub(super) fn class_names(imported: &ImportedModel) -> Vec<&str> {
    let classes = imported.package.classes.iter().skip(1);
    classes.map(|class| class.name.as_str()).collect()
}

/// `name: Type` for the properties of a class; `*` for a list.
pub(super) fn properties(imported: &ImportedModel, name: &str) -> Vec<String> {
    let class = class(imported, name);
    let property = |name: &str, type_name: &str, upper_bound| {
        let many = if upper_bound == -1 { "*" } else { "" };
        format!("{name}: {type_name}{many}")
    };
    let attributes =
        (class.attributes.iter()).map(|a| property(&a.name, &a.type_name, a.upper_bound));
    let references =
        (class.references.iter()).map(|r| property(&r.name, &r.type_name, r.upper_bound));
    attributes.chain(references).collect()
}

pub(super) fn literals(def: &EnumDef) -> Vec<&str> {
    def.literals.iter().map(|l| l.name.as_str()).collect()
}

pub(super) fn dropped(imported: &ImportedModel) -> Vec<(&str, DropReason)> {
    let dropped = imported.dropped.iter();
    dropped.map(|d| (d.path.as_str(), d.reason)).collect()
}

fn network() -> ImportedModel {
    let _lock = lock();
    import_json(&test_file("reseau-meteo/reseau-exemple.json")).expect("a model")
}

/// Scenarios "Fichier du réseau", "Points du réseau", "Équipements", "Types du réseau" and
/// "Énumérés du réseau".
#[test]
fn model_of_the_network() {
    let imported = network();
    assert_eq!(imported.dropped, []);
    assert_eq!(imported.package.classes.len(), 21);
    let json = std::fs::read(test_file("reseau-meteo/reseau-exemple.json")).expect("read");
    assert_eq!(read_again(&imported, &json).object_count(), 43);

    assert_eq!(
        properties(&imported, "Sommet"),
        ["lat: Float", "lon: Float"]
    );
    let all: Vec<&str> = (imported.package.classes.iter())
        .flat_map(|class| &class.references)
        .filter(|r| ["sommets", "coins", "centre"].contains(&r.name.as_str()))
        .map(|r| r.type_name.as_str())
        .collect();
    assert_eq!(all, ["Sommet"; 3]);

    let equipment = class(&imported, "Equipement");
    assert!(equipment.is_abstract);
    assert!(
        equipment
            .attributes
            .iter()
            .any(|a| a.name == "numero_serie")
    );
    for name in ["Thermometre", "Anemometre", "Pluviometre", "Camera"] {
        let class = class(&imported, name);
        assert_eq!(class.super_class.as_deref(), Some("Equipement"));
        assert!(class.attributes.iter().all(|a| a.name != "numero_serie"));
    }

    let station = properties(&imported, "Station");
    for property in [
        "altitude: Int",
        "latitude: Float",
        "mise_en_service: Date",
        "active: Boolean",
        "description: String",
    ] {
        assert!(
            station.iter().any(|p| p == property),
            "{property}: {station:?}"
        );
    }
    assert!(properties(&imported, "Mesure").contains(&"instant: DateTime".to_owned()));

    let mut enums: Vec<&str> = (imported.package.enums.iter())
        .map(|def| def.name.as_str())
        .collect();
    enums.sort_unstable();
    assert_eq!(
        enums,
        ["Categorie", "Gravite", "Niveau", "Qualite", "Statut"]
    );
    let mut enums = imported.package.enums.iter();
    let quality = enums.find(|def| def.name == "Qualite").expect("Qualite");
    let mut quality = literals(quality);
    quality.sort_unstable();
    assert_eq!(quality, ["BONNE", "DOUTEUSE", "FAUSSE"]);
}

/// Scenario "Fichier qui contient une liste".
#[test]
fn model_of_a_list() {
    let _lock = lock();
    let file = test_file("annuaire/personnes.json");
    let imported = import_json(&file).expect("a model");
    assert_eq!(imported.list.as_deref(), Some("personnes"));
    let root = &imported.package.classes[0];
    assert_eq!((root.attributes.len(), root.references.len()), (0, 1));
    assert_eq!(root.references[0].type_name, "Personne");
    assert_eq!(properties(&imported, "Personne").len(), 9);
    let json = std::fs::read(&file).expect("read");
    assert_eq!(read_again(&imported, &json).object_count(), 10);
    assert_eq!(root_name(&imported, &file), "Racine");
    assert_eq!(imported.source_target(), "/personnes");
}

/// Scenario "Clé tardive".
#[test]
fn late_key() {
    let mut json = r#"{ "points": ["#.to_owned();
    for index in 0..999 {
        write!(json, r#"{{ "x": {index} }}, "#).expect("write");
    }
    json.push_str(r#"{ "x": 1, "remarque": "fin" }] }"#);
    let imported = import_all(&json);
    assert_eq!(
        properties(&imported, "Point"),
        ["x: Int", "remarque: String"]
    );
}

/// Scenario "Liste et objet".
#[test]
fn lists_and_objects() {
    let imported = import_all(r#"{ "stations": [{ "position": { "lat": 48.4, "lon": -4.4 } }] }"#);
    let root = &imported.package.classes[0];
    assert_eq!(root.references[0].type_name, "Station");
    assert_eq!(root.references[0].upper_bound, -1);
    assert_eq!(properties(&imported, "Station"), ["position: Position"]);
}

/// Scenario "Même clé à deux endroits".
#[test]
fn same_key_in_two_places() {
    let imported = import_all(
        r#"{ "stations": [{ "notes": [{ "texte": "a" }] }],
             "zones": [{ "notes": [{ "texte": "b", "auteur": "c" }] }] }"#,
    );
    assert_eq!(
        properties(&imported, "Note"),
        ["texte: String", "auteur: String"]
    );
}

/// Scenario "Une seule clé commune", and the same keys with values that do not go together.
#[test]
fn shapes_not_joined() {
    let imported =
        import_all(r#"{ "marques": [{ "nom": "a" }], "villes": [{ "nom": "b" }], "rues": [] }"#);
    assert_eq!(class_names(&imported), ["Marque", "Ville", "Rue"]);
    let imported = import_all(r#"{ "a": { "x": 1, "y": "u" }, "b": { "x": "1", "y": "v" } }"#);
    assert_eq!(class_names(&imported), ["A", "B"]);
}

/// Scenario "Objets sans `_type_` dans la même liste".
#[test]
fn super_class_with_objects() {
    let imported = import_all(
        r#"{ "personnes": [{ "nom": "a" }, { "nom": "b", "poste": 1, "_type_": "Employe" }] }"#,
    );
    let person = class(&imported, "Personne");
    assert!(!person.is_abstract);
    assert_eq!(properties(&imported, "Personne"), ["nom: String"]);
    assert_eq!(properties(&imported, "Employe"), ["poste: Int"]);
    assert_eq!(
        class(&imported, "Employe").super_class.as_deref(),
        Some("Personne")
    );
}

/// Scenario "Classe présente dans deux listes".
#[test]
fn class_in_two_lists() {
    let imported = import_all(
        r#"{ "vehicules": [{ "_type_": "Camion", "poids": 3 }, { "_type_": "Velo" }],
             "engins": [{ "_type_": "Camion", "poids": 4 }, { "_type_": "Grue" }] }"#,
    );
    let root = &imported.package.classes[0];
    assert_eq!(root.references[0].type_name, "Vehicule");
    assert_eq!(root.references[1].type_name, "Vehicule");
}

/// The classes of the keys are also named by `_type_`: one then inherits from the other.
#[test]
fn super_classes_named_by_type() {
    import_all(
        r#"{ "vehicules": [{ "_type_": "Camion" }, { "_type_": "Vehicule" }],
             "engins": [{ "_type_": "Camion" }, { "_type_": "Engin" }] }"#,
    );
    let imported = import_all(
        r#"{ "camions": [{ "poids": 3 }, { "_type_": "Benne", "poids": 2 }],
             "vehicules": [{ "_type_": "Camion" }, { "_type_": "Benne" }, { "_type_": "Velo" }] }"#,
    );
    assert_eq!(
        class(&imported, "Benne").super_class.as_deref(),
        Some("Camion")
    );
    assert_eq!(
        class(&imported, "Camion").super_class.as_deref(),
        Some("Vehicule")
    );
}

/// Two classes that would inherit from each other: one of the keys is left out.
#[test]
fn inheritance_cycle() {
    let json = r#"{ "a": { "_type_": "B" }, "b": { "_type_": "A" }, "c": 1 }"#;
    let imported = import(json);
    assert_eq!(dropped(&imported), [("b", DropReason::InheritanceCycle)]);
    compile(&imported);
}

/// Scenarios "Entiers et décimaux", "Date-heure sans décalage", "Code qui n'est pas un littéral"
/// and "Nom d'un type de base".
#[test]
fn types_of_attributes() {
    let imported = import_all(
        r#"{ "p": [{ "f": 11, "t": "2026-03-12T10:00:00", "c": "PT100", "date": "LUNDI",
                      "m": "2026-03-12", "grand": 18446744073709551615 },
                    { "f": 11.4, "t": "2026-03-12T10:00:00Z", "c": "BRS-01", "date": "MARDI",
                      "m": "2026-03-12T10:00:00Z", "grand": 1 },
                    { "f": null }] }"#,
    );
    assert_eq!(
        properties(&imported, "P"),
        [
            "f: Float",
            "t: String",
            "c: String",
            "date: Date2",
            "m: String",
            "grand: Float"
        ]
    );
    let imported = import_all(r#"{ "date": { "jour": 1 }, "dates": [{ "date": "LUNDI" }] }"#);
    assert_eq!(imported.package.enums[0].name, "Date3");
}

/// Scenario "Deux statuts sans rapport", and an enum of more than twenty values.
#[test]
fn enums() {
    let imported = import_all(
        r#"{ "pannes": [{ "statut": "OUVERT" }, { "statut": "FERME" }],
             "mailles": [{ "statut": "ACQUISE", "x": 1 }],
             "alertes": [{ "statut": "FERME", "y": 1 }] }"#,
    );
    let enums: Vec<_> = (imported.package.enums.iter())
        .map(|def| (def.name.as_str(), literals(def)))
        .collect();
    assert_eq!(
        enums,
        [
            ("Statut", vec!["OUVERT", "FERME"]),
            ("StatutMaille", vec!["ACQUISE"])
        ]
    );
    // An attribute that has literals of two enums joins them.
    let imported = import_all(
        r#"{ "a": { "s": "UN" }, "b": { "s": "DEUX", "x": 1 },
             "c": [{ "s": "UN" }, { "s": "DEUX", "y": 1 }] }"#,
    );
    assert_eq!(imported.package.enums.len(), 1);

    let codes: Vec<String> = (b'A'..=b'U')
        .map(|c| format!(r#"{{ "c": "X{}" }}"#, c as char))
        .collect();
    let imported = import_all(&format!(r#"{{ "p": [{}] }}"#, codes.join(",")));
    assert_eq!(properties(&imported, "P"), ["c: String"]);
    let imported = import_all(&format!(r#"{{ "p": [{}] }}"#, codes[1..].join(",")));
    assert_eq!(properties(&imported, "P"), ["c: C"]);
}

/// The object of the file has a `_type_`: its class keeps this name.
#[test]
fn root_with_a_type() {
    let imported = import_all(r#"{ "nom": "a", "_type_": "Reseau" }"#);
    assert_eq!(imported.root_class.as_deref(), Some("Reseau"));
    assert_eq!(imported.package("p", "Autre").classes[0].name, "Reseau");
    let imported = import(r#"{ "nom": "a", "_type_": 3 }"#);
    assert_eq!(dropped(&imported), [("_type_", DropReason::TypeName)]);
}

/// Scenario "Fichier sans objet".
#[test]
fn files_refused() {
    for json in ["[1, 2, 3]", "[]", "3", "null", "[{}, 1]"] {
        let result = import_text(json.as_bytes(), "x");
        assert!(
            matches!(result, Err(ImportError::NoObject(FileKind::Data))),
            "{json}"
        );
    }
    let error = import_text("{ \"a\": 1,\n \"b\": }".as_bytes(), "x").expect_err("syntax");
    assert!(error.to_string().contains("line 2"), "{error}");
    let error = import_text("{} {}".as_bytes(), "x").expect_err("trailing");
    assert!(matches!(error, ImportError::Read(_)));

    let keys: Vec<String> = (0..=MAX_ELEMENTS)
        .map(|n| format!(r#""k{n}": 1"#))
        .collect();
    let result = import_text(format!("{{ {} }}", keys.join(",")).as_bytes(), "x");
    assert!(matches!(
        result,
        Err(ImportError::TooManyKeys(FileKind::Data))
    ));

    let error = import_json(&test_file("absent.json")).expect_err("absent");
    assert!(matches!(error, ImportError::Read(SourceError::Io { .. })));
}

/// Scenarios "Liste de textes" and "Listes de nombres et de codes", and the other types: the lists of
/// every object count, those that are empty too.
#[test]
fn lists_of_values() {
    let imported = import_all(
        r#"{ "stations": [
               { "tags": ["cote", "vent"], "seuils": [1, 2], "niveaux": ["JAUNE", "ORANGE"],
                 "revisions": ["2026-01-12"], "pannes": ["2026-01-12T10:00:00Z"], "options": [true],
                 "codes": [1, 2], "niveau": "JAUNE" },
               { "tags": [], "seuils": [2.5], "niveaux": ["ROUGE", "JAUNE"], "pannes": [] } ] }"#,
    );
    assert_eq!(imported.unsure, []);
    assert_eq!(
        properties(&imported, "Station"),
        [
            "tags: String*",
            "seuils: Float*",
            "niveaux: Niveaux*",
            "revisions: Date*",
            "pannes: DateTime*",
            "options: Boolean*",
            "codes: Int*",
            "niveau: Niveau"
        ]
    );
    let attributes = &class(&imported, "Station").attributes;
    assert!(attributes.iter().all(|a| a.lower_bound == 0 && !a.unique));
    assert_eq!(
        literals(&imported.package.enums[0]),
        ["JAUNE", "ORANGE", "ROUGE"]
    );
    // A list of values has no class.
    assert_eq!(class_names(&imported), ["Station"]);

    // Beyond twenty literals, they are texts.
    let codes: Vec<String> = (b'A'..=b'U')
        .map(|c| format!("\"X{}\"", c as char))
        .collect();
    let imported = import_all(&format!(r#"{{ "p": {{ "c": [{}] }} }}"#, codes.join(",")));
    assert_eq!(properties(&imported, "P"), ["c: String*"]);
}

/// A property that each subclass has, as a list in one of them only, is not that of the super class.
#[test]
fn list_in_one_subclass() {
    let imported = import_all(
        r#"{ "capteurs": [ { "_type_": "Girouette", "nom": "a", "codes": ["x1"] },
                          { "_type_": "Pluviometre", "nom": "b", "codes": "x1" } ] }"#,
    );
    assert_eq!(properties(&imported, "Capteur"), ["nom: String"]);
    assert_eq!(properties(&imported, "Girouette"), ["codes: String*"]);
    assert_eq!(properties(&imported, "Pluviometre"), ["codes: String"]);
}

/// Scenarios "Liste de listes", "Élément nul", "Liste ou valeur seule" and "Nombre ou texte", and
/// the other reasons.
#[test]
fn keys_left_out() {
    let imported = import(
        r#"{ "stations": [
               { "tags": "cote", "numero": 12, "a.b": 1, "wind-speed": 2, "nom": "a",
                 "contour": [[1.0, 2.0], [3.0, 4.0]], "seuils": [1.5, null], "q": { "_type_": "a b" },
                 "r": { "x": 1 }, "r": { "x": 2 } },
               { "tags": ["cote", "vent"], "numero": "12 bis", "mixte": [{ "z": 1 }, 3],
                 "valeurs": [1, "a"], "trous": [{ "z": 1 }, null], "seuils": [3] } ] }"#,
    );
    assert_eq!(
        dropped(&imported),
        [
            ("stations.tags", DropReason::MixedKinds),
            ("stations.numero", DropReason::MixedKinds),
            ("stations.a.b", DropReason::KeyName),
            ("stations.wind-speed", DropReason::KeyName),
            ("stations.contour", DropReason::NestedLists),
            ("stations.seuils", DropReason::NullElement),
            ("stations.q", DropReason::TypeName),
            ("stations.r", DropReason::Repeated),
            ("stations.mixte", DropReason::MixedKinds),
            ("stations.valeurs", DropReason::MixedKinds),
            ("stations.trous", DropReason::MixedKinds),
        ]
    );
    // What only a key left out would use is not in the model.
    assert_eq!(class_names(&imported), ["Station"]);
    assert_eq!(properties(&imported, "Station"), ["nom: String"]);
    compile(&imported);
}

/// A key repeated is left out whatever it holds: only one of its values could be kept.
#[test]
fn repeated_keys() {
    let imported = import(
        r#"{ "stations": [ { "nom": "a", "nom": "b", "l": [{ "x": 1 }], "l": [], "code": 1 } ] }"#,
    );
    let expected = ["stations.nom", "stations.l"].map(|path| (path, DropReason::Repeated));
    assert_eq!(dropped(&imported), expected);
}

/// Keys with accents that hold objects.
#[test]
fn accented_keys() {
    let imported = import(
        r#"{ "état": { "x": 1 }, "équipements": [{ "x": 1 }], "point_élevé": { "x": 1 }, "à": [] }"#,
    );
    let expected = ["état", "équipements", "point_élevé", "à"];
    assert_eq!(
        dropped(&imported),
        expected.map(|path| (path, DropReason::KeyName))
    );
}

/// A key left out of a class stays in another one of the same shape.
#[test]
fn key_left_out_of_one_class() {
    let imported = import(
        r#"{ "bornes": [{ "x": 1, "y": 1 }, { "x": 1, "y": "t" }], "sommets": [{ "x": 1, "y": 2 }] }"#,
    );
    assert_eq!(dropped(&imported), [("bornes.y", DropReason::MixedKinds)]);
    assert_eq!(properties(&imported, "Borne"), ["x: Int"]);
    assert_eq!(properties(&imported, "Sommet"), ["x: Int", "y: Int"]);
}

/// Scenario "Clé toujours nulle", and a list always empty.
#[test]
fn keys_to_check() {
    let imported = import_all(r#"{ "stations": [{ "remarque": null, "pannes": [] }] }"#);
    assert_eq!(
        properties(&imported, "Station"),
        ["remarque: String", "pannes: Panne*"]
    );
    let unsure: Vec<_> = (imported.unsure.iter())
        .map(|unsure| (unsure.path.as_str(), unsure.doubt))
        .collect();
    assert_eq!(
        unsure,
        [
            ("stations.remarque", Doubt::Null),
            ("stations.pannes", Doubt::EmptyList)
        ]
    );
}

#[test]
fn names_proposed() {
    let file = PathBuf::from("x/reseau-exemple.json");
    assert_eq!(package_name(&file), "reseau_exemple");
    assert_eq!(root_name(&import("{}"), &file), "ReseauExemple");
    assert_eq!(package_name(&PathBuf::from("2026 été.json")), "_2026_t");
    assert_eq!(class_name("point_haut", false), "PointHaut");
    assert_eq!(class_name("zones", true), "Zone");
    assert_eq!(class_name("_", false), "_");
    let imported = import(r#"{ "stations": [{ "etat": "BON" }] }"#);
    for name in ["Station", "Etat", "Date"] {
        assert!(imported.is_taken(name), "{name}");
    }
    assert!(!imported.is_taken("Reseau"));
}

/// The names accepted are those that the metamodel accepts.
#[test]
fn identifiers_are_those_of_the_metamodel() {
    let metamodel = include_str!("../../../ortelia-model/builtin/metamodel.model.json");
    assert!(metamodel.contains(r#""pattern": "^[A-Za-z_][A-Za-z0-9_]*$""#));
    for (name, valid) in [
        ("a", true),
        ("_1", true),
        ("1a", false),
        ("é", false),
        ("a-b", false),
        ("", false),
    ] {
        assert_eq!(is_identifier(name), valid, "{name}");
    }
}

/// Scenario "Journal d'une déduction".
#[test]
fn log_without_data() {
    let folder = tempfile::tempdir().expect("folder");
    let file = folder.path().join("f.json");
    std::fs::write(&file, r#"{ "secret": "CONFIDENTIEL", "autre": ["CACHE"] }"#).expect("write");
    let _lock = lock();
    let buffer = SharedBuffer::default();
    let writer = buffer.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(move || writer.clone())
        .with_ansi(false)
        .finish();
    let imported = tracing::subscriber::with_default(subscriber, || import_json(&file));
    imported.expect("a model");
    let log = String::from_utf8(buffer.0.lock().expect("log").clone()).expect("UTF-8");
    assert!(log.contains("classes=1"), "{log}");
    assert!(
        !log.contains("secret") && !log.contains("CONFIDENTIEL"),
        "{log}"
    );
}

/// Files at random, with few names so that they meet: each model compiles, and reads its file
/// when nothing was left out.
#[test]
fn models_read_their_file() {
    let mut whole = 0;
    for seed in 0..4000 {
        let mut random = fastrand::Rng::with_seed(seed);
        let mut json = String::new();
        let mixed = seed % 4 == 0;
        write_object(&mut random, &mut json, 0, mixed);
        let imported = import(&json);
        if imported.dropped.is_empty() {
            whole += 1;
            read_again(&imported, json.as_bytes());
        } else {
            compile(&imported);
        }
    }
    assert!(whole > 1000, "{whole}");
}

/// Writes an object whose keys have a fixed kind each, unless `mixed`.
fn write_object(random: &mut fastrand::Rng, json: &mut String, depth: usize, mixed: bool) {
    json.push('{');
    let mut keys = vec![
        "n", "t", "e", "d", "v", "as", "bs", "cs", "a", "b", "ns", "es", "ts",
    ];
    random.shuffle(&mut keys);
    keys.truncate(random.usize(0..=5));
    let mut entries: Vec<String> = Vec::new();
    for key in keys {
        let kind = if mixed && random.u8(0..20) == 0 {
            "n"
        } else {
            key
        };
        let value = match kind {
            "n" => ["1", "2.5", "null"][random.usize(0..3)].to_owned(),
            "t" => ["\"x y\"", "\"\"", "\"AB\""][random.usize(0..3)].to_owned(),
            "e" => ["\"UN\"", "\"DEUX\"", "\"TROIS\""][random.usize(0..3)].to_owned(),
            "d" => ["\"2026-01-02\"", "\"2026-01-02T00:00:00Z\""][random.usize(0..2)].to_owned(),
            "v" => "true".to_owned(),
            "ns" => ["[1, 2.5]", "[3]", "[]"][random.usize(0..3)].to_owned(),
            "es" => ["[\"UN\", \"DEUX\"]", "[\"TROIS\"]", "null"][random.usize(0..3)].to_owned(),
            "ts" => {
                ["[\"x y\", \"2026-01-02\"]", "[\"2026-01-02\"]"][random.usize(0..2)].to_owned()
            }
            _ if depth > 3 => "null".to_owned(),
            "a" | "b" => {
                let mut value = String::new();
                write_object(random, &mut value, depth + 1, mixed);
                value
            }
            _ => {
                let mut value = "[".to_owned();
                for index in 0..random.usize(0..4) {
                    if index > 0 {
                        value.push(',');
                    }
                    write_object(random, &mut value, depth + 1, mixed);
                }
                value.push(']');
                value
            }
        };
        entries.push(format!("\"{key}\": {value}"));
    }
    if depth > 0 && random.u8(0..3) == 0 {
        let name = ["X", "Y", "Z", "A", "B"][random.usize(0..5)];
        let at = random.usize(0..=entries.len());
        entries.insert(at, format!("\"_type_\": \"{name}\""));
    }
    json.push_str(&entries.join(", "));
    json.push('}');
}
