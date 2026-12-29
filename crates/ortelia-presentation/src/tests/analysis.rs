//! Tests of the analysis of the model edited by the editor of models (specification
//! `model-analysis`, deltas of `model-editor` and `metamodel`): its errors of compilation,
//! found at each revision, located on the objects and the fields, shown as problems, and
//! masked by a problem of the validation on the same feature.

use std::path::Path;

use ortelia_model::metamodel::ModelError;
use ortelia_model::store::ObjectId;
use ortelia_model::validation::{Feature, ProblemKind};
use ortelia_model::value::OwnedValue;
use tempfile::TempDir;

use crate::test_support::{form, test_data};
use crate::tests::model_editor::{
    FORM, attr, choose, constraint_problems, create_in, field_problem_lines, form_intent, marked,
    model_file, open_editor, open_editor_at, problems, rename, select, shown, test_data_copy,
    type_and_leave, unfold,
};
use crate::{AppState, FormIntent, Intent, LinkFate};

/// The errors of compilation of the document, with their objects and features.
fn compile_problems(state: &AppState) -> Vec<(ObjectId, Option<Feature>, ModelError)> {
    problems(state)
        .into_iter()
        .filter_map(|problem| match problem.kind {
            ProblemKind::Compile(error) => Some((problem.object, problem.feature, error)),
            _ => None,
        })
        .collect()
}

/// The feature `class.name` of the metamodel, as a problem gives it.
fn feature(state: &AppState, class: &str, name: &str) -> Option<Feature> {
    Some(Feature::Attribute(attr(state, class, name)))
}

/// The number of compilations of the models of the document since the opening.
fn analyses(state: &AppState) -> usize {
    state.app.as_ref().expect("app").validation.analyses
}

/// Gives the attribute `notes` of `Personne` an unlimited upper bound, which an attribute may
/// not have, and applies: the form shows it.
fn notes_multi_valued(state: &mut AppState) {
    unfold(state, "Classe : Personne");
    select(state, "Attribut notes : TexteLong");
    let upper_bound = attr(state, "Feature", "upperBound");
    type_and_leave(state, upper_bound, "*");
    form_intent(state, FormIntent::Apply);
}

/// The editor on a copy of `test-data` whose model file `annuaire.model.json` is changed by
/// `edit`.
fn editor_on_changed_directory(edit: impl FnOnce(String) -> String) -> (TempDir, AppState) {
    let dir = test_data_copy();
    let file = model_file(&dir);
    let text = std::fs::read_to_string(&file).expect("read");
    std::fs::write(&file, edit(text)).expect("write");
    let state = open_editor_at(&dir.path().join("model-editor/app.json"));
    (dir, state)
}

