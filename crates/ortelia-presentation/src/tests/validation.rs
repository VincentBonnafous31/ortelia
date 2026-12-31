//! Tests of the validation in the presentation, on the directory (specifications `validation`,
//! `app-launch`, `form-view` and `ui-texts`): the problems follow the revision, the working
//! copy of a form, the status bar, the banner and the fields. The tests of the model editor are
//! in `tests::model_editor`.

use crate::test_support::{
    add_label, click, directory_copy, directory_with, form, open_dir, test_file,
};
use crate::{AppState, AttrId, FieldCell, FormIntent, Intent, Severity};

const FORM: &str = "proprietes";

/// The attribute `name` of `Personne`.
fn attr(state: &AppState, name: &str) -> AttrId {
    let model = state.app.as_ref().expect("app").context.document().model();
    let personne = model.class_id("Personne").expect("Personne");
    model.class(personne).attribute(name).expect(name)
}

fn form_intent(state: &mut AppState, intent: FormIntent) {
    state.dispatch(Intent::form(FORM, intent));
    state.prepare();
}

/// Types `text` in the field of `attr`, then leaves the field.
fn type_and_leave(state: &mut AppState, attr: AttrId, text: &str) {
    form_intent(
        state,
        FormIntent::Type {
            attr,
            text: text.to_owned(),
            format: None,
        },
    );
    form_intent(state, FormIntent::Commit { attr });
}

/// The problems of the document of `state`, as the presentation keeps them.
fn problem_count(state: &AppState) -> usize {
    state.app.as_ref().expect("app").validation.problems().len()
}

/// The number of validations of the document of `state` since its opening.
fn validations(state: &AppState) -> u64 {
    state.app.as_ref().expect("app").validation.validations
}

/// The field of the attribute `attr` in the form, groups included.
fn field(state: &AppState, attr: AttrId) -> &FieldCell {
    form(state, FORM).field(attr).expect("field")
}

/// Runs the action `ajouter-personne` of the table: the person created is shown by the form.
fn add_person(state: &mut AppState) {
    state.dispatch(Intent::Action {
        view: "personnes".into(),
        action: "ajouter-personne".into(),
    });
    state.prepare();
}

