//! Tests of the three formats of an export (specification `table-export`), without a table.

use ortelia_model::metamodel::{AttrType, ModelFile};

use super::*;

/// A list of an abstract class, and one of a class without subclass.
fn model() -> Model {
    let file = ModelFile::parse(
        r#"{ "formatVersion": "0.11", "packages": [ { "name": "p", "classes": [
            { "name": "Racine", "references": [
                { "name": "interventions", "type": "Intervention", "upperBound": -1 },
                { "name": "personnes", "type": "Personne", "upperBound": -1 } ] },
            { "name": "Intervention", "abstract": true },
            { "name": "Panne", "superClass": "Intervention" },
            { "name": "Personne", "attributes": [ { "name": "etat", "type": "Etat" } ] } ],
          "enums": [ { "name": "Etat", "literals": [ { "name": "actif" }, { "name": "parti" } ] } ]
        } ] }"#,
    )
    .expect("parse");
    Model::compile(&[file]).expect("compile")
}

fn list(model: &Model, name: &str) -> RefId {
    let root = model.class_id("Racine").expect("Racine");
    model.class(root).reference(name).expect("a list")
}

fn names(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

/// The text written by `write`.
fn written(write: impl FnOnce(&mut Vec<u8>) -> io::Result<()>) -> String {
    let mut bytes = Vec::new();
    write(&mut bytes).expect("written");
    String::from_utf8(bytes).expect("UTF-8")
}

fn csv(separator: char, headers: &[&str], rows: &[&[&str]]) -> String {
    let rows = rows.iter().map(|row| row.iter());
    written(|writer| write_csv(writer, separator, headers.iter(), rows))
}

/// Scenarios "Cellule entre guillemets" and "Virgule partout"; the mark, the ends of lines.
#[test]
fn cells_of_a_csv() {
    assert_eq!(
        csv(';', &["Nom", "Note"], &[&["Dupont", "Dit \"Jo\" ; absent"]]),
        "\u{feff}Nom;Note\r\nDupont;\"Dit \"\"Jo\"\" ; absent\"\r\n"
    );
    assert_eq!(
        csv(',', &["a;b"], &[&["1,68"], &["deux\nlignes"], &[""]]),
        "\u{feff}a;b\r\n\"1,68\"\r\n\"deux\nlignes\"\r\n\r\n"
    );
    assert_eq!(
        csv('\t', &["a", "b"], &[&["1;2", "3,4"]]),
        "\u{feff}a\tb\r\n1;2\t3,4\r\n"
    );
}

/// Scenario "Personne en JSON": raw values, the absent ones left out; no type, known by the list.
#[test]
fn values_in_json() {
    let model = model();
    let person = model.class_id("Personne").expect("Personne");
    let state = model.class(person).attributes()[0].attr_type();
    let names = names(&[
        "nom", "taille", "né", "etat", "contact", "amis", "chef", "rang",
    ]);
    let records = Records {
        model: &model,
        list: list(&model, "personnes"),
        names: &names,
    };
    let values = vec![
        Some(Exported::Value(AttrType::String, Value::Str("Du \"pont\""))),
        Some(Exported::Value(AttrType::Float, Value::Float(1.68))),
        Some(Exported::Value(
            AttrType::Date,
            Value::Date("1985-03-14".parse().expect("a date")),
        )),
        Some(Exported::Value(state, Value::Enum(1))),
        None,
        Some(Exported::Names(vec!["a".to_owned(), "b".to_owned()])),
        None,
        Some(Exported::Value(AttrType::Int, Value::Int(-3))),
    ];
    let row = Record {
        class: person,
        values,
    };
    let text = written(|writer| records.write_json(writer, [row].into_iter()));
    assert_eq!(
        text,
        r#"[
  {
    "nom": "Du \"pont\"",
    "taille": 1.68,
    "né": "1985-03-14",
    "etat": "parti",
    "amis": [
      "a",
      "b"
    ],
    "rang": -3
  }
]
"#
    );
    let empty = written(|writer| records.write_json(writer, std::iter::empty()));
    assert_eq!(empty, "[]\n");
}

/// Scenarios "Colonnes d'un conteneur", "Interventions en XML", "Texte protégé" and "Nom refusé
/// par XML".
#[test]
fn a_failure_in_both() {
    let model = model();
    let names = names(&["Station", "Station.nom", "2e prénom", "note", "liens"]);
    let records = Records {
        model: &model,
        list: list(&model, "interventions"),
        names: &names,
    };
    let row = || {
        let values = vec![
            Some(Exported::Text("CEV-01 Aigoual".to_owned())),
            Some(Exported::Value(AttrType::String, Value::Str("Aigoual"))),
            Some(Exported::Value(AttrType::Boolean, Value::Bool(true))),
            Some(Exported::Value(
                AttrType::String,
                Value::Str("a < b & c\r\n\u{1}"),
            )),
            Some(Exported::Names(vec!["x".to_owned(), "y".to_owned()])),
        ];
        let class = model.class_id("Panne").expect("Panne");
        [Record { class, values }].into_iter()
    };
    let json = written(|writer| records.write_json(writer, row()));
    let start = "[\n  {\n    \"_type_\": \"Panne\",\n    \"Station\": \"CEV-01 Aigoual\",\n    \
                 \"Station.nom\": \"Aigoual\",\n";
    assert!(json.starts_with(start), "{json}");
    assert_eq!(
        written(|writer| records.write_xml(writer, row())),
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <interventions>\n  \
           <Panne>\n    \
             <Station>CEV-01 Aigoual</Station>\n    \
             <Station.nom>Aigoual</Station.nom>\n    \
             <_2e_prénom>true</_2e_prénom>\n    \
             <note>a &lt; b &amp; c&#13;\n\u{fffd}</note>\n    \
             <liens>x</liens>\n    \
             <liens>y</liens>\n  \
           </Panne>\n\
         </interventions>\n"
    );
}

#[test]
fn names_of_xml() {
    for (name, expected) in [
        ("nom", "nom"),
        ("Station.nom", "Station.nom"),
        ("p:nom", "p_nom"),
        ("-a", "_-a"),
        ("été 2026", "été_2026"),
    ] {
        assert_eq!(xml_name(name), expected);
    }
}
