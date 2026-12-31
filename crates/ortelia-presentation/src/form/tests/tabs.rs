//! Tests of the tabs of a form (specification `form-tabs`): the current one, kept from an object
//! to another, the values and the problems of those that are not, and their titles.

use ortelia_model::document::OwnedValue;
use ortelia_model::validation::Severity;
use ortelia_model::value::Value;
use serde_json::{Value as Json, json};

use super::*;
use crate::test_support::{show_tab, shown_labels};
use crate::tests::content::revision;

const VIEW: &str = "proprietes";

fn field_json(path: &str) -> Json {
    json!({ "_type_": "Field", "path": path })
}

/// An element `Tabs`: the key of the title and the elements of each tab.
fn tabs_json(tabs: &[(&str, Json)]) -> Json {
    let tabs: Vec<Json> = (tabs.iter())
        .map(|(label, elements)| json!({ "label": label, "elements": elements }))
        .collect();
    json!({ "_type_": "Tabs", "tabs": tabs })
}

/// The directory whose form of `Personne` has the elements `elements`, with the texts of the
/// titles `un`, `deux`, `a` and `b`; `edit` then changes the application.
fn directory_with(elements: &Json, edit: impl FnOnce(&mut Json)) -> TempDir {
    directory_edited(|app| {
        for (key, fr, en) in [
            ("un", "Un", "One"),
            ("deux", "Deux", "Two"),
            ("a", "A", "A"),
            ("b", "B", "B"),
        ] {
            add_label(app, "fr", key, fr);
            add_label(app, "en", key, en);
        }
        *self::elements(app) = elements.clone();
        edit(app);
    })
}

/// `nom` in the first tab, `notes` in the second.
fn two_tabs() -> Json {
    json!([tabs_json(&[
        ("un", json!([field_json("nom")])),
        ("deux", json!([field_json("notes")])),
    ])])
}

/// The warnings of labels without text.
fn missing_labels(state: &AppState) -> Vec<&str> {
    let missing = |warning: &&String| warning.starts_with("libellé manquant");
    state
        .warnings
        .iter()
        .filter(missing)
        .map(String::as_str)
        .collect()
}

/// What the form shows: see [`shown_labels`].
fn shown(state: &AppState) -> Vec<String> {
    shown_labels(&form(state, VIEW))
}

/// Chooses the tab of title `title`.
fn choose(state: &mut AppState, title: &str) {
    show_tab(state, VIEW, title);
}

/// The severity of the mark of each title of the first tabs, with its messages.
fn marks(state: &AppState) -> Vec<Option<(Severity, Vec<String>)>> {
    let shown = form(state, VIEW);
    let grid = shown.form().expect("a form");
    let index = (grid.cells.iter())
        .position(|cell| matches!(cell, FormCell::Tabs(_)))
        .expect("tabs");
    let FormCell::Tabs(cell) = &grid.cells[index] else {
        unreachable!("found above");
    };
    let layouts = (shown.layout().expect("a layout").tabs(index)).expect("shown");
    let problems = shown.problem_set();
    (0..cell.tabs.len())
        .map(|rank| shown.tab_problems(&problems, cell, layouts, rank))
        .map(|problems| problems.map(|p| (p.severity, p.lines)))
        .collect()
}

fn attr(state: &AppState, name: &str) -> AttrId {
    let model = model(state);
    let personne = model.class_id("Personne").expect("Personne");
    model.class(personne).attribute(name).expect(name)
}

fn type_in(state: &mut AppState, name: &str, text: &str) {
    let attr = attr(state, name);
    let text = text.to_owned();
    state.dispatch(Intent::form(
        VIEW,
        FormIntent::Type {
            attr,
            text,
            format: None,
        },
    ));
    state.prepare();
}

/// Scenarios "Premier onglet à l'ouverture" and "Autre onglet choisi".
#[test]
fn first_tab_then_the_other() {
    let dir = directory_with(&two_tabs(), |_| {});
    let mut state = open_dir(&dir);
    assert_eq!(missing_labels(&state), Vec::<&str>::new());
    // The titles cite their texts.
    let uncited = |key: &str| {
        state
            .warnings
            .iter()
            .any(|w| w.ends_with(&format!("`{key}`")))
    };
    assert!(!uncited("un") && !uncited("deux"), "{:?}", state.warnings);
    // Without object too: the same tabs, and another one can be chosen.
    assert_eq!(shown(&state), ["|Un*|Deux|", "Nom"]);
    choose(&mut state, "Deux");
    assert_eq!(shown(&state), ["|Un|Deux*|", "Notes"]);
    choose(&mut state, "Un");
    show(&mut state, "Dupont");
    let before = revision(&state);
    choose(&mut state, "Deux");
    assert_eq!(shown(&state), ["|Un|Deux*|", "Notes"]);
    assert_eq!(revision(&state), before);
    assert!(!form(&state, VIEW).modified());
}

