//! Tests of the icon of an object (specification `icons`, requirements « Icône d'un objet » and
//! « Décorations d'une icône »), on the directory and on the model editor with sections written
//! by the tests.

use ortelia_config::{AppFile, CheckedApp, Corner, IconId, SetId};
use ortelia_model::metamodel::{AttrId, Model};
use ortelia_model::store::{ObjectId, Position, Store};
use ortelia_model::value::Value;
use ortelia_service::app::AppContext;
use serde_json::{Value as Json, json};

use super::{IconImage, ObjectIcon, ObjectIcons};
use crate::test_support::{directory, name_of, test_data};

/// The identifier of the icon `id` in `app`.
fn icon(app: &CheckedApp, id: &str) -> IconId {
    IconId(app.icons.iter().position(|i| i.id == id).expect(id))
}

/// The icon `id` alone, without decoration.
fn only(app: &CheckedApp, id: &str) -> Option<ObjectIcon> {
    Some(ObjectIcon {
        icon: Some(IconImage::Declared(icon(app, id))),
        decorations: vec![],
    })
}

/// The icons of the objects of `classes`, with `app`.
fn icons_of(app: &CheckedApp, store: &Store, classes: &[&str]) -> ObjectIcons {
    let model = store.model();
    let classes: Vec<_> = classes
        .iter()
        .map(|c| model.class_id(c).expect("class"))
        .collect();
    ObjectIcons::new(app, model, SetId::DEFAULT, &classes)
}

/// Scenarios "Icône par défaut" and "Classe sans section", on the directory.
#[test]
fn icons_of_the_directory() {
    let context = directory();
    let document = context.document();
    let store = document.store();
    let icons = icons_of(context.app(), store, &["Racine", "Annuaire", "Personne"]);
    let dupont = store
        .descendants(document.root())
        .into_iter()
        .find(|&o| {
            store.model().class(store.class_of(o)).name() == "Personne"
                && name_of(store, o) == "Dupont"
        })
        .expect("Dupont");
    assert_eq!(
        icons.icon(store, dupont, None),
        only(context.app(), "personne")
    );
    assert_eq!(icons.icon(store, document.root(), None), None);
}

/// A class that the widget does not show has no icon, even with a section.
#[test]
fn class_not_shown() {
    let context = directory();
    let document = context.document();
    let store = document.store();
    let annuaire = store
        .descendants(document.root())
        .into_iter()
        .find(|&o| store.model().class(store.class_of(o)).name() == "Annuaire")
        .expect("Annuaire");
    let icons = icons_of(context.app(), store, &["Personne"]);
    assert_eq!(icons.icon(store, annuaire, None), None);
    let icons = icons_of(context.app(), store, &["Annuaire"]);
    assert_eq!(
        icons.icon(store, annuaire, None),
        only(context.app(), "annuaire")
    );
}

/// The application of the model editor, with the icons `ids` and the section `icon` given for
/// the presentation of `class` (and no other section `icon`), checked against `model`. The
/// files of the icons are never read: only the checked application is used.
fn editor_app(model: &Model, ids: &[&str], class: &str, section: Json) -> CheckedApp {
    let mut app: Json =
        serde_json::from_str(&ortelia_service::test_apps::design_text("app.json")).expect("JSON");
    app["icons"]["items"] = ids
        .iter()
        .map(|id| json!({ "id": id, "file": format!("icons/{id}.svg") }))
        .collect();
    let presentations = app["presentations"]["items"]
        .as_array_mut()
        .expect("presentations");
    for presentation in presentations.iter_mut() {
        presentation.as_object_mut().expect("object").remove("icon");
    }
    match presentations.iter_mut().find(|p| p["class"] == class) {
        Some(presentation) => presentation["icon"] = section,
        None => presentations.push(json!({ "class": class, "icon": section })),
    }
    AppFile::parse(&app.to_string())
        .expect("parse")
        .check(model)
        .unwrap_or_else(|errors| panic!("{errors:?}"))
}

fn attr(model: &Model, class: &str, name: &str) -> AttrId {
    let class = model.class_id(class).expect("class");
    model.class(class).attribute(name).expect("attribute")
}

