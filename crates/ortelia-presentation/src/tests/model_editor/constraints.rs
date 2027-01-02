//! The constraints of the metamodel, and those that the user declares.

use super::*;

/// Checks the box `identifier` of the attribute `prenom` of `Personne`, and applies.
fn prenom_made_identifier(state: &mut AppState) {
    unfold(state, "Classe : Personne");
    select(state, "Attribut prenom : String");
    let attr = attr(state, "Attribute", "identifier");
    form_intent(
        state,
        FormIntent::Set {
            attr,
            value: OwnedValue::Bool(true),
        },
    );
    form_intent(state, FormIntent::Apply);
}

/// Scenario "Classe super-classe d'elle-même" (`model-editor`).
#[test]
fn class_super_class_of_itself() {
    let mut state = open_editor();
    select(&mut state, "Classe : Personne");
    choose(&mut state, "Super-classe", "Classe : Personne");
    // Chosen, not applied: the working copy tells it, the document does not.
    let cell = link_cell(&state, "Super-classe");
    let lines = form(&state, FORM)
        .link_problems(cell)
        .expect("problems")
        .lines;
    assert_eq!(lines, ["Une classe ne peut pas hériter d'elle-même."]);
    assert_eq!(constraint_problems(&state), []);
    form_intent(&mut state, FormIntent::Apply);
    let class = shown(&state);
    assert_eq!(
        constraint_problems(&state),
        [(class, "cycleHeritage".to_owned(), Severity::Error)]
    );
    let problems = form(&state, FORM)
        .link_problems(link_cell(&state, "Super-classe"))
        .expect("problems");
    assert_eq!(problems.severity, Severity::Error);
    assert_eq!(
        problems.lines,
        ["Une classe ne peut pas hériter d'elle-même."]
    );
    let banner = form(&state, FORM).problems().expect("banner");
    assert_eq!(banner.summary, "✖ 1 erreur");
    assert_eq!(
        marked(&state),
        [
            "Espace de travail",
            "* Modèle",
            "Package : annuaire",
            "Classe : Personne <- Personne"
        ]
    );
}

/// Scenarios "Borne inférieure supérieure à la borne supérieure" (`model-editor`), "Borne
/// inférieure trop grande" and "Borne saisie sans appliquer" (`model-constraints`), "Bornes
/// inversées" and "Problème sur deux propriétés" (`form-view`), and "Message traduit".
#[test]
fn lower_bound_above_the_upper_bound() {
    let mut state = open_editor();
    unfold(&mut state, "Classe : Annuaire");
    let label = "Référence personnes : Personne";
    select(&mut state, label);
    let (lower, upper) = (
        attr(&state, "Reference", "lowerBound"),
        attr(&state, "Reference", "upperBound"),
    );
    type_and_leave(&mut state, lower, "3");
    type_and_leave(&mut state, upper, "2");
    for field in ["Borne inférieure", "Borne supérieure"] {
        assert_eq!(
            field_problem_lines(&state, field),
            ["La borne inférieure dépasse la borne supérieure."],
            "{field}"
        );
    }
    assert_eq!(
        form(&state, FORM).problems().expect("banner").lines,
        ["Borne inférieure, Borne supérieure : La borne inférieure dépasse la borne supérieure."]
    );
    assert_eq!(constraint_problems(&state), []);
    form_intent(&mut state, FormIntent::Apply);
    let reference = shown(&state);
    assert_eq!(
        constraint_problems(&state),
        [(reference, "bornes".to_owned(), Severity::Error)]
    );
    let [problem] = &problems(&state)[..] else {
        panic!("{:?}", problems(&state))
    };
    // One problem, on both bounds.
    assert_eq!(
        problem.features(),
        [
            ortelia_model::validation::Feature::Attribute(lower),
            ortelia_model::validation::Feature::Attribute(upper)
        ]
    );
    assert_eq!(
        form(&state, FORM).problems().expect("banner").summary,
        "✖ 1 erreur"
    );
    assert!(marked(&state).contains(&label.to_owned()));
    state.dispatch(Intent::SetLanguage("en".into()));
    state.prepare();
    assert_eq!(
        field_problem_lines(&state, "Lower bound"),
        ["The lower bound exceeds the upper bound."]
    );
}

