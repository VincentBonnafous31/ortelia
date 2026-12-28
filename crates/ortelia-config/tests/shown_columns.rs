//! Tests of the key `columns` of a widget `ContentTable` (specification `app-config`).

use std::sync::Arc;

use ortelia_config::{
    AppFile, CheckedApp, CheckedContentWidget, CheckedElement, ConfigError, ShownColumnFault,
};
use ortelia_model::metamodel::{Model, ModelFile};
use ortelia_model::validation::Feature;
use serde_json::{Value, json};

/// A page of blocks of two classes: `rang` is a property of each of them, `nom` is inherited,
/// and `note` and `cible` are of one of them.
const MODEL: &str = r#"{ "formatVersion": "0.10", "packages": [ { "name": "p", "classes": [
    { "name": "Page", "references": [
        { "name": "blocs", "type": "Bloc", "upperBound": -1 } ] },
    { "name": "Bloc", "abstract": true, "attributes": [
        { "name": "nom", "type": "String", "identifier": true } ] },
    { "name": "Titre", "superClass": "Bloc", "attributes": [
        { "name": "rang", "type": "Int" } ] },
    { "name": "Note", "superClass": "Bloc", "attributes": [
        { "name": "rang", "type": "Int" }, { "name": "note", "type": "String" } ],
      "references": [
        { "name": "cible", "type": "Titre", "containment": false },
        { "name": "detail", "type": "Titre" },
        { "name": "textes", "type": "Texte", "upperBound": -1 } ] },
    { "name": "Texte", "attributes": [ { "name": "texte", "type": "String" } ],
      "references": [
        { "name": "titre", "type": "Titre", "containment": false } ] } ] } ] }"#;

fn model() -> Arc<Model> {
    let file = ModelFile::parse(MODEL).expect("parse");
    Arc::new(Model::compile(&[file]).expect("compile"))
}

fn application(presentations: Vec<Value>) -> Value {
    json!({ "formatVersion": "0.46", "id": "a", "name": "A", "icons": {}, "actions": {},
        "labels": { "languages": [ { "code": "fr" } ] },
        "model": { "file": "m.model.json", "root": "Page" },
        "presentations": { "items": presentations },
        "window": { "content": { "_type_": "View", "id": "v", "widget": { "_type_": "Form" } } } })
}

/// Checks the table of the blocks of a page, with the columns `names`, and the form of a note that
/// `form` declares.
fn check(
    names: &[&str],
    form: Option<Value>,
) -> Result<(CheckedApp, Arc<Model>), Vec<ConfigError>> {
    let columns: Vec<Value> = names.iter().map(|name| json!({ "path": name })).collect();
    let mut presentations = vec![json!({ "class": "Page", "form": { "elements": [
        { "_type_": "Field", "path": "blocs",
          "widget": { "_type_": "ContentTable", "columns": columns } } ] } })];
    presentations.extend(form.map(|form| json!({ "class": "Note", "form": form })));
    let app = application(presentations);
    let model = model();
    let checked = AppFile::parse(&app.to_string())
        .unwrap_or_else(|e| panic!("{e}"))
        .check(&model)?;
    Ok((checked, model))
}

fn refused(names: &[&str], form: Option<Value>) -> ShownColumnFault {
    let errors = check(names, form).expect_err("refused");
    let [
        ConfigError::ContentShownColumn {
            class,
            location,
            path,
            fault,
        },
    ] = &errors[..]
    else {
        panic!("{errors:?}")
    };
    assert_eq!(
        (class.as_str(), location.as_str(), path.as_str()),
        ("Page", "form.elements[0]", "blocs")
    );
    assert!(errors[0].to_string().contains("`blocs`"), "{}", errors[0]);
    fault.clone()
}