/// The model editor, opened, and the class `Personne` of the model it edits.
fn editor() -> (AppContext, ObjectId) {
    let context = AppContext::open_design(&test_data().join("annuaire/annuaire.model.json"), None)
        .expect("model editor");
    let store = context.document().store();
    let model = store.model();
    let class = model.class_id("Class").unwrap();
    let name = attr(model, "Class", "name");
    let personne = store
        .descendants(context.document().root())
        .into_iter()
        .find(|&o| store.class_of(o) == class && store.get(o, name) == Value::Str("Personne"))
        .expect("Personne");
    (context, personne)
}

/// Sets the attribute `name` of the class `class` of `obj` to `value`, in one transaction.
fn set(context: &mut AppContext, obj: ObjectId, class: &str, name: &str, value: Value<'_>) {
    let attr = attr(context.document().model(), class, name);
    let mut edit = context.document_mut().edit();
    edit.set(obj, attr, value).expect("set");
}

/// The section of `Class` of the scenarios « Première règle vraie » and « Aucune règle vraie ».
fn class_section() -> Json {
    json!({
        "default": "classe",
        "rules": [
            { "when": { "_type_": "Compare", "path": "abstract", "op": "EQ", "value": "true" },
              "icon": "classe-abstraite" },
            { "when": { "_type_": "Not", "condition": { "_type_": "IsSet", "path": "name" } },
              "icon": "classe-sans-nom" }
        ]
    })
}

const CLASS_ICONS: [&str; 3] = ["classe", "classe-abstraite", "classe-sans-nom"];

/// Scenarios "Première règle vraie", "Aucune règle vraie" and "Valeur modifiée": the icon
/// follows the values of the document, and a later rule is reached when the first does not
/// hold.
#[test]
fn first_rule_that_holds() {
    let (mut context, personne) = editor();
    let app = editor_app(
        context.document().model(),
        &CLASS_ICONS,
        "Class",
        class_section(),
    );
    let icons = icons_of(&app, context.document().store(), &["Class"]);
    let icon_of = |context: &AppContext| icons.icon(context.document().store(), personne, None);
    assert_eq!(icon_of(&context), only(&app, "classe"));
    set(
        &mut context,
        personne,
        "Class",
        "abstract",
        Value::Bool(true),
    );
    assert_eq!(icon_of(&context), only(&app, "classe-abstraite"));
    set(
        &mut context,
        personne,
        "Class",
        "abstract",
        Value::Bool(false),
    );
    set(&mut context, personne, "Class", "name", Value::Unset);
    assert_eq!(icon_of(&context), only(&app, "classe-sans-nom"));
}

/// Scenario "Règles sans défaut".
#[test]
fn rules_without_default() {
    let (context, personne) = editor();
    let section = json!({
        "rules": [
            { "when": { "_type_": "Compare", "path": "abstract", "op": "EQ", "value": "true" },
              "icon": "classe-abstraite" }
        ]
    });
    let model = context.document().model();
    let app = editor_app(model, &["classe-abstraite"], "Class", section);
    let store = context.document().store();
    assert_eq!(
        icons_of(&app, store, &["Class"]).icon(store, personne, None),
        None
    );
}

/// New attributes of `Personne`, of the upper bounds `bounds` (`None`: no upper bound).
fn new_attributes(
    context: &mut AppContext,
    personne: ObjectId,
    bounds: &[Option<i64>],
) -> Vec<ObjectId> {
    let model = context.document().model();
    let attributes = model
        .class(model.class_id("Class").unwrap())
        .reference("attributes")
        .unwrap();
    let attribute = model.class_id("Attribute").unwrap();
    let upper = attr(model, "Feature", "upperBound");
    let mut edit = context.document_mut().edit();
    let mut created = Vec::new();
    for bound in bounds {
        let obj = edit
            .create_child(personne, attributes, Position::End, attribute)
            .expect("create");
        if let Some(bound) = bound {
            edit.set(obj, upper, Value::Int(*bound)).expect("set");
        }
        created.push(obj);
    }
    created
}

