//! Tests of the actions of `app.json` (specification `app-config`, format 0.21): their reading,
//! their check against the model and against the widgets that cite them, their shortcuts.

use std::sync::Arc;

use ortelia_config::{
    ActionDef, AppFile, CheckedActionKind, CheckedApp, CheckedMenuEntry, CheckedView, ConfigError,
    ConfigWarning, CreateActionDef, CsvSeparator, DecimalSeparator, DeleteActionDef, ExportFormat,
    ItemDef, MenuEntryDef, Shortcut, ShortcutKey, SourceActionDef, SourceOp, ToolbarFault,
    WindowActionDef,
};
use ortelia_model::metamodel::{Model, ModelFile};
use serde_json::{Value, json};

fn test_file(path: &str) -> String {
    let path = format!("{}/../../test-data/{path}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn compile(text: &str) -> Arc<Model> {
    Arc::new(Model::compile(&[ModelFile::parse(text).expect("parse")]).expect("compile"))
}

fn directory_model() -> Arc<Model> {
    compile(&test_file("annuaire/annuaire.model.json"))
}

/// The `app.json` of the directory, as a JSON value to alter.
fn directory() -> Value {
    serde_json::from_str(&test_file("annuaire/app.json")).expect("JSON")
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
    app["actions"]["items"]
        .as_array_mut()
        .expect("actions")
        .iter_mut()
        .find(|a| a["id"] == id)
        .unwrap_or_else(|| panic!("no action {id}"))
}

/// The entries `Item` of the actions `actions`, as `app.json` writes them.
fn items(actions: &[&str]) -> Value {
    Value::Array(actions.iter().map(|a| item(a)).collect())
}

/// The same entries, as read.
fn parsed_items(actions: &[&str]) -> Vec<MenuEntryDef> {
    actions
        .iter()
        .map(|a| {
            MenuEntryDef::Item(ItemDef {
                action: (*a).to_owned(),
            })
        })
        .collect()
}

fn item(action: &str) -> Value {
    json!({ "_type_": "Item", "action": action })
}

/// A menu of label `label` and of entries `entries`.
fn menu(label: &str, entries: Value) -> Value {
    json!({ "_type_": "Menu", "label": label, "entries": entries })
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
        app.actions.items,
        [
            ActionDef::Create(CreateActionDef {
                id: "ajouter-personne".into(),
                label: "action-ajouter-personne".into(),
                shortcut: Some("Ctrl+N".into()),
                owner: "Annuaire".into(),
                reference: "personnes".into(),
                class: None,
            }),
            ActionDef::Delete(DeleteActionDef {
                id: "supprimer-personne".into(),
                label: "action-supprimer-personne".into(),
                shortcut: Some("Delete".into()),
                class: Some("Personne".into()),
            }),
        ]
    );
    let both = parsed_items(&["ajouter-personne", "supprimer-personne"]);
    let views = app.window.content.clone().expect("a content");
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
    tree_widget(&mut app)["toolbar"] = items(&["ajouter-personne"]);
    let message = parse_error(&app);
    assert!(message.contains("toolbar"), "{message}");

    let mut app = directory();
    form_widget(&mut app)["contextMenu"] = items(&["supprimer-personne"]);
    let message = parse_error(&app);
    assert!(message.contains("contextMenu"), "{message}");

    let mut app = directory();
    app["window"]["content"]["children"][1]["children"][0]["toolbar"] = items(&[]);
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
        (add.id.as_str(), add.label.as_deref()),
        ("ajouter-personne", Some("action-ajouter-personne"))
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

    let views = checked.window.views();
    let CheckedView::Tree(tree) = views[0] else {
        panic!("a tree")
    };
    let both = [CheckedMenuEntry::Item(0), CheckedMenuEntry::Item(1)];
    assert_eq!(tree.context_menu, both);
    let CheckedView::Table(table) = views[1] else {
        panic!("a table")
    };
    assert_eq!(
        (table.toolbar.as_slice(), table.context_menu.as_slice()),
        (&both[..], &both[..])
    );
    assert!(checked.warnings.is_empty(), "{:?}", checked.warnings);
}

