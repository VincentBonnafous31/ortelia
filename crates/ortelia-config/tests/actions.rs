//! Tests of the actions of `app.json` (specification `app-config`, format 0.16): their reading,
//! their check against the model and against the widgets that cite them, their shortcuts.

use std::sync::Arc;

use ortelia_config::{
    ActionDef, AppFile, CheckedActionKind, CheckedApp, CheckedView, ConfigError, ConfigWarning,
    CreateActionDef, DeleteActionDef, Shortcut, ShortcutKey,
};
use ortelia_model::metamodel::{Model, ModelFile};
use serde_json::{Value, json};

fn example(path: &str) -> String {
    let path = format!("{}/../../examples/{path}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn compile(text: &str) -> Arc<Model> {
    Arc::new(Model::compile(&[ModelFile::parse(text).expect("parse")]).expect("compile"))
}

fn directory_model() -> Arc<Model> {
    compile(&example("annuaire/annuaire.model.json"))
}

/// The `app.json` of the directory, as a JSON value to alter.
fn directory() -> Value {
    serde_json::from_str(&example("annuaire/app.json")).expect("JSON")
}

/// The widget of the tree, of the table and of the form of the directory.
fn tree_widget(app: &mut Value) -> &mut Value {
    &mut app["window"]["content"]["children"][0]["widget"]
}

fn table_widget(app: &mut Value) -> &mut Value {
    &mut app["window"]["content"]["children"][1]["children"][0]["widget"]
}

fn form_widget(app: &mut Value) -> &mut Value {
    &mut app["window"]["content"]["children"][1]["children"][1]["widget"]
}

/// The action of identifier `id` of the directory.
fn action<'a>(app: &'a mut Value, id: &str) -> &'a mut Value {
    app["actions"]
        .as_array_mut()
        .expect("actions")
        .iter_mut()
        .find(|a| a["id"] == id)
        .unwrap_or_else(|| panic!("no action {id}"))
}

fn parse(app: &Value) -> Result<AppFile, ConfigError> {
    AppFile::parse(&app.to_string())
}

/// The error of reading `app`, as displayed.
fn parse_error(app: &Value) -> String {
    parse(app).expect_err("refused").to_string()
}

fn check_with(app: &Value, model: &Model) -> Result<CheckedApp, Vec<ConfigError>> {
    parse(app).expect("parse").check(model)
}

fn check(app: &Value) -> Result<CheckedApp, Vec<ConfigError>> {
    check_with(app, &directory_model())
}

/// The errors of the check of `app`, with the model of the directory.
fn errors(app: &Value) -> Vec<ConfigError> {
    check(app).expect_err("errors")
}

/// Asserts that `errors` is the single error `expected`, whose message cites each of `cited`
/// in back quotes.
fn assert_single(errors: &[ConfigError], expected: ConfigError, cited: &[&str]) {
    assert_eq!(errors, [expected]);
    let message = errors[0].to_string();
    for name in cited {
        assert!(message.contains(&format!("`{name}`")), "{name}: {message}");
    }
}

// --- Reading ---

/// Scenarios "Application de l'annuaire" (its actions) and "Actions de l'annuaire".
#[test]
fn actions_of_the_directory() {
    let app = parse(&directory()).expect("parse");
    assert_eq!(
        app.actions,
        [
            ActionDef::Create(CreateActionDef {
                id: "ajouter-personne".into(),
                label: "action.ajouter-personne".into(),
                shortcut: Some("Ctrl+N".into()),
                owner: "Annuaire".into(),
                reference: "personnes".into(),
                class: None,
            }),
            ActionDef::Delete(DeleteActionDef {
                id: "supprimer-personne".into(),
                label: "action.supprimer-personne".into(),
                shortcut: Some("Delete".into()),
                class: Some("Personne".into()),
            }),
        ]
    );
    let both = ["ajouter-personne", "supprimer-personne"];
    let views = app.window.content.clone();
    let ortelia_config::Content::Split(general) = views else {
        panic!("a split")
    };
    let ortelia_config::Content::View(tree) = &general.children[0] else {
        panic!("a view")
    };
    assert_eq!(tree.widget.context_menu(), both);
    assert!(tree.widget.toolbar().is_empty());
    let ortelia_config::Content::Split(principal) = &general.children[1] else {
        panic!("a split")
    };
    let ortelia_config::Content::View(table) = &principal.children[0] else {
        panic!("a view")
    };
    assert_eq!(table.widget.toolbar(), both);
    assert_eq!(table.widget.context_menu(), both);
}

