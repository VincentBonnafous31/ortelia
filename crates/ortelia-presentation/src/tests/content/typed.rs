//! The fields typed by the path of a condition (specification `typed-comparisons`).

use super::*;

/// A constraint just created in `Personne`, whose condition is a comparison of path `path`.
fn comparison_on(path: &str) -> (TempDir, AppState) {
    let (dir, mut state) = new_constraint("Comparaison");
    let row = nth_row(&state, "Comparaison", 0);
    choose_path(&mut state, &row, "Chemin", path);
    (dir, state)
}

/// The field of label `label` of the last row of class `class`, as the interface draws it.
fn shown_row_field(state: &AppState, class: &str, label: &str) -> crate::form::FieldCell {
    let row = last_row(state, class);
    let shown = form(state, FORM);
    let cell = content_cell(state);
    let row_form = shown.row_form(row.class).expect("a row form");
    let field = row_form
        .fields
        .iter()
        .find_map(|f| match &f.cell {
            FormCell::Widget(widget) if f.label == label => Some(widget),
            _ => None,
        })
        .unwrap_or_else(|| panic!("no field {label}"));
    shown.row(&cell, &row).shown_field(field).clone()
}

/// The value of the field `label` of the last row of class `class`.
fn row_value(state: &AppState, class: &str, label: &str) -> String {
    let row = last_row(state, class);
    row_values(state, &row)
        .into_iter()
        .find(|(l, _)| l == label)
        .map(|(_, value)| value)
        .unwrap_or_else(|| panic!("no value {label}"))
}

/// Names the constraint shown `essai`, applies, and gives its condition as the model file
/// would write it.
fn applied_condition(state: &mut AppState) -> ConditionDef {
    let name = crate::tests::model_editor::attr(state, "Constraint", "name");
    crate::tests::model_editor::type_and_leave(state, name, "essai");
    form_intent(state, FormIntent::Apply);
    condition_named(state, "essai")
}

/// The value of the comparison `condition`.
fn compared_value(condition: &ConditionDef) -> &str {
    match condition {
        ConditionDef::Compare(compare) => &compare.value,
        other => panic!("{other:?}"),
    }
}

/// Scenario "Éditeur de modèles" (`typed-comparisons`): the value `-1` of the comparison of
/// `upperBound` in `bornes` is a number.
#[test]
fn value_of_bornes_is_a_number() {
    let (_dir, state) = bornes();
    // The last comparison is that of `lowerBound`, an integer too.
    let field = shown_row_field(&state, "Comparaison", "Valeur");
    assert_eq!(field.kind(), FieldKind::NumberField);
    let upper = nth_row(&state, "Comparaison", 0);
    assert!(
        row_values(&state, &upper).contains(&("Valeur".to_owned(), "-1".to_owned())),
        "{:?}",
        row_values(&state, &upper)
    );
}

/// Scenario "Nombre décimal en français".
#[test]
fn decimal_in_french() {
    let (_dir, mut state) = comparison_on("taille");
    assert_eq!(
        shown_row_field(&state, "Comparaison", "Valeur").kind(),
        FieldKind::NumberField
    );
    let row = last_row(&state, "Comparaison");
    choose_in_row(&mut state, &row, "Opérateur", "=");
    let row = last_row(&state, "Comparaison");
    type_in_row(&mut state, &row, "Valeur", "1,75");
    assert_eq!(row_value(&state, "Comparaison", "Valeur"), "1,75");
    assert_eq!(compared_value(&applied_condition(&mut state)), "1.75");
}

