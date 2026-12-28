//! The choice dialogs: a super class, a dotted path.

use super::*;

/// Scenarios "Propriétés d'un type de donnée", and "Chemin d'une comparaison" (opening) and
/// "Propriétés héritées" (`object-chooser`): the dialog of the path of `facetteMotif`, titled by
/// the field, has for root `DataType`, unfolded; the properties of `Type` come first, without a
/// row for `Type`; `baseType` has only `name`.
#[test]
fn properties_of_a_data_type() {
    let (_dir, state) = chooser_tests::pattern_dialog();
    let dialog = state.chooser().expect("a dialog");
    assert_eq!(dialog.title(), "Chemin");
    let root = dialog.node(0).expect("the root");
    assert!(root.expanded && root.depth == 0);
    assert_eq!(chooser_tests::rows(&state)[0], "DataType");
    assert_eq!(
        chooser_tests::children_of(&state, 0),
        [
            "name",
            "pattern",
            "min",
            "max",
            "minLength",
            "maxLength",
            "baseType"
        ]
    );
    let base_type = chooser_tests::row_at(&state, &["baseType"]);
    assert_eq!(chooser_tests::children_of(&state, base_type), ["name"]);
}

/// Scenario "Arbre de la fenêtre inchangé": the sets of the dialogs leave the tree of the window
/// as it was: the children of `Personne` are its attributes.
#[test]
fn tree_of_the_window_unchanged() {
    let mut state = open_editor();
    unfold(&mut state, "Classe : Personne");
    let personne = row(&state, "Classe : Personne");
    let children: Vec<String> = {
        let tree = tree(&state);
        let depth = tree.depth(personne);
        (personne + 1..tree.row_count())
            .take_while(|&r| tree.depth(r) > depth)
            .map(|r| tree.label(r).to_owned())
            .collect()
    };
    let text =
        std::fs::read_to_string(test_data().join("annuaire/annuaire.model.json")).expect("read");
    let file: serde_json::Value = serde_json::from_str(&text).expect("JSON");
    let personne = file["packages"][0]["classes"]
        .as_array()
        .expect("classes")
        .iter()
        .find(|c| c["name"] == "Personne")
        .expect("Personne");
    let attributes = personne["attributes"].as_array().expect("attributes").len();
    assert!(personne.get("superClass").is_none() && personne.get("references").is_none());
    assert_eq!(children.len(), attributes, "{children:?}");
    assert!(
        children.iter().all(|c| c.starts_with("Attribut ")),
        "{children:?}"
    );
}

/// Scenario "Chemin d'un cycle": `superClass` selected, chosen and without child; `name` cannot
/// be chosen.
#[test]
fn path_of_a_cycle() {
    let (_dir, mut state) = chooser_tests::metamodel_editor(|_| {});
    chooser_tests::select_constraint(&mut state, "Class", "cycleHeritage");
    chooser_tests::open_from_row(&mut state, "Cycle", 0, "Chemin");
    assert_eq!(
        chooser_tests::selected(&state),
        Some(vec!["superClass".to_owned()])
    );
    let dialog = state.chooser().expect("a dialog");
    let super_class = chooser_tests::row_at(&state, &["superClass"]);
    assert!(dialog.selectable(super_class));
    assert!(!dialog.node(super_class).expect("a row").expandable);
    assert!(!dialog.selectable(chooser_tests::row_at(&state, &["name"])));
}

/// Scenario "Attribut d'un `Unique`": `name` selected and chosen; `packages` and `classes`
/// cannot be.
#[test]
fn attribute_of_a_unique() {
    let (_dir, mut state) = chooser_tests::metamodel_editor(|_| {});
    chooser_tests::select_constraint(&mut state, "Package", "packageUnique");
    chooser_tests::open_from_row(&mut state, "Unique", 0, "Chemin");
    assert_eq!(
        chooser_tests::selected(&state),
        Some(vec!["name".to_owned()])
    );
    let dialog = state.chooser().expect("a dialog");
    assert!(dialog.selectable(chooser_tests::row_at(&state, &["name"])));
    for name in ["packages", "classes"] {
        assert!(
            !dialog.selectable(chooser_tests::row_at(&state, &[name])),
            "{name}"
        );
    }
}