/// Scenario "Genre inconnu".
#[test]
fn unknown_kind_of_action() {
    let mut app = directory();
    action(&mut app, "ajouter-personne")["_type_"] = json!("Move");
    let message = parse_error(&app);
    assert!(message.contains("Move"), "{message}");
}

/// Scenario "Création sans référence".
#[test]
fn creation_without_reference() {
    let mut app = directory();
    action(&mut app, "ajouter-personne")
        .as_object_mut()
        .expect("object")
        .remove("reference");
    let message = parse_error(&app);
    assert!(message.contains("reference"), "{message}");
}

/// Scenario "Référence sur une suppression".
#[test]
fn reference_on_a_deletion() {
    let mut app = directory();
    action(&mut app, "supprimer-personne")["reference"] = json!("personnes");
    let message = parse_error(&app);
    assert!(message.contains("reference"), "{message}");
}

/// Scenarios "Bandeau d'un arbre" and "Menu d'un formulaire"; neither has a place on a view.
#[test]
fn actions_refused_where_a_widget_has_none() {
    let mut app = directory();
    tree_widget(&mut app)["toolbar"] = json!(["ajouter-personne"]);
    let message = parse_error(&app);
    assert!(message.contains("toolbar"), "{message}");

    let mut app = directory();
    form_widget(&mut app)["contextMenu"] = json!(["supprimer-personne"]);
    let message = parse_error(&app);
    assert!(message.contains("contextMenu"), "{message}");

    let mut app = directory();
    app["window"]["content"]["children"][1]["children"][0]["toolbar"] = json!([]);
    let message = parse_error(&app);
    assert!(message.contains("toolbar"), "{message}");
}

// --- Checking against the model ---

/// Scenarios "Classe créée déduite", "Raccourcis de l'annuaire" and "Référence montrée": the
/// actions checked, resolved, and cited by the views.
#[test]
fn actions_of_the_directory_checked() {
    let model = directory_model();
    let checked = check(&directory()).expect("check");
    let class = |name| model.class_id(name).expect(name);
    let personnes = model
        .class(class("Annuaire"))
        .reference("personnes")
        .expect("personnes");
    assert_eq!(checked.actions.len(), 2);
    let add = &checked.actions[0];
    assert_eq!(
        (add.id.as_str(), add.label.as_str()),
        ("ajouter-personne", "action.ajouter-personne")
    );
    assert_eq!(
        add.kind,
        CheckedActionKind::Create {
            owner: class("Annuaire"),
            reference: personnes,
            class: class("Personne")
        }
    );
    assert_eq!(
        add.shortcut,
        Some(Shortcut {
            ctrl: true,
            shift: false,
            alt: false,
            key: ShortcutKey::Letter('N')
        })
    );
    let delete = &checked.actions[1];
    assert_eq!(delete.id, "supprimer-personne");
    assert_eq!(
        delete.kind,
        CheckedActionKind::Delete {
            class: Some(class("Personne"))
        }
    );
    assert_eq!(
        delete.shortcut.map(|s| s.to_string()).as_deref(),
        Some("Delete")
    );

    let views = checked.window.content.views();
    let CheckedView::Tree(tree) = views[0] else {
        panic!("a tree")
    };
    assert_eq!(tree.context_menu, [0, 1]);
    let CheckedView::Table(table) = views[1] else {
        panic!("a table")
    };
    assert_eq!(
        (table.toolbar.as_slice(), table.context_menu.as_slice()),
        (&[0, 1][..], &[0, 1][..])
    );
    assert!(checked.warnings.is_empty(), "{:?}", checked.warnings);
}

/// Scenario "Identifiant en double".
#[test]
fn duplicate_action_identifier() {
    let mut app = directory();
    let copy = action(&mut app, "supprimer-personne").clone();
    app["actions"].as_array_mut().expect("actions").push(copy);
    assert_single(
        &errors(&app),
        ConfigError::DuplicateAction {
            id: "supprimer-personne".into(),
        },
        &["supprimer-personne"],
    );
}