/// Scenarios "Erreur apparue après Appliquer", "Attribut multivalué", "Erreur montrée
/// dans l'éditeur", "Classe saine malgré une erreur" and "Erreur corrigée".
#[test]
fn error_after_apply() {
    let mut state = open_editor();
    assert_eq!(analyses(&state), 1);
    assert_eq!(compile_problems(&state), []);
    unfold(&mut state, "Classe : Personne");
    select(&mut state, "Attribut notes : TexteLong");
    let upper_bound = attr(&state, "Feature", "upperBound");
    type_and_leave(&mut state, upper_bound, "*");
    // Not applied: nothing compiled again, nothing reported.
    assert_eq!(compile_problems(&state), []);
    form_intent(&mut state, FormIntent::Apply);
    let notes = shown(&state);
    let [(object, on, error)] = &compile_problems(&state)[..] else {
        panic!("{:?}", compile_problems(&state))
    };
    assert_eq!(
        (*object, *on),
        (notes, Some(Feature::Attribute(upper_bound)))
    );
    assert!(
        matches!(error, ModelError::MultiValuedAttribute { .. }),
        "{error:?}"
    );
    // Shown as a problem: the field, the banner, the tree and the status bar.
    assert_eq!(field_problem_lines(&state, "Borne supérieure").len(), 1);
    let banner = form(&state, FORM).problems().expect("banner");
    assert_eq!(banner.summary, "✖ 1 erreur");
    assert_eq!(
        marked(&state),
        [
            "Espace de travail",
            "* Modèle",
            "Package : annuaire",
            "Classe : Personne",
            "Attribut notes : TexteLong"
        ]
    );
    assert_eq!(state.validation_count(), Some("✖ 1 erreur"));
    // The partial model: the sound classes compiled, `Personne` with its sound attributes.
    let model = state.analysis_model().expect("partial model").clone();
    let classes: Vec<&str> = model.classes().iter().map(|c| c.name()).collect();
    assert_eq!(classes, ["Racine", "Annuaire", "Personne"]);
    let person = model.class(model.class_id("Personne").expect("Personne"));
    let type_of = |name: &str| {
        let attr = model.attribute(person.attribute(name).expect(name));
        model.type_name(attr.attr_type()).to_owned()
    };
    assert_eq!(type_of("nom"), "String");
    assert_eq!(type_of("situation"), "SituationFamiliale");
    // Corrected and applied: no error any more.
    type_and_leave(&mut state, upper_bound, "1");
    form_intent(&mut state, FormIntent::Apply);
    assert_eq!(compile_problems(&state), []);
    assert_eq!(marked(&state), Vec::<String>::new());
}

/// Scenario "Sans nouvelle révision": compiled once per revision.
#[test]
fn without_new_revision() {
    let mut state = open_editor();
    state.prepare();
    state.prepare();
    assert_eq!(analyses(&state), 1);
    notes_multi_valued(&mut state);
    let count = analyses(&state);
    state.prepare();
    assert_eq!(analyses(&state), count);
}

/// Scenario "Message dans la langue courante": rendered again, not compiled again.
#[test]
fn message_in_the_current_language() {
    let mut state = open_editor();
    notes_multi_valued(&mut state);
    let french = field_problem_lines(&state, "Borne supérieure");
    let count = analyses(&state);
    state.dispatch(Intent::SetLanguage("en".into()));
    state.prepare();
    let english = field_problem_lines(&state, "Upper bound");
    assert_eq!(analyses(&state), count);
    assert_eq!((french.len(), english.len()), (1, 1));
    assert_ne!(french, english);
    assert!(french[0].contains("Personne") && english[0].contains("Personne"));
}

/// Scenario "Deux erreurs à la fois".
#[test]
fn two_errors_at_once() {
    let mut state = open_editor();
    notes_multi_valued(&mut state);
    let notes = shown(&state);
    select(&mut state, "Attribut nombre_enfants : Int");
    let children = shown(&state);
    let default_value = attr(&state, "Attribute", "defaultValue");
    type_and_leave(&mut state, default_value, "deux");
    form_intent(&mut state, FormIntent::Apply);
    let found: Vec<(ObjectId, Option<Feature>)> = compile_problems(&state)
        .into_iter()
        .map(|(object, feature, _)| (object, feature))
        .collect();
    assert_eq!(
        found,
        [
            (children, feature(&state, "Attribute", "defaultValue")),
            (notes, feature(&state, "Feature", "upperBound"))
        ]
    );
}

/// Scenario "Propriété déclarée deux fois": a duplicated identifier, as for two classes, since a
/// label of a configuration may designate an attribute.
#[test]
fn feature_declared_twice() {
    let mut state = open_editor();
    unfold(&mut state, "Classe : Personne");
    rename(&mut state, "Attribut prenom : String", "Feature", "nom");
    let found = problems(&state);
    assert_eq!(found.len(), 2, "{found:?}");
    assert!(
        found
            .iter()
            .all(|p| p.kind == ProblemKind::DuplicateIdentifier
                && p.feature == feature(&state, "Feature", "name")),
        "{found:?}"
    );
}