/// Scenario "Date choisie dans le calendrier".
#[test]
fn date_chosen_in_the_calendar() {
    let (_dir, mut state) = comparison_on("date_naissance");
    let row = last_row(&state, "Comparaison");
    choose_in_row(&mut state, &row, "Opérateur", "=");
    let field = shown_row_field(&state, "Comparaison", "Valeur");
    assert_eq!(field.kind(), FieldKind::DateField);
    let row = last_row(&state, "Comparaison");
    let open = {
        let shown = form(&state, FORM);
        shown
            .row(&content_cell(&state), &row)
            .calendar_button_intent(&field)
    };
    run(&mut state, open);
    let calendar = |state: &AppState| {
        let shown = form(state, FORM);
        shown
            .row(&content_cell(state), &last_row(state, "Comparaison"))
            .calendar(&field)
            .expect("calendar open")
    };
    let year = calendar(&state).year_intent(1985);
    run(&mut state, year);
    let month = calendar(&state).month_intent(3);
    run(&mut state, month);
    let day = calendar(&state).day_intent(12);
    run(&mut state, day);
    assert_eq!(row_value(&state, "Comparaison", "Valeur"), "12/03/1985");
    assert_eq!(compared_value(&applied_condition(&mut state)), "1985-03-12");
}

/// Scenario "Littéral choisi dans une liste".
#[test]
fn literal_chosen_in_a_list() {
    let (_dir, mut state) = comparison_on("situation");
    let field = shown_row_field(&state, "Comparaison", "Valeur");
    assert_eq!(field.kind(), FieldKind::ComboBox);
    assert_eq!(
        field.choices(),
        ["CELIBATAIRE", "MARIE", "PACSE", "DIVORCE", "VEUF"]
    );
    let row = last_row(&state, "Comparaison");
    choose_in_row(&mut state, &row, "Opérateur", "=");
    let row = last_row(&state, "Comparaison");
    choose_in_row(&mut state, &row, "Valeur", "MARIE");
    assert_eq!(row_value(&state, "Comparaison", "Valeur"), "MARIE");
    assert_eq!(compared_value(&applied_condition(&mut state)), "MARIE");
}

/// Scenarios "Booléen choisi dans une liste" (`typed-comparisons`) and "Liste d'un booléen"
/// (`ui-texts`).
#[test]
fn boolean_chosen_in_a_list() {
    let (_dir, mut state) = comparison_on("contact_autorise");
    let field = shown_row_field(&state, "Comparaison", "Valeur");
    assert_eq!(field.kind(), FieldKind::ComboBox);
    assert_eq!(field.choices(), ["vrai", "faux"]);
    let row = last_row(&state, "Comparaison");
    choose_in_row(&mut state, &row, "Valeur", "vrai");
    assert_eq!(row_value(&state, "Comparaison", "Valeur"), "vrai");
    run(&mut state, Intent::SetLanguage("en".into()));
    let field = shown_row_field(&state, "Comparison", "Value");
    assert_eq!(field.choices(), ["true", "false"]);
    assert_eq!(row_value(&state, "Comparison", "Value"), "true");
    run(&mut state, Intent::SetLanguage("fr".into()));
    let condition = applied_condition(&mut state);
    assert_eq!(compared_value(&condition), "true");
    let ConditionDef::Compare(compare) = condition else {
        panic!("{condition:?}");
    };
    assert_eq!(compare.op, ortelia_model::condition::CompareOp::Eq);
}

/// Scenario "Opérateur d'un booléen": `=` is the only operator of a boolean, the value of the
/// operator of a comparison created; its list is not shown.
#[test]
fn operator_of_a_boolean() {
    let (_dir, state) = comparison_on("contact_autorise");
    let row = last_row(&state, "Comparaison");
    let labels: Vec<String> = row_values(&state, &row)
        .into_iter()
        .map(|(l, _)| l)
        .collect();
    assert_eq!(labels, ["Chemin", "Valeur"]);
    // A path of another type shows it again.
    let (_dir, state) = comparison_on("nombre_enfants");
    let row = last_row(&state, "Comparaison");
    let labels: Vec<String> = row_values(&state, &row)
        .into_iter()
        .map(|(l, _)| l)
        .collect();
    assert_eq!(labels, ["Chemin", "Opérateur", "Valeur"]);
    assert_eq!(row_value(&state, "Comparaison", "Opérateur"), "=");
}