/// Scenario "Classe propriétaire inconnue".
#[test]
fn unknown_owner() {
    let mut app = directory();
    action(&mut app, "ajouter-personne")["owner"] = json!("Anuaire");
    assert_single(
        &errors(&app),
        ConfigError::UnknownActionClass {
            action: "ajouter-personne".into(),
            class: "Anuaire".into(),
        },
        &["ajouter-personne", "Anuaire"],
    );
}

/// An action `Create` of identifier `a`, with the given keys, added to the directory.
fn with_create(keys: Value) -> Value {
    let mut app = directory();
    let mut action = json!({ "_type_": "Create", "id": "a", "label": "action.a" });
    for (key, value) in keys.as_object().expect("object") {
        action[key] = value.clone();
    }
    app["actions"].as_array_mut().expect("actions").push(action);
    app
}

/// Scenario "Attribut cité comme référence".
#[test]
fn attribute_cited_as_reference() {
    let app = with_create(json!({ "owner": "Personne", "reference": "nom" }));
    assert_single(
        &errors(&app),
        ConfigError::UnknownActionReference {
            action: "a".into(),
            class: "Personne".into(),
            reference: "nom".into(),
        },
        &["a", "nom"],
    );
}

/// Scenario "Classe incompatible".
#[test]
fn class_not_held_by_the_reference() {
    let mut app = directory();
    action(&mut app, "ajouter-personne")["class"] = json!("Annuaire");
    assert_single(
        &errors(&app),
        ConfigError::ActionClassMismatch {
            action: "ajouter-personne".into(),
            class: "Annuaire".into(),
            reference: "personnes".into(),
        },
        &["ajouter-personne", "Annuaire"],
    );
}

/// An application of the weather network, with one action `Create` of identifier `a`, of owner
/// `Station` and of reference `equipements`, and the given keys.
fn network_errors(keys: Value) -> Vec<ConfigError> {
    let mut action = json!({ "_type_": "Create", "id": "a", "label": "action.a",
                             "owner": "Station", "reference": "equipements" });
    for (key, value) in keys.as_object().expect("object") {
        action[key] = value.clone();
    }
    let app = json!({ "formatVersion": "0.16", "id": "r", "name": "R", "languages": ["fr"],
        "model": { "files": ["reseau.model.json"], "root": "Reseau" },
        "actions": [action],
        "window": { "content": { "_type_": "View", "id": "stations",
            "widget": { "_type_": "Table", "data": "/stations" } } } });
    let model = compile(&example("reseau-meteo/reseau.model.json"));
    check_with(&app, &model).expect_err("errors")
}

/// Scenarios "Cible abstraite sans classe" and "Classe abstraite"; a concrete subclass is
/// accepted.
#[test]
fn abstract_class_created() {
    assert_single(
        &network_errors(json!({})),
        ConfigError::AbstractActionClass {
            action: "a".into(),
            class: "Equipement".into(),
        },
        &["a", "Equipement"],
    );
    assert_single(
        &network_errors(json!({ "class": "Capteur" })),
        ConfigError::AbstractActionClass {
            action: "a".into(),
            class: "Capteur".into(),
        },
        &["a", "Capteur"],
    );
    let mut action = json!({ "_type_": "Create", "id": "a", "label": "action.a",
                             "owner": "Station", "reference": "equipements",
                             "class": "Thermometre" });
    action["shortcut"] = json!("Insert");
    let app = json!({ "formatVersion": "0.16", "id": "r", "name": "R", "languages": ["fr"],
        "model": { "files": ["reseau.model.json"], "root": "Reseau" },
        "actions": [action],
        "window": { "content": { "_type_": "View", "id": "stations",
            "widget": { "_type_": "Table", "data": "/stations" } } } });
    let model = compile(&example("reseau-meteo/reseau.model.json"));
    let checked = check_with(&app, &model).expect("concrete subclass");
    assert!(matches!(
        checked.actions[0].kind,
        CheckedActionKind::Create { class, .. } if class == model.class_id("Thermometre").expect("class")
    ));
}