/// Scenario "Identifiant en double".
#[test]
fn duplicate_action_identifier() {
    let mut app = directory();
    let copy = action(&mut app, "supprimer-personne").clone();
    app["actions"]["items"]
        .as_array_mut()
        .expect("actions")
        .push(copy);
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
    let mut action = json!({ "_type_": "Create", "id": "a", "label": "action-a" });
    for (key, value) in keys.as_object().expect("object") {
        action[key] = value.clone();
    }
    app["actions"]["items"]
        .as_array_mut()
        .expect("actions")
        .push(action);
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
    let mut action = json!({ "_type_": "Create", "id": "a", "label": "action-a",
                             "owner": "Station", "reference": "equipements" });
    for (key, value) in keys.as_object().expect("object") {
        action[key] = value.clone();
    }
    let app = json!({ "formatVersion": "0.66", "id": "r", "name": "R", "presentations": {}, "icons": {}, "styles": {}, "labels": { "languages": [{ "code": "fr" }] },
        "model": { "file": "reseau.model.json", "root": "Reseau" },
        "actions": { "items": [action] },
        "window": { "content": { "_type_": "View", "id": "stations",
            "widget": { "_type_": "Table", "data": "/stations" } } } });
    let model = compile(&test_file("reseau-meteo/reseau.model.json"));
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
    let mut action = json!({ "_type_": "Create", "id": "a", "label": "action-a",
                             "owner": "Station", "reference": "equipements",
                             "class": "Thermometre" });
    action["shortcut"] = json!("Insert");
    let app = json!({ "formatVersion": "0.66", "id": "r", "name": "R", "presentations": {}, "icons": {}, "styles": {}, "labels": { "languages": [{ "code": "fr" }] },
        "model": { "file": "reseau.model.json", "root": "Reseau" },
        "actions": { "items": [action] },
        "window": { "content": { "_type_": "View", "id": "stations",
            "widget": { "_type_": "Table", "data": "/stations" } } } });
    let model = compile(&test_file("reseau-meteo/reseau.model.json"));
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
    table_widget(&mut app)["toolbar"] = items(&["ajouter-personnes"]);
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
    tree_widget(&mut app)["contextMenu"] = items(&["supprimer-personne", "supprimer-personne"]);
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
    table_widget(&mut app)["toolbar"] = items(&["ajouter-personne"]);
    table_widget(&mut app)["contextMenu"] = items(&["ajouter-personne"]);
    check(&app).expect("check");
}

/// Scenario "Même action dans deux sous-menus": once at the first level and once in a submenu.
#[test]
fn same_action_in_two_lists_of_a_menu() {
    let mut app = directory();
    tree_widget(&mut app)["contextMenu"] = json!([
        item("supprimer-personne"),
        menu(
            "menu-plus",
            items(&["supprimer-personne", "ajouter-personne"])
        )
    ]);
    let checked = check(&app).expect("check");
    let CheckedView::Tree(tree) = checked.window.views()[0] else {
        panic!("a tree")
    };
    assert_eq!(
        tree.context_menu,
        [
            CheckedMenuEntry::Item(1),
            CheckedMenuEntry::Menu {
                label: "menu-plus".into(),
                entries: vec![CheckedMenuEntry::Item(1), CheckedMenuEntry::Item(0)]
            }
        ]
    );
    assert_eq!(CheckedMenuEntry::actions(&tree.context_menu), [1, 1, 0]);
}

/// An action cited twice in a submenu, or unknown in a submenu, is reported with its view.
#[test]
fn actions_of_a_submenu_checked() {
    let mut app = directory();
    tree_widget(&mut app)["contextMenu"] = json!([menu(
        "menu-plus",
        items(&["supprimer-personne", "supprimer-personne", "inconnue"])
    )]);
    assert_eq!(
        errors(&app),
        [
            ConfigError::DuplicateWidgetAction {
                view: "arbre".into(),
                action: "supprimer-personne".into(),
            },
            ConfigError::UnknownAction {
                view: "arbre".into(),
                action: "inconnue".into(),
            }
        ]
    );
}

/// Scenario "Genre inconnu" of an entry.
#[test]
fn unknown_kind_of_entry() {
    let mut app = directory();
    table_widget(&mut app)["toolbar"] = json!([{ "_type_": "Toggle" }]);
    let message = parse_error(&app);
    assert!(message.contains("Toggle"), "{message}");
}

/// The separator of a form is not that of a menu, whose `_type_` is `MenuSeparator`.
#[test]
fn separator_of_a_form_in_a_menu() {
    let mut app = directory();
    table_widget(&mut app)["toolbar"] = json!([{ "_type_": "Separator" }]);
    let message = parse_error(&app);
    assert!(message.contains("`Separator`"), "{message}");
    assert!(message.contains("`MenuSeparator`"), "{message}");
}

/// Scenario "Menu sans libellé"; a key too many is refused as well.
#[test]
fn menu_without_label() {
    let mut app = directory();
    table_widget(&mut app)["toolbar"] =
        json!([{ "_type_": "Menu", "entries": items(&["ajouter-personne"]) }]);
    let message = parse_error(&app);
    assert!(message.contains("label"), "{message}");

    let mut app = directory();
    table_widget(&mut app)["toolbar"] = json!([{ "_type_": "MenuSeparator", "label": "x" }]);
    let message = parse_error(&app);
    assert!(message.contains("label"), "{message}");
}

/// Scenario "Ancienne forme": identifiers rather than entries.
#[test]
fn old_form_of_the_toolbar() {
    let mut app = directory();
    table_widget(&mut app)["toolbar"] = json!(["ajouter-personne"]);
    parse(&app).expect_err("refused");
}

/// Scenario "Menu vide".
#[test]
fn empty_menu() {
    let mut app = directory();
    table_widget(&mut app)["contextMenu"] = json!([menu("menu-plus", json!([]))]);
    assert_single(
        &errors(&app),
        ConfigError::EmptyMenu {
            view: "personnes".into(),
            label: "menu-plus".into(),
        },
        &["personnes"],
    );
}

