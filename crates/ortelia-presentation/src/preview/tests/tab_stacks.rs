//! Tests of the tab stacks of the window (specifications `tab-stacks`, `session-state`,
//! `configuration-preview` and `layout-editor`).

use serde_json::{Value as Json, json};

use super::arrange::{add, arrange, content, menu, remove, set_language, shown};
use super::configuration::configure;
use super::start::save_design;
use super::view_config::click_in_the_tree;
use super::*;
use crate::form::FormCell;
use crate::test_support::{add_label, cell_labelled, directory_edited, entry_intent, table};
use crate::tests::config_paths::{apply, follow};
use crate::tests::model_editor::{FORM, select, unfold};
use crate::{ArrangeIntent, Side, TableIntent};

/// The table and the form of the directory in the tabs of the stack `fiches`, in the place of
/// their split.
fn stacked(app: &mut Json) {
    let split = app["window"]["content"]["children"][1].take();
    app["window"]["content"]["children"][1] = json!({ "_type_": "TabStack", "id": "fiches",
        "weight": 80, "children": split["children"] });
}

fn tabs(app: &mut Json) -> &mut Vec<Json> {
    let tabs = app["window"]["content"]["children"][1]["children"].as_array_mut();
    tabs.expect("tabs")
}

/// The directory with the stack, in design mode.
pub(super) fn designed() -> (TempDir, AppState) {
    let dir = directory_edited(stacked);
    let state = enter(&dir);
    (dir, state)
}

/// The directory with the stack, changed by `change`, out of the design mode.
fn opened(change: impl FnOnce(&mut Json)) -> AppState {
    open_dir(&directory_edited(|app| {
        stacked(app);
        change(app);
    }))
}

pub(super) fn show(state: &mut AppState, stack: &str, tab: &str) {
    let (stack, tab) = (stack.into(), tab.into());
    state.dispatch(Intent::ShowTab { stack, tab });
}

/// The stack `fiches`, as [`shown`] writes it.
fn stack(state: &AppState) -> String {
    let text = shown(state);
    let start = text.find("fiches").unwrap_or_else(|| panic!("{text}"));
    text[start..=text.find(')').expect("the end")].to_owned()
}

pub(super) fn filter(state: &mut AppState, text: &str) {
    let intent = TableIntent::SetFilter(text.into());
    state.dispatch(Intent::table("personnes", intent));
}

pub(super) fn filter_text(state: &AppState) -> String {
    table(state).filter().unwrap_or_default().to_owned()
}

// --- The current tab ---

/// Scenarios "Pile à l'ouverture", "Clic sur un titre" and "Enfant inconnu".
#[test]
fn current_tab() {
    let mut state = opened(|_| {});
    assert_eq!(
        shown(&state),
        "general h(arbre 200, fiches t(personnes!, proprietes) 800)"
    );
    show(&mut state, "fiches", "proprietes");
    assert_eq!(stack(&state), "fiches t(personnes, proprietes!)");
    show(&mut state, "fiches", "arbre");
    show(&mut state, "general", "arbre");
    show(&mut state, "nulle", "personnes");
    assert_eq!(stack(&state), "fiches t(personnes, proprietes!)");
}

/// Scenarios "Titre traduit" and "Split sans titre".
#[test]
fn titles_of_tabs() {
    let mut state = opened(|app| {
        tabs(app)[0]["title"] = json!("onglet");
        let views = [json!({ "_type_": "View", "id": "a", "widget": { "_type_": "Empty" } })];
        let more = json!({ "_type_": "View", "id": "b", "widget": { "_type_": "Empty" } });
        tabs(app).push(
            json!({ "_type_": "Split", "id": "s", "direction": "vertical",
            "children": [views[0], more] }),
        );
        add_label(app, "fr", "onglet", "Personnes");
        add_label(app, "en", "onglet", "People");
    });
    show(&mut state, "fiches", "proprietes");
    assert_eq!(state.tab_titles("fiches"), ["Personnes", "proprietes", "a"]);
    assert_eq!(state.status_bar(), None);
    state.dispatch(Intent::SetLanguage("en".into()));
    assert_eq!(state.tab_titles("fiches"), ["People", "proprietes", "a"]);
    assert_eq!(stack(&state).matches('!').count(), 1);
    assert!(stack(&state).contains("proprietes!"));
}

