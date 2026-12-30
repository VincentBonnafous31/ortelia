//! Tests of the drawing of the tabs of a form (specification `form-tabs`), without a screen: the
//! titles, their marks, and what the current tab holds.

use egui::accesskit::Toggled;
use egui::{Key, Rangef, Role};
use egui_kittest::kittest::{NodeT as _, Queryable};
use egui_kittest::{Harness, Node};
use ortelia_presentation::{AppState, FormCell, Intent, TabsCell, ViewRef};
use serde_json::{Value as Json, json};

use super::{form, harness, loaded, view_right, widget};
use crate::tabs::tests::{assert_line, line_under, outline};
use crate::tests::{Recorder, directory_copy, edited, field_intent, show, take_intents};

/// The directory whose form of `Personne` has one tab for each of `tabs`: its title and the
/// paths of its fields.
pub(crate) fn directory_with_tabs(tabs: &[(&str, &[&str])]) -> AppState {
    let dir = directory_copy();
    edited(&dir, "app.json", |app| {
        let field = |path: &&str| json!({ "_type_": "Field", "path": path });
        let tab = |(title, paths): &(&str, &[&str])| {
            json!({ "label": title,
                "elements": paths.iter().map(field).collect::<Vec<Json>>() })
        };
        let element = json!({ "_type_": "Tabs",
            "tabs": tabs.iter().map(tab).collect::<Vec<Json>>() });
        let presentations = app["presentations"]["items"]
            .as_array_mut()
            .expect("presentations");
        let person = (presentations.iter_mut()).find(|p| p["class"] == "Personne");
        person.expect("Personne")["form"]["elements"] = json!([element]);
        let labels = app["labels"]["items"].as_array_mut().expect("labels");
        for (title, _) in tabs {
            labels.push(json!({ "_type_": "TextLabel", "key": title,
                "texts": [ { "lang": "fr", "text": title }, { "lang": "en", "text": title } ] }));
        }
    });
    // Everything is read at the opening: the folder can go.
    let state = AppState::open(&dir.path().join("app.json"));
    assert!(state.open_errors().is_empty(), "{:?}", state.open_errors());
    state
}

/// The tabs of the form of the view `proprietes`.
fn tabs_cell(state: &AppState) -> &TabsCell {
    let Some(ViewRef::Form(form)) = state.view("proprietes") else {
        panic!("no form")
    };
    match &form.form().expect("a form").cells[0] {
        FormCell::Tabs(tabs) => tabs,
        other => panic!("{other:?}"),
    }
}

/// The intent that shows the tab of rank `rank`, as the interface would build it.
pub(crate) fn tab_intent(state: &AppState, rank: usize) -> Intent {
    let Some(ViewRef::Form(form)) = state.view("proprietes") else {
        panic!("no form")
    };
    form.tab_intent(tabs_cell(state), rank)
}

fn title<'h>(harness: &'h Harness<'_, Recorder>, text: &'h str) -> Node<'h> {
    widget(harness, Role::Tab, text)
}

fn is_current(node: &Node<'_>) -> bool {
    node.accesskit_node().toggled() == Some(Toggled::True)
}

const TABS: &[(&str, &[&str])] = &[("Identité", &["nom", "prenom"]), ("Divers", &["taille"])];

/// Scenario "Clic sur un titre": the intent of the tab, and nothing else; the fields of the other
/// tab are not drawn. A form without object has its tabs too.
#[test]
fn click_on_a_title() {
    let shown = directory_with_tabs(TABS);
    for state in [show(shown, "Dupont"), directory_with_tabs(TABS)] {
        let mut harness = harness(state);
        assert!(is_current(&title(&harness, "Identité")));
        assert!(!is_current(&title(&harness, "Divers")));
        widget(&harness, Role::TextInput, "Nom");
        assert!(form(&harness).query_by_label("Taille (m)").is_none());

        title(&harness, "Identité").click();
        harness.run();
        assert_eq!(take_intents(&mut harness), []);
        title(&harness, "Divers").click();
        harness.run();
        let expected = tab_intent(&harness.state().state, 1);
        assert_eq!(take_intents(&mut harness), std::slice::from_ref(&expected));

        harness.state_mut().state.dispatch(expected);
        harness.run();
        assert!(is_current(&title(&harness, "Divers")));
        widget(&harness, Role::TextInput, "Taille (m)");
        assert!(form(&harness).query_by_label("Nom").is_none());
    }
}

/// The sides of the form, whose first title is `first`.
fn across(harness: &Harness<'_, Recorder>, first: &str) -> Rangef {
    Rangef::new(title(harness, first).rect().left(), view_right(harness))
}

/// Scenario "Titre courant ouvert sur son contenu".
#[test]
fn current_title_open_on_its_content() {
    let tabs: &[(&str, &[&str])] = &[
        ("Un", &["nom"]),
        ("Deux", &["prenom"]),
        ("Trois", &["taille"]),
    ];
    let mut state = show(directory_with_tabs(tabs), "Dupont");
    let intent = tab_intent(&state, 1);
    state.dispatch(intent);
    let harness = harness(state);
    let current = title(&harness, "Deux").rect();
    assert_line(
        &line_under(&harness, current),
        across(&harness, "Un"),
        Some(current),
    );
    let looks = ["Un", "Deux", "Trois"].map(|text| outline(&harness, title(&harness, text).rect()));
    assert_eq!(looks[0], looks[2]);
    assert_ne!(looks[0].1.color, looks[1].1.color);
}