/// Opens the dialog of the super class of the class shown.
fn open_super_class_dialog(state: &mut AppState) {
    let button = form(state, FORM)
        .link_chooser(chooser_tests::link_cell(state, "Super-classe"))
        .expect("a chooser button");
    state.dispatch(form(state, FORM).chooser_intent(&button));
    state.prepare();
    assert!(state.chooser().is_some());
}

/// Scenarios "Super-classe choisie dans l'arbre" and "Package non choisissable": the package
/// `annuaire` cannot be chosen; the class `Annuaire` chosen, then applied, is the super class of
/// `Personne`.
#[test]
fn super_class_chosen_in_the_tree() {
    let mut state = open_editor();
    select(&mut state, "Classe : Personne");
    open_super_class_dialog(&mut state);
    // The dialog starts at the workspace: the model edited, then the models imported.
    chooser_tests::toggle(&mut state, &["[Model]"]);
    chooser_tests::click(&mut state, &["[Model]", "annuaire"]);
    assert!(!state.chooser().expect("a dialog").can_choose());
    chooser_tests::toggle(&mut state, &["[Model]", "annuaire"]);
    chooser_tests::click(&mut state, &["[Model]", "annuaire", "Annuaire"]);
    chooser_tests::apply_intent(&mut state, ChooserIntent::Choose);
    assert!(state.chooser().is_none());
    form_intent(&mut state, FormIntent::Apply);
    assert_eq!(list_value(&state, "Super-classe").text, "Classe : Annuaire");
    let app = state.app.as_ref().expect("app");
    let store = app.context.document().store();
    let model = store.model();
    let class = model.class_id("Class").expect("Class");
    let super_class = model
        .class(class)
        .reference("superClass")
        .expect("superClass");
    let personne = shown(&state);
    let Some(ortelia_model::store::LinkRef::Object(target)) = store.link(personne, super_class)
    else {
        panic!("a super class");
    };
    assert_eq!(store.identifier_of(target), Some("Annuaire"));
}

/// Scenario "Chemin pointé choisi et enregistré": `pattern` chosen in the dialog for the
/// comparison of `facetteMotif`, applied, saved; the file written has this path, and compiles.
#[test]
fn dotted_path_chosen_and_saved() {
    let (dir, mut state) = chooser_tests::pattern_dialog();
    chooser_tests::click(&mut state, &["pattern"]);
    chooser_tests::apply_intent(&mut state, ChooserIntent::Choose);
    form_intent(&mut state, FormIntent::Apply);
    state.dispatch(Intent::Save);
    state.prepare();
    let text = std::fs::read_to_string(dir.path().join("model-editor/metamodel.model.json"))
        .expect("the model written");
    Model::compile(&[ModelFile::parse(&text).expect("parse")]).expect("compile");
    let file: serde_json::Value = serde_json::from_str(&text).expect("JSON");
    let data_type = file["packages"][0]["classes"]
        .as_array()
        .expect("classes")
        .iter()
        .find(|c| c["name"] == "DataType")
        .expect("DataType");
    let constraint = data_type["constraints"]
        .as_array()
        .expect("constraints")
        .iter()
        .find(|c| c["name"] == "facetteMotif")
        .expect("facetteMotif");
    let compare = &constraint["condition"]["conditions"][1];
    assert_eq!(compare["_type_"], "Compare");
    assert_eq!(compare["path"], "pattern");
}

/// Runs the action `action` of the tree on its selection.
fn tree_action(state: &mut AppState, action: &str) {
    state.dispatch(Intent::Action {
        view: TREE.into(),
        action: action.into(),
    });
    state.prepare();
}