/// Scenario "Langues au premier niveau d'un menu contextuel", and the same for the units; in a
/// submenu, they are accepted.
#[test]
fn languages_and_units_outside_a_menu() {
    for entry in ["Languages", "UnitMenus"] {
        let mut app = directory();
        tree_widget(&mut app)["contextMenu"] = json!([{ "_type_": entry }]);
        assert_single(
            &errors(&app),
            ConfigError::EntryOutsideMenu {
                view: "arbre".into(),
                entry,
            },
            &["arbre", entry],
        );

        let mut app = directory();
        tree_widget(&mut app)["contextMenu"] =
            json!([menu("menu-reglages", json!([{ "_type_": entry }]))]);
        with_menu_labels(&mut app, &["menu-reglages"]);
        check(&app).expect("in a menu");
    }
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
    table_widget(&mut app)["toolbar"] = items(&["a"]);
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
    app["actions"]["items"]
        .as_array_mut()
        .expect("actions")
        .push(json!({ "_type_": "Delete", "id": "d", "label": "action-d", "class": "Annuaire" }));
    table_widget(&mut app)["contextMenu"] = items(&["d"]);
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

/// The directory with the action `export`, of identifier `exporter`.
fn with_export(mut export: Value) -> Value {
    let mut app = directory();
    export["id"] = json!("exporter");
    let actions = app["actions"]["items"].as_array_mut().expect("actions");
    actions.push(export);
    app
}

/// Scenario "Export déclaré": without option, that of the language.
#[test]
fn export_of_a_table() {
    let kind = |export: Value| {
        let mut app = with_export(export);
        table_widget(&mut app)["toolbar"] = items(&["exporter"]);
        let checked = check(&app).expect("valid");
        checked.actions.last().expect("an action").kind
    };
    assert_eq!(
        kind(json!({ "_type_": "ExportCsv", "separator": "tab", "decimalSeparator": "point" })),
        CheckedActionKind::Export(ExportFormat::Csv {
            separator: Some(CsvSeparator::Tab),
            decimal: Some(DecimalSeparator::Point),
        })
    );
    let kinds = ["ExportCsv", "ExportJson", "ExportXml"];
    assert_eq!(
        kinds.map(|name| kind(json!({ "_type_": name }))),
        ExportFormat::ALL.map(CheckedActionKind::Export)
    );
}

/// Scenarios "Option du CSV sur un autre format" and "Séparateur inconnu".
#[test]
fn wrong_options_of_an_export() {
    for (export, cited) in [
        (
            json!({ "_type_": "ExportJson", "separator": "comma" }),
            "separator",
        ),
        (
            json!({ "_type_": "ExportCsv", "separator": "pipe" }),
            "pipe",
        ),
    ] {
        let error = AppFile::parse(&with_export(export).to_string()).expect_err("refused");
        assert!(error.to_string().contains(cited), "{error}");
    }
}

/// Scenarios "Export dans un arbre" and "Export dans la barre de menus".
#[test]
fn export_out_of_a_table() {
    let export = || with_export(json!({ "_type_": "ExportXml" }));
    let mut app = export();
    tree_widget(&mut app)["contextMenu"] = items(&["exporter"]);
    assert_single(
        &errors(&app),
        ConfigError::TreeExport {
            view: "arbre".into(),
            action: "exporter".into(),
        },
        &["arbre", "exporter"],
    );

    let mut app = export();
    let label = app["actions"]["items"][0]["label"].clone();
    app["window"]["menu"] =
        json!([ { "_type_": "Menu", "label": label, "entries": items(&["exporter"]) } ]);
    assert_single(
        &errors(&app),
        ConfigError::MenuBarWidgetAction {
            action: "exporter".into(),
        },
        &["exporter"],
    );
}

/// Scenario "Référence que l'arbre ne montre pas".
#[test]
fn reference_not_shown_by_the_tree() {
    let mut app = directory();
    app["presentations"]["items"][1]["tree"] = json!({ "children": [] });
    assert_single(
        &errors(&app),
        ConfigError::TreeActionHidden {
            view: "arbre".into(),
            action: "ajouter-personne".into(),
        },
        &["arbre", "ajouter-personne"],
    );
}

/// Scenario "Création d'une station remplacée": the persons replaced by their own children.
#[test]
fn reference_replaced_in_the_tree() {
    let mut app = directory();
    app["presentations"]["items"][1]["tree"] =
        json!({ "children": [ { "path": "personnes", "inline": true } ] });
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
        serde_json::from_str(&test_file("annuaire/annuaire.model.json")).expect("JSON");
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
    app["presentations"]["items"][1] = json!({ "class": "Annuaire",
        "table": { "columns": [ { "path": "titre" } ] } });
    app["presentations"]["items"]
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
    app["presentations"]["items"]
        .as_array_mut()
        .expect("presentations")
        .remove(1);
    check(&app).expect("check");
}

// --- Shortcuts ---

/// Scenarios "Touche inconnue", "Modificateurs dans le désordre" and "Ctrl+S avec la barre par
/// défaut".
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
    // Scenario "Ctrl+S avec la barre par défaut": the default menu bar has Ctrl+S.
    assert_single(
        &shortcut_error("ajouter-personne", "Ctrl+S"),
        ConfigError::WindowShortcutTaken {
            shortcut: "Ctrl+S".into(),
            actions: vec!["SaveAll".into(), "ajouter-personne".into()],
        },
        &["Ctrl+S", "ajouter-personne"],
    );
    // Scenario "Barre vide": an empty menu bar is the default one.
    let mut app = directory();
    app["window"]["menu"] = json!([]);
    check(&app).expect("an empty menu bar");
    action(&mut app, "ajouter-personne")["shortcut"] = json!("Ctrl+S");
    assert_eq!(
        errors(&app),
        shortcut_error("ajouter-personne", "Ctrl+S"),
        "as without menu bar"
    );
}