/// Scenario "Attribut créé sans nom ni type": the validation reports it, the compilation leaves
/// it out.
#[test]
fn attribute_created_without_name_nor_type() {
    let mut state = open_editor();
    create_in(&mut state, "Classe : Personne", "nouvel-attribut");
    let created = shown(&state);
    let required: Vec<Option<Feature>> = problems(&state)
        .into_iter()
        .filter(|p| p.object == created)
        .map(|p| {
            assert!(matches!(p.kind, ProblemKind::Required { .. }), "{p:?}");
            p.feature
        })
        .collect();
    let type_ref = {
        let model = state.app.as_ref().expect("app").context.document().model();
        let class = model.class(model.class_id("Attribute").expect("Attribute"));
        Feature::Reference(class.reference("type").expect("type"))
    };
    assert_eq!(
        required,
        [feature(&state, "Feature", "name"), Some(type_ref)]
    );
    assert_eq!(compile_problems(&state), []);
    let model = state.analysis_model().expect("partial model");
    let person = model.class(model.class_id("Personne").expect("Personne"));
    assert_eq!(person.attributes().len(), 9);
}

/// Scenario "Modèle fautif enregistré": never blocking.
#[test]
fn faulty_model_saved() {
    let dir = test_data_copy();
    let mut state = open_editor_at(&dir.path().join("model-editor/app.json"));
    notes_multi_valued(&mut state);
    assert_eq!(compile_problems(&state).len(), 1);
    state.dispatch(Intent::Save);
    assert_eq!(state.dialog(), None);
    assert!(!state.is_modified());
    let text = std::fs::read_to_string(model_file(&dir)).expect("read");
    let file: serde_json::Value = serde_json::from_str(&text).expect("JSON");
    let notes = (file["packages"][0]["classes"][2]["attributes"].as_array())
        .expect("attributes")
        .iter()
        .find(|a| a["name"] == "notes");
    assert_eq!(notes.expect("notes")["upperBound"], -1);
}

/// Scenario "Chemin d'une condition qui ne désigne plus rien": on the condition, not on its
/// constraint.
#[test]
fn path_of_a_condition() {
    let (_dir, mut state) = editor_on_changed_directory(|text| {
        text.replacen(
            r#""name": "Personne","#,
            r#""name": "Personne",
          "constraints": [ { "name": "nomConnu",
            "condition": { "_type_": "Compare", "path": "nom", "op": "NE", "value": "x" } } ],"#,
            1,
        )
    });
    assert_eq!(compile_problems(&state), []);
    unfold(&mut state, "Classe : Personne");
    crate::tests::model_editor::ask_deletion(&mut state, "Attribut nom : String");
    // Nothing designates it by a reference: a path is a text.
    state.dispatch(Intent::ConfirmDelete(LinkFate::Keep));
    state.prepare();
    let found = compile_problems(&state);
    let [(object, on, _)] = &found[..] else {
        panic!("{found:?}")
    };
    let store = state.app.as_ref().expect("app").context.document().store();
    let class = store.model().class(store.class_of(*object));
    assert_eq!(class.name(), "Compare");
    assert_eq!(
        *on,
        Some(Feature::Attribute(class.attribute("path").expect("path")))
    );
}

/// Scenario "Super-classe introuvable" (`La validation l'emporte`).
#[test]
fn unknown_super_class_masked() {
    let (_dir, mut state) = editor_on_changed_directory(|text| {
        text.replacen(
            r#""name": "Personne","#,
            r#""name": "Personne", "superClass": "Inconnue","#,
            1,
        )
    });
    select(&mut state, "Classe : Personne");
    let person = shown(&state);
    let kinds: Vec<ProblemKind> = problems(&state)
        .into_iter()
        .filter(|p| p.object == person)
        .map(|p| p.kind)
        .collect();
    assert!(
        matches!(kinds[..], [ProblemKind::Unresolved { .. }]),
        "{kinds:?}"
    );
}

