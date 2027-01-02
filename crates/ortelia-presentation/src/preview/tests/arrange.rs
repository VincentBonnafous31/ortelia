//! Tests of the layout arranged in design mode (specifications `layout-editor` and
//! `window-layout`). Those of the windows beside the main one are in `windows`.

use serde_json::{Value as Json, json};

use super::configuration::{configure, configured, reasons, revision, selected_in_the_tree};
use super::*;
use crate::test_support::{entry_intent, outline};
use crate::tests::model_editor::attr;
use crate::{ArrangeIntent, Direction, LayoutNode, MainContent, Side};

pub(super) fn arrange(state: &mut AppState, intent: ArrangeIntent) {
    // As before each frame of its window.
    editor(state).prepare();
    state.dispatch(Intent::Arrange(intent));
    assert_eq!(state.preview_stale(), None);
}

pub(super) fn add(state: &mut AppState, beside: &str, side: Side) {
    let beside = beside.to_owned();
    arrange(state, ArrangeIntent::AddView { beside, side });
}

pub(super) fn remove(state: &mut AppState, view: &str) {
    let view = view.to_owned();
    arrange(state, ArrangeIntent::AskRemoveView { view });
    let answer = state.dialog().expect("asked").buttons[0].intent.clone();
    state.dispatch(answer);
    assert!(state.dialog().is_none());
}

/// The layout of the main window, as [`text_of`] writes it.
pub(super) fn shown(state: &AppState) -> String {
    match state.content() {
        MainContent::Layout(node) => text_of(node),
        MainContent::Nothing => String::new(),
    }
}

/// A layout: a split by its direction (`h`, `v`) and its children, each with its share in
/// thousandths; a tab stack by `t` and its children, the current one with a `!`.
pub(super) fn text_of(node: &LayoutNode) -> String {
    let split = match node {
        LayoutNode::View(view) => return view.id().to_owned(),
        LayoutNode::TabStack(stack) => {
            let tabs: Vec<String> = (stack.children().iter().enumerate())
                .map(|(rank, child)| {
                    let mark = if rank == stack.current() { "!" } else { "" };
                    text_of(child) + mark
                })
                .collect();
            return format!("{} t({})", stack.id(), tabs.join(", "));
        }
        LayoutNode::Split(split) => split,
    };
    let direction = match split.direction() {
        Direction::Horizontal => "h",
        Direction::Vertical => "v",
    };
    let children: Vec<String> = (split.children().iter().zip(split.parts()))
        .map(|(child, part)| format!("{} {}", text_of(child), (part * 1000.0).round()))
        .collect();
    format!("{} {direction}({})", split.id(), children.join(", "))
}

const DIRECTORY: &str = "general h(arbre 200, principal h(personnes 650, proprietes 350) 800)";

pub(super) fn content(state: &AppState) -> Json {
    configured(state)["window"]["content"].clone()
}

pub(super) fn menu(state: &AppState, view: &str) -> Vec<String> {
    outline(&state.context_menu(view, None))
}

/// The levels of a menu: its lines that are not indented.
pub(super) fn levels(state: &AppState, view: &str) -> Vec<String> {
    let mut lines = menu(state, view);
    lines.retain(|line| !line.starts_with(' '));
    lines
}

pub(super) fn set_language(state: &mut AppState, code: &str) {
    state.dispatch(Intent::SetLanguage(code.into()));
}

// --- The menu ---