/// Scenarios "Focus d'un titre" and "Titre survolé": the title of the current tab and that of
/// another one.
#[test]
fn title_with_the_focus_or_hovered() {
    let mut harness = harness(show(directory_with_tabs(TABS), "Dupont"));
    let titles = ["Identité", "Divers"];
    let places = |harness: &Harness<'_, Recorder>| titles.map(|text| title(harness, text).rect());
    let at_rest = places(&harness);
    let looks = |harness: &Harness<'_, Recorder>| at_rest.map(|place| outline(harness, place));
    let before = looks(&harness);
    for (rank, text) in titles.into_iter().enumerate() {
        let other = 1 - rank;
        title(&harness, text).focus();
        harness.run();
        assert_eq!(places(&harness), at_rest, "{text} moved");
        assert_ne!(looks(&harness)[rank], before[rank], "{text}");
        assert_eq!(looks(&harness)[other], before[other], "{text}");
        harness.key_press(Key::Escape);
        harness.run();
        assert_eq!(looks(&harness), before);

        harness.hover_at(at_rest[rank].center());
        harness.run();
        assert_eq!(places(&harness), at_rest, "{text} moved");
        assert_ne!(looks(&harness)[rank], before[rank], "{text}");
        assert_eq!(looks(&harness)[other], before[other], "{text}");
        harness.hover_at(egui::Pos2::ZERO);
        harness.run();
        assert_eq!(looks(&harness), before);
    }
}

const FOUR_TITLES: [&str; 4] = [
    "Coordonnées",
    "Situation de famille",
    "Inscription",
    "Observations",
];

/// The form with four tabs, of these titles, in a view too narrow for them.
fn narrow_view() -> Harness<'static, Recorder> {
    let paths = [["nom"], ["prenom"], ["taille"], ["notes"]];
    let tabs: Vec<(&str, &[&str])> = (FOUR_TITLES.into_iter().zip(&paths))
        .map(|(title, paths)| (title, &paths[..]))
        .collect();
    let mut state = show(directory_with_tabs(&tabs), "Dupont");
    state.dispatch(Intent::SplitResized {
        split: "principal".into(),
        shares: vec![0.7, 0.3],
    });
    harness(state)
}

/// Scenario "Vue étroite": the titles that do not fit go to the next line.
#[test]
fn titles_in_a_narrow_view() {
    let harness = narrow_view();
    // The grid starts with its labels.
    let left = widget(&harness, Role::Label, "Nom").rect().left();
    let rects = FOUR_TITLES.map(|text| title(&harness, text).rect());
    for rect in rects {
        assert!(
            rect.left() >= left - 1.0 && rect.right() <= view_right(&harness),
            "{rect:?} {left}"
        );
    }
    assert!(rects[3].top() >= rects[0].bottom(), "{rects:?}");
    // The first field is under the last title.
    let name = widget(&harness, Role::TextInput, "Nom").rect();
    assert!(name.top() >= rects[3].bottom(), "{name:?} {rects:?}");
}

/// Scenario "Titres sur plusieurs lignes": the current one is in the first line.
#[test]
fn line_under_each_line_of_titles() {
    let harness = narrow_view();
    let first = title(&harness, FOUR_TITLES[0]).rect();
    let last = title(&harness, FOUR_TITLES[3]).rect();
    let across = across(&harness, FOUR_TITLES[0]);
    assert_line(&line_under(&harness, first), across, Some(first));
    assert_line(&line_under(&harness, last), across, None);
}

/// The name of the person erased in the first tab, the second one being current.
pub(crate) fn name_erased(mut state: AppState) -> AppState {
    // Both made before the first is applied.
    let intents = [
        field_intent(&state, "Nom", |form, field| {
            form.type_intent(field, String::new())
        }),
        field_intent(&state, "Nom", |form, field| form.commit_intent(field)),
    ];
    for intent in intents {
        state.dispatch(intent);
    }
    let intent = tab_intent(&state, 1);
    state.dispatch(intent);
    state.prepare();
    state
}

/// The title of a tab in error has the mark, painted, and the messages in its tooltip, though it
/// is not the current one; its accessible name stays its text.
#[test]
fn title_marked() {
    let state = name_erased(show(directory_with_tabs(TABS), "Dupont"));
    let harness = harness(state);
    let marked = title(&harness, "Identité");
    let message = "Nom : valeur obligatoire absente";
    assert_eq!(
        marked.accesskit_node().description().as_deref(),
        Some(message)
    );
    assert_eq!(
        title(&harness, "Divers").accesskit_node().description(),
        None
    );
    // The mark of the title and that of the banner: two sizes, two textures.
    assert_eq!(loaded(&harness, crate::icon::ERROR_MARK_URI), 2);
}