/// Scenario "Titre sans libellé".
#[test]
fn title_without_label() {
    let state = opened(|app| tabs(app)[0]["title"] = json!("absent"));
    assert_eq!(state.tab_titles("fiches")[0], "#absent#");
    assert_eq!(state.warnings, ["libellé manquant : `absent` (fr)"]);
}

/// Scenarios "Sélection reçue par un formulaire caché" and "État gardé".
#[test]
fn hidden_views_follow() {
    let mut state = opened(|_| {});
    filter(&mut state, "dup");
    state.prepare();
    click(&mut state, "personnes", "Dupont");
    assert_eq!(stack(&state), "fiches t(personnes!, proprietes)");
    show(&mut state, "fiches", "proprietes");
    assert!(form(&state, "proprietes").object().is_some());
    show(&mut state, "fiches", "personnes");
    assert_eq!(filter_text(&state), "dup");
}

/// Scenario "Saisie cachée".
#[test]
fn changes_not_applied_in_the_title() {
    let mut state = opened(|_| {});
    click(&mut state, "personnes", "Dupont");
    type_first_name(&mut state, "proprietes", "Jeanne");
    show(&mut state, "fiches", "personnes");
    assert_eq!(state.tab_titles("fiches"), ["personnes", "* proprietes"]);
    state.dispatch(Intent::form("proprietes", FormIntent::Cancel));
    assert_eq!(state.tab_titles("fiches"), ["personnes", "proprietes"]);
}

/// Scenario "Saisie en cours": what was typed is read when its tab is hidden.
#[test]
fn input_read_when_the_tab_is_hidden() {
    let mut state = opened(|_| {});
    click(&mut state, "personnes", "Dupont");
    show(&mut state, "fiches", "proprietes");
    let app = state.app.as_ref().expect("opened");
    let model = app.context.model();
    let class = model.class(model.class_id("Personne").expect("Personne"));
    let attr = class.attribute("nombre_enfants").expect("nombre_enfants");
    let text = "x".to_owned();
    state.dispatch(Intent::form(
        "proprietes",
        FormIntent::Type {
            attr,
            text,
            format: None,
        },
    ));
    assert!(form(&state, "proprietes").modified());
    // Unreadable: given up.
    show(&mut state, "fiches", "personnes");
    assert!(!form(&state, "proprietes").modified());
}

// --- The session state ---

/// Scenario "Onglet rendu", then "Onglet disparu" and "Split devenu pile".
#[test]
fn tab_in_the_session_state() {
    let dir = directory_edited(stacked);
    let path = dir.path().join("app.json");
    let mut state = AppState::open_with_session(&path, &[]);
    show(&mut state, "fiches", "proprietes");
    state.save_session();
    let saved = dir.path().join("app.session.json");
    let mut json: Json =
        serde_json::from_slice(&std::fs::read(&saved).expect("saved")).expect("JSON");
    let entry = json!({ "id": "fiches", "tabs": { "current": "proprietes" } });
    let containers = json["containers"].as_array().expect("containers");
    assert!(containers.contains(&entry), "{containers:?}");
    let state = AppState::open_with_session(&path, &[]);
    assert_eq!(stack(&state), "fiches t(personnes, proprietes!)");

    for entry in [
        json!({ "id": "fiches", "tabs": { "current": "carte" } }),
        json!({ "id": "fiches", "split": { "weights": [0.3, 0.7] } }),
    ] {
        json["containers"] = json!([entry]);
        std::fs::write(&saved, json.to_string()).expect("written");
        let state = AppState::open_with_session(&path, &[]);
        assert_eq!(stack(&state), "fiches t(personnes!, proprietes)");
        assert!(state.dialog().is_none());
    }
}