/// Scenarios "Problème corrigé" (`validation`): a name given and applied.
#[test]
fn problem_corrected() {
    let dir = directory_with(&test_file("annuaire/app.json"), r#"[ { "prenom": "B" } ]"#);
    let mut state = open_dir(&dir);
    assert_eq!(problem_count(&state), 1);
    state.dispatch(Intent::table(
        "personnes",
        crate::TableIntent::ClickRow {
            row: 0,
            toggle: false,
            range: false,
        },
    ));
    let nom = attr(&state, "nom");
    type_and_leave(&mut state, nom, "Durand");
    form_intent(&mut state, FormIntent::Apply);
    assert_eq!(problem_count(&state), 0);
    assert_eq!(state.validation_count(), None);
}

/// Scenario "Sans nouvelle révision" (`validation`): intents that change nothing in the
/// document validate nothing again.
#[test]
fn without_new_revision() {
    let mut state = open_dir(&directory_copy());
    assert_eq!(validations(&state), 1);
    click(&mut state, "personnes", "Dupont");
    let prenom = attr(&state, "prenom");
    type_and_leave(&mut state, prenom, "Anne");
    state.dispatch(Intent::SetLanguage("en".into()));
    state.prepare();
    assert_eq!(validations(&state), 1);
    form_intent(&mut state, FormIntent::Apply);
    assert_eq!(validations(&state), 2);
}

/// Scenarios "Nom vidé sans appliquer" (`validation`) and "Nom vidé" (`form-view`).
#[test]
fn name_emptied_without_applying() {
    let mut state = open_dir(&directory_copy());
    click(&mut state, "personnes", "Dupont");
    let (nom, prenom) = (attr(&state, "nom"), attr(&state, "prenom"));
    type_and_leave(&mut state, nom, "");
    let shown = form(&state, FORM);
    let problems = shown.field_problems(field(&state, nom)).expect("problems");
    assert_eq!(problems.severity, Severity::Error);
    assert_eq!(problems.lines, ["valeur obligatoire absente"]);
    assert_eq!(shown.field_problems(field(&state, prenom)), None);
    assert_eq!(problem_count(&state), 0);
}

/// Scenarios "Personne créée" (`validation`, `form-view`), "Erreur apparue en session",
/// "Nom saisi sans appliquer" (`form-view`), then "Erreur corrigée" (`app-launch`).
#[test]
fn person_created() {
    let mut state = open_dir(&directory_copy());
    assert_eq!(state.validation_count(), None);
    add_person(&mut state);
    assert_eq!(problem_count(&state), 1);
    assert_eq!(state.status_bar(), None);
    assert_eq!(state.validation_count(), Some("✖ 1 erreur"));
    let shown = form(&state, FORM);
    let problems = shown.problems().expect("problems");
    assert_eq!(problems.count, 1);
    assert_eq!(problems.summary, "✖ 1 erreur");
    assert_eq!(problems.lines, ["Nom : valeur obligatoire absente"]);
    assert_eq!(
        shown.banner().expect("banner").marked,
        Some(Severity::Error)
    );

    // Typed, not applied: the copy has no problem, the document still has one.
    let nom = attr(&state, "nom");
    type_and_leave(&mut state, nom, "Durand");
    let shown = form(&state, FORM);
    assert_eq!(shown.problems(), None);
    assert_eq!(
        shown.banner().expect("banner").marked,
        Some(Severity::Error)
    );

    form_intent(&mut state, FormIntent::Apply);
    assert_eq!(state.validation_count(), None);
    assert_eq!(form(&state, FORM).banner().expect("banner").marked, None);
}

/// Scenario "Objet sans problème" (`form-view`).
#[test]
fn object_without_problem() {
    let mut state = open_dir(&directory_copy());
    click(&mut state, "personnes", "Dupont");
    let shown = form(&state, FORM);
    assert_eq!(shown.problems(), None);
    assert_eq!(shown.banner().expect("banner").marked, None);
}

/// Scenario "Ligne du bandeau en anglais" (`ui-texts`).
#[test]
fn banner_line_in_english() {
    let mut state = open_dir(&directory_copy());
    state.dispatch(Intent::SetLanguage("en".into()));
    add_person(&mut state);
    let problems = form(&state, FORM).problems().expect("problems");
    assert_eq!(problems.summary, "✖ 1 error");
    assert!(
        problems.lines[0].starts_with("Last name: "),
        "{:?}",
        problems.lines
    );
}

/// Scenario "Ligne d'un problème" (`ui-texts`): a facet of a data type of the model, and the
/// label of the person.
#[test]
fn line_of_a_problem() {
    let model = test_file("annuaire/annuaire.model.json")
        .replace(
            r#"{ "name": "nombre_enfants", "type": "Int" }"#,
            r#"{ "name": "nombre_enfants", "type": "Enfants" }"#,
        )
        .replace(
            r#"{ "name": "TexteLong", "baseType": "String" }"#,
            r#"{ "name": "TexteLong", "baseType": "String" },
        { "name": "Enfants", "baseType": "Int", "max": 10 }"#,
        );
    let dir = directory_with(
        &test_file("annuaire/app.json"),
        r#"[ { "nom": "Dupont", "nombre_enfants": 12 } ]"#,
    );
    std::fs::write(dir.path().join("annuaire.model.json"), model).expect("write");
    let mut state = open_dir(&dir);
    state.dispatch(Intent::ShowValidation);
    let dialog = state.dialog().expect("dialog");
    assert_eq!(dialog.lines.len(), 1);
    assert!(
        dialog.lines[0].starts_with("✖ Dupont — Enfants : "),
        "{:?}",
        dialog.lines
    );
}

/// Scenario "Validation jamais bloquante" on the directory: a person without a name is applied
/// and saved without any dialog.
#[test]
fn never_blocking() {
    let dir = directory_copy();
    let mut state = open_dir(&dir);
    click(&mut state, "personnes", "Dupont");
    let nom = attr(&state, "nom");
    type_and_leave(&mut state, nom, "");
    form_intent(&mut state, FormIntent::Apply);
    assert_eq!(state.dialog(), None);
    assert_eq!(problem_count(&state), 1);
    state.dispatch(Intent::Save);
    assert_eq!(state.dialog(), None);
    assert!(!state.is_modified());
}

/// The dialog of the validation errors follows the revision while it is open.
#[test]
fn dialog_follows_the_revision() {
    let mut state = open_dir(&directory_copy());
    add_person(&mut state);
    add_person(&mut state);
    state.dispatch(Intent::ShowValidation);
    assert_eq!(state.dialog().expect("dialog").lines.len(), 2);
    // The dialog is modal: the intents of the window do nothing; Close closes it.
    state.dispatch(Intent::ShowWarnings);
    assert_eq!(
        state.dialog().expect("dialog").title,
        "Problèmes de validation"
    );
    state.dispatch(Intent::CloseDialog);
    assert_eq!(state.dialog(), None);
    // Without error, the intent opens nothing.
    let mut clean = open_dir(&directory_copy());
    clean.dispatch(Intent::ShowValidation);
    assert_eq!(clean.dialog(), None);
}

// --- Constraints ---

/// The condition that asks for a first name: its problem is on the property `prenom`.
const FIRST_NAME_SET: &str = r#"{ "_type_": "IsSet", "path": "prenom" }"#;

/// A condition that reads no property, false for every person: its problem is on the object
/// only.
const NOT_A_PERSON: &str =
    r#"{ "_type_": "Not", "condition": { "_type_": "InstanceOf", "class": "Personne" } }"#;

/// The directory whose model gives `Personne` a constraint `WARNING` of condition `condition`,
/// with the message `message` if any; the labels of the application are changed by `edit`.
/// Dupont has a first name, the person `Sans prénom` does not.
fn directory_with_constraint(
    condition: &str,
    message: Option<&str>,
    edit: impl FnOnce(&mut serde_json::Value),
) -> tempfile::TempDir {
    let message = message.map_or(String::new(), |key| format!(r#""message": "{key}","#));
    let model = test_file("annuaire/annuaire.model.json").replacen(
        r#""name": "Personne","#,
        &format!(
            r#""name": "Personne",
          "constraints": [ {{ "name": "prenomConseille", "severity": "WARNING", {message}
            "condition": {condition} }} ],"#
        ),
        1,
    );
    let mut app: serde_json::Value =
        serde_json::from_str(&test_file("annuaire/app.json")).expect("app.json");
    edit(&mut app);
    let app = serde_json::to_string_pretty(&app).expect("JSON");
    let dir = directory_with(
        &app,
        r#"[ { "nom": "Dupont", "prenom": "Jean" }, { "nom": "Sans prénom" } ]"#,
    );
    std::fs::write(dir.path().join("annuaire.model.json"), model).expect("write");
    dir
}

/// Shows the person `name` in the form.
fn show(state: &mut AppState, name: &str) {
    click(state, "personnes", name);
    state.prepare();
}

/// Scenarios "Problème sans propriété" (`form-view`), "Ligne d'un problème sans propriété"
/// (`ui-texts`), "Message en anglais" (`labels`) and "Contrainte sans propriété".
#[test]
fn constraint_without_feature() {
    let dir = directory_with_constraint(NOT_A_PERSON, Some("contrainte-prenom-conseille"), |app| {
        add_label(
            app,
            "fr",
            "contrainte-prenom-conseille",
            "Prénom conseillé.",
        );
        add_label(
            app,
            "en",
            "contrainte-prenom-conseille",
            "First name advised.",
        );
    });
    let mut state = open_dir(&dir);
    assert_eq!(state.status_bar(), None);
    assert_eq!(state.validation_count(), Some("⚠ 2 avertissements"));
    show(&mut state, "Sans prénom");
    let banner = form(&state, FORM).problems().expect("banner");
    assert_eq!(banner.lines, ["Prénom conseillé."]);
    assert_eq!(banner.summary, "⚠ 1 avertissement");
    // No field gives a problem without feature.
    for name in ["nom", "prenom"] {
        let attr = attr(&state, name);
        assert_eq!(
            form(&state, FORM).field_problems(field(&state, attr)),
            None,
            "{name}"
        );
    }
    state.dispatch(Intent::SetLanguage("en".into()));
    state.dispatch(Intent::ShowValidation);
    let dialog = state.dialog().expect("dialog");
    assert_eq!(dialog.title, "Validation problems");
    assert_eq!(
        dialog.lines,
        [
            "⚠ Dupont: First name advised.",
            "⚠ Sans prénom: First name advised."
        ]
    );
}

/// Scenarios "Sans message" (`model-constraints`) and "Contrainte sans message" (`ui-texts`).
#[test]
fn constraint_without_message() {
    let dir = directory_with_constraint(FIRST_NAME_SET, None, |_| {});
    let mut state = open_dir(&dir);
    assert_eq!(state.status_bar(), None);
    show(&mut state, "Sans prénom");
    let banner = form(&state, FORM).problems().expect("banner");
    assert_eq!(
        banner.lines,
        ["Prénom : Contrainte `prenomConseille` non respectée."]
    );
    state.dispatch(Intent::SetLanguage("en".into()));
    state.prepare();
    let banner = form(&state, FORM).problems().expect("banner");
    assert_eq!(
        banner.lines,
        ["First name: Constraint `prenomConseille` not satisfied."]
    );
}

/// Scenario "Message d'une contrainte manquant" (`labels`): a warning at the opening, whether
/// an object breaks the constraint or not, and `#key#` as its message.
#[test]
fn missing_message_of_a_constraint() {
    let dir =
        directory_with_constraint(FIRST_NAME_SET, Some("contrainte-prenom-conseille"), |_| {});
    let mut state = open_dir(&dir);
    assert_eq!(
        state.status_bar(),
        Some("⚠ 1 avertissement de configuration")
    );
    state.dispatch(Intent::ShowWarnings);
    let lines = state.dialog().expect("dialog").lines.to_vec();
    assert!(
        lines
            .iter()
            .any(|l| l.contains("contrainte-prenom-conseille") && l.contains("fr")),
        "{lines:?}"
    );
    state.dispatch(Intent::CloseDialog);
    show(&mut state, "Sans prénom");
    let banner = form(&state, FORM).problems().expect("banner");
    assert_eq!(banner.lines, ["Prénom : #contrainte-prenom-conseille#"]);
}

/// Scenario "Plusieurs sévérités" (`ui-texts`): one part per severity present, the most severe
/// first.
#[test]
fn several_severities() {
    let catalog = crate::texts::Catalog::new();
    let counts = crate::validation::Counts {
        errors: 1,
        warnings: 2,
        infos: 1,
    };
    let text = |language| crate::validation::count_text(&catalog, language, counts);
    assert_eq!(
        text(crate::texts::TextLanguage::French).as_deref(),
        Some("✖ 1 erreur · ⚠ 2 avertissements · ℹ 1 information")
    );
    assert_eq!(
        text(crate::texts::TextLanguage::English).as_deref(),
        Some("✖ 1 error · ⚠ 2 warnings · ℹ 1 notice")
    );
    let none = crate::validation::count_text(
        &catalog,
        crate::texts::TextLanguage::French,
        crate::validation::Counts::default(),
    );
    assert_eq!(none, None);
}
