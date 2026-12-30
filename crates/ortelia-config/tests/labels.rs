//! Tests of the labels of `app.json` (specification `labels`): the labels of the elements of the
//! model, and the texts cited by their keys.

mod common;

use std::sync::Arc;

use common::{check_with, compile, directory_model, test_file};
use ortelia_config::{AppFile, CheckedApp, ConfigError, ConfigWarning};
use ortelia_model::elements::Element;
use ortelia_model::metamodel::{ClassId, Model};
use serde_json::{Value, json};

/// The warnings of the check, without their places.
fn warnings(app: &CheckedApp) -> Vec<ConfigWarning> {
    app.warnings.iter().map(|w| w.what.clone()).collect()
}

fn directory() -> Value {
    serde_json::from_str(&test_file("annuaire/app.json")).expect("JSON")
}

/// A model where `Employe` inherits from `Personne`.
fn inherited_model() -> Arc<Model> {
    compile(
        r#"{ "formatVersion": "0.10", "packages": [ { "name": "p", "classes": [
            { "name": "Racine", "references": [ { "name": "annuaire", "type": "Annuaire" } ] },
            { "name": "Annuaire", "references": [
                { "name": "personnes", "type": "Personne", "upperBound": -1 } ] },
            { "name": "Personne", "attributes": [ { "name": "nom", "type": "String" } ] },
            { "name": "Employe", "superClass": "Personne" } ] } ] }"#,
    )
}

/// An application of languages `fr` and `en` with the labels `labels`, whose window shows the
/// table of `/annuaire/personnes`.
fn app(labels: Value) -> Value {
    json!({ "formatVersion": "0.61", "id": "a", "name": "A", "presentations": {}, "icons": {}, "styles": {}, "actions": {},
        "labels": { "languages": [ { "code": "fr" }, { "code": "en" } ], "items": labels },
        "model": { "file": "m.model.json", "root": "Racine" },
        "window": { "content": { "_type_": "View", "id": "v",
            "widget": { "_type_": "Table", "data": "/annuaire/personnes" } } } })
}

/// The label of `element`, with its texts by language.
fn element(element: &str, texts: &[(&str, &str)]) -> Value {
    json!({ "_type_": "ElementLabel", "element": element, "texts": texts_of(texts) })
}

/// The same, for a subclass.
fn element_for(class: &str, name: &str, texts: &[(&str, &str)]) -> Value {
    let mut label = element(name, texts);
    label["class"] = json!(class);
    label
}

/// The text of key `key`, by language.
fn text(key: &str, texts: &[(&str, &str)]) -> Value {
    json!({ "_type_": "TextLabel", "key": key, "texts": texts_of(texts) })
}

fn texts_of(texts: &[(&str, &str)]) -> Value {
    (texts.iter())
        .map(|(lang, text)| json!({ "lang": lang, "text": text }))
        .collect()
}

/// The application checked against `model`.
fn checked(labels: Value, model: &Model) -> CheckedApp {
    check_with(&app(labels), model).expect("check")
}

/// The errors of the labels `labels`, against the model of the directory.
fn errors(labels: Value) -> Vec<ConfigError> {
    check_with(&app(labels), &directory_model()).expect_err("errors")
}

/// Asserts that the message of `error` cites each of `parts`, in back quotes.
fn assert_cites(message: &str, parts: &[&str]) {
    for part in parts {
        assert!(message.contains(&format!("`{part}`")), "{part}: {message}");
    }
}

/// The attribute `name` that the class `class` of `model` declares.
fn attribute(model: &Model, class: &str, name: &str) -> Element {
    let class = model.find_class(class).expect("class");
    Element::Attribute(model.class(class).attribute(name).expect("attribute"))
}

/// The literal `index` of the enum `name`.
fn literal(model: &Model, name: &str, index: u32) -> Element {
    Element::Literal(model.find_enum(name).expect("enum"), index)
}

// --- Reading ---

