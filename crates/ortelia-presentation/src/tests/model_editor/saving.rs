//! The changes made, then saved, on a copy of `test-data`: imports, attributes, references.

use super::*;

/// Scenario "Import créé et enregistré": the import is shown before the packages, with its
/// icon, and written in the model file.
#[test]
fn import_created_and_saved() {
    let dir = test_data_copy();
    let mut state = open_editor_at(&dir.path().join("model-editor/app.json"));
    create_in(&mut state, "Modèle", "nouvel-import");
    let model = attr(&state, "Import", "model");
    type_and_leave(&mut state, model, "ortelia:metamodel");
    form_intent(&mut state, FormIntent::Apply);
    let shown = labels(&state);
    let position = |label: &str| {
        (shown.iter())
            .position(|shown| shown == label)
            .unwrap_or_else(|| panic!("{label} in {shown:?}"))
    };
    assert!(position("Import : ortelia:metamodel") < position("Package : annuaire"));
    assert_eq!(
        icon_of(&state, "Import : ortelia:metamodel"),
        (Some("import".to_owned()), Vec::new())
    );
    // The built-in model imported: no problem of compilation.
    assert_eq!(problems(&state), []);
    state.dispatch(Intent::Save);
    assert!(!state.is_modified());
    let text = std::fs::read_to_string(model_file(&dir)).expect("read");
    let file: serde_json::Value = serde_json::from_str(&text).expect("JSON");
    assert_eq!(
        file["imports"],
        serde_json::json!([ { "model": "ortelia:metamodel" } ])
    );
}

/// Scenario "Modèle de l'éditeur analysé avec le métamodèle importé" (`model-analysis`): the
/// editor edits its own model, `editor.model.json`, which imports the built-in metamodel.
#[test]
fn editor_model_analysed_with_the_metamodel_imported() {
    let dir = test_data_copy();
    let app_file = dir.path().join("model-editor/app.json");
    let app = std::fs::read_to_string(&app_file).expect("read");
    let app = app.replace("../annuaire/annuaire.model.json", "editor.model.json");
    std::fs::write(&app_file, app).expect("write");
    let state = open_editor_at(&app_file);
    assert!(state.open_errors().is_empty(), "{:?}", state.open_errors());
    // No error of compilation. The types `Model` and `BaseType` are not objects of the
    // document: the validation reports them unresolved, which is not the analysis.
    let compile: Vec<_> = (problems(&state).into_iter())
        .filter(|problem| {
            matches!(
                problem.kind,
                ortelia_model::validation::ProblemKind::Compile(_)
            )
        })
        .collect();
    assert_eq!(compile, []);
    let model = state.analysis_model().expect("partial model");
    let workspace = model.class(model.class_id("Workspace").expect("Workspace"));
    let reference = model.reference(workspace.reference("model").expect("model"));
    assert_eq!(Some(reference.target()), model.metamodel_class("Model"));
}

/// Scenario "Attribut rendu multiple".
#[test]
fn attribute_made_multiple() {
    let dir = test_data_copy();
    let mut state = open_editor_at(&dir.path().join("model-editor/app.json"));
    unfold(&mut state, "Classe : Personne");
    select(&mut state, "Attribut prenom : String");
    let upper_bound = attr(&state, "Attribute", "upperBound");
    type_and_leave(&mut state, upper_bound, "*");
    assert_eq!(value(&state, "Borne supérieure"), text("*"));
    form_intent(&mut state, FormIntent::Apply);
    state.dispatch(Intent::Save);
    assert!(!state.is_modified());
    let prenom = attributes_in(&model_file(&dir), "Personne")
        .into_iter()
        .find(|a| a["name"] == "prenom")
        .expect("prenom");
    assert_eq!(prenom["upperBound"], -1);
}

/// Scenario "Attribut renommé": the file saved compiles as a model.
#[test]
fn attribute_renamed() {
    let dir = test_data_copy();
    let mut state = open_editor_at(&dir.path().join("model-editor/app.json"));
    unfold(&mut state, "Classe : Personne");
    select(&mut state, "Attribut notes : TexteLong");
    let name = attr(&state, "Attribute", "name");
    type_and_leave(&mut state, name, "remarques");
    form_intent(&mut state, FormIntent::Apply);
    state.dispatch(Intent::Save);
    assert!(!state.is_modified());
    let text = std::fs::read_to_string(model_file(&dir)).expect("read");
    let model = Model::compile(&[ModelFile::parse(&text).expect("parse")]).expect("compile");
    let personne = model.class(model.class_id("Personne").expect("Personne"));
    assert!(personne.attribute("remarques").is_some());
    assert!(personne.attribute("notes").is_none());
}

/// The icon of the row `label` of the tree: the identifiers of its icon and of its decorations.
fn icon_of(state: &AppState, label: &str) -> (Option<String>, Vec<String>) {
    let icon = tree(state).icon(row(state, label)).expect("icon");
    let name = |id: crate::IconId| state.icons()[id.0].id.clone();
    (
        icon.icon.map(declared).map(name),
        icon.decorations
            .into_iter()
            .map(|(id, _)| name(id))
            .collect(),
    )
}

/// Scenario "Icône à jour" (`tree-view`): the decoration follows the upper bound applied.
#[test]
fn icon_up_to_date() {
    let mut state = open_editor();
    unfold(&mut state, "Classe : Personne");
    let label = "Attribut prenom : String";
    assert_eq!(
        icon_of(&state, label),
        (Some("attribut".to_owned()), vec![])
    );
    select(&mut state, label);
    let upper_bound = attr(&state, "Attribute", "upperBound");
    type_and_leave(&mut state, upper_bound, "*");
    form_intent(&mut state, FormIntent::Apply);
    assert_eq!(
        icon_of(&state, label),
        (Some("attribut".to_owned()), vec!["multiple".to_owned()])
    );
}