/// Scenario "Ligne d'un problème sur deux propriétés" (`ui-texts`): the labels of both
/// properties of the constraint in the line of the dialog.
#[test]
fn dialog_line_of_a_problem_on_two_properties() {
    let mut state = open_editor();
    unfold(&mut state, "Classe : Personne");
    select(&mut state, "Attribut taille : Float");
    let (lower, upper) = (
        attr(&state, "Attribute", "lowerBound"),
        attr(&state, "Attribute", "upperBound"),
    );
    type_and_leave(&mut state, lower, "3");
    type_and_leave(&mut state, upper, "2");
    form_intent(&mut state, FormIntent::Apply);
    state.dispatch(Intent::ShowValidation);
    let lines = state.dialog().expect("dialog").lines.to_vec();
    assert_eq!(
        lines,
        [
            "✖ Attribut taille : Float — Borne inférieure, Borne supérieure : La borne inférieure dépasse la borne supérieure."
        ]
    );
}

/// Scenario "Deux classes de même nom": one problem per class, the duplicate identifier, and
/// no constraint that says it again.
#[test]
fn two_classes_of_the_same_name() {
    let mut state = open_editor();
    rename(&mut state, "Classe : Annuaire", "Class", "Personne");
    let found = problems(&state);
    assert_eq!(found.len(), 2);
    assert!(
        found
            .iter()
            .all(|p| p.kind == ortelia_model::validation::ProblemKind::DuplicateIdentifier)
    );
    assert_ne!(found[0].object, found[1].object);
    assert_eq!(field_problem_lines(&state, "Nom").len(), 1);
}

/// Scenarios "Identifiant facultatif" (`model-editor`), "Avertissement" (`tree-view`),
/// "Avertissements seuls" (`ui-texts`) and "Avertissement d'une contrainte" (`form-view`).
#[test]
fn optional_identifier() {
    let mut state = open_editor();
    prenom_made_identifier(&mut state);
    let attribute = shown(&state);
    assert_eq!(
        constraint_problems(&state),
        [(
            attribute,
            "identifiantObligatoire".to_owned(),
            Severity::Warning
        )]
    );
    assert_eq!(state.validation_count(), Some("⚠ 1 avertissement"));
    let field = form(&state, FORM)
        .field_problems(field(&state, "Borne inférieure"))
        .expect("problems");
    assert_eq!(field.severity, Severity::Warning);
    assert_eq!(
        field.lines,
        ["Un attribut identifiant devrait être obligatoire (borne inférieure 1)."]
    );
    // The same problem on the other property its condition reads.
    assert_eq!(
        field_problem_lines(&state, "Identifiant"),
        ["Un attribut identifiant devrait être obligatoire (borne inférieure 1)."]
    );
    assert_eq!(
        marked_with(&state, Severity::Warning),
        [
            "Espace de travail",
            "* Modèle",
            "Package : annuaire",
            "Classe : Personne",
            "Attribut prenom : String"
        ]
    );
    assert_eq!(marked(&state), Vec::<String>::new());
    assert_eq!(
        form(&state, FORM).banner().expect("banner").marked,
        Some(Severity::Warning)
    );
}