/// Scenario "Libellés de l'annuaire": no warning either (scenario "Textes cités").
#[test]
fn labels_of_the_directory() {
    let model = directory_model();
    let checked = check_with(&directory(), &model).expect("check");
    assert_eq!(checked.languages, ["fr", "en"]);
    assert_eq!(checked.warnings, []);
    let nom = attribute(&model, "Personne", "nom");
    assert_eq!(checked.labels.element("fr", nom, None), Some("Nom"));
    assert_eq!(checked.labels.element("en", nom, None), Some("Last name"));
    assert_eq!(checked.labels.element("de", nom, None), None);
    assert_eq!(
        checked.labels.text("en", "personne-identite"),
        Some("Identity")
    );
    assert_eq!(
        checked.labels.text("en", "annuaire-titre"),
        Some("Directory")
    );
    // A key and a name of element are two different things.
    assert_eq!(checked.labels.text("fr", "Personne.nom"), None);
}

/// Scenarios "Genre inconnu" and "Ancienne forme".
#[test]
fn unknown_kind_of_label() {
    let parse = |labels| {
        let error = AppFile::parse(&app(labels).to_string()).expect_err("refused");
        error.to_string()
    };
    assert_cites(
        &parse(json!([ { "_type_": "Label", "key": "a", "texts": [] } ])),
        &["Label"],
    );
    assert_cites(
        &parse(json!([ { "lang": "fr", "entries": [] } ])),
        &["_type_"],
    );
}

// --- Languages ---

/// Scenario "Langue absente de la liste".
#[test]
fn undeclared_language() {
    let errors = errors(json!([element(
        "Personne.nom",
        &[("fr", "Nom"), ("de", "Name")]
    )]));
    let expected = ConfigError::UndeclaredLabelLanguage {
        lang: "de".into(),
        label: "Personne.nom".into(),
    };
    assert_eq!(errors, [expected]);
    assert_cites(&errors[0].to_string(), &["Personne.nom", "de"]);
}

/// Scenario "Même langue dans plusieurs libellés": a single error, with the first label.
#[test]
fn language_taken_away() {
    let mut app = directory();
    app["labels"]["languages"] = json!([ { "code": "fr" } ]);
    let errors = check_with(&app, &directory_model()).expect_err("errors");
    let expected = ConfigError::UndeclaredLabelLanguage {
        lang: "en".into(),
        label: "annuaire-titre".into(),
    };
    assert_eq!(errors, [expected]);
}

// --- Duplicates ---

/// Scenarios "Doublon" and "Même élément sous deux noms": a warning, and the first label is kept,
/// for every language.
#[test]
fn element_labelled_twice() {
    let model = directory_model();
    for name in ["Personne.nom", "annuaire.Personne.nom"] {
        let labels = json!([
            element("Personne.nom", &[("fr", "Nom")]),
            element(name, &[("fr", "Autre"), ("en", "Name")]),
        ]);
        let found = checked(labels, &model);
        let expected = ConfigWarning::DuplicateElementLabel {
            element: name.into(),
        };
        assert_eq!(warnings(&found), [expected]);
        assert_cites(&found.warnings[0].to_string(), &[name]);
        let nom = attribute(&model, "Personne", "nom");
        assert_eq!(found.labels.element("fr", nom, None), Some("Nom"));
        assert_eq!(found.labels.element("en", nom, None), None);
    }
}