/// The icon of the row `label`, without decoration.
fn plain(state: &AppState, label: &str) -> String {
    let (icon, decorations) = icon_of(state, label);
    assert!(decorations.is_empty(), "{label}: {decorations:?}");
    icon.unwrap_or_else(|| panic!("{label}: no icon"))
}

/// Scenario "Genres distingués".
#[test]
fn kinds_told_apart() {
    let mut state = open_editor();
    unfold(&mut state, "Package : annuaire");
    let icons: Vec<String> = [
        "Espace de travail",
        "Modèle",
        "Package : annuaire",
        "Classe : Personne",
        "Énuméré : SituationFamiliale",
        "Type de donnée : TexteLong",
        "Types de base",
        "Type de base : String",
    ]
    .iter()
    .map(|label| plain(&state, label))
    .collect();
    assert_eq!(
        icons,
        [
            "espace",
            "modele",
            "package",
            "classe",
            "enumere",
            "type-de-donnee",
            "types-de-base",
            "type-de-base"
        ]
    );
    for label in BASE_TYPES {
        assert_eq!(plain(&state, label), "type-de-base");
    }
}

/// Scenario "Référence multiple et attributs simples".
#[test]
fn multiple_reference_and_single_attributes() {
    let mut state = open_editor();
    unfold(&mut state, "Classe : Annuaire");
    unfold(&mut state, "Classe : Personne");
    assert_eq!(
        icon_of(&state, "Référence personnes : Personne"),
        (Some("reference".to_owned()), vec!["multiple".to_owned()])
    );
    assert_eq!(
        icon_of(&state, "Attribut nom : String"),
        (Some("attribut".to_owned()), vec!["un".to_owned()])
    );
    assert_eq!(plain(&state, "Attribut prenom : String"), "attribut");
}

/// Scenario "Cardinalités": one decoration at most, for the bounds applied; none for `0..1`.
#[test]
fn cardinalities() {
    let mut state = open_editor();
    unfold(&mut state, "Classe : Personne");
    let label = "Attribut prenom : String";
    select(&mut state, label);
    let lower_bound = attr(&state, "Attribute", "lowerBound");
    let upper_bound = attr(&state, "Attribute", "upperBound");
    for (attr, text, decoration) in [
        (lower_bound, "1", Some("un")),
        (upper_bound, "*", Some("un-ou-plus")),
        (lower_bound, "0", Some("multiple")),
        (upper_bound, "3", Some("intervalle")),
        (upper_bound, "1", None),
    ] {
        type_and_leave(&mut state, attr, text);
        form_intent(&mut state, FormIntent::Apply);
        let decorations: Vec<String> = decoration.map(str::to_owned).into_iter().collect();
        assert_eq!(
            icon_of(&state, label),
            (Some("attribut".to_owned()), decorations),
            "{text}"
        );
    }
}

/// Scenario "Classe rendue abstraite", on a copy of `test-data`: the document changes, never the
/// file.
#[test]
fn class_made_abstract() {
    let dir = test_data_copy();
    let mut state = open_editor_at(&dir.path().join("model-editor/app.json"));
    select(&mut state, "Classe : Personne");
    let attr = attr(&state, "Class", "abstract");
    form_intent(
        &mut state,
        FormIntent::Set {
            attr,
            value: OwnedValue::Bool(true),
        },
    );
    assert_eq!(plain(&state, "Classe : Personne"), "classe");
    form_intent(&mut state, FormIntent::Apply);
    assert_eq!(plain(&state, "Classe : Personne"), "classe-abstraite");
}

/// Scenario "Littéral".
#[test]
fn literal() {
    let mut state = open_editor();
    unfold(&mut state, "Énuméré : SituationFamiliale");
    assert_eq!(plain(&state, "CELIBATAIRE"), "litteral");
}

/// Scenario "Changement de langue" of « Bandeau du formulaire » (`form-view`), and scenario
/// « Référence sélectionnée » of « Bandeau de l'éditeur » (`model-editor`).
#[test]
fn banner_of_the_editor() {
    let mut state = open_editor();
    select(&mut state, "Classe : Personne");
    let label = |state: &AppState| form(state, FORM).banner().and_then(|b| b.label);
    assert_eq!(label(&state).as_deref(), Some("Classe : Personne"));
    state.dispatch(Intent::SetLanguage("en".to_owned()));
    state.prepare();
    assert_eq!(label(&state).as_deref(), Some("Class: Personne"));

    let mut state = open_editor();
    unfold(&mut state, "Classe : Annuaire");
    select(&mut state, "Référence personnes : Personne");
    let banner = form(&state, FORM).banner().expect("banner");
    let icon = banner.icon.expect("icon");
    let name = |id: crate::IconId| state.icons()[id.0].id.clone();
    assert_eq!(
        icon.icon.map(declared).map(name).as_deref(),
        Some("reference")
    );
    let decorations: Vec<String> = icon
        .decorations
        .into_iter()
        .map(|(id, _)| name(id))
        .collect();
    assert_eq!(decorations, ["multiple"]);
    assert_eq!(
        banner.label.as_deref(),
        Some("Référence personnes : Personne")
    );
}