/// Scenarios "Case montrée" and "Case gardée" (`model-editor`).
#[test]
fn distinct_values_of_a_list() {
    const BOX: &str = "Valeurs distinctes";
    let mut state = open_editor();
    unfold(&mut state, "Classe : Personne");
    select(&mut state, "Attribut prenom : String");
    let (upper, unique) = (
        attr(&state, "Attribute", "upperBound"),
        attr(&state, "Attribute", "unique"),
    );
    let is_shown = |state: &AppState| shown_labels(&form(state, FORM)).contains(&BOX.to_owned());
    assert!(!is_shown(&state));
    for (bound, shown) in [("*", true), ("1", false), ("2", true)] {
        type_and_leave(&mut state, upper, bound);
        assert_eq!(is_shown(&state), shown, "{bound}");
    }
    assert!(!matches!(value(&state, BOX), FieldValue::Check(Some(true))));
    let checked = FormIntent::Set {
        attr: unique,
        value: OwnedValue::Bool(true),
    };
    form_intent(&mut state, checked);
    type_and_leave(&mut state, upper, "1");
    assert!(is_shown(&state));
    form_intent(&mut state, FormIntent::Apply);
    assert!(is_shown(&state));
    assert_eq!(
        constraint_problems(&state),
        [(
            shown(&state),
            "valeursDistinctesSansListe".to_owned(),
            Severity::Warning
        )]
    );
    let line = "« Valeurs distinctes » ne s'applique qu'à un attribut à plusieurs valeurs (borne supérieure * ou au moins 2).";
    assert_eq!(field_problem_lines(&state, BOX), [line]);
}

/// Scenario "La plus grave l'emporte" (`tree-view`).
#[test]
fn most_severe_wins() {
    let mut state = open_editor();
    prenom_made_identifier(&mut state);
    rename(&mut state, "Classe : Personne", "Class", "2Personne");
    assert_eq!(
        marked_with(&state, Severity::Warning),
        ["Attribut prenom : String"]
    );
    assert_eq!(
        marked(&state),
        [
            "Espace de travail",
            "* Modèle",
            "Package : annuaire",
            "Classe : 2Personne"
        ]
    );
    assert_eq!(
        state.validation_count(),
        Some("✖ 1 erreur · ⚠ 1 avertissement")
    );
}

/// Scenario "Erreur et avertissement" (`form-view`).
#[test]
fn error_and_warning_in_the_banner() {
    let mut state = open_editor();
    prenom_made_identifier(&mut state);
    rename(&mut state, "Attribut prenom : String", "Feature", "2prenom");
    let banner = form(&state, FORM).problems().expect("banner");
    assert_eq!(banner.count, 2);
    assert_eq!(banner.summary, "✖ 1 erreur · ⚠ 1 avertissement");
    assert_eq!(
        form(&state, FORM).banner().expect("banner").marked,
        Some(Severity::Error)
    );
}

/// Scenario "Contrainte du métamodèle" (`model-editor`): a constraint has no child in the tree.
#[test]
fn constraints_of_the_metamodel_in_the_tree() {
    let (_dir, mut state) = metamodel_in_the_editor();
    unfold(&mut state, "Classe : Class");
    let constraint = row(&state, "Contrainte : cycleHeritage");
    assert!(!tree(&state).expandable(constraint));
    let shown = labels(&state);
    for label in ["Non", "Cycle : superClass"] {
        assert!(!shown.iter().any(|l| l == label), "{label}: {shown:?}");
    }
}

/// Scenario "Formulaire d'une contrainte" (`model-editor`).
#[test]
fn form_of_a_constraint() {
    let (_dir, mut state) = metamodel_in_the_editor();
    unfold(&mut state, "Classe : Feature");
    select(&mut state, "Contrainte : bornes");
    assert_eq!(field_labels(&state), ["Nom", "Sévérité", "Message"]);
    assert_eq!(value(&state, "Nom"), text("bornes"));
    assert_eq!(
        value(&state, "Sévérité"),
        FieldValue::Choice {
            selected: None,
            text: String::new()
        }
    );
    assert_eq!(value(&state, "Message"), text("contrainte-bornes"));
    let shown = form(&state, FORM);
    let grid = shown.form().expect("a form");
    let content = grid
        .cells
        .windows(2)
        .find_map(|pair| match pair {
            [FormCell::Label(label), FormCell::Content(content)] if label == "Condition" => {
                Some(content)
            }
            _ => None,
        })
        .expect("the field Condition, last");
    assert!(matches!(grid.cells.last(), Some(FormCell::Content(_))));
    let Some(crate::form::ContentLine::Row(first)) = shown.content_lines(content).first().cloned()
    else {
        panic!("a first row");
    };
    let or = state
        .app
        .as_ref()
        .expect("app")
        .context
        .document()
        .model()
        .class_id("Or");
    assert_eq!(Some(first.class), or);
}