/// Scenarios "Niveaux d'une vue de l'annuaire", "Hors du mode design" and "Menu en anglais"; the
/// window of design has none of these entries.
#[test]
fn levels_of_a_view() {
    let (_dir, mut state) = directory();
    assert_eq!(
        menu(&state, "proprietes"),
        [
            "Vue : proprietes",
            "  Ajouter une vue",
            "    à droite",
            "    à gauche",
            "    au-dessus",
            "    au-dessous",
            "    dans un onglet",
            "  Déplacer vers",
            "    Nouvelle fenêtre",
            "  Configurer…",
            "  ---",
            "  Supprimer",
            "Split : principal",
            "  Ajouter une vue",
            "    à droite",
            "    à gauche",
            "    au-dessus",
            "    au-dessous",
            "    dans un onglet",
            "  Mettre l'un sous l'autre",
            "  Mettre en onglets",
            "  Inverser l'ordre",
            "  Égaliser les tailles",
            "  Déplacer vers",
            "    Nouvelle fenêtre",
            "  Configurer…",
            "Split : general",
            "  Ajouter une vue",
            "    à droite",
            "    à gauche",
            "    au-dessus",
            "    au-dessous",
            "    dans un onglet",
            "  Mettre l'un sous l'autre",
            "  Mettre en onglets",
            "  Inverser l'ordre",
            "  Égaliser les tailles",
            "  Déplacer vers",
            "    Nouvelle fenêtre [off]",
            "  Configurer…",
            "Fenêtre",
            "  Garder cette taille [off]",
            "  Configurer…",
            "Fenêtres",
            "  Ajouter une fenêtre",
        ]
    );
    assert!(!editor(&mut state).arranges());
    assert_eq!(menu(editor(&mut state), "proprietes"), [""; 0]);
    set_language(&mut state, "en");
    assert_eq!(
        levels(&state, "proprietes"),
        [
            "View: proprietes",
            "Split: principal",
            "Split: general",
            "Window",
            "Windows"
        ]
    );
    state.dispatch(Intent::ToggleDesign);
    assert!(!state.arranges());
    assert_eq!(menu(&state, "proprietes"), [""; 0]);
}

/// Scenario "Après les actions de l'application".
#[test]
fn levels_after_the_actions() {
    let (_dir, state) = directory();
    let nodes = state.context_menu("personnes", Some(0));
    let mut lines = outline(&nodes);
    lines.retain(|line| !line.starts_with(' '));
    assert_eq!(
        lines,
        [
            "Ajouter une personne (Ctrl+N)",
            "Supprimer (Suppr)",
            "---",
            "Vue : personnes",
            "Split : principal",
            "Split : general",
            "Fenêtre",
            "Fenêtres",
        ]
    );
}

/// Scenario "Configuration en erreur".
#[test]
fn preview_frozen() {
    let (_dir, mut state) = directory();
    configure(&mut state, |json| {
        json["window"]["content"]["children"][0]["id"] = json!("proprietes");
    });
    assert_eq!(menu(&state, "proprietes"), ["Aperçu non à jour"]);
    let intent = entry_intent(&state.context_menu("proprietes", None), "Aperçu non à jour");
    let before = content(&state);
    state.dispatch(Intent::Arrange(ArrangeIntent::Reverse {
        split: "general".into(),
    }));
    assert_eq!(content(&state), before);
    state.dispatch(intent);
    assert!(state.dialog().is_some());
    state.dispatch(Intent::CloseDialog);
    assert_ne!(reasons(&mut state), [""; 0]);
}

/// Scenario "Saisie en cours"; the same while the window of design asks a question.
#[test]
fn input_first() {
    const BUSY: [&str; 1] = ["Terminez d'abord la saisie ou la boîte ouverte [off]"];
    let (_dir, mut state) = directory();
    click(&mut state, "personnes", "Dupont");
    type_first_name(&mut state, "proprietes", "Zoé");
    assert_eq!(menu(&state, "proprietes"), BUSY);
    state.dispatch(Intent::Arrange(ArrangeIntent::Reverse {
        split: "general".into(),
    }));
    assert_eq!(shown(&state), DIRECTORY);
    state.dispatch(Intent::form("proprietes", FormIntent::Apply));
    assert_eq!(levels(&state, "proprietes").len(), 5);

    add(&mut state, "arbre", Side::Right);
    state.dispatch(Intent::ToggleDesign);
    assert!(state.design().expect("asked").dialog().is_some());
    assert_eq!(menu(&state, "proprietes"), BUSY);
}

// --- The views ---