/// Scenario "Source en lecture seule": the fields of the second tab are disabled.
#[test]
fn tabs_of_a_read_only_source() {
    let dir = directory_with(&two_tabs(), |app| {
        app["sources"][0]["readOnly"] = json!(true);
    });
    let mut state = open_dir(&dir);
    show(&mut state, "Dupont");
    choose(&mut state, "Deux");
    assert_eq!(shown(&state), ["|Un|Deux*|", "Notes"]);
    let shown = form(&state, VIEW);
    let notes = field(shown.form().expect("form"), model(&state), "notes").expect("notes");
    assert!(!shown.field_editable(notes));
}

/// Scenario "Autre personne".
#[test]
fn tab_kept_for_another_person() {
    let dir = directory_with(&two_tabs(), |_| {});
    let mut state = open_dir(&dir);
    show(&mut state, "Dupont");
    choose(&mut state, "Deux");
    show(&mut state, "Durand");
    assert_eq!(shown(&state), ["|Un|Deux*|", "Notes"]);
}

/// Scenario "Retour à une classe": the view has no class of its own.
#[test]
fn tab_found_again_for_a_class() {
    let dir = directory_with(&two_tabs(), |app| {
        let widget = &mut app["window"]["content"]["children"][1]["children"][1]["widget"];
        widget.as_object_mut().expect("widget").remove("class");
    });
    let mut state = open_dir(&dir);
    show(&mut state, "Dupont");
    choose(&mut state, "Deux");
    let annuaire = annuaire(&state);
    state.publish_on("personne", &Event::select(vec![annuaire]));
    state.prepare();
    assert!(form(&state, VIEW).form().expect("form").cells.is_empty());
    show(&mut state, "Martin");
    assert_eq!(shown(&state), ["|Un|Deux*|", "Notes"]);
}

/// Scenario "Application rouverte": the current tab is not in the session state.
#[test]
fn first_tab_when_reopened() {
    let dir = directory_with(&two_tabs(), |_| {});
    let open = || {
        let mut state = AppState::open_with_session(&dir.path().join("app.json"), &[]);
        state.prepare();
        state
    };
    let mut state = open();
    show(&mut state, "Dupont");
    choose(&mut state, "Deux");
    state.save_session();
    let state = open();
    assert_eq!(shown(&state), ["|Un*|Deux|", "Nom"]);
}

/// Scenario "Titre traduit": another language does not change the current tab.
#[test]
fn title_translated() {
    let dir = directory_with(&two_tabs(), |_| {});
    let mut state = open_dir(&dir);
    show(&mut state, "Dupont");
    choose(&mut state, "Deux");
    state.dispatch(Intent::SetLanguage("en".into()));
    state.prepare();
    assert_eq!(shown(&state), ["|One|Two*|", "Notes"]);
}

/// Scenario "Titre sans texte".
#[test]
fn title_without_text() {
    let elements = json!([tabs_json(&[("onglet-adresse", json!([field_json("nom")]))])]);
    let state = open_dir(&directory_with(&elements, |_| {}));
    assert_eq!(shown(&state), ["|#onglet-adresse#*|", "Nom"]);
    assert_eq!(
        missing_labels(&state),
        ["libellé manquant : `onglet-adresse` (fr)"]
    );
}

/// Scenario "Champ sous les onglets": on the next row, whatever the current tab; the tabs take
/// the whole row, after a field that does not fill the previous one.
#[test]
fn field_under_the_tabs() {
    let mut elements = two_tabs();
    let list = elements.as_array_mut().expect("elements");
    list.insert(0, field_json("prenom"));
    list.push(field_json("taille"));
    let mut state = open_dir(&directory_with(&elements, |_| {}));
    show(&mut state, "Dupont");
    let expected = [
        cell("Prénom", 0, 0, 1),
        cell("prenom:TextField", 0, 1, 1),
        cell("Tabs(Un, Deux)", 1, 0, 2),
        cell("Taille (m)", 2, 0, 1),
        cell("taille:NumberField", 2, 1, 1),
    ];
    for title in ["Deux", "Un"] {
        choose(&mut state, title);
        let grid = form(&state, VIEW).form().expect("form");
        assert_eq!(describe(grid, model(&state)), expected);
    }
}

/// Scenario "Élément visible selon une condition": the condition reads the working copy, changed
/// in another tab.
#[test]
fn condition_in_a_hidden_tab() {
    let visible = json!({ "_type_": "Compare", "path": "contact_autorise", "op": "EQ",
        "value": "true" });
    let elements = json!([tabs_json(&[
        ("un", json!([field_json("contact_autorise")])),
        (
            "deux",
            json!([field_json("nom"), { "_type_": "Field", "path": "notes", "visible": visible }])
        ),
    ])]);
    let mut state = open_dir(&directory_with(&elements, |_| {}));
    show(&mut state, "Dupont");
    let attr = attr(&state, "contact_autorise");
    for (value, expected) in [(true, vec!["Nom", "Notes"]), (false, vec!["Nom"])] {
        let value = OwnedValue::Bool(value);
        state.dispatch(Intent::form(VIEW, FormIntent::Set { attr, value }));
        choose(&mut state, "Deux");
        assert_eq!(shown(&state)[1..], expected);
        choose(&mut state, "Un");
    }
}