/// Scenario "Valeur parmi depuis les opérateurs": the entry « parmi… » of the operators of a
/// comparison of an enum changes it into a value among of the same path, whose box of the value
/// already chosen is checked.
#[test]
fn among_from_the_operators() {
    let (_dir, mut state) = comparison_on("situation");
    let row = last_row(&state, "Comparaison");
    choose_in_row(&mut state, &row, "Valeur", "MARIE");
    let row = last_row(&state, "Comparaison");
    choose_in_row(&mut state, &row, "Opérateur", "parmi…");
    assert_eq!(outline(&state), [("Valeur parmi".to_owned(), 0)]);
    let checked: Vec<String> = boxes(&state)
        .into_iter()
        .filter(|(_, on)| *on)
        .map(|(name, _)| name)
        .collect();
    assert_eq!(checked, ["MARIE"]);
    assert_eq!(row_value(&state, "Valeur parmi", "Chemin"), "situation");
}

/// Scenario "Valeur illisible": the text that is not a number is given up, as in the field of
/// an integer attribute (`form-editing`, « Texte illisible »).
#[test]
fn unreadable_value() {
    let (_dir, mut state) = comparison_on("nombre_enfants");
    let row = last_row(&state, "Comparaison");
    type_in_row(&mut state, &row, "Valeur", "2");
    let row = last_row(&state, "Comparaison");
    type_in_row(&mut state, &row, "Valeur", "deux");
    assert_eq!(row_value(&state, "Comparaison", "Valeur"), "2");
}

/// Scenario "Chemin non résolu": a path that designates nothing leaves a text field.
#[test]
fn unresolved_path() {
    let (_dir, mut state) = comparison_on("age");
    let field = shown_row_field(&state, "Comparaison", "Valeur");
    assert_eq!(field.kind(), FieldKind::TextField);
    let row = last_row(&state, "Comparaison");
    type_in_row(&mut state, &row, "Valeur", "30");
    assert_eq!(row_value(&state, "Comparaison", "Valeur"), "30");
}

/// The class of the model of the analysis that compiles the class holding the constraint
/// shown, and its name.
fn context_class_name(state: &AppState, constraint: ObjectId) -> String {
    let app = state.app.as_ref().expect("app");
    let store = app.context.document().store();
    let (class_obj, _) = store.container(constraint).expect("a class");
    let class = app
        .validation
        .class_of_object(class_obj)
        .expect("a class compiled");
    let model = state.analysis_model().expect("a model of the analysis");
    model.class(class).name().to_owned()
}

/// Scenario "Contrainte d'une classe".
#[test]
fn context_of_a_constraint() {
    let (_dir, state) = bornes();
    assert_eq!(context_class_name(&state, shown(&state)), "Feature");
}

/// Scenario "Classe renommée sans appliquer": the class is found by its object, and the paths
/// of its conditions are resolved as before.
#[test]
fn class_renamed_without_applying() {
    let (_dir, mut state) = comparison_on("taille");
    let constraint = shown(&state);
    form_intent(&mut state, FormIntent::Cancel);
    select(&mut state, "Classe : Personne");
    let name = crate::tests::model_editor::attr(&state, "Class", "name");
    crate::tests::model_editor::type_and_leave(&mut state, name, "Individu");
    assert!(modified(&state));
    assert_eq!(context_class_name(&state, constraint), "Personne");
}

/// The entries of the list `Opérateur` (`label`) of the last row of class `class`.
fn operators(state: &AppState, class: &str, label: &str) -> Vec<String> {
    shown_row_field(state, class, label).choices().to_vec()
}