/// Scenarios "Vue ajoutée à droite", "Vue gardée" and "Geste non enregistré".
#[test]
fn view_added() {
    let (dir, mut state) = directory();
    click(&mut state, "personnes", "Dupont");
    state.dispatch(Intent::table(
        "personnes",
        TableIntent::SetFilter("dup".into()),
    ));
    let file = read(&dir, "app.json");
    let title = |state: &AppState| state.design().expect("design").window().title.clone();
    assert!(!title(&state).starts_with('*'));
    add(&mut state, "arbre", Side::Right);
    assert_eq!(
        shown(&state),
        "general h(split-1 h(arbre 500, vue-1 500) 200, \
         principal h(personnes 650, proprietes 350) 800)"
    );
    let shown_table = table(&state);
    assert_eq!(shown_table.filter(), Some("dup"));
    assert_eq!(selected_names(&state, "personnes"), ["Dupont"]);
    assert!(matches!(state.view("vue-1"), Some(ViewRef::Empty)));
    assert!(title(&state).starts_with('*'));
    assert_eq!(read(&dir, "app.json"), file);
    state.dispatch(Intent::ToggleDesign);
}

/// Scenario "Vue ajoutée sous toute la fenêtre", and the sides that come first.
#[test]
fn view_added_around_a_split() {
    let (_dir, mut state) = directory();
    add(&mut state, "general", Side::Below);
    assert_eq!(
        shown(&state),
        format!("split-1 v({DIRECTORY} 500, vue-1 500)")
    );
    add(&mut state, "vue-1", Side::Left);
    add(&mut state, "vue-1", Side::Above);
    assert_eq!(
        shown(&state),
        format!(
            "split-1 v({DIRECTORY} 500, \
             split-2 h(vue-2 500, split-3 v(vue-3 500, vue-1 500) 500) 500)"
        )
    );
}

/// Scenario "Premier nombre libre", in both languages.
#[test]
fn identifiers_given() {
    let (_dir, mut state) = directory();
    configure(&mut state, |json| {
        json["window"]["content"]["children"][0]["id"] = json!("vue-1");
        json["window"]["content"]["children"][1]["children"][1]["id"] = json!("vue-3");
    });
    add(&mut state, "vue-1", Side::Right);
    assert!(state.view("vue-2").is_some());
    set_language(&mut state, "en");
    add(&mut state, "vue-1", Side::Right);
    assert!(state.view("view-1").is_some());
}

/// Scenario "Saisie de la fenêtre de design gardée".
#[test]
fn input_of_the_window_of_design_kept() {
    let (_dir, mut state) = directory();
    arrange(
        &mut state,
        ArrangeIntent::Configure {
            content: "personnes".into(),
        },
    );
    let weight = attr(editor(&mut state), "View", "weight");
    editor(&mut state).dispatch(Intent::form(
        "proprietes",
        FormIntent::Type {
            attr: weight,
            text: "70".into(),
            format: None,
        },
    ));
    add(&mut state, "arbre", Side::Left);
    assert!(state.view("vue-1").is_some());
    assert_eq!(selected_label(&mut state), "Vue : personnes");
    let design = state.design().expect("design");
    assert!(form(design, "proprietes").modified());
}

/// The label of the only row selected in the tree of the window of design.
pub(super) fn selected_label(state: &mut AppState) -> String {
    let design = editor(state);
    // As before each frame: the rows follow the nodes unfolded.
    design.prepare();
    let [label] = &selected_in_the_tree(design)[..] else {
        panic!("one row selected")
    };
    label.clone()
}

/// Scenarios "Split qui disparaît" and "Suppression abandonnée"; the channels stay.
#[test]
fn view_removed() {
    let (_dir, mut state) = directory();
    let before = configured(&state);
    arrange(
        &mut state,
        ArrangeIntent::AskRemoveView {
            view: "proprietes".into(),
        },
    );
    let dialog = state.dialog().expect("asked");
    assert_eq!(dialog.title, "Supprimer");
    assert_eq!(
        dialog.lines,
        ["Supprimer la vue « proprietes » de la fenêtre ?"]
    );
    let cancel = dialog.buttons[1].intent.clone();
    state.dispatch(cancel);
    assert_eq!(configured(&state), before);

    remove(&mut state, "proprietes");
    assert_eq!(shown(&state), "general h(arbre 200, personnes 800)");
    let after = configured(&state);
    for key in ["channels", "sources", "actions"] {
        assert_eq!(after[key], before[key], "{key}");
    }
}