// --- The configuration edited ---

/// Scenarios "Onglet ajouté avant" and "Vue renommée".
#[test]
fn tab_kept_when_the_configuration_changes() {
    let (_dir, mut state) = designed();
    show(&mut state, "fiches", "proprietes");
    configure(&mut state, |app| {
        let view = json!({ "_type_": "View", "id": "a", "widget": { "_type_": "Empty" } });
        tabs(app).insert(0, view);
    });
    assert_eq!(stack(&state), "fiches t(a, personnes, proprietes!)");
    configure(&mut state, |app| tabs(app)[2]["id"] = json!("fiche"));
    assert_eq!(stack(&state), "fiches t(a, personnes, fiche!)");
}

/// Scenario "Pile renommée".
#[test]
fn stack_renamed() {
    let (_dir, mut state) = designed();
    show(&mut state, "fiches", "proprietes");
    configure(&mut state, |app| {
        app["window"]["content"]["children"][1]["id"] = json!("details");
    });
    assert!(shown(&state).contains("details t(personnes, proprietes!)"));
}

/// Scenario "Suivi coché": from the box of the window of design to the file.
#[test]
fn following_checked_in_the_window_of_design() {
    let (dir, mut state) = designed();
    add_tab(&mut state, "personnes");
    let design = editor(&mut state);
    design.prepare();
    unfold(design, "Split : general");
    select(design, "Onglets : fiches");
    let label = "Montrer l'onglet de l'objet sélectionné";
    let (form, FormCell::Widget(field)) = cell_labelled(design, FORM, label) else {
        panic!("no check box")
    };
    let click = form.toggle_intent(field);
    design.dispatch(click);
    apply(design);
    follow(&mut state);

    // The new view shows nothing: the person chosen in the tree brings the table back.
    assert_eq!(stack(&state), "fiches t(personnes, vue-1!, proprietes)");
    click_in_the_tree(&mut state, "Dupont");
    assert_eq!(stack(&state), "fiches t(personnes!, vue-1, proprietes)");

    save_design(&mut state);
    let written: Json = serde_json::from_str(&read(&dir, "app.json")).expect("JSON");
    let fiches = &written["window"]["content"]["children"][1];
    assert_eq!(fiches["followSelection"], json!(true));
}

fn add_tab(state: &mut AppState, beside: &str) {
    let beside = beside.to_owned();
    arrange(state, ArrangeIntent::AddTab { beside });
}

/// Scenarios "Pile créée" and "Onglet ajouté à une pile", then a view added on the stack.
#[test]
fn view_added_in_a_tab() {
    let (_dir, mut state) = directory();
    add_tab(&mut state, "personnes");
    let principal = |tabs: &str| {
        format!("general h(arbre 200, principal h(onglets-1 t({tabs}) 650, proprietes 350) 800)")
    };
    assert_eq!(shown(&state), principal("personnes, vue-1!"));
    assert!(state.view_config("vue-1").is_some());
    show(&mut state, "onglets-1", "personnes");
    add_tab(&mut state, "personnes");
    assert_eq!(shown(&state), principal("personnes, vue-2!, vue-1"));
    add_tab(&mut state, "onglets-1");
    assert_eq!(shown(&state), principal("personnes, vue-2, vue-1, vue-3!"));
    set_language(&mut state, "en");
    add_tab(&mut state, "arbre");
    assert!(shown(&state).starts_with("general h(tabs-1 t(arbre, view-1!) 200,"));
}