/// Scenario "Raccourci d'Ortelia": with a declared menu bar without `SaveAll`, Ctrl+S is free.
#[test]
fn ctrl_s_free_with_a_declared_menu_bar() {
    let mut app = with_window_actions();
    app["window"]["menu"] = json!([menu("menu-fichier", items(&["quitter"]))]);
    action(&mut app, "ajouter-personne")["shortcut"] = json!("Ctrl+S");
    check(&app).expect("check");
}

/// Scenario "Ctrl+S pris deux fois"; a widget that proposes both reports it once, by the
/// actions of the window.
#[test]
fn shortcut_of_an_action_of_the_window_taken() {
    let mut app = with_window_actions();
    app["window"]["menu"] = json!([menu("menu-fichier", items(&["enregistrer"]))]);
    action(&mut app, "enregistrer")["shortcut"] = json!("Ctrl+S");
    action(&mut app, "ajouter-personne")["shortcut"] = json!("Ctrl+S");
    table_widget(&mut app)["contextMenu"] = items(&["ajouter-personne", "enregistrer"]);
    assert_single(
        &errors(&app),
        ConfigError::WindowShortcutTaken {
            shortcut: "Ctrl+S".into(),
            actions: vec!["ajouter-personne".into(), "enregistrer".into()],
        },
        &["Ctrl+S", "ajouter-personne", "enregistrer"],
    );
}

/// A declared `SaveAll` of shortcut Ctrl+S, without a declared menu bar, does what the default
/// one does: accepted.
#[test]
fn save_all_with_the_shortcut_of_the_default_bar() {
    let mut app = with_window_actions();
    action(&mut app, "enregistrer")["shortcut"] = json!("Ctrl+S");
    table_widget(&mut app)["contextMenu"] = items(&["enregistrer"]);
    check(&app).expect("check");
}

/// Scenario "Bascule déclarée" (`app-config`): an action of the window, cited by the menu bar.
#[test]
fn toggle_design_declared() {
    let mut app = directory();
    app["actions"]["items"]
        .as_array_mut()
        .expect("actions")
        .push(json!({ "_type_": "ToggleDesign", "id": "design", "shortcut": "Ctrl+Shift+D" }));
    app["window"]["menu"] = json!([menu("menu-affichage", items(&["design"]))]);
    let checked = check(&app).expect("check");
    let design = checked
        .actions
        .iter()
        .find(|a| a.id == "design")
        .expect("design");
    assert_eq!(design.kind, CheckedActionKind::ToggleDesign);
    assert!(!design.kind.needs_widget());
}

/// Scenario "Clé en trop" of the toggle (`app-config`).
#[test]
fn toggle_design_with_a_source() {
    let mut app = directory();
    app["actions"]["items"]
        .as_array_mut()
        .expect("actions")
        .push(json!({ "_type_": "ToggleDesign", "id": "design", "source": "modele" }));
    let message = parse_error(&app);
    assert!(message.contains("source"), "{message}");
}

/// Scenarios "Action déclarée" and "Clé en trop" of the creation of a model, and "Création d'un
/// modèle dans la barre" (`app-config`).
#[test]
fn import_model() {
    let mut app = directory();
    let actions = app["actions"]["items"].as_array_mut().expect("actions");
    actions.push(json!({ "_type_": "ImportModel", "id": "importer-modele" }));
    let checked = check(&app).expect("check");
    let import = checked.actions.iter().find(|a| a.id == "importer-modele");
    let import = import.expect("the action");
    assert_eq!(import.kind, CheckedActionKind::ImportModel);
    assert!(import.kind.needs_widget());

    let mut in_the_bar = app.clone();
    in_the_bar["window"]["menu"] = json!([{ "_type_": "Menu", "label": "annuaire-titre",
        "entries": [{ "_type_": "Item", "action": "importer-modele" }] }]);
    let refused = check(&in_the_bar).expect_err("in the menu bar");
    let refused = format!("{refused:?}");
    assert!(
        refused.contains("importer-modele") && refused.contains("MenuBar"),
        "{refused}"
    );

    action(&mut app, "importer-modele")["class"] = json!("Personne");
    let message = parse_error(&app);
    assert!(message.contains("class"), "{message}");
}

/// The directory with the action `SyncLabels` `synchroniser`, and the form of `Annuaire` that
/// shows its persons in a table, whose toolbar has `entries`.
fn with_content_toolbar(entries: Value) -> Value {
    let mut app = directory();
    let actions = app["actions"]["items"].as_array_mut().expect("actions");
    actions.push(json!({ "_type_": "SyncLabels", "id": "synchroniser" }));
    let presentations = app["presentations"]["items"]
        .as_array_mut()
        .expect("presentations");
    let annuaire = presentations.iter_mut().find(|p| p["class"] == "Annuaire");
    annuaire.expect("presentation")["form"] = json!({ "elements": [
        { "_type_": "Field", "path": "personnes",
          "widget": { "_type_": "ContentTable", "toolbar": entries } } ] });
    app
}