/// Scenarios "Opérateurs d'un entier", "Opérateurs d'un booléen et d'un énuméré"
/// (`typed-comparisons`) and "Opérateurs d'un texte" (`model-editor`).
#[test]
fn operators_by_type() {
    for (path, expected) in [
        (
            "nombre_enfants",
            &["=", "≠", "<", "≤", ">", "≥", "parmi…"][..],
        ),
        ("taille", &["=", "≠", "<", "≤", ">", "≥"][..]),
        ("contact_autorise", &["="][..]),
        ("situation", &["=", "≠", "parmi…"][..]),
        ("nom", &["=", "≠", "contient", "commence par", "parmi…"][..]),
    ] {
        let (_dir, state) = comparison_on(path);
        assert_eq!(
            operators(&state, "Comparaison", "Opérateur"),
            expected,
            "{path}"
        );
    }
    let (_dir, mut state) = comparison_on("nom");
    run(&mut state, Intent::SetLanguage("en".into()));
    assert_eq!(
        operators(&state, "Comparison", "Operator"),
        ["=", "≠", "contains", "starts with", "among…"]
    );
}

/// The same constraint, in a model whose `Personne` has also `tags`, a list of texts, and
/// `seuils`, a list of decimals.
fn comparison_on_a_list(path: &str) -> (TempDir, AppState) {
    let dir = crate::tests::model_editor::test_data_copy();
    let file = crate::tests::model_editor::model_file(&dir);
    crate::tests::label_editor::edit_json(&file, |model| {
        let classes = model["packages"][0]["classes"].as_array_mut();
        let mut classes = classes.expect("classes").iter_mut();
        let person = classes.find(|class| class["name"] == "Personne");
        let attributes = person.expect("Personne")["attributes"].as_array_mut();
        attributes.expect("attributes").extend([
            serde_json::json!({ "name": "tags", "type": "String", "upperBound": -1 }),
            serde_json::json!({ "name": "seuils", "type": "Float", "upperBound": -1 }),
        ]);
    });
    let app = dir.path().join("model-editor/app.json");
    let mut state = crate::tests::model_editor::open_editor_at(&app);
    create_in(&mut state, "Classe : Personne", "nouvelle-contrainte");
    choose_empty(&mut state, "Comparaison");
    let row = nth_row(&state, "Comparaison", 0);
    choose_path(&mut state, &row, "Chemin", path);
    (dir, state)
}

/// Scenario "Opérateurs d'une liste de valeurs".
#[test]
fn operators_of_a_list() {
    for (path, expected) in [
        ("tags", &["contient", "parmi…"][..]),
        ("seuils", &["contient"]),
    ] {
        let (_dir, state) = comparison_on_a_list(path);
        assert_eq!(operators(&state, "Comparaison", "Opérateur"), expected);
        assert_eq!(row_value(&state, "Comparaison", "Opérateur"), "contient");
    }
}

/// Scenario "Texte remplacé par une liste", then the list replaced by a text: `contient` stays.
#[test]
fn text_replaced_by_a_list() {
    let (_dir, mut state) = comparison_on_a_list("nom");
    let row = last_row(&state, "Comparaison");
    type_in_row(&mut state, &row, "Valeur", "vent");
    for path in ["tags", "nom"] {
        let row = last_row(&state, "Comparaison");
        choose_path(&mut state, &row, "Chemin", path);
        assert_eq!(row_value(&state, "Comparaison", "Opérateur"), "contient");
        assert_eq!(row_value(&state, "Comparaison", "Valeur"), "vent");
    }
    let row = last_row(&state, "Comparaison");
    choose_path(&mut state, &row, "Chemin", "seuils");
    assert_eq!(row_value(&state, "Comparaison", "Valeur"), "");
    let row = last_row(&state, "Comparaison");
    type_in_row(&mut state, &row, "Valeur", "1,5");
    assert_eq!(compared_value(&applied_condition(&mut state)), "1.5");
}

/// Scenario "Texte remplacé par un entier": the operator becomes `=`, and the value, which is
/// not an integer, is emptied.
#[test]
fn text_replaced_by_an_integer() {
    let (_dir, mut state) = comparison_on("nom");
    let row = last_row(&state, "Comparaison");
    choose_in_row(&mut state, &row, "Opérateur", "contient");
    let row = last_row(&state, "Comparaison");
    type_in_row(&mut state, &row, "Valeur", "Du");
    let row = last_row(&state, "Comparaison");
    choose_path(&mut state, &row, "Chemin", "nombre_enfants");
    assert_eq!(row_value(&state, "Comparaison", "Opérateur"), "=");
    assert_eq!(row_value(&state, "Comparaison", "Valeur"), "");
}