/// An answer that comes without its question changes nothing.
#[test]
fn removal_not_asked() {
    let (_dir, mut state) = directory();
    arrange(
        &mut state,
        ArrangeIntent::RemoveView {
            view: "arbre".into(),
        },
    );
    assert_eq!(shown(&state), DIRECTORY);
}

/// Three empty views in a split `s`, with the weights given.
fn three(state: &mut AppState, weights: [Option<f64>; 3]) {
    let views: Vec<Json> = (["a", "b", "c"].iter().zip(weights))
        .map(|(id, weight)| {
            let mut view = json!({ "_type_": "View", "id": id, "widget": { "_type_": "Empty" } });
            if let Some(weight) = weight {
                view["weight"] = json!(weight);
            }
            view
        })
        .collect();
    configure(state, |json| {
        json["window"]["content"] = json!({ "_type_": "Split", "id": "s",
            "direction": "horizontal", "children": views });
    });
}

/// Scenario "Trois enfants" of the removal; a child without weight, the mean of the others,
/// keeps its proportion.
#[test]
fn neighbours_keep_their_proportions() {
    let (_dir, mut state) = directory();
    three(&mut state, [Some(50.0), Some(30.0), Some(20.0)]);
    remove(&mut state, "c");
    assert_eq!(shown(&state), "s h(a 625, b 375)");

    three(&mut state, [Some(50.0), None, Some(10.0)]);
    remove(&mut state, "c");
    assert_eq!(shown(&state), "s h(a 625, b 375)");
}

/// The shares that the user gave stay in proportion too.
#[test]
fn neighbours_keep_the_shares_of_the_user() {
    let (_dir, mut state) = directory();
    three(&mut state, [Some(50.0), Some(30.0), Some(20.0)]);
    // As shares of the session state: no separator released.
    resize(&mut state, "s", &[0.2, 0.6, 0.2]);
    remove(&mut state, "c");
    assert_eq!(shown(&state), "s h(a 250, b 750)");
}

/// Scenarios "Dernière vue" and "Première vue", then the menu of the window alone.
#[test]
fn last_view_removed() {
    let (_dir, mut state) = directory();
    assert_eq!(state.first_view_button(None), None);
    configure(&mut state, |json| {
        json["window"]["content"] =
            json!({ "_type_": "View", "id": "seule", "widget": { "_type_": "Empty" } });
    });
    remove(&mut state, "seule");
    assert!(matches!(state.content(), MainContent::Nothing));
    assert_eq!(content(&state), Json::Null);
    assert_eq!(
        outline(&state.window_menu(None)),
        [
            "Fenêtre",
            "  Garder cette taille [off]",
            "  Configurer…",
            "Fenêtres",
            "  Ajouter une fenêtre"
        ]
    );
    let button = state.first_view_button(None).expect("a button");
    assert_eq!((button.text, button.enabled), ("Ajouter une vue", true));
    let intent = button.intent;
    state.dispatch(intent);
    assert_eq!(shown(&state), "vue-1");
    assert_eq!(state.first_view_button(None), None);
}

/// The button is greyed out while the layout cannot be arranged.
#[test]
fn first_view_waits() {
    let (_dir, mut state) = directory();
    configure(&mut state, |json| json["window"]["content"] = Json::Null);
    configure(&mut state, |json| json["name"] = Json::Null);
    assert!(state.preview_stale().is_some());
    assert!(!state.first_view_button(None).expect("a button").enabled);
}

// --- The splits and the window ---