/// Scenarios "Action déclarée" and "Action de la fenêtre" (`app-config`).
#[test]
fn sync_labels_in_the_toolbar_of_a_content() {
    let checked = check(&with_content_toolbar(items(&["synchroniser"]))).expect("check");
    let sync = checked.actions.iter().find(|a| a.id == "synchroniser");
    let sync = sync.expect("the action");
    assert_eq!(sync.kind, CheckedActionKind::SyncLabels);
    assert!(!sync.kind.needs_widget());
}

/// Scenario "Clé en trop" of the synchronization (`app-config`).
#[test]
fn sync_labels_with_a_class() {
    let mut app = with_content_toolbar(json!([]));
    action(&mut app, "synchroniser")["class"] = json!("Personne");
    let message = parse_error(&app);
    assert!(message.contains("class"), "{message}");
}

/// Scenarios "Action de synchronisation déclarée" and "Clé en trop de la synchronisation"
/// (`app-config`).
#[test]
fn sync_presentations() {
    let mut app = directory();
    let actions = app["actions"]["items"].as_array_mut().expect("actions");
    actions.push(json!({ "_type_": "SyncPresentations", "id": "synchroniser-presentations" }));
    let checked = check(&app).expect("check");
    let sync = (checked.actions.iter()).find(|a| a.id == "synchroniser-presentations");
    let kind = sync.expect("the action").kind;
    assert_eq!(kind, CheckedActionKind::SyncPresentations);
    assert!(!kind.needs_widget());

    action(&mut app, "synchroniser-presentations")["class"] = json!("Personne");
    let message = parse_error(&app);
    assert!(message.contains("class"), "{message}");
}

/// Scenario "Action qui dépend d'une sélection" (`app-config`).
#[test]
fn toolbar_of_a_content_with_an_action_of_a_widget() {
    assert_single(
        &errors(&with_content_toolbar(items(&["ajouter-personne"]))),
        ConfigError::ContentToolbar {
            class: "Annuaire".into(),
            location: "form.elements[0]".into(),
            fault: ToolbarFault::WidgetAction {
                action: "ajouter-personne".into(),
            },
        },
        &["ajouter-personne"],
    );
}

/// The default menu bar has Ctrl+Shift+D, for its entry « Mode design » (`menus`).
#[test]
fn ctrl_shift_d_taken_by_the_default_bar() {
    let mut app = directory();
    action(&mut app, "ajouter-personne")["shortcut"] = json!("Ctrl+Shift+D");
    assert_single(
        &errors(&app),
        ConfigError::WindowShortcutTaken {
            shortcut: "Ctrl+Shift+D".into(),
            actions: vec!["ToggleDesign".into(), "ajouter-personne".into()],
        },
        &["Ctrl+Shift+D", "ajouter-personne"],
    );
}