/// Scenario "Cycle d'héritage" (`La validation l'emporte`).
#[test]
fn inheritance_cycle_masked() {
    let mut state = open_editor();
    select(&mut state, "Classe : Personne");
    choose(&mut state, "Super-classe", "Classe : Personne");
    form_intent(&mut state, FormIntent::Apply);
    let class = shown(&state);
    assert_eq!(
        constraint_problems(&state),
        [(class, "cycleHeritage".to_owned(), crate::Severity::Error)]
    );
    assert_eq!(compile_problems(&state), []);
}

/// Scenario "Bornes incohérentes" (`La validation l'emporte`).
#[test]
fn inconsistent_bounds_masked() {
    let mut state = open_editor();
    unfold(&mut state, "Classe : Annuaire");
    select(&mut state, "Référence personnes : Personne");
    let (lower, upper) = (
        attr(&state, "Feature", "lowerBound"),
        attr(&state, "Feature", "upperBound"),
    );
    type_and_leave(&mut state, lower, "3");
    type_and_leave(&mut state, upper, "2");
    form_intent(&mut state, FormIntent::Apply);
    let reference = shown(&state);
    let constraints: Vec<String> = constraint_problems(&state)
        .into_iter()
        .filter(|(object, _, _)| *object == reference)
        .map(|(_, name, _)| name)
        .collect();
    assert_eq!(constraints, ["bornes"]);
    assert_eq!(compile_problems(&state), []);
}

/// Scenario "Deux classes de même nom" (`La validation l'emporte`).
#[test]
fn two_classes_of_the_same_name_masked() {
    let mut state = open_editor();
    rename(&mut state, "Classe : Annuaire", "Class", "Personne");
    let found = problems(&state);
    assert_eq!(found.len(), 2, "{found:?}");
    assert!(
        found
            .iter()
            .all(|p| p.kind == ProblemKind::DuplicateIdentifier
                && p.feature == feature(&state, "Class", "name")),
        "{found:?}"
    );
}

/// Scenario "Motif invalide" (`model-editor`).
#[test]
fn invalid_pattern() {
    let mut state = open_editor();
    select(&mut state, "Type de donnée : TexteLong");
    let pattern = attr(&state, "DataType", "pattern");
    type_and_leave(&mut state, pattern, "[a-z");
    form_intent(&mut state, FormIntent::Apply);
    let data_type = shown(&state);
    let found: Vec<(ObjectId, Option<Feature>)> = compile_problems(&state)
        .into_iter()
        .map(|(object, feature, _)| (object, feature))
        .collect();
    assert_eq!(found, [(data_type, Some(Feature::Attribute(pattern)))]);
    // The field `Motif` is in the group `Chaîne`: found by its attribute.
    let shown = form(&state, FORM);
    let cell = shown.field(pattern).expect("field");
    assert_eq!(shown.field_problems(cell).expect("problems").lines.len(), 1);
}

/// Scenario "Classe cible sans identifiant" (`model-editor`).
#[test]
fn target_class_without_identifier() {
    let mut state = open_editor();
    create_in(&mut state, "Classe : Annuaire", "nouvelle-reference");
    let name = attr(&state, "Feature", "name");
    type_and_leave(&mut state, name, "responsable");
    choose(&mut state, "Type", "Classe : Personne");
    let containment = attr(&state, "Reference", "containment");
    form_intent(
        &mut state,
        FormIntent::Set {
            attr: containment,
            value: OwnedValue::Bool(false),
        },
    );
    form_intent(&mut state, FormIntent::Apply);
    let reference = shown(&state);
    let found = compile_problems(&state);
    let [(object, Some(Feature::Reference(on)), error)] = &found[..] else {
        panic!("{found:?}")
    };
    assert_eq!(*object, reference);
    let store = state.app.as_ref().expect("app").context.document().store();
    assert_eq!(store.model().reference(*on).name(), "type");
    assert!(
        matches!(error, ModelError::TargetWithoutIdentifier { .. }),
        "{error:?}"
    );
}