/// Scenarios "Direction changée" and "Ordre inversé".
#[test]
fn split_arranged() {
    let (_dir, mut state) = directory();
    let intent = entry_intent(
        &state.context_menu("proprietes", None),
        "Mettre l'un sous l'autre",
    );
    state.dispatch(intent);
    assert_eq!(
        shown(&state),
        "general h(arbre 200, principal v(personnes 650, proprietes 350) 800)"
    );
    assert!(menu(&state, "proprietes").contains(&"  Mettre côte à côte".into()));
    let split = || "general".to_owned();
    arrange(&mut state, ArrangeIntent::Reverse { split: split() });
    assert_eq!(
        shown(&state),
        "general h(principal v(personnes 650, proprietes 350) 800, arbre 200)"
    );
}

pub(super) fn resize(state: &mut AppState, split: &str, shares: &[f32]) {
    state.dispatch(Intent::SplitResized {
        split: split.into(),
        shares: shares.to_vec(),
    });
}

pub(super) fn release(state: &mut AppState, split: &str) {
    state.dispatch(Intent::SplitReleased {
        split: split.into(),
    });
}

/// Scenario "Tailles égales"; the shares of the user follow the children in a new order too.
#[test]
fn shares_of_the_user() {
    let (_dir, mut state) = directory();
    state.dispatch(Intent::ToggleDesign);
    resize(&mut state, "principal", &[0.55, 0.45]);
    state.dispatch(Intent::ToggleDesign);
    let split = || "principal".to_owned();
    arrange(&mut state, ArrangeIntent::Reverse { split: split() });
    assert!(shown(&state).contains("principal h(proprietes 450, personnes 550)"));
    let generation = state.generation();
    arrange(&mut state, ArrangeIntent::Equalize { split: split() });
    assert!(shown(&state).contains("principal h(proprietes 500, personnes 500)"));
    assert_ne!(state.generation(), generation);
    for child in content(&state)["children"][1]["children"]
        .as_array()
        .expect("children")
    {
        assert_eq!(child["weight"], Json::Null);
    }
}

/// The weights of the children of `principal` in the configuration.
fn weights(state: &AppState) -> [Json; 2] {
    let content = content(state);
    let children = &content["children"][1]["children"];
    [children[0]["weight"].clone(), children[1]["weight"].clone()]
}

/// Scenario "Poids écrits à la fin du geste": one transaction, and none for the same shares.
#[test]
fn separator_released() {
    let (_dir, mut state) = directory();
    let before = revision(editor(&mut state));
    resize(&mut state, "principal", &[0.5472, 0.4528]);
    assert_eq!(revision(editor(&mut state)), before);
    release(&mut state, "principal");
    let written = revision(editor(&mut state));
    assert_ne!(written, before);
    assert_eq!(weights(&state), [json!(55.0), json!(45.0)]);
    assert!(shown(&state).contains("principal h(personnes 550, proprietes 450)"));
    release(&mut state, "principal");
    assert_eq!(revision(editor(&mut state)), written);
}

/// Scenario "Hors du mode design" of the separators.
#[test]
fn separator_released_without_design() {
    let (_dir, mut state) = directory();
    state.dispatch(Intent::ToggleDesign);
    resize(&mut state, "principal", &[0.5472, 0.4528]);
    release(&mut state, "principal");
    assert!(shown(&state).contains("principal h(personnes 547, proprietes 453)"));
    state.dispatch(Intent::ToggleDesign);
    assert_eq!(weights(&state), [json!(65.0), json!(35.0)]);
}

/// Scenario "Pendant une saisie".
#[test]
fn separator_released_during_an_input() {
    let (_dir, mut state) = directory();
    click(&mut state, "personnes", "Dupont");
    type_first_name(&mut state, "proprietes", "Zoé");
    for shares in [[0.5, 0.5], [0.3, 0.7]] {
        resize(&mut state, "principal", &shares);
        release(&mut state, "principal");
    }
    assert!(form(&state, "proprietes").modified());
    state.dispatch(Intent::form("proprietes", FormIntent::Apply));
    assert_eq!(state.preview_stale(), None);
    assert_eq!(weights(&state), [json!(30.0), json!(70.0)]);
    assert!(shown(&state).contains("principal h(personnes 300, proprietes 700)"));
}