/// Scenario "Doublon né d'un changement du modèle": the homonym of a class deleted, an ambiguous
/// label comes to name the class that another one names; the application still opens.
#[test]
fn duplicate_by_a_change_of_the_model() {
    let model = |homonym: &str| {
        compile(&format!(
            r#"{{ "formatVersion": "0.10", "packages": [
                {{ "name": "annuaire", "classes": [
                    {{ "name": "Racine", "references": [
                        {{ "name": "annuaire", "type": "Annuaire" }} ] }},
                    {{ "name": "Annuaire", "references": [ {{ "name": "personnes",
                        "type": "rh.Personne", "upperBound": -1 }} ] }} {homonym} ] }},
                {{ "name": "rh", "classes": [ {{ "name": "Personne" }} ] }} ] }}"#
        ))
    };
    let labels = json!([
        element("rh.Personne", &[("fr", "Salarié")]),
        element("Personne", &[("fr", "Personne")]),
    ]);
    let before = checked(labels.clone(), &model(r#", { "name": "Personne" }"#));
    assert!(
        matches!(
            &warnings(&before)[..],
            [ConfigWarning::AmbiguousElementLabel { .. }]
        ),
        "{:?}",
        before.warnings
    );
    let model = model("");
    let after = checked(labels, &model);
    let element = "Personne".to_owned();
    assert_eq!(
        warnings(&after),
        [ConfigWarning::DuplicateElementLabel { element }]
    );
    let class = Element::Class(model.class_id("Personne").expect("Personne"));
    assert_eq!(after.labels.element("fr", class, None), Some("Salarié"));
}

/// The labels of an attribute for the class that declares it and for a subclass are two labels;
/// the declaring class, named by `class`, gives the label without `class`.
#[test]
fn labels_of_an_attribute_for_two_classes() {
    let model = inherited_model();
    let labels = json!([
        element("Personne.nom", &[("fr", "Nom")]),
        element_for("Employe", "Personne.nom", &[("fr", "Nom d'usage")]),
    ]);
    let found = checked(labels, &model);
    assert!(
        !(found.warnings.iter())
            .any(|w| matches!(w.what, ConfigWarning::UnknownElementLabel { .. })),
        "{:?}",
        found.warnings
    );
    let nom = attribute(&model, "Personne", "nom");
    let employe: ClassId = model.class_id("Employe").expect("Employe");
    assert_eq!(found.labels.element("fr", nom, None), Some("Nom"));
    assert_eq!(
        found.labels.element("fr", nom, Some(employe)),
        Some("Nom d'usage")
    );

    let labels = json!([
        element("Personne.nom", &[("fr", "Nom")]),
        element_for("Personne", "Personne.nom", &[("fr", "Nom")]),
    ]);
    let warnings = warnings(&checked(labels, &model));
    assert!(
        matches!(&warnings[..], [ConfigWarning::DuplicateElementLabel { .. }]),
        "{warnings:?}"
    );
}

/// Scenario "Deux textes de même clé".
#[test]
fn text_twice() {
    let errors = errors(json!([
        text("annuaire-titre", &[("fr", "Annuaire")]),
        text("annuaire-titre", &[("en", "Directory")]),
    ]));
    let expected = ConfigError::DuplicateText {
        key: "annuaire-titre".into(),
    };
    assert_eq!(errors, [expected]);
    assert_cites(&errors[0].to_string(), &["annuaire-titre"]);
}

/// Scenario "Langue répétée dans un libellé": once, even for a third text.
#[test]
fn language_twice_in_a_label() {
    let errors = errors(json!([element(
        "Personne.nom",
        &[("fr", "Nom"), ("fr", "Nom 2"), ("fr", "Nom 3")]
    )]));
    let expected = ConfigError::DuplicateLabelLanguage {
        label: "Personne.nom".into(),
        lang: "fr".into(),
    };
    assert_eq!(errors, [expected]);
    assert_cites(&errors[0].to_string(), &["Personne.nom", "fr"]);
}

// --- Labels of the elements ---

/// Scenario "Libellé d'un littéral", and the label of a class.
#[test]
fn literal_and_class() {
    let model = directory_model();
    let labels = json!([
        element("Personne", &[("fr", "Personne")]),
        element("SituationFamiliale.MARIE", &[("fr", "Marié(e)")]),
    ]);
    let found = checked(labels, &model);
    assert_eq!(found.warnings, []);
    let personne = Element::Class(model.class_id("Personne").expect("Personne"));
    assert_eq!(found.labels.element("fr", personne, None), Some("Personne"));
    let literals = model.enum_type(model.find_enum("SituationFamiliale").expect("enum"));
    let marie = (literals.literals().iter()).position(|l| l == "MARIE");
    let marie = literal(&model, "SituationFamiliale", marie.expect("MARIE") as u32);
    assert_eq!(found.labels.element("fr", marie, None), Some("Marié(e)"));
}

/// Scenarios "Faute de frappe", "Attribut hérité nommé par la sous-classe" and "Classe étrangère
/// à la propriété": a warning per label, whatever the number of its texts. A containment
/// reference (`Annuaire.personnes`) is an element: the label of its content field.
#[test]
fn label_that_names_nothing() {
    let both = [("fr", "x"), ("en", "x")];
    let unknown = |element: &str, class: Option<&str>| ConfigWarning::UnknownElementLabel {
        element: element.into(),
        class: class.map(str::to_owned),
    };
    let found = checked(
        json!([
            element("Personne.nmo", &both),
            element("Personn", &both),
            element("SituationFamiliale.MARIEE", &both),
            element("SituationFamiliale", &both),
            element("Annuaire.personnes", &both),
            element_for("Annuaire", "Personne.nom", &both),
            element_for("Employe", "Personne.nom", &both),
            element_for("Personne", "SituationFamiliale.MARIE", &both),
        ]),
        &directory_model(),
    );
    assert_eq!(
        warnings(&found),
        [
            unknown("Personne.nmo", None),
            unknown("Personn", None),
            unknown("SituationFamiliale.MARIEE", None),
            unknown("SituationFamiliale", None),
            unknown("Personne.nom", Some("Annuaire")),
            unknown("Personne.nom", Some("Employe")),
            unknown("SituationFamiliale.MARIE", Some("Personne")),
        ]
    );
    assert_cites(&found.warnings[0].to_string(), &["Personne.nmo"]);
    assert_cites(
        &found.warnings[4].to_string(),
        &["Personne.nom", "Annuaire"],
    );

    let found = checked(json!([element("Employe.nom", &both)]), &inherited_model());
    assert_eq!(warnings(&found), [unknown("Employe.nom", None)]);
}

/// A model whose packages `annuaire` and `rh` each declare a class `Personne`.
fn homonyms() -> Arc<Model> {
    compile(
        r#"{ "formatVersion": "0.10", "packages": [
            { "name": "annuaire", "classes": [
                { "name": "Racine", "references": [ { "name": "annuaire", "type": "Annuaire" } ] },
                { "name": "Annuaire", "references": [
                    { "name": "personnes", "type": "rh.Personne", "upperBound": -1 } ] },
                { "name": "Personne", "attributes": [ { "name": "nom", "type": "String" } ] } ] },
            { "name": "rh", "classes": [
                { "name": "Personne", "attributes": [
                    { "name": "nom", "type": "String" },
                    { "name": "matricule", "type": "String" } ] } ] } ] }"#,
    )
}