/// Scenario "Même raccourci dans un sous-menu".
#[test]
fn same_shortcut_in_a_submenu() {
    let mut app = directory();
    action(&mut app, "ajouter-personne")["shortcut"] = json!("Delete");
    tree_widget(&mut app)["contextMenu"] = json!([]);
    table_widget(&mut app)["toolbar"] = json!([]);
    table_widget(&mut app)["contextMenu"] = json!([
        item("ajouter-personne"),
        menu("menu-plus", items(&["supprimer-personne"]))
    ]);
    assert_single(
        &errors(&app),
        ConfigError::DuplicateShortcut {
            view: "personnes".into(),
            shortcut: "Delete".into(),
        },
        &["personnes", "Delete"],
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
    tree_widget(&mut app)["contextMenu"] = items(&["ajouter-personne"]);
    table_widget(&mut app)["toolbar"] = items(&["supprimer-personne"]);
    table_widget(&mut app)["contextMenu"] = items(&[]);
    check(&app).expect("check");
}

// --- Labels ---

/// Scenarios "Libellé d'une action" (the label found) and "Textes cités" (no warning); a text
/// cited by no action is still reported.
#[test]
fn texts_of_the_actions() {
    let checked = check(&directory()).expect("check");
    assert_eq!(
        checked.labels.text("en", "action-ajouter-personne"),
        Some("Add a person")
    );
    assert!(checked.warnings.is_empty(), "{:?}", checked.warnings);

    let mut app = directory();
    action(&mut app, "ajouter-personne")["label"] = json!("action-ajouter");
    let checked = check(&app).expect("check");
    let key = "action-ajouter-personne".to_owned();
    assert_eq!(checked.warnings.len(), 1);
    assert_eq!(checked.warnings[0].what, ConfigWarning::UnusedText { key });
}

// --- Actions of the window and menu bar ---

/// The directory, with the actions of the window `enregistrer` (`SaveAll`) and `quitter`
/// (`Quit`), without label nor shortcut, cited nowhere.
fn with_window_actions() -> Value {
    let mut app = directory();
    let actions = app["actions"]["items"].as_array_mut().expect("actions");
    actions.push(json!({ "_type_": "SaveAll", "id": "enregistrer" }));
    actions.push(json!({ "_type_": "Quit", "id": "quitter" }));
    app
}

/// Adds the texts of keys `keys`, each key as its text in each language.
fn with_menu_labels(app: &mut Value, keys: &[&str]) {
    let labels = app["labels"]["items"].as_array_mut().expect("labels");
    for key in keys {
        labels.push(json!({ "_type_": "TextLabel", "key": key, "texts": [
            { "lang": "fr", "text": key }, { "lang": "en", "text": key } ] }));
    }
}

/// Scenario "Enregistrer sans libellé": the action has no key of label, and its kind is that of
/// the window.
#[test]
fn save_without_label() {
    let mut app = with_window_actions();
    table_widget(&mut app)["contextMenu"] = items(&["enregistrer", "quitter"]);
    let parsed = parse(&app).expect("parse");
    assert_eq!(
        parsed.actions.items[2],
        ActionDef::SaveAll(WindowActionDef {
            id: "enregistrer".into(),
            label: None,
            shortcut: None,
        })
    );
    let checked = check(&app).expect("check");
    let save = &checked.actions[2];
    assert_eq!(
        (save.label.as_deref(), save.kind),
        (None, CheckedActionKind::SaveAll)
    );
    assert_eq!(checked.actions[3].kind, CheckedActionKind::Quit);
    assert!(!save.kind.needs_widget());
    assert!(checked.actions[0].kind.needs_widget());
    assert!(checked.warnings.is_empty(), "{:?}", checked.warnings);
}

/// Scenario "Classe sur Quitter".
#[test]
fn class_on_quit() {
    let mut app = with_window_actions();
    action(&mut app, "quitter")["class"] = json!("Personne");
    let message = parse_error(&app);
    assert!(message.contains("class"), "{message}");
}

/// A declared menu bar, checked: its menus, submenus, separators and languages.
#[test]
fn declared_menu_bar_checked() {
    let mut app = with_window_actions();
    app["window"]["menu"] = json!([
        menu(
            "menu-fichier",
            json!([item("enregistrer"), { "_type_": "MenuSeparator" }, item("quitter")])
        ),
        menu(
            "menu-affichage",
            json!([menu("menu-langue", json!([{ "_type_": "Languages" }]))])
        )
    ]);
    with_menu_labels(&mut app, &["menu-fichier", "menu-affichage", "menu-langue"]);
    let checked = check(&app).expect("check");
    assert_eq!(
        checked.window.menu,
        Some(vec![
            CheckedMenuEntry::Menu {
                label: "menu-fichier".into(),
                entries: vec![
                    CheckedMenuEntry::Item(2),
                    CheckedMenuEntry::Separator,
                    CheckedMenuEntry::Item(3)
                ]
            },
            CheckedMenuEntry::Menu {
                label: "menu-affichage".into(),
                entries: vec![CheckedMenuEntry::Menu {
                    label: "menu-langue".into(),
                    entries: vec![CheckedMenuEntry::Languages]
                }]
            }
        ])
    );
    assert!(checked.warnings.is_empty(), "{:?}", checked.warnings);
    // Without `window.menu`, the default menu bar.
    assert_eq!(check(&directory()).expect("check").window.menu, None);
}

/// Scenarios "Entrée hors d'un menu" and "Unités au premier niveau de la barre", for each kind of
/// entry.
#[test]
fn entry_outside_a_menu_in_the_menu_bar() {
    for (entry, kind) in [
        (item("quitter"), "Item"),
        (json!({ "_type_": "MenuSeparator" }), "MenuSeparator"),
        (json!({ "_type_": "Languages" }), "Languages"),
        (json!({ "_type_": "UnitMenus" }), "UnitMenus"),
    ] {
        let mut app = with_window_actions();
        app["window"]["menu"] = json!([entry]);
        let errors = errors(&app);
        assert_eq!(errors, [ConfigError::MenuBarNotMenu { entry: kind }]);
        let message = errors[0].to_string();
        assert!(message.contains("menu bar"), "{message}");
    }
}

/// Scenario "Suppression dans la barre", in a submenu; an unknown action, an action cited twice
/// and an empty menu of the menu bar are reported with it.
#[test]
fn errors_of_the_menu_bar() {
    let mut app = with_window_actions();
    app["window"]["menu"] = json!([menu(
        "menu-fichier",
        json!([menu("menu-plus", items(&["supprimer-personne"]))])
    )]);
    assert_single(
        &errors(&app),
        ConfigError::MenuBarWidgetAction {
            action: "supprimer-personne".into(),
        },
        &["supprimer-personne"],
    );
    let message = errors(&app)[0].to_string();
    assert!(message.contains("menu bar"), "{message}");

    let mut app = with_window_actions();
    app["window"]["menu"] = json!([
        menu("menu-fichier", items(&["quitter", "quitter", "fermer"])),
        menu("menu-vide", json!([]))
    ]);
    assert_eq!(
        errors(&app),
        [
            ConfigError::MenuBarDuplicateAction {
                action: "quitter".into()
            },
            ConfigError::MenuBarUnknownAction {
                action: "fermer".into()
            },
            ConfigError::MenuBarEmptyMenu {
                label: "menu-vide".into()
            },
        ]
    );
}

// --- Labels of the menus ---

/// Scenario "Textes cités" (`labels`): those of a menu of a context menu and of a menu of the
/// menu bar; a text cited by no menu is still reported.
#[test]
fn texts_of_the_menus() {
    let mut app = with_window_actions();
    app["window"]["menu"] = json!([menu("menu-fichier", items(&["quitter"]))]);
    tree_widget(&mut app)["contextMenu"] =
        json!([menu("menu-nouveau", items(&["ajouter-personne"]))]);
    with_menu_labels(&mut app, &["menu-fichier", "menu-nouveau", "menu-rien"]);
    let checked = check(&app).expect("check");
    let key = "menu-rien".to_owned();
    assert_eq!(checked.warnings.len(), 1);
    assert_eq!(checked.warnings[0].what, ConfigWarning::UnusedText { key });
}

// --- The model editor ---

fn model_editor() -> Value {
    serde_json::from_str(&test_file(
        "../crates/ortelia-service/builtin/design/app.json",
    ))
    .expect("JSON")
}

/// The model of the editor, loaded as Ortelia loads it: `editor.model.json` and the metamodel
/// built into Ortelia, which it imports.
fn model_editor_model() -> Arc<Model> {
    let text = test_file("../crates/ortelia-service/builtin/design/editor.model.json");
    Arc::new(
        Model::load_texts("editor.model.json", &[("editor.model.json", &text)]).expect("model"),
    )
}

/// Scenarios "Actions de la fenêtre de l'éditeur" and "Libellé de la source de l'éditeur"
/// (`app-config`), and "Actions de l'éditeur" (`model-editor`).
#[test]
fn actions_of_the_window_of_the_editor() {
    let app = parse(&model_editor()).expect("parse");
    let source = |id: &str, label: &str, source: &str| SourceActionDef {
        id: id.into(),
        label: Some(label.into()),
        shortcut: None,
        source: Some(source.into()),
    };
    let last: Vec<&ActionDef> = app.actions.items.iter().rev().take(8).rev().collect();
    assert_eq!(
        last,
        [
            &ActionDef::ReloadSource(source(
                "recharger-modele",
                "action-recharger-modele",
                "modele"
            )),
            &ActionDef::ReloadSource(source(
                "recharger-configuration",
                "action-recharger-configuration",
                "application"
            )),
            &ActionDef::SaveAll(WindowActionDef {
                id: "enregistrer".into(),
                label: None,
                shortcut: Some("Ctrl+S".into()),
            }),
            &ActionDef::Quit(WindowActionDef {
                id: "quitter".into(),
                label: None,
                shortcut: None,
            }),
            &ActionDef::ToggleDesign(WindowActionDef {
                id: "mode-design".into(),
                label: None,
                shortcut: Some("Ctrl+Shift+D".into()),
            }),
            &ActionDef::SyncLabels(WindowActionDef {
                id: "synchroniser".into(),
                label: Some("action-synchroniser".into()),
                shortcut: None,
            }),
            &ActionDef::SyncPresentations(WindowActionDef {
                id: "synchroniser-presentations".into(),
                label: Some("action-synchroniser-presentations".into()),
                shortcut: None,
            }),
            &ActionDef::ImportModel(WindowActionDef {
                id: "importer-modele".into(),
                label: Some("action-importer-modele".into()),
                shortcut: None,
            }),
        ]
    );
    // The `Create` and `Delete` come before them.
    let before = &app.actions.items[..app.actions.items.len() - 8];
    assert!(
        before
            .iter()
            .all(|a| matches!(a, ActionDef::Create(_) | ActionDef::Delete(_)))
    );
    assert_eq!(
        app.sources[0]
            .as_file()
            .expect("a file source")
            .label
            .as_deref(),
        Some("source-modele")
    );
}

/// Scenario "Barre de l'éditeur de modèles" (`app-config`): checked without warning, with the
/// menus `menu-fichier` then `menu-affichage`; the context menu of the tree has the
/// creations, a separator and the deletion.
#[test]
fn menu_bar_of_the_editor() {
    let checked = check_with(&model_editor(), &model_editor_model()).expect("check");
    assert!(checked.warnings.is_empty(), "{:?}", checked.warnings);
    let labels: Vec<&str> = checked
        .window
        .menu
        .as_ref()
        .expect("a declared menu bar")
        .iter()
        .map(|entry| match entry {
            CheckedMenuEntry::Menu { label, .. } => label.as_str(),
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(labels, ["menu-fichier", "menu-affichage"]);
    let CheckedView::Tree(tree) = checked.window.views()[0] else {
        panic!("a tree")
    };
    let [
        creations @ ..,
        CheckedMenuEntry::Separator,
        CheckedMenuEntry::Item(delete),
    ] = tree.context_menu.as_slice()
    else {
        panic!("{:?}", tree.context_menu)
    };
    assert_eq!(creations.len(), 32);
    let is_item = |entry: &CheckedMenuEntry| matches!(entry, CheckedMenuEntry::Item(_));
    assert!(creations.iter().all(is_item), "{creations:?}");
    assert_eq!(checked.actions[*delete].id, "supprimer");
}

// --- Actions on a source ---

/// The directory with the actions on its source `personnes`: `ouvrir` names it, `recharger`
/// does not.
fn with_source_actions() -> Value {
    let mut app = directory();
    let actions = app["actions"]["items"].as_array_mut().expect("actions");
    actions.push(json!({ "_type_": "OpenSource", "id": "ouvrir", "source": "personnes" }));
    actions.push(json!({ "_type_": "ReloadSource", "id": "recharger" }));
    app
}

/// Scenarios "Ouvrir sans libellé" (its check: no label, the text of Ortelia shows instead) and
/// "Actions de source citées par un widget" (an action without source, in the context menu of
/// the table).
#[test]
fn actions_on_a_source_checked() {
    let mut app = with_source_actions();
    table_widget(&mut app)["contextMenu"] = items(&["recharger", "ouvrir"]);
    let checked = check(&app).expect("check");
    let kinds: Vec<(&str, Option<&str>, CheckedActionKind)> = checked.actions[2..]
        .iter()
        .map(|a| (a.id.as_str(), a.label.as_deref(), a.kind))
        .collect();
    assert_eq!(
        kinds,
        [
            (
                "ouvrir",
                None,
                CheckedActionKind::Source {
                    op: SourceOp::Open,
                    source: Some(0)
                }
            ),
            (
                "recharger",
                None,
                CheckedActionKind::Source {
                    op: SourceOp::Reload,
                    source: None
                }
            )
        ]
    );
    assert!(!checked.actions[2].kind.needs_widget());
    assert!(checked.actions[3].kind.needs_widget());
}

/// Each kind of action on a source is read, with its operation.
#[test]
fn kinds_of_actions_on_a_source() {
    let mut app = directory();
    let kinds = [
        "NewSource",
        "OpenSource",
        "ReloadSource",
        "SaveSource",
        "SaveSourceAs",
    ];
    let actions = app["actions"]["items"].as_array_mut().expect("actions");
    for kind in kinds {
        actions.push(json!({ "_type_": kind, "id": kind, "source": "personnes" }));
    }
    let checked = check(&app).expect("check");
    let ops: Vec<CheckedActionKind> = checked.actions[2..].iter().map(|a| a.kind).collect();
    let expected: Vec<CheckedActionKind> = [
        SourceOp::New,
        SourceOp::Open,
        SourceOp::Reload,
        SourceOp::Save,
        SourceOp::SaveAs,
    ]
    .into_iter()
    .map(|op| CheckedActionKind::Source {
        op,
        source: Some(0),
    })
    .collect();
    assert_eq!(ops, expected);
}

/// Scenarios "Source sur Tout enregistrer" and "Classe sur Recharger".
#[test]
fn keys_of_an_action_on_a_source() {
    let mut app = with_window_actions();
    action(&mut app, "enregistrer")["source"] = json!("personnes");
    assert!(parse_error(&app).contains("source"));
    let mut app = with_source_actions();
    action(&mut app, "recharger")["class"] = json!("Personne");
    assert!(parse_error(&app).contains("class"));
}

/// Scenario "Source inconnue".
#[test]
fn unknown_source_of_an_action() {
    let mut app = with_source_actions();
    action(&mut app, "ouvrir")["source"] = json!("personne");
    assert_single(
        &errors(&app),
        ConfigError::UnknownActionSource {
            action: "ouvrir".into(),
            source: "personne".into(),
        },
        &["ouvrir", "personne"],
    );
}

/// Scenario "Action de source sans source dans la barre"; with its source, the same action is
/// accepted there.
#[test]
fn action_on_a_source_in_the_menu_bar() {
    let mut app = with_source_actions();
    with_menu_labels(&mut app, &["menu-fichier"]);
    app["window"]["menu"] = json!([menu("menu-fichier", items(&["ouvrir", "recharger"]))]);
    assert_single(
        &errors(&app),
        ConfigError::MenuBarWidgetAction {
            action: "recharger".into(),
        },
        &["recharger"],
    );
    action(&mut app, "recharger")["source"] = json!("personnes");
    check(&app).expect("check");
}

/// Scenario "Ctrl+N de Nouveau modèle", on the directory: the shortcut of an action on a source
/// that names it is unique among all the actions.
#[test]
fn shortcut_of_an_action_on_a_named_source_taken() {
    let mut app = directory();
    app["actions"]["items"]
        .as_array_mut()
        .expect("actions")
        .push(
            json!({ "_type_": "NewSource", "id": "nouveau", "source": "personnes",
                      "shortcut": "Ctrl+N" }),
        );
    table_widget(&mut app)["contextMenu"] = items(&["nouveau"]);
    assert_single(
        &errors(&app),
        ConfigError::WindowShortcutTaken {
            shortcut: "Ctrl+N".into(),
            actions: vec!["ajouter-personne".into(), "nouveau".into()],
        },
        &["Ctrl+N", "ajouter-personne", "nouveau"],
    );
}
