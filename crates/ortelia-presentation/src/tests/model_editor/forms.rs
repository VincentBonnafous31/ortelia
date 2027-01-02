//! The forms of the elements of a model.

use super::*;

/// Scenario "Classe sélectionnée".
#[test]
fn class_selected() {
    let mut state = open_editor();
    select(&mut state, "Classe : Personne");
    assert_eq!(
        field_labels(&state),
        ["Nom", "Abstraite", "Noms qualifiés", "Super-classe"]
    );
    assert_eq!(value(&state, "Nom"), text("Personne"));
    // A reference field is a list, active and empty.
    let cell = link_cell(&state, "Super-classe");
    assert!(cell.list() && form(&state, FORM).link_editable(cell));
    assert_eq!(list_value(&state, "Super-classe").target, LinkTarget::Empty);
}

/// Scenarios "Classe du métamodèle" and "Widget d'une référence" (`form-view`), and "Champ non
/// modifiable" (`object-references`): the metamodel edited in place of the directory model.
#[test]
fn class_of_the_metamodel() {
    let dir = test_data_copy();
    std::fs::copy(
        ortelia_service::test_apps::metamodel_file(),
        model_file(&dir),
    )
    .expect("copy");
    let mut state = open_editor_at(&dir.path().join("model-editor/app.json"));
    assert!(state.warnings.is_empty(), "{:?}", state.warnings);
    select(&mut state, "Classe : Attribute");
    assert_eq!(
        field_labels(&state),
        ["Nom", "Abstraite", "Noms qualifiés", "Super-classe"]
    );
    assert_eq!(link_value(&state, "Super-classe"), "Feature");
    unfold(&mut state, "Classe : Attribute");
    select(&mut state, "Attribut defaultValue : String");
    assert_eq!(link_value(&state, "Type"), "String");
    let form = form(&state, FORM);
    let grid = form.form().expect("a form");
    let model = state.app.as_ref().expect("app").context.document().model();
    let attribute = model.class(model.class_id("Attribute").expect("Attribute"));
    let reference = attribute.reference("type").expect("type");
    // The field of `type` has the widget `ComboBox`: a list of the targets of the reference.
    assert!(grid.cells.iter().any(
        |cell| matches!(cell, FormCell::Link(link) if link.reference() == reference && link.list())
    ));
}

/// The types an attribute can have, in the order of the document: those of the model, then the
/// base types.
const TYPES: [&str; 8] = [
    "Énuméré : SituationFamiliale",
    "Type de donnée : TexteLong",
    "Type de base : String",
    "Type de base : Int",
    "Type de base : Float",
    "Type de base : Boolean",
    "Type de base : Date",
    "Type de base : DateTime",
];

/// Scenarios "Type d'un attribut" (`object-references` and `form-view`), "Cible dans une autre
/// source" and "Candidats du type d'un attribut".
#[test]
fn type_of_an_attribute() {
    let mut state = open_editor();
    unfold(&mut state, "Classe : Personne");
    select(&mut state, "Attribut taille : Float");
    assert_eq!(link_value(&state, "Type"), "Float");
    let value = list_value(&state, "Type");
    assert_eq!(value.text, "Type de base : Float");
    assert_eq!(icon_name(&state, &value).as_deref(), Some("type-de-base"));
    assert_eq!(list_entries(&state, "Type"), TYPES);
}

/// Scenarios "Type choisi puis appliqué" and "Choix annulé".
#[test]
fn type_chosen() {
    let mut state = open_editor();
    unfold(&mut state, "Classe : Personne");
    select(&mut state, "Attribut taille : Float");
    choose(&mut state, "Type", "Type de base : Int");
    assert_eq!(list_value(&state, "Type").text, "Type de base : Int");
    assert_eq!(link_value(&state, "Type"), "Float");
    assert!(form(&state, FORM).modified());
    form_intent(&mut state, FormIntent::Cancel);
    assert_eq!(list_value(&state, "Type").text, "Type de base : Float");
    assert!(!form(&state, FORM).modified());

    let revision = state
        .app
        .as_ref()
        .expect("app")
        .context
        .document()
        .revision();
    choose(&mut state, "Type", "Type de base : Int");
    form_intent(&mut state, FormIntent::Apply);
    let context = &state.app.as_ref().expect("app").context;
    assert_eq!(context.document().revision(), revision + 1);
    assert_eq!(link_value(&state, "Type"), "Int");
    assert!(labels(&state).iter().any(|l| l == "Attribut taille : Int"));
}

/// Scenarios "Candidats d'une super-classe" and "Super-classe choisie puis vidée".
#[test]
fn super_class_chosen_then_emptied() {
    let mut state = open_editor();
    select(&mut state, "Classe : Personne");
    assert_eq!(
        list_entries(&state, "Super-classe"),
        [
            "",
            "Classe : Racine",
            "Classe : Annuaire",
            "Classe : Personne"
        ]
    );
    choose(&mut state, "Super-classe", "Classe : Annuaire");
    form_intent(&mut state, FormIntent::Apply);
    assert_eq!(link_value(&state, "Super-classe"), "Annuaire");
    choose(&mut state, "Super-classe", "");
    form_intent(&mut state, FormIntent::Apply);
    assert_eq!(link_value(&state, "Super-classe"), "");
}