/// Scenario "Colonnes connues": the property of each class that has one of this name, in the order
/// of the list. An empty list is an absent one.
#[test]
fn columns_chosen() {
    let columns = |names: &[&str]| {
        let (checked, model) = check(names, None).expect("accepted");
        let page = model.find_class("Page").expect("Page");
        let form = checked.presentations()[&page].form.as_ref().expect("form");
        let [CheckedElement::Content(content)] = &form.elements[..] else {
            panic!("{form:?}")
        };
        let CheckedContentWidget::Table { columns, .. } = &content.widget else {
            panic!("{content:?}")
        };
        (columns.clone(), model)
    };
    let (found, model) = columns(&["rang", "nom", "cible"]);
    let class = |name: &str| model.class(model.find_class(name).expect("a class"));
    let attribute =
        |of: &str, name: &str| Feature::Attribute(class(of).attribute(name).expect("attribute"));
    let link = class("Note").reference("cible").expect("a reference");
    assert_eq!(
        found,
        [
            vec![attribute("Titre", "rang"), attribute("Note", "rang")],
            vec![attribute("Bloc", "nom")],
            vec![Feature::Reference(link)],
        ]
    );
    assert_eq!(columns(&[]).0, Vec::<Vec<Feature>>::new());
}

/// Scenarios "Nom inconnu", "Référence de contenance", "Colonne en double" and "Propriété sans
/// champ". Scenario "Avec une ligne par objet désigné": see the places of the errors.
#[test]
fn columns_refused() {
    let unknown = |column: &str| ShownColumnFault::Unknown {
        column: column.into(),
    };
    assert_eq!(refused(&["nom", "noms"], None), unknown("noms"));
    assert_eq!(refused(&["detail"], None), unknown("detail"));
    assert_eq!(
        refused(&["nom", "rang", "nom"], None),
        ShownColumnFault::Duplicate {
            column: "nom".into()
        }
    );
    let form = json!({ "elements": [ { "_type_": "Group", "elements": [
        { "_type_": "Field", "path": "note" } ] } ] });
    check(&["nom", "note"], Some(form.clone())).expect("in a group");
    assert_eq!(
        refused(&["nom", "cible"], Some(form)),
        ShownColumnFault::NotShown {
            column: "cible".into()
        }
    );
}

/// Scenarios "Contenu en colonnes" and "Liste montrée autrement".
#[test]
fn content_in_columns_chosen() {
    let form = |widget: Value| {
        json!({ "elements": [ { "_type_": "Field", "path": "note" },
            { "_type_": "Field", "path": "textes", "widget": widget } ] })
    };
    let columns = json!({ "_type_": "ContentColumns", "by": "titre", "value": "texte" });
    check(&["textes", "note"], Some(form(columns))).expect("accepted");
    let not_shown = ShownColumnFault::NotShown {
        column: "textes".into(),
    };
    assert_eq!(refused(&["textes"], None), not_shown);
    let table = json!({ "_type_": "ContentTable" });
    assert_eq!(refused(&["textes"], Some(form(table))), not_shown);
}

/// Scenario "Liste montrée deux fois": the columns of a list are the same in all its fields.
#[test]
fn list_shown_twice() {
    let field = |widget: Value| json!({ "_type_": "Field", "path": "blocs", "widget": widget });
    let errors = |second: Value| {
        let first = json!({ "_type_": "ContentTable", "columns": [ { "path": "nom" } ] });
        let app = application(vec![json!({ "class": "Page", "form": { "elements": [
            field(first), { "_type_": "Group", "elements": [ field(second) ] } ] } })]);
        AppFile::parse(&app.to_string())
            .expect("parse")
            .check(&model())
            .expect_err("refused")
    };
    let twice = |errors: &[ConfigError]| -> Vec<String> {
        (errors.iter())
            .map(|error| match error {
                ConfigError::ContentShownColumn {
                    location,
                    fault: ShownColumnFault::ListShownTwice,
                    ..
                } => location.clone(),
                other => panic!("{other}"),
            })
            .collect()
    };
    assert_eq!(
        twice(&errors(json!({ "_type_": "ContentTable" }))),
        ["form.elements[0]"]
    );
    let columns = json!({ "_type_": "ContentTable", "columns": [ { "path": "rang" } ] });
    assert_eq!(
        twice(&errors(columns)),
        ["form.elements[0]", "form.elements[1].elements[0]"]
    );
}