/// Scenarios "Taille gardée" and "Taille changée sans demande".
#[test]
fn size_kept() {
    let (_dir, mut state) = directory();
    state.dispatch(Intent::WindowResized {
        width: 1200.4,
        height: 799.6,
    });
    assert_eq!(configured(&state)["window"]["width"], 1000);
    assert!(menu(&state, "arbre").contains(&"  Garder cette taille".into()));
    let (window, size) = (None, (1200, 800));
    arrange(&mut state, ArrangeIntent::KeepSize { window, size });
    let window = configured(&state)["window"].clone();
    assert_eq!(
        (&window["width"], &window["height"]),
        (&json!(1200), &json!(800))
    );
    assert!(menu(&state, "arbre").contains(&"  Garder cette taille [off]".into()));
}

/// Scenarios "Vue configurée" and "Titre de la fenêtre".
#[test]
fn level_configured() {
    let (_dir, mut state) = directory();
    let questions = state.design_questions();
    let content = "personnes".to_owned();
    arrange(&mut state, ArrangeIntent::Configure { content });
    assert_ne!(state.design_questions(), questions);
    assert_eq!(selected_label(&mut state), "Vue : personnes");
    let design = state.design().expect("design");
    let banner = form(design, "proprietes").banner().expect("a banner");
    assert_eq!(banner.label.as_deref(), Some("Vue : personnes"));
    arrange(&mut state, ArrangeIntent::ConfigureWindow { window: None });
    assert_eq!(selected_label(&mut state), "Fenêtre");
}

/// The form of an object moved, in the window of design, keeps its input: the view configured
/// changes of container.
#[test]
fn input_of_an_object_moved() {
    let (_dir, mut state) = directory();
    let content = "personnes".to_owned();
    arrange(&mut state, ArrangeIntent::Configure { content });
    let attr = attr(editor(&mut state), "View", "id");
    let text = "typed".to_owned();
    let intent = FormIntent::Type {
        attr,
        text,
        format: None,
    };
    editor(&mut state).dispatch(Intent::form("proprietes", intent));
    add(&mut state, "personnes", Side::Left);
    let design = state.design().expect("design");
    assert!(form(design, "proprietes").modified());
    let apply = Intent::form("proprietes", FormIntent::Apply);
    state.dispatch(in_design(apply));
    assert!(state.view("typed").is_some());
}

// --- From nothing ---

/// Scenarios "Première vue" and "Disposition de l'annuaire refaite": the criterion of the change.
#[test]
fn layout_of_the_directory_from_nothing() {
    let (_dir, folder) = super::start::stock();
    let mut state = super::start::begin(&folder);
    let intent = state.first_view_button(None).expect("a button").intent;
    state.dispatch(intent);
    assert_eq!(shown(&state), "vue-1");
    assert_eq!(reasons(&mut state), [""; 0]);
    add(&mut state, "vue-1", Side::Right);
    add(&mut state, "vue-2", Side::Right);
    resize(&mut state, "split-1", &[0.2, 0.8]);
    release(&mut state, "split-1");
    resize(&mut state, "split-2", &[0.65, 0.35]);
    release(&mut state, "split-2");
    // Reversed and back, a view removed and put back.
    for _ in 0..2 {
        let split = "split-1".to_owned();
        arrange(&mut state, ArrangeIntent::Reverse { split });
    }
    remove(&mut state, "vue-3");
    add(&mut state, "vue-2", Side::Right);
    resize(&mut state, "split-2", &[0.65, 0.35]);
    release(&mut state, "split-2");
    let layout = "split-1 h(vue-1 200, split-2 h(vue-2 650, vue-3 350) 800)";
    assert_eq!(shown(&state), layout);
    super::start::save_design(&mut state);

    let mut again = AppState::open(&folder.join("app.json"));
    again.prepare();
    assert!(again.dialog().is_none(), "{:?}", again.open_errors());
    assert_eq!(shown(&again), layout);
}