/// Scenario "Vue ajoutée à côté d'un onglet": the title stays that of the tab. Then the view
/// removed: its neighbour takes the title back.
#[test]
fn view_added_beside_a_tab() {
    let (_dir, mut state) = designed();
    configure(&mut state, |app| {
        tabs(app)[0]["title"] = json!("annuaire-titre");
    });
    let title = state.tab_titles("fiches")[0].to_string();
    assert_ne!(title, "personnes");
    add(&mut state, "personnes", Side::Right);
    let first = |state: &AppState| content(state)["children"][1]["children"][0].clone();
    let split = first(&state);
    assert_eq!(split["_type_"], "Split");
    assert_eq!(split["title"], "annuaire-titre");
    assert_eq!(split["children"][0]["title"], Json::Null);
    assert_eq!(state.tab_titles("fiches")[0], title);
    remove(&mut state, "vue-1");
    assert_eq!(first(&state)["id"], "personnes");
    assert_eq!(state.tab_titles("fiches")[0], title);
}

/// The title of a view stays when the stack that held it, without title, disappears, and so does a
/// title whose text does not exist yet, whatever the gesture.
#[test]
fn titles_kept() {
    let (_dir, mut state) = designed();
    let titled = |state: &mut AppState, title: &str| {
        configure(state, |app| tabs(app)[0]["title"] = json!(title));
    };
    titled(&mut state, "annuaire-titre");
    remove(&mut state, "proprietes");
    assert_eq!(content(&state)["children"][1]["id"], "personnes");
    assert_eq!(content(&state)["children"][1]["title"], "annuaire-titre");

    let (_dir, mut state) = designed();
    titled(&mut state, "absent");
    add(&mut state, "personnes", Side::Right);
    let first = &content(&state)["children"][1]["children"][0];
    assert_eq!(
        (&first["_type_"], &first["title"]),
        (&json!("Split"), &json!("absent"))
    );
}

/// Scenarios "Aller et retour" and "Contenu gardé".
#[test]
fn split_put_in_tabs() {
    let (_dir, mut state) = directory();
    let before = content(&state);
    filter(&mut state, "dup");
    let choose = |state: &mut AppState, label: &str| {
        let intent = entry_intent(&state.context_menu("proprietes", None), label);
        state.dispatch(intent);
    };
    choose(&mut state, "Mettre en onglets");
    assert_eq!(
        shown(&state),
        "general h(arbre 200, principal t(personnes!, proprietes) 800)"
    );
    assert_eq!(filter_text(&state), "dup");
    choose(&mut state, "Mettre côte à côte");
    assert_eq!(content(&state), before);
    assert_eq!(filter_text(&state), "dup");
}

/// Scenario "Onglet déplacé à droite", and the entries of a stack.
#[test]
fn tab_moved() {
    let (_dir, mut state) = designed();
    let entries = |state: &AppState| {
        let lines = menu(state, "personnes");
        let start = lines.iter().position(|l| l == "Onglets : fiches");
        lines[start.expect("the stack") + 1..][6..10].to_vec()
    };
    assert_eq!(
        entries(&state),
        [
            "  Mettre côte à côte",
            "  Mettre l'un sous l'autre",
            "  Déplacer l'onglet courant à gauche [off]",
            "  Déplacer l'onglet courant à droite",
        ]
    );
    let menu = state.context_menu("personnes", None);
    let intent = entry_intent(&menu, "Déplacer l'onglet courant à droite");
    drop(menu);
    state.dispatch(intent);
    assert_eq!(stack(&state), "fiches t(proprietes, personnes!)");
    assert_eq!(
        entries(&state)[2..],
        [
            "  Déplacer l'onglet courant à gauche",
            "  Déplacer l'onglet courant à droite [off]"
        ]
    );
}

/// Scenario "Onglet supprimé", then the stack left with one tab, which gives it its place.
#[test]
fn tab_removed() {
    let (_dir, mut state) = designed();
    show(&mut state, "fiches", "proprietes");
    add_tab(&mut state, "proprietes");
    show(&mut state, "fiches", "proprietes");
    remove(&mut state, "proprietes");
    assert_eq!(stack(&state), "fiches t(personnes, vue-1!)");
    remove(&mut state, "personnes");
    assert_eq!(shown(&state), "general h(arbre 200, vue-1 800)");
}