/// The editor on a copy of `test-data` whose source `modele` reads the model of the weather
/// network.
fn editor_on_network() -> (TempDir, AppState) {
    let dir = test_data_copy();
    let network = dir.path().join("reseau-meteo");
    std::fs::create_dir_all(&network).expect("folder");
    std::fs::copy(
        test_data().join("reseau-meteo/reseau.model.json"),
        network.join("reseau.model.json"),
    )
    .expect("copy");
    let app = dir.path().join("model-editor/app.json");
    let text = std::fs::read_to_string(&app).expect("read");
    let text = text.replace(
        "\"../annuaire/annuaire.model.json\"",
        "\"../reseau-meteo/reseau.model.json\"",
    );
    std::fs::write(&app, text).expect("write");
    let state = open_editor_at(Path::new(&app));
    (dir, state)
}

/// Scenarios "Réseau météo et métamodèle" and "Attribut qui redéclare un attribut hérité"
/// (`model-editor`).
#[test]
fn network_and_redeclared_attribute() {
    let (_dir, mut state) = editor_on_network();
    assert_eq!(compile_problems(&state), []);
    assert!(state.analysis_model().is_some());
    create_in(&mut state, "Classe : Thermometre", "nouvel-attribut");
    let name = attr(&state, "Feature", "name");
    type_and_leave(&mut state, name, "modele");
    choose(&mut state, "Type", "Type de base : String");
    form_intent(&mut state, FormIntent::Apply);
    let created = shown(&state);
    let found: Vec<(ObjectId, Option<Feature>)> = compile_problems(&state)
        .into_iter()
        .map(|(object, feature, _)| (object, feature))
        .collect();
    assert_eq!(found, [(created, Some(Feature::Attribute(name)))]);
    assert_eq!(field_problem_lines(&state, "Nom").len(), 1);
    assert!(
        marked(&state)
            .iter()
            .any(|row| row == "Classe : Thermometre <- Capteur")
    );
}

/// Scenarios "Réseau météo et métamodèle" (`model-editor`) and "Métamodèle édité comme des
/// données" (`metamodel`).
#[test]
fn metamodel_edited_as_data() {
    let (_dir, state) = crate::tests::model_editor::metamodel_in_the_editor();
    assert!(state.analysis_model().is_some());
    assert_eq!(compile_problems(&state), []);
}

/// Scenario "Annuaire" (`model-editor`): the model edited is compiled, without error.
#[test]
fn directory_compiled_without_error() {
    let state = open_editor();
    assert_eq!(analyses(&state), 1);
    assert_eq!(state.validation_count(), None);
    assert_eq!(compile_problems(&state), []);
}

/// A warning of the validation does not mask an error of the compilation on the same feature:
/// a pattern for a base type `Int` (warning `facetteMotif`) that is not a valid expression.
#[test]
fn warning_does_not_mask_an_error() {
    let mut state = open_editor();
    select(&mut state, "Type de donnée : TexteLong");
    let pattern = attr(&state, "DataType", "pattern");
    type_and_leave(&mut state, pattern, "[a-z");
    choose(&mut state, "Type de base", "Type de base : Int");
    form_intent(&mut state, FormIntent::Apply);
    let data_type = shown(&state);
    assert_eq!(
        constraint_problems(&state),
        [(
            data_type,
            "facetteMotif".to_owned(),
            crate::Severity::Warning
        )]
    );
    let found: Vec<(ObjectId, Option<Feature>)> = compile_problems(&state)
        .into_iter()
        .map(|(object, feature, _)| (object, feature))
        .collect();
    assert_eq!(found, [(data_type, Some(Feature::Attribute(pattern)))]);
}