/// Scenario "Booléen remplacé par un énuméré": the value `faux` is not a literal of
/// `SituationFamiliale`, and is emptied; the list of the value shows no entry chosen.
#[test]
fn boolean_replaced_by_an_enum() {
    let (_dir, mut state) = comparison_on("contact_autorise");
    let row = last_row(&state, "Comparaison");
    choose_in_row(&mut state, &row, "Valeur", "faux");
    assert_eq!(row_value(&state, "Comparaison", "Valeur"), "faux");
    let row = last_row(&state, "Comparaison");
    choose_path(&mut state, &row, "Chemin", "situation");
    assert_eq!(row_value(&state, "Comparaison", "Valeur"), "");
    let row = last_row(&state, "Comparaison");
    choose_in_row(&mut state, &row, "Valeur", "MARIE");
    assert_eq!(compared_value(&applied_condition(&mut state)), "MARIE");
}

/// Scenario "Valeur encore lisible": `2`, an integer, reads as a decimal, and stays.
#[test]
fn value_still_readable() {
    let (_dir, mut state) = comparison_on("nombre_enfants");
    let row = last_row(&state, "Comparaison");
    type_in_row(&mut state, &row, "Valeur", "2");
    let row = last_row(&state, "Comparaison");
    choose_path(&mut state, &row, "Chemin", "taille");
    assert_eq!(row_value(&state, "Comparaison", "Valeur"), "2");
}

/// Scenario "Opérateur encore permis".
#[test]
fn operator_still_allowed() {
    let (_dir, mut state) = comparison_on("nombre_enfants");
    let row = last_row(&state, "Comparaison");
    choose_in_row(&mut state, &row, "Opérateur", "<");
    let row = last_row(&state, "Comparaison");
    choose_path(&mut state, &row, "Chemin", "taille");
    assert_eq!(row_value(&state, "Comparaison", "Opérateur"), "<");
}