/// Scenario "Nom qualifié".
#[test]
fn qualified_names() {
    let model = homonyms();
    let found = checked(
        json!([
            element("rh.Personne", &[("fr", "Salarié")]),
            element("rh.Personne.nom", &[("fr", "Nom du salarié")]),
            element("annuaire.Personne.nom", &[("fr", "Nom")]),
            // Only one of the two classes declares it.
            element("Personne.matricule", &[("fr", "Matricule")]),
        ]),
        &model,
    );
    assert_eq!(found.warnings, []);
    let label = |element| found.labels.element("fr", element, None);
    let rh = Element::Class(model.find_class("rh.Personne").expect("rh"));
    assert_eq!(label(rh), Some("Salarié"));
    for (class, name, expected) in [
        ("rh.Personne", "nom", "Nom du salarié"),
        ("annuaire.Personne", "nom", "Nom"),
        ("rh.Personne", "matricule", "Matricule"),
    ] {
        assert_eq!(label(attribute(&model, class, name)), Some(expected));
    }
}

/// Scenario "Classe homonyme", and an ambiguous `class`: a warning, the application opens.
#[test]
fn ambiguous_names() {
    let found = checked(
        json!([
            element("Personne.nom", &[("fr", "Nom"), ("en", "Name")]),
            element_for("Personne", "rh.Personne.nom", &[("fr", "Nom")]),
        ]),
        &homonyms(),
    );
    let ambiguous = |name: &str, candidates: [&str; 2]| ConfigWarning::AmbiguousElementLabel {
        name: name.into(),
        candidates: candidates.map(str::to_owned).to_vec(),
    };
    assert_eq!(
        warnings(&found),
        [
            ambiguous("Personne.nom", ["annuaire.Personne.nom", "rh.Personne.nom"]),
            ambiguous("Personne", ["annuaire.Personne", "rh.Personne"]),
        ]
    );
    assert_cites(
        &found.warnings[0].to_string(),
        &["Personne.nom", "annuaire.Personne.nom", "rh.Personne.nom"],
    );
}