/// Scenario "Classe inconnue" of a deletion.
#[test]
fn unknown_class_of_a_deletion() {
    let mut app = directory();
    action(&mut app, "supprimer-personne")["class"] = json!("Personnne");
    assert_single(
        &errors(&app),
        ConfigError::UnknownActionClass {
            action: "supprimer-personne".into(),
            class: "Personnne".into(),
        },
        &["supprimer-personne", "Personnne"],
    );
}

// --- Actions of a widget ---

/// Scenario "Action inconnue".
#[test]
fn unknown_action_cited() {
    let mut app = directory();
    table_widget(&mut app)["toolbar"] = json!(["ajouter-personnes"]);
    assert_single(
        &errors(&app),
        ConfigError::UnknownAction {
            view: "personnes".into(),
            action: "ajouter-personnes".into(),
        },
        &["personnes", "ajouter-personnes"],
    );
}

/// Scenario "Action citée deux fois".
#[test]
fn action_cited_twice() {
    let mut app = directory();
    tree_widget(&mut app)["contextMenu"] = json!(["supprimer-personne", "supprimer-personne"]);
    assert_single(
        &errors(&app),
        ConfigError::DuplicateWidgetAction {
            view: "arbre".into(),
            action: "supprimer-personne".into(),
        },
        &["arbre", "supprimer-personne"],
    );
}

/// Scenario "Même action dans le bandeau et le menu": the directory does it, with the shortcut
/// of each action counted once.
#[test]
fn same_action_in_the_toolbar_and_the_menu() {
    let mut app = directory();
    table_widget(&mut app)["toolbar"] = json!(["ajouter-personne"]);
    table_widget(&mut app)["contextMenu"] = json!(["ajouter-personne"]);
    check(&app).expect("check");
}

/// An action cited by a widget whose own check failed is not reported again.
#[test]
fn wrong_action_not_reported_by_its_widgets() {
    let mut app = directory();
    action(&mut app, "supprimer-personne")["shortcut"] = json!("Suppr");
    assert_eq!(errors(&app).len(), 1);
}

/// Scenario "Création dans une autre référence".
#[test]
fn creation_in_another_reference() {
    let mut app = with_create(json!({ "owner": "Racine", "reference": "annuaire" }));
    table_widget(&mut app)["toolbar"] = json!(["a"]);
    assert_single(
        &errors(&app),
        ConfigError::TableActionMismatch {
            view: "personnes".into(),
            action: "a".into(),
        },
        &["personnes", "a"],
    );
}

/// Scenario "Suppression d'une autre classe"; a deletion without class, or of a super class,
/// may apply.
#[test]
fn deletion_of_another_class() {
    let mut app = directory();
    app["actions"]
        .as_array_mut()
        .expect("actions")
        .push(json!({ "_type_": "Delete", "id": "d", "label": "action.d", "class": "Annuaire" }));
    table_widget(&mut app)["contextMenu"] = json!(["d"]);
    assert_single(
        &errors(&app),
        ConfigError::TableActionMismatch {
            view: "personnes".into(),
            action: "d".into(),
        },
        &["personnes", "d"],
    );

    action(&mut app, "d")
        .as_object_mut()
        .expect("object")
        .remove("class");
    check(&app).expect("without class");
}

/// Scenario "Référence que l'arbre ne montre pas".
#[test]
fn reference_not_shown_by_the_tree() {
    let mut app = directory();
    app["presentations"][1]["tree"] = json!({ "children": [] });
    assert_single(
        &errors(&app),
        ConfigError::TreeActionHidden {
            view: "arbre".into(),
            action: "ajouter-personne".into(),
        },
        &["arbre", "ajouter-personne"],
    );
}

/// Scenario "Arbre déclaré par la classe mère": the presentation of `Annuaire`, which declares
/// only a table, does not hide the tree of `Conteneur`, its super class.
#[test]
fn tree_declared_by_the_super_class() {
    let mut model: Value =
        serde_json::from_str(&example("annuaire/annuaire.model.json")).expect("JSON");
    let classes = model["packages"][0]["classes"]
        .as_array_mut()
        .expect("classes");
    classes.push(json!({ "name": "Conteneur",
                         "attributes": [ { "name": "titre", "type": "String" } ] }));
    let annuaire = classes
        .iter_mut()
        .find(|c| c["name"] == "Annuaire")
        .expect("Annuaire");
    annuaire["superClass"] = json!("Conteneur");
    let model = compile(&model.to_string());

    let mut app = directory();
    app["presentations"][1] = json!({ "class": "Annuaire",
        "table": { "columns": [ { "path": "titre" } ] } });
    app["presentations"]
        .as_array_mut()
        .expect("presentations")
        .push(json!({ "class": "Conteneur", "tree": { "children": [] } }));
    assert_single(
        &check_with(&app, &model).expect_err("errors"),
        ConfigError::TreeActionHidden {
            view: "arbre".into(),
            action: "ajouter-personne".into(),
        },
        &["arbre", "ajouter-personne"],
    );
}