/// The editor on a copy of `test-data` whose class `Personne` has the constraint
/// `situationConnue`, a value among of `path` with the values `values`, selected.
fn value_among(path: &str, values: &[&str]) -> (TempDir, AppState) {
    let values = values
        .iter()
        .map(|value| format!(r#"{{ "value": "{value}" }}"#))
        .collect::<Vec<_>>()
        .join(", ");
    with_constraint(&format!(
        r#"{{ "_type_": "In", "path": "{path}", "values": [{values}] }}"#
    ))
}

/// The editor on a copy of `test-data` whose class `Personne` has the constraint
/// `situationConnue` of condition `condition` (JSON), selected.
fn with_constraint(condition: &str) -> (TempDir, AppState) {
    let dir = crate::tests::model_editor::test_data_copy();
    let file = crate::tests::model_editor::model_file(&dir);
    let text = std::fs::read_to_string(&file).expect("model file");
    let last = "{ \"name\": \"notes\", \"type\": \"TexteLong\" }\n          ]";
    assert!(text.contains(last));
    let constraint = format!(
        "{last},\n          \"constraints\": [ {{ \"name\": \"situationConnue\", \"condition\": \
         {condition} }} ]"
    );
    std::fs::write(&file, text.replacen(last, &constraint, 1)).expect("write");
    let app = dir.path().join("model-editor/app.json");
    let mut state = crate::tests::model_editor::open_editor_at(&app);
    unfold(&mut state, "Classe : Personne");
    select(&mut state, "Contrainte : situationConnue");
    (dir, state)
}

/// The boxes of the row `Valeur parmi`.
fn boxes(state: &AppState) -> Vec<(String, bool)> {
    nth_row(state, "Valeur parmi", 0)
        .literals
        .expect("boxes of the literals")
}

/// Clicks on the box of `literal`.
fn click_box(state: &mut AppState, literal: &str, on: bool) {
    let row = nth_row(state, "Valeur parmi", 0);
    let intent = form(state, FORM).literal_intent(&content_cell(state), &row, literal, on);
    run(state, intent);
}

/// Scenario "Cases cochées".
#[test]
fn boxes_checked() {
    let (_dir, state) = value_among("situation", &["MARIE", "PACSE"]);
    assert_eq!(
        boxes(&state),
        [
            ("CELIBATAIRE".to_owned(), false),
            ("MARIE".to_owned(), true),
            ("PACSE".to_owned(), true),
            ("DIVORCE".to_owned(), false),
            ("VEUF".to_owned(), false)
        ]
    );
    assert_eq!(outline(&state), [("Valeur parmi".to_owned(), 0)]);
    assert!(
        !lines(&state)
            .iter()
            .any(|line| matches!(line, ContentLine::Add(_))),
        "{:?}",
        lines(&state)
    );
}

/// Scenario "Cocher et décocher".
#[test]
fn check_and_uncheck() {
    let (_dir, mut state) = value_among("situation", &["MARIE", "PACSE"]);
    click_box(&mut state, "CELIBATAIRE", true);
    click_box(&mut state, "PACSE", false);
    assert_eq!(
        boxes(&state)
            .into_iter()
            .filter(|(_, on)| *on)
            .map(|(name, _)| name)
            .collect::<Vec<_>>(),
        ["CELIBATAIRE", "MARIE"]
    );
    form_intent(&mut state, FormIntent::Apply);
    let condition = condition_named(&state, "situationConnue");
    let ConditionDef::In(in_def) = condition else {
        panic!("{condition:?}");
    };
    let values: Vec<String> = in_def.values.into_iter().map(|v| v.value).collect();
    assert_eq!(values, ["CELIBATAIRE", "MARIE"]);
}

/// Scenario "Valeur qui n'est pas un littéral".
#[test]
fn value_that_is_no_literal() {
    let (_dir, state) = value_among("situation", &["MARIE", "INCONNU"]);
    let checked: Vec<String> = boxes(&state)
        .into_iter()
        .filter(|(_, on)| *on)
        .map(|(name, _)| name)
        .collect();
    assert_eq!(checked, ["MARIE"]);
    assert_eq!(
        outline(&state),
        [("Valeur parmi".to_owned(), 0), ("Valeur".to_owned(), 1)]
    );
    assert_eq!(row_value(&state, "Valeur", "Valeur"), "INCONNU");
    let value = crate::tests::model_editor::attr(&state, "InValue", "value");
    assert!(
        problems(&state)
            .iter()
            .any(|problem| matches!(problem.kind, ProblemKind::Compile(_))
                && problem.feature == Some(ortelia_model::validation::Feature::Attribute(value))),
        "{:?}",
        problems(&state)
    );
}

/// Scenario "Valeurs d'un entier".
#[test]
fn values_of_an_integer() {
    let (_dir, state) = value_among("nombre_enfants", &["1", "2"]);
    assert_eq!(nth_row(&state, "Valeur parmi", 0).literals, None);
    assert_eq!(
        outline(&state),
        [
            ("Valeur parmi".to_owned(), 0),
            ("Valeur".to_owned(), 1),
            ("Valeur".to_owned(), 1)
        ]
    );
    assert_eq!(
        shown_row_field(&state, "Valeur", "Valeur").kind(),
        FieldKind::NumberField
    );
    assert!(matches!(lines(&state).last(), Some(ContentLine::Add(add)) if add.depth == 1));
}

/// The filter of `other` in the annuaire: in the dialog of `Autre chemin` of a comparison of
/// attributes whose path is `nombre_enfants`, only the integers can be chosen.
#[test]
fn other_path_of_the_same_type() {
    use crate::chooser::tests::open_from_row;
    let (_dir, mut state) = new_constraint("Comparaison d'attributs");
    let row = nth_row(&state, "Comparaison d'attributs", 0);
    choose_path(&mut state, &row, "Chemin", "nombre_enfants");
    open_from_row(&mut state, "CompareAttributes", 0, "Autre chemin");
    assert!(selectable_row(&state, "nombre_enfants"));
    for other in [
        "nom",
        "taille",
        "date_naissance",
        "contact_autorise",
        "situation",
    ] {
        assert!(!selectable_row(&state, other), "{other}");
    }
}

/// Scenario "Bornes d'une propriété": in the dialog of `Autre chemin` of the comparison of
/// attributes of `bornes`, of path `lowerBound`, the two bounds can be chosen, not `name`.
#[test]
fn bounds_of_a_property() {
    use crate::chooser::tests::open_from_row;
    let (_dir, mut state) = bornes();
    open_from_row(&mut state, "CompareAttributes", 0, "Autre chemin");
    assert!(selectable_row(&state, "lowerBound"));
    assert!(selectable_row(&state, "upperBound"));
    assert!(!selectable_row(&state, "name"));
}

/// The typed fields of a row follow it into the draft: typing the first character in the text
/// value of a comparison copies the content, and the comparison of `nombre_enfants` keeps its
/// number field and its operators of an integer.
#[test]
fn typed_fields_follow_the_copy() {
    let (_dir, mut state) = with_constraint(
        r#"{ "_type_": "And", "conditions": [
            { "_type_": "Compare", "path": "nom", "op": "EQ", "value": "x" },
            { "_type_": "Compare", "path": "nombre_enfants", "op": "GT", "value": "1" } ] }"#,
    );
    let first = nth_row(&state, "Comparaison", 0);
    type_in_row(&mut state, &first, "Valeur", "xy");
    assert!(modified(&state));
    assert_eq!(
        shown_row_field(&state, "Comparaison", "Valeur").kind(),
        FieldKind::NumberField
    );
    assert_eq!(
        operators(&state, "Comparaison", "Opérateur"),
        ["=", "≠", "<", "≤", ">", "≥", "parmi…"]
    );
}