// --- Texts ---

/// Scenarios "Clé avec un point" and "Clé avec un tiret"; an empty key.
#[test]
fn point_in_a_key() {
    for key in ["menu.fichier", ""] {
        let errors = errors(json!([text(key, &[("fr", "x")])]));
        assert_eq!(errors, [ConfigError::TextKey { key: key.into() }]);
        assert_cites(&errors[0].to_string(), &[key]);
    }
    checked(
        json!([text("menu-fichier", &[("fr", "x")])]),
        &directory_model(),
    );
}

/// Scenario "Texte sans usage": one warning, not one per language.
#[test]
fn unused_text() {
    let mut app = directory();
    let labels = app["labels"]["items"].as_array_mut().expect("labels");
    labels.push(text("annuaire-ttire", &[("fr", "x"), ("en", "x")]));
    let found = check_with(&app, &directory_model()).expect("check");
    let key = "annuaire-ttire".to_owned();
    assert_eq!(warnings(&found), [ConfigWarning::UnusedText { key }]);
    assert_cites(&found.warnings[0].to_string(), &["annuaire-ttire"]);
}

/// Scenario "Libellé cité" of the prepared filters.
#[test]
fn text_cited_by_a_prepared_filter() {
    let mut app = app(json!([text("nommes", &[("fr", "x"), ("en", "y")])]));
    app["presentations"]["items"] = json!([ { "class": "Personne", "table": { "preparedFilters": [
        { "name": "n", "label": "nommes", "when": { "_type_": "IsSet", "path": "nom" } } ] } } ]);
    let found = check_with(&app, &directory_model()).expect("check");
    assert_eq!(found.warnings, []);
}

/// Scenarios "Titre d'un groupe de formulaire" and "Titre de la fenêtre": the keys of the title
/// of a group, of a fixed text, of the label of a field and of the title of the window are
/// cited; the title taken away, its text is reported.
#[test]
fn texts_cited_by_a_form_and_the_window() {
    let texts = [("fr", "x"), ("en", "y")];
    let mut app = app(json!([
        text("identite", &texts),
        text("aide", &texts),
        text("nom-usage", &texts),
        text("titre", &texts),
    ]));
    app["presentations"]["items"] = json!([ { "class": "Personne", "form": { "elements": [
        { "_type_": "Group", "label": "identite", "elements": [
            { "_type_": "Field", "path": "nom", "label": "nom-usage" } ] },
        { "_type_": "Text", "label": "aide" } ] } } ]);
    app["window"]["title"] = json!("titre");
    let model = directory_model();
    let found = check_with(&app, &model).expect("check");
    assert_eq!(found.warnings, []);
    assert_eq!(found.window.title.as_deref(), Some("titre"));
    assert_eq!(found.labels.text("en", "identite"), Some("y"));

    app["window"]
        .as_object_mut()
        .expect("window")
        .remove("title");
    let found = check_with(&app, &model).expect("check");
    let key = "titre".to_owned();
    assert_eq!(warnings(&found), [ConfigWarning::UnusedText { key }]);
}