/// Without a declared tree, the tree shows all the containment references.
#[test]
fn reference_shown_without_declared_tree() {
    let mut app = directory();
    app["presentations"]
        .as_array_mut()
        .expect("presentations")
        .remove(1);
    check(&app).expect("check");
}

// --- Shortcuts ---

/// Scenarios "Touche inconnue", "Modificateurs dans le désordre" and "Raccourci d'Ortelia".
#[test]
fn wrong_shortcuts() {
    let shortcut_error = |id: &str, shortcut: &str| {
        let mut app = directory();
        action(&mut app, id)["shortcut"] = json!(shortcut);
        errors(&app)
    };
    assert_single(
        &shortcut_error("supprimer-personne", "Suppr"),
        ConfigError::InvalidShortcut {
            action: "supprimer-personne".into(),
            shortcut: "Suppr".into(),
        },
        &["supprimer-personne", "Suppr"],
    );
    assert_single(
        &shortcut_error("ajouter-personne", "Shift+Ctrl+N"),
        ConfigError::InvalidShortcut {
            action: "ajouter-personne".into(),
            shortcut: "Shift+Ctrl+N".into(),
        },
        &["ajouter-personne", "Shift+Ctrl+N"],
    );
    assert_single(
        &shortcut_error("ajouter-personne", "Ctrl+S"),
        ConfigError::ReservedShortcut {
            action: "ajouter-personne".into(),
            shortcut: "Ctrl+S".into(),
        },
        &["ajouter-personne", "Ctrl+S"],
    );
}

/// Scenario "Même raccourci": reported once for the table, once for the tree.
#[test]
fn same_shortcut_in_a_widget() {
    let mut app = directory();
    action(&mut app, "ajouter-personne")["shortcut"] = json!("Delete");
    let shortcut = |view: &str| ConfigError::DuplicateShortcut {
        view: view.into(),
        shortcut: "Delete".into(),
    };
    let errors = errors(&app);
    assert_eq!(errors, [shortcut("arbre"), shortcut("personnes")]);
    let message = errors[1].to_string();
    assert!(
        message.contains("`personnes`") && message.contains("`Delete`"),
        "{message}"
    );

    // Two widgets may share a shortcut: only the table proposes the deletion.
    let mut app = directory();
    action(&mut app, "ajouter-personne")["shortcut"] = json!("Delete");
    tree_widget(&mut app)["contextMenu"] = json!(["ajouter-personne"]);
    table_widget(&mut app)["toolbar"] = json!(["supprimer-personne"]);
    table_widget(&mut app)["contextMenu"] = json!([]);
    check(&app).expect("check");
}

// --- Labels ---

/// Scenarios "Clé libre d'une action" (the label found) and "Clé du libellé d'une action" (no
/// warning); a free key cited by no action is still reported.
#[test]
fn free_keys_of_the_actions() {
    let checked = check(&directory()).expect("check");
    assert_eq!(
        checked.labels.text("en", "action.ajouter-personne"),
        Some("Add a person")
    );
    assert!(checked.warnings.is_empty(), "{:?}", checked.warnings);

    let mut app = directory();
    action(&mut app, "ajouter-personne")["label"] = json!("action.ajouter");
    let checked = check(&app).expect("check");
    let keys: Vec<&str> = checked
        .warnings
        .iter()
        .map(|w| match w {
            ConfigWarning::UnknownLabelKey { key, .. } => key.as_str(),
            other => panic!("{other}"),
        })
        .collect();
    assert_eq!(keys, ["action.ajouter-personne", "action.ajouter-personne"]);
}