/// The labels of the conditions of the constraints `bornes` and `cycleHeritage`, prepared in
/// `lang` as the tree and the dialogs prepare them, in the order of the document.
fn condition_labels(state: &AppState, lang: &str) -> Vec<String> {
    let app = state.app.as_ref().expect("app");
    let store = app.context.document().store();
    let model = store.model();
    let condition = model.class_id("Condition").expect("Condition");
    let classes: Vec<_> = model
        .classes()
        .iter()
        .filter(|c| !c.is_abstract() && model.is_subclass_of(c.id(), condition))
        .map(|c| c.id())
        .collect();
    let checked = app.context.app();
    let mut lookup = crate::labels::LabelLookup::new(&checked.labels, model, lang);
    let labels = crate::object_label::ObjectLabels::new(
        checked,
        model,
        ortelia_config::SetId::DEFAULT,
        classes,
        &mut lookup,
    );
    let constraint = model.class_id("Constraint").expect("Constraint");
    let name = model.class(constraint).attribute("name").expect("name");
    let root = store.root().expect("root");
    store
        .descendants(root)
        .into_iter()
        .filter(|&obj| store.class_of(obj) == constraint)
        .filter(|&obj| {
            matches!(store.get(obj, name), ortelia_model::value::Value::Str(n)
                if n == "bornes" || n == "cycleHeritage")
        })
        .flat_map(|obj| store.descendants(obj).into_iter().skip(1))
        .map(|obj| labels.text(store, obj))
        .collect()
}

/// Scenarios "Libellés d'une comparaison" and "Libellés en anglais" (`model-editor`).
#[test]
fn labels_of_the_conditions() {
    let (_dir, state) = metamodel_in_the_editor();
    let shown = condition_labels(&state, "fr");
    for label in [
        "Ou",
        "Comparer : upperBound = -1",
        "Comparer : lowerBound ≤ upperBound",
        "Non",
        "Cycle : superClass",
    ] {
        assert!(shown.iter().any(|l| l == label), "{label}: {shown:?}");
    }
    let shown = condition_labels(&state, "en");
    for label in ["Not", "Cycle: superClass", "Or", "Compare: upperBound = -1"] {
        assert!(shown.iter().any(|l| l == label), "{label}: {shown:?}");
    }
}

/// Scenario "Sévérité modifiée" (`model-editor`).
#[test]
fn severity_changed() {
    let (_dir, mut state) = metamodel_in_the_editor();
    unfold(&mut state, "Classe : Class");
    select(&mut state, "Contrainte : cycleHeritage");
    let severity = attr(&state, "Constraint", "severity");
    form_intent(
        &mut state,
        FormIntent::Set {
            attr: severity,
            value: OwnedValue::Enum(1),
        },
    );
    form_intent(&mut state, FormIntent::Apply);
    let constraint = shown(&state);
    let store = state.app.as_ref().expect("app").context.document().store();
    let model = store.model();
    let warning = model
        .enum_id("Severity")
        .map(|id| model.enum_type(id).literals()[1].clone());
    assert_eq!(warning.as_deref(), Some("WARNING"));
    assert_eq!(
        store.get(constraint, severity),
        ortelia_model::value::Value::Enum(1)
    );
}