/// Gives the name `name` to the object shown by the form, of class `class`, and applies.
fn name_shown(state: &mut AppState, class: &str, name: &str) {
    let attr = attr(state, class, "name");
    type_and_leave(state, attr, name);
    form_intent(state, FormIntent::Apply);
}

/// Scenarios "Deux classes Personne" (`model-editor`) and "Libellé qualifié par un homonyme"
/// (`object-references`).
#[test]
fn two_classes_personne() {
    let dir = test_data_copy();
    let mut state = open_editor_at(&dir.path().join("model-editor/app.json"));
    // A package `rh`, a class `Personne` in it, then a reference of this class: each created
    // object is selected, and shown by the form.
    select(&mut state, "Modèle");
    tree_action(&mut state, "nouveau-package-du-modele");
    name_shown(&mut state, "Package", "rh");
    tree_action(&mut state, "nouvelle-classe");
    name_shown(&mut state, "Class", "Personne");
    tree_action(&mut state, "nouvelle-reference");
    let name = attr(&state, "Reference", "name");
    type_and_leave(&mut state, name, "collegue");
    // The two classes have the same label: that of `rh` comes after, in the order of the
    // document.
    let intent = {
        let shown = form(&state, FORM);
        let cell = link_cell(&state, "Type");
        let entries = shown.link_candidates(cell);
        let personnes: Vec<_> = entries
            .iter()
            .filter(|e| e.text == "Classe : Personne")
            .collect();
        assert_eq!(personnes.len(), 2, "{entries:?}");
        shown
            .link_intent(cell, personnes[1].target)
            .expect("intent")
    };
    state.dispatch(intent);
    state.prepare();
    form_intent(&mut state, FormIntent::Apply);

    assert_eq!(problems(&state), []);
    let shown = labels(&state);
    assert!(
        shown
            .iter()
            .any(|l| l == "Référence collegue : rh.Personne"),
        "{shown:?}"
    );
    if !shown
        .iter()
        .any(|l| l == "Référence personnes : annuaire.Personne")
    {
        unfold(&mut state, "Classe : Annuaire");
    }
    let shown = labels(&state);
    assert!(
        shown
            .iter()
            .any(|l| l == "Référence personnes : annuaire.Personne"),
        "{shown:?}"
    );

    state.dispatch(Intent::Save);
    assert!(!state.is_modified());
    let file = model_file(&dir);
    assert_eq!(
        reference_in(&file, "Annuaire", "personnes")["type"],
        "annuaire.Personne"
    );
    let text = std::fs::read_to_string(&file).expect("read");
    let model = Model::compile(&[ModelFile::parse(&text).expect("parse")]).expect("compile");
    let rh = model.find_class("rh.Personne").expect("rh.Personne");
    let collegue = model.class(rh).reference("collegue").expect("collegue");
    assert_eq!(model.reference(collegue).target(), rh);
}

/// Scenario "Ouverture de l'éditeur d'essai" (`model-editor`).
#[test]
fn test_editor_opened() {
    let dir = test_editor_copy();
    let state = open_editor_at(&dir.path().join("model-editor/app.json"));
    assert!(state.open_errors().is_empty(), "{:?}", state.open_errors());
    assert!(state.warnings.is_empty(), "{:?}", state.warnings);
    assert_eq!(state.validation_count(), None);
    assert_eq!(
        outline(&state.menu_bar().expect("menu"))[..11],
        [
            "Fichier",
            "  Créer le modèle depuis un fichier JSON… [off]",
            "  ---",
            "  Nouveau modèle (Ctrl+N)",
            "  Ouvrir un modèle… (Ctrl+O)",
            "  Recharger le modèle",
            "  ---",
            "  Enregistrer (Ctrl+S) [off]",
            "  Enregistrer sous… (Ctrl+Maj+S)",
            "  ---",
            "  Quitter",
        ]
    );
}