/// Scenario "Type de base d'un type de donnée": the base types only, no enum, no data type.
#[test]
fn base_type_of_a_data_type() {
    let mut state = open_editor();
    select(&mut state, "Type de donnée : TexteLong");
    assert_eq!(
        list_value(&state, "Type de base").text,
        "Type de base : String"
    );
    assert_eq!(list_entries(&state, "Type de base"), TYPES[2..]);
}

/// Scenario "Type de base d'un type de donnée écrit à la main": an enum named as the base type
/// is not a base type, and the reference stays unresolved.
#[test]
fn base_type_written_by_hand() {
    let dir = test_data_copy();
    let path = model_file(&dir);
    let text = std::fs::read_to_string(&path).expect("read");
    let edited = text.replace(
        r#"{ "name": "TexteLong", "baseType": "String" }"#,
        r#"{ "name": "TexteLong", "baseType": "SituationFamiliale" }"#,
    );
    assert_ne!(edited, text, "TexteLong not found");
    std::fs::write(&path, edited).expect("write");
    let state = open_editor_at(&dir.path().join("model-editor/app.json"));
    let model = state.app.as_ref().expect("app").context.document().model();
    let base_type = model
        .class(model.class_id("DataType").expect("DataType"))
        .reference("baseType")
        .expect("baseType");
    let [problem] = &problems(&state)[..] else {
        panic!("{:?}", problems(&state))
    };
    assert_eq!(
        problem.kind,
        ortelia_model::validation::ProblemKind::Unresolved {
            target: "BaseType".into(),
            identifier: "SituationFamiliale".into()
        }
    );
    assert_eq!(
        problem.feature,
        Some(ortelia_model::validation::Feature::Reference(base_type))
    );
}

/// Scenarios "Types de base de l'éditeur" (`read-only-sources`) and "Type de base sélectionné",
/// "Intention ignorée".
#[test]
fn base_types_in_read_only_mode() {
    let mut state = open_editor();
    let context = &state.app.as_ref().expect("app").context;
    let read_only: Vec<(&str, bool)> = context
        .sources()
        .iter()
        .map(|s| (s.id.as_str(), s.read_only))
        .collect();
    assert_eq!(
        read_only,
        [
            ("modele", false),
            ("types-de-base", true),
            ("unites", true),
            ("application", false)
        ]
    );
    assert!(matches!(
        context.sources()[1].status,
        SourceStatus::Loaded { .. }
    ));
    let store = context.document().store();
    let base_types = store.descendants(context.document().root());
    let count = base_types
        .iter()
        .filter(|&&o| store.model().class(store.class_of(o)).name() == "BaseType")
        .count();
    assert_eq!(count, 6);
    select(&mut state, "Type de base : String");
    assert_eq!(field_labels(&state), ["Nom"]);
    assert_eq!(value(&state, "Nom"), text("String"));
    let shown = form(&state, FORM);
    assert!(shown.editable() && !shown.field_editable(field(&state, "Nom")));
    let name = attr(&state, "Type", "name");
    form_intent(
        &mut state,
        FormIntent::Type {
            attr: name,
            text: "Texte".into(),
            format: None,
        },
    );
    assert_eq!(value(&state, "Nom"), text("String"));
    assert!(!form(&state, FORM).modified());
}

/// Scenario "Référence sélectionnée": the fields of `Feature`, then those of `Reference`.
#[test]
fn reference_selected() {
    let mut state = open_editor();
    unfold(&mut state, "Classe : Annuaire");
    select(&mut state, "Référence personnes : Personne");
    assert_eq!(
        field_labels(&state),
        [
            "Nom",
            "Borne inférieure",
            "Borne supérieure",
            "Contenance",
            "Ordonnée",
            "Type"
        ]
    );
    assert_eq!(value(&state, "Nom"), text("personnes"));
    // Without the key in the file: indeterminate.
    assert_eq!(value(&state, "Ordonnée"), FieldValue::Check(None));
    assert_eq!(value(&state, "Borne supérieure"), text("*"));
    assert_eq!(link_value(&state, "Type"), "Personne");
    assert_eq!(list_value(&state, "Type").text, "Classe : Personne");
    assert!(form(&state, FORM).link_editable(link_cell(&state, "Type")));
}

/// Scenario "Racine sélectionnée".
#[test]
fn root_selected() {
    let mut state = open_editor();
    select(&mut state, "Modèle");
    let shown = form(&state, FORM);
    assert!(shown.editable());
    assert_eq!(value(&state, "Version du format"), text("0.14"));
    assert!(!shown.field_editable(field(&state, "Version du format")));
}