/// `true` if the row of the property `name` below the source of the dialog can be chosen.
fn selectable_row(state: &AppState, name: &str) -> bool {
    use crate::chooser::tests::row_at;
    state
        .chooser()
        .expect("a dialog")
        .selectable(row_at(state, &[name]))
}

/// Scenario "Texte remplacé par un énuméré dans une valeur parmi": the values that are not
/// literals of `SituationFamiliale` are removed, the others become checked boxes.
#[test]
fn among_text_replaced_by_an_enum() {
    let (_dir, mut state) = value_among("nom", &["MARIE", "Dupont"]);
    assert_eq!(boxes_or_none(&state), None);
    let row = nth_row(&state, "Valeur parmi", 0);
    choose_path(&mut state, &row, "Chemin", "situation");
    assert_eq!(outline(&state), [("Valeur parmi".to_owned(), 0)]);
    let checked: Vec<String> = boxes(&state)
        .into_iter()
        .filter(|(_, on)| *on)
        .map(|(name, _)| name)
        .collect();
    assert_eq!(checked, ["MARIE"]);
}

/// Scenario "Valeurs encore lisibles": from a text to an integer, `2` stays, `deux` goes.
#[test]
fn among_values_still_readable() {
    let (_dir, mut state) = value_among("nom", &["2", "deux"]);
    let row = nth_row(&state, "Valeur parmi", 0);
    choose_path(&mut state, &row, "Chemin", "nombre_enfants");
    assert_eq!(
        outline(&state),
        [("Valeur parmi".to_owned(), 0), ("Valeur".to_owned(), 1)]
    );
    assert_eq!(row_value(&state, "Valeur", "Valeur"), "2");
}

/// The boxes of the row `Valeur parmi`, if it has some.
fn boxes_or_none(state: &AppState) -> Option<Vec<(String, bool)>> {
    nth_row(state, "Valeur parmi", 0).literals
}