/// Scenario "Onglets dans un onglet": each one has its own current tab.
#[test]
fn tabs_in_a_tab() {
    let inner = tabs_json(&[
        ("a", json!([field_json("notes")])),
        ("b", json!([field_json("taille")])),
    ]);
    let elements = json!([tabs_json(&[
        ("un", json!([field_json("nom")])),
        ("deux", json!([inner])),
    ])]);
    let mut state = open_dir(&directory_with(&elements, |_| {}));
    show(&mut state, "Dupont");
    choose(&mut state, "Deux");
    assert_eq!(shown(&state), ["|Un|Deux*|", "|A*|B|", "Notes"]);
    choose(&mut state, "B");
    assert_eq!(shown(&state), ["|Un|Deux*|", "|A|B*|", "Taille (m)"]);
    choose(&mut state, "Un");
    assert_eq!(shown(&state), ["|Un*|Deux|", "Nom"]);
    choose(&mut state, "Deux");
    assert_eq!(shown(&state), ["|Un|Deux*|", "|A|B*|", "Taille (m)"]);
}

/// Scenario "Deux onglets modifiés": applied together, in one transaction.
#[test]
fn two_tabs_changed() {
    let mut state = open_dir(&directory_with(&two_tabs(), |_| {}));
    let dupont = show(&mut state, "Dupont");
    let before = revision(&state);
    type_in(&mut state, "nom", "Durant");
    choose(&mut state, "Deux");
    type_in(&mut state, "notes", "Rappeler");
    state.dispatch(Intent::form(VIEW, FormIntent::Apply));
    state.prepare();
    let store = state.app.as_ref().expect("app").context.document().store();
    assert_eq!(store.get(dupont, attr(&state, "nom")), Value::Str("Durant"));
    assert_eq!(
        store.get(dupont, attr(&state, "notes")),
        Value::Str("Rappeler")
    );
    assert_eq!(revision(&state), before + 1);
    assert_eq!(shown(&state), ["|Un|Deux*|", "Notes"]);
}

/// Scenario "Nombre en cours de saisie": choosing a tab leaves the field.
#[test]
fn number_being_typed() {
    let elements = json!([tabs_json(&[
        ("un", json!([field_json("nombre_enfants")])),
        ("deux", json!([field_json("notes")])),
    ])]);
    let mut state = open_dir(&directory_with(&elements, |_| {}));
    show(&mut state, "Dupont");
    type_in(&mut state, "nombre_enfants", "3");
    choose(&mut state, "Deux");
    let copy = form(&state, VIEW).copy_value(attr(&state, "nombre_enfants"));
    assert_eq!(copy, Value::Int(3));
}

/// Scenarios "Erreur dans un onglet caché" and "Erreur corrigée".
#[test]
fn error_in_a_hidden_tab() {
    let mut state = open_dir(&directory_with(&two_tabs(), |_| {}));
    show(&mut state, "Dupont");
    assert_eq!(marks(&state), [None, None]);
    type_in(&mut state, "nom", "");
    choose(&mut state, "Deux");
    let marked = marks(&state);
    let (severity, lines) = marked[0].as_ref().expect("the first tab marked");
    assert_eq!(*severity, Severity::Error);
    assert_eq!(lines.len(), 1);
    assert!(lines[0].starts_with("Nom"), "{lines:?}");
    assert_eq!(marked[1], None);
    let banner = form(&state, VIEW).problems().expect("problems");
    assert_eq!((banner.count, banner.lines), (1, lines.clone()));
    choose(&mut state, "Un");
    type_in(&mut state, "nom", "Durant");
    assert_eq!(marks(&state), [None, None]);
}

/// A field that a condition hides does not mark the tab, though the banner counts its problem.
#[test]
fn error_of_a_hidden_field() {
    let never = json!({ "_type_": "Not", "condition": { "_type_": "IsSet", "path": "notes" } });
    let elements = json!([tabs_json(&[
        (
            "un",
            json!([{ "_type_": "Field", "path": "nom", "visible": never }])
        ),
        ("deux", json!([field_json("notes")])),
    ])]);
    let mut state = open_dir(&directory_with(&elements, |_| {}));
    show(&mut state, "Dupont");
    type_in(&mut state, "notes", "x");
    type_in(&mut state, "nom", "");
    assert_eq!(marks(&state), [None, None]);
    assert_eq!(form(&state, VIEW).problems().map(|p| p.count), Some(1));
}

/// The calendar of a field of a tab is closed when another tab is shown: the interface no longer
/// draws its button.
#[test]
fn calendar_closed_with_its_tab() {
    let elements = json!([tabs_json(&[
        ("un", json!([field_json("date_naissance")])),
        ("deux", json!([field_json("notes")])),
    ])]);
    let mut state = open_dir(&directory_with(&elements, |_| {}));
    show(&mut state, "Dupont");
    let attr = attr(&state, "date_naissance");
    state.dispatch(Intent::form(VIEW, FormIntent::OpenCalendar { attr }));
    state.prepare();
    let open = |state: &AppState| form(state, VIEW).view.calendar.is_some();
    assert!(open(&state));
    choose(&mut state, "Deux");
    assert!(!open(&state));
}