/// The decoration `multiple` of `Attribute`: `upperBound` -1 or greater than 1.
fn multiple() -> Json {
    json!({
        "when": { "_type_": "Or", "conditions": [
            { "_type_": "Compare", "path": "upperBound", "op": "EQ", "value": "-1" },
            { "_type_": "Compare", "path": "upperBound", "op": "GT", "value": "1" }
        ] },
        "icon": "multiple",
        "corner": "bottomRight"
    })
}

/// Scenarios "Attribut multiple" and "Attribut simple".
#[test]
fn multiple_attribute() {
    let (mut context, personne) = editor();
    let objs = new_attributes(&mut context, personne, &[Some(-1), Some(5), Some(1), None]);
    let section = json!({ "default": "attribut", "decorations": [multiple()] });
    let model = context.document().model();
    let app = editor_app(model, &["attribut", "multiple"], "Attribute", section);
    let store = context.document().store();
    let icons = icons_of(&app, store, &["Attribute"]);
    let decorated = Some(ObjectIcon {
        icon: Some(IconImage::Declared(icon(&app, "attribut"))),
        decorations: vec![(icon(&app, "multiple"), Corner::BottomRight)],
    });
    let shown: Vec<_> = objs.iter().map(|&o| icons.icon(store, o, None)).collect();
    assert_eq!(
        shown,
        [
            decorated.clone(),
            decorated,
            only(&app, "attribut"),
            only(&app, "attribut")
        ]
    );
}

/// Scenario "Deux décorations", in the order of the section; and decorations without an icon
/// by default.
#[test]
fn two_decorations() {
    let (mut context, personne) = editor();
    let objs = new_attributes(&mut context, personne, &[Some(-1), Some(1)]);
    let mut required = multiple();
    required["icon"] = json!("obligatoire");
    required["corner"] = json!("topLeft");
    let section = json!({ "decorations": [multiple(), required] });
    let model = context.document().model();
    let app = editor_app(model, &["multiple", "obligatoire"], "Attribute", section);
    let store = context.document().store();
    let icons = icons_of(&app, store, &["Attribute"]);
    assert_eq!(
        icons.icon(store, objs[0], None),
        Some(ObjectIcon {
            icon: None,
            decorations: vec![
                (icon(&app, "multiple"), Corner::BottomRight),
                (icon(&app, "obligatoire"), Corner::TopLeft),
            ],
        })
    );
    // Neither an icon nor a decoration: nothing.
    assert_eq!(icons.icon(store, objs[1], None), None);
}

/// The decoration of a reference whose type is an abstract class, in the application of the
/// model editor: a condition through the reference `type` (`type.abstract`). No reference of the
/// models of `test-data` has an abstract type: `Personne` is made abstract here.
#[test]
fn reference_to_an_abstract_class() {
    let (mut context, personne) = editor();
    let store = context.document().store();
    let model = store.model();
    let (reference_class, name) = (
        model.class_id("Reference").unwrap(),
        attr(model, "Feature", "name"),
    );
    let personnes = store
        .descendants(context.document().root())
        .into_iter()
        .find(|&o| {
            store.class_of(o) == reference_class && store.get(o, name) == Value::Str("personnes")
        })
        .expect("personnes");
    let app = context.app().clone();
    let multiple = (icon(&app, "multiple"), Corner::BottomRight);
    let abstract_type = (icon(&app, "classe-abstraite"), Corner::TopRight);
    let icon_of = |context: &AppContext| {
        let store = context.document().store();
        icons_of(&app, store, &["Reference"]).icon(store, personnes, None)
    };
    assert_eq!(
        icon_of(&context),
        Some(ObjectIcon {
            icon: Some(IconImage::Declared(icon(&app, "reference"))),
            decorations: vec![multiple],
        })
    );
    set(
        &mut context,
        personne,
        "Class",
        "abstract",
        Value::Bool(true),
    );
    assert_eq!(
        icon_of(&context),
        Some(ObjectIcon {
            icon: Some(IconImage::Declared(icon(&app, "reference"))),
            decorations: vec![multiple, abstract_type],
        })
    );
}
