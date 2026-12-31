//! Tests of the actions in the configuration of a view, in design mode (specification
//! `view-configuration`, "Actions proposées" to "Raccourci d'une action créée").

use serde_json::{Value as Json, json};

use super::arrange::{add, set_language};
use super::configuration::{configure, configured, reasons, revision};
use super::start::{remodel, rows, save_design};
use super::view_config::{
    add_services, apply, choose, flip, refusal, send, settings, title, widget,
};
use super::*;
use crate::test_support::{presentation_of, widget_of};
use crate::{ActionPlace, LinkFate, Side, ViewConfigIntent, ViewKind};

/// The lines of the three exports, which every table proposes.
const EXPORTS: [&str; 3] = ["Exporter en CSV…", "Exporter en JSON…", "Exporter en XML…"];

/// The lines without those of the exports, checked to be all there and unchecked.
fn changes(state: &AppState, view: &str) -> Vec<String> {
    let mut lines = lines(state, view);
    for export in EXPORTS {
        let line = format!("{export} ..");
        let place = lines.iter().position(|found| *found == line);
        lines.remove(place.unwrap_or_else(|| panic!("no {line}: {lines:?}")));
    }
    lines
}

/// The lines: the label, then the places checked (`B` for the toolbar, `M` for the menu), those
/// unchecked as dots.
fn lines(state: &AppState, view: &str) -> Vec<String> {
    (settings(state, view).actions.iter())
        .map(|line| {
            let boxes: String = (line.boxes.iter())
                .map(|shown| match (shown.is_checked, shown.place) {
                    (false, _) => '.',
                    (true, ActionPlace::Toolbar) => 'B',
                    (true, ActionPlace::Menu) => 'M',
                })
                .collect();
            format!("{} {boxes}", line.label)
        })
        .collect()
}

/// Clicks on the box of the line `label` at `place`.
pub(super) fn tick(state: &mut AppState, view: &str, label: &str, place: ActionPlace) {
    let found = (settings(state, view).actions.iter()).find(|line| line.label == label);
    let line = found.unwrap_or_else(|| panic!("no {label}: {:?}", lines(state, view)));
    let shown = line.boxes.iter().find(|b| b.place == place).expect("a box");
    let intent = ViewConfigIntent::Action {
        action: line.key.clone(),
        place,
        is_checked: !shown.is_checked,
    };
    send(state, view, intent);
}

pub(super) fn tick_all(state: &mut AppState, view: &str, labels: &[&str]) {
    for label in labels {
        tick(state, view, label, ActionPlace::Toolbar);
        tick(state, view, label, ActionPlace::Menu);
    }
}

fn hint(state: &AppState, view: &str, line: usize) -> String {
    settings(state, view).actions[line].hint.clone()
}

/// The actions that the entries `list` of the widget of `view` cite.
fn cited(state: &AppState, view: &str, list: &str) -> Vec<String> {
    let widget = widget(state, view);
    let entries = widget[list].as_array().cloned().unwrap_or_default();
    (entries.iter())
        .map(|entry| entry["action"].as_str().unwrap_or("menu").to_owned())
        .collect()
}

fn actions(state: &AppState) -> Vec<Json> {
    let items = configured(state)["actions"]["items"].as_array().cloned();
    items.unwrap_or_default()
}

/// The texts of the key `key`, by language.
fn texts(state: &AppState, key: &str) -> Json {
    let labels = configured(state)["labels"]["items"].clone();
    let label = (labels.as_array().expect("labels").iter()).find(|label| label["key"] == key);
    label.unwrap_or_else(|| panic!("no text {key}"))["texts"].clone()
}

/// Takes every action away from the configuration, with their texts.
fn without_actions(state: &mut AppState) {
    configure(state, |json| {
        json["actions"] = json!({});
        let labels = json["labels"]["items"].as_array_mut().expect("labels");
        labels.retain(|label| !label["key"].as_str().unwrap_or("").starts_with("action-"));
        for view in ["arbre", "personnes"] {
            let widget = widget_of(json, view).as_object_mut().expect("a widget");
            widget.remove("contextMenu");
            widget.remove("toolbar");
        }
    });
    assert_eq!(reasons(state), [""; 0]);
}

/// Gives the class `Annuaire` a list `services`, of `Service` and its subclass `Agence`, shown by
/// the tree.
fn with_offices(state: &mut AppState) {
    add_services(state);
    remodel(state, |json| {
        let classes = json["packages"][0]["classes"].as_array_mut();
        classes
            .expect("classes")
            .push(json!({ "name": "Agence", "superClass": "Service" }));
    });
    show_in_tree(state, "services");
}

fn show_in_tree(state: &mut AppState, list: &str) {
    configure(state, |json| {
        let children = presentation_of(json, "Annuaire")["tree"]["children"].as_array_mut();
        children.expect("children").push(json!({ "path": list }));
    });
    assert_eq!(reasons(state), [""; 0]);
}

const ADD: &str = "Ajouter : Personne";
const DELETE: &str = "Supprimer";

/// Scenario "Actions de l'annuaire" ("Actions proposées").
#[test]
fn actions_of_the_directory() {
    let (_dir, mut state) = directory();
    flip(&mut state, "personnes");
    flip(&mut state, "arbre");
    flip(&mut state, "proprietes");
    let exports = EXPORTS.map(|export| format!("{export} .."));
    let mut expected = vec![format!("{ADD} BM"), format!("{DELETE} BM")];
    expected.extend(exports);
    assert_eq!(lines(&state, "personnes"), expected);
    assert_eq!(
        lines(&state, "arbre"),
        [format!("{ADD} M"), format!("{DELETE} M")]
    );
    assert_eq!(lines(&state, "proprietes"), [""; 0]);
    assert_eq!(
        hint(&state, "personnes", 0),
        "Action existante : ajouter-personne"
    );
    let name = &settings(&state, "personnes").actions[1].boxes[0].name;
    assert_eq!(name, "Supprimer : Bandeau");
    assert!(!state.view_config("personnes").expect("shown").can_apply);
}

/// Scenarios "Plusieurs classes et plusieurs listes" and "Même classe dans deux listes".
#[test]
fn several_lists() {
    let (_dir, mut state) = directory();
    with_offices(&mut state);
    add(&mut state, "proprietes", Side::Right);
    assert_eq!(
        settings(&state, "vue-1")
            .data
            .as_ref()
            .expect("data")
            .selected
            .path,
        "/annuaire/services"
    );
    assert_eq!(
        changes(&state, "vue-1"),
        [
            "Ajouter : Service ..",
            "Ajouter : Agence ..",
            "Supprimer .."
        ]
    );
    flip(&mut state, "arbre");
    assert_eq!(
        lines(&state, "arbre"),
        [
            "Ajouter : Personne M",
            "Ajouter : Service .",
            "Ajouter : Agence .",
            "Supprimer M"
        ]
    );

    let (_dir, mut state) = directory();
    remodel(&mut state, |json| {
        let classes = json["packages"][0]["classes"].as_array_mut();
        let directory = (classes.expect("classes").iter_mut()).find(|c| c["name"] == "Annuaire");
        let references = directory.expect("Annuaire")["references"].as_array_mut();
        let former = json!({ "name": "anciens", "type": "Personne", "upperBound": -1 });
        references.expect("references").push(former);
    });
    show_in_tree(&mut state, "anciens");
    flip(&mut state, "arbre");
    assert_eq!(
        lines(&state, "arbre"),
        [
            "Ajouter : Personne (Annuaire, personnes) M",
            "Ajouter : Personne (Annuaire, anciens) .",
            "Supprimer M"
        ]
    );
}

/// Scenario "Données en lecture seule".
#[test]
fn read_only_data() {
    let (_dir, mut state) = directory();
    without_actions(&mut state);
    configure(&mut state, |json| {
        json["sources"][0]["readOnly"] = json!(true);
    });
    add(&mut state, "proprietes", Side::Right);
    assert_eq!(
        lines(&state, "vue-1"),
        EXPORTS.map(|export| format!("{export} .."))
    );
    // The tree starts above these data, and has no other list.
    flip(&mut state, "arbre");
    assert_eq!(lines(&state, "arbre"), [""; 0]);
    // The configuration written again is another object: the tree is turned over again.
    with_offices(&mut state);
    flip(&mut state, "arbre");
    let offices = ["Ajouter : Service .", "Ajouter : Agence .", "Supprimer ."];
    assert_eq!(lines(&state, "arbre"), offices);
}

/// Scenarios "Vue ajoutée", "Autre action citée", "Case remise" and "Données changées".
#[test]
fn boxes() {
    let (_dir, mut state) = directory();
    add(&mut state, "proprietes", Side::Right);
    assert_eq!(
        changes(&state, "vue-1"),
        [format!("{ADD} .."), format!("{DELETE} ..")]
    );
    // Another kind forgets them, not the same one chosen again.
    tick(&mut state, "vue-1", ADD, ActionPlace::Menu);
    choose(&mut state, "vue-1", ViewKind::Table);
    let same = ViewConfigIntent::Data("/annuaire/personnes".into());
    send(&mut state, "vue-1", same);
    assert_eq!(lines(&state, "vue-1")[0], format!("{ADD} .M"));
    choose(&mut state, "vue-1", ViewKind::Tree);
    assert_eq!(
        lines(&state, "vue-1"),
        [format!("{ADD} ."), format!("{DELETE} .")]
    );

    let (_dir, mut state) = directory();
    add_services(&mut state);
    configure(&mut state, |json| {
        let actions = json["actions"]["items"].as_array_mut().expect("actions");
        actions.push(json!({ "_type_": "SaveAll", "id": "tout" }));
        let menu = widget_of(json, "personnes")["contextMenu"]
            .as_array_mut()
            .expect("a menu");
        menu.push(
            json!({ "_type_": "Menu", "label": "annuaire-titre", "entries": [
            { "_type_": "Item", "action": "tout" }] }),
        );
    });
    assert_eq!(reasons(&mut state), [""; 0]);
    flip(&mut state, "personnes");
    assert_eq!(lines(&state, "personnes")[5], "Enregistrer .M");

    tick(&mut state, "personnes", DELETE, ActionPlace::Toolbar);
    assert_eq!(title(&state, "personnes"), "personnes *");
    assert_eq!(lines(&state, "personnes")[1], format!("{DELETE} .M"));
    tick(&mut state, "personnes", DELETE, ActionPlace::Toolbar);
    assert_eq!(title(&state, "personnes"), "personnes");
    assert!(!state.view_config("personnes").expect("shown").can_apply);

    tick(&mut state, "personnes", DELETE, ActionPlace::Toolbar);
    let data = |path: &str| ViewConfigIntent::Data(path.into());
    send(&mut state, "personnes", data("/annuaire/services"));
    assert_eq!(
        changes(&state, "personnes"),
        ["Ajouter : Service ..", "Supprimer ..", "Enregistrer .M"]
    );
    send(&mut state, "personnes", data("/annuaire/personnes"));
    assert_eq!(title(&state, "personnes"), "personnes");

    // Scenario "Sous-menu vidé".
    tick(&mut state, "personnes", "Enregistrer", ActionPlace::Menu);
    apply(&mut state, "personnes");
    assert_eq!(
        cited(&state, "personnes", "contextMenu"),
        ["ajouter-personne", "supprimer-personne"]
    );
}

/// Scenarios "Seconde table" and "Case décochée".
#[test]
fn existing_actions_cited() {
    let (_dir, mut state) = directory();
    let before = actions(&state);
    add(&mut state, "proprietes", Side::Right);
    tick_all(&mut state, "vue-1", &[ADD, DELETE]);
    apply(&mut state, "vue-1");
    for list in ["toolbar", "contextMenu"] {
        assert_eq!(
            cited(&state, "personnes-2", list),
            ["ajouter-personne", "supprimer-personne"]
        );
    }
    assert_eq!(actions(&state), before);

    flip(&mut state, "personnes");
    tick(&mut state, "personnes", DELETE, ActionPlace::Toolbar);
    apply(&mut state, "personnes");
    assert_eq!(cited(&state, "personnes", "toolbar"), ["ajouter-personne"]);
    assert_eq!(cited(&state, "personnes", "contextMenu").len(), 2);
    assert_eq!(actions(&state), before);
}

/// Scenarios "Actions de l'annuaire refaites" and "Personne ajoutée et supprimée", then the tree
/// that cites the same actions, saved and opened again.
#[test]
fn actions_created() {
    let (dir, mut state) = directory();
    without_actions(&mut state);
    flip(&mut state, "personnes");
    assert_eq!(
        hint(&state, "personnes", 0),
        "Appliquer créera cette action"
    );
    // Checked then unchecked: nothing to create.
    tick(&mut state, "personnes", ADD, ActionPlace::Menu);
    tick(&mut state, "personnes", ADD, ActionPlace::Menu);
    assert!(!state.view_config("personnes").expect("shown").can_apply);

    tick_all(&mut state, "personnes", &[ADD, DELETE]);
    let before = revision(editor(&mut state));
    apply(&mut state, "personnes");
    assert_eq!(revision(editor(&mut state)), before + 1);
    assert_eq!(
        Json::from(actions(&state)),
        json!([
            { "_type_": "Create", "id": "ajouter-personne", "label": "action-ajouter-personne",
              "owner": "Annuaire", "reference": "personnes", "shortcut": "Ctrl+N" },
            { "_type_": "Delete", "id": "supprimer-personne",
              "label": "action-supprimer-personne", "class": "Personne", "shortcut": "Delete" }
        ])
    );
    assert_eq!(
        texts(&state, "action-ajouter-personne"),
        json!([{ "lang": "fr", "text": "Ajouter : Personne" },
               { "lang": "en", "text": "Add: Person" }])
    );
    assert_eq!(
        texts(&state, "action-supprimer-personne"),
        json!([{ "lang": "fr", "text": "Supprimer" }, { "lang": "en", "text": "Delete" }])
    );

    let run = |state: &mut AppState, action: &str| {
        let (view, action) = ("personnes".to_owned(), action.to_owned());
        state.dispatch(Intent::Action { view, action });
        state.prepare();
    };
    state.prepare();
    run(&mut state, "ajouter-personne");
    assert_eq!(rows(&state, "personnes"), 11);
    run(&mut state, "supprimer-personne");
    state.dispatch(Intent::ConfirmDelete(LinkFate::Keep));
    state.prepare();
    assert_eq!(rows(&state, "personnes"), 10);

    flip(&mut state, "arbre");
    tick(&mut state, "arbre", ADD, ActionPlace::Menu);
    tick(&mut state, "arbre", DELETE, ActionPlace::Menu);
    apply(&mut state, "arbre");
    assert_eq!(actions(&state).len(), 2);
    assert_eq!(cited(&state, "arbre", "contextMenu").len(), 2);
    save_design(&mut state);
    let mut again = open_dir(&dir);
    again.prepare();
    assert!(again.dialog().is_none(), "{:?}", again.open_errors());
    assert_eq!(again.shortcuts("personnes").len(), 2);
    assert_eq!(again.shortcuts("arbre").len(), 2);
}

/// A text left by an action that went away is taken again; one that is cited is not.
#[test]
fn texts_of_the_actions_created() {
    let (_dir, mut state) = directory();
    without_actions(&mut state);
    configure(&mut state, |json| {
        let labels = json["labels"]["items"].as_array_mut().expect("labels");
        labels.push(
            json!({ "_type_": "TextLabel", "key": "action-ajouter-personne",
            "texts": [{ "lang": "fr", "text": "Embaucher" }] }),
        );
        labels.push(
            json!({ "_type_": "TextLabel", "key": "action-supprimer-personne",
            "texts": [{ "lang": "fr", "text": "Annuaire" }] }),
        );
        json["window"]["title"] = json!("action-supprimer-personne");
    });
    flip(&mut state, "personnes");
    tick(&mut state, "personnes", ADD, ActionPlace::Toolbar);
    tick(&mut state, "personnes", DELETE, ActionPlace::Toolbar);
    apply(&mut state, "personnes");
    let labels: Vec<Json> = actions(&state).iter().map(|a| a["label"].clone()).collect();
    assert_eq!(
        labels,
        ["action-ajouter-personne", "action-supprimer-personne-2"]
    );
    assert_eq!(
        texts(&state, "action-ajouter-personne")[0]["text"],
        "Embaucher"
    );
}

/// Scenarios "Sous-classe" and "Suppression dans une autre table".
#[test]
fn actions_of_subclasses() {
    let (_dir, mut state) = directory();
    with_offices(&mut state);
    add(&mut state, "proprietes", Side::Right);
    let labels = ["Ajouter : Service", "Ajouter : Agence", DELETE];
    tick_all(&mut state, "vue-1", &labels);
    apply(&mut state, "vue-1");
    let created = &actions(&state)[2..];
    let keys = |action: &Json| {
        ["id", "class", "shortcut"].map(|key| action[key].as_str().unwrap_or("-").to_owned())
    };
    // Ctrl+N is taken by `ajouter-personne`.
    assert_eq!(
        created.iter().map(keys).collect::<Vec<_>>(),
        [
            ["ajouter-service", "-", "Ctrl+Shift+N"],
            ["ajouter-agence", "Agence", "-"],
            ["supprimer-service", "Service", "Delete"]
        ]
    );
}

/// Scenarios "Raccourcis pris" and "Même raccourci dans une vue".
#[test]
fn shortcuts() {
    let (_dir, mut state) = directory();
    without_actions(&mut state);
    with_offices(&mut state);
    remodel(&mut state, |json| {
        let classes = json["packages"][0]["classes"].as_array_mut();
        classes
            .expect("classes")
            .push(json!({ "name": "Siege", "superClass": "Service" }));
    });
    add(&mut state, "proprietes", Side::Right);
    for name in ["Service", "Agence", "Siege"] {
        let label = format!("Ajouter : {name}");
        tick(&mut state, "vue-1", &label, ActionPlace::Menu);
    }
    apply(&mut state, "vue-1");
    let shortcuts: Vec<Json> = (actions(&state).iter())
        .map(|a| a["shortcut"].clone())
        .collect();
    assert_eq!(
        shortcuts,
        [json!("Ctrl+N"), json!("Ctrl+Shift+N"), Json::Null]
    );

    configure(&mut state, |json| {
        json["actions"]["items"][1]["shortcut"] = json!("Ctrl+N");
        let mut views = json["window"].to_string();
        views = views.replace(r#"{"_type_":"Item","action":"ajouter-agence"},"#, "");
        json["window"] = serde_json::from_str(&views).expect("JSON");
    });
    assert_eq!(reasons(&mut state), [""; 0]);
    flip(&mut state, "arbre");
    tick(&mut state, "arbre", "Ajouter : Service", ActionPlace::Menu);
    tick(&mut state, "arbre", "Ajouter : Agence", ActionPlace::Menu);
    assert_eq!(
        refusal(&state, "arbre"),
        "Deux actions de cette vue auraient le même raccourci, Ctrl+N"
    );
}

/// Scenario "Actions en anglais" (texts of the presentation).
#[test]
fn actions_in_english() {
    let (_dir, mut state) = directory();
    flip(&mut state, "personnes");
    set_language(&mut state, "en");
    let lines = lines(&state, "personnes");
    assert_eq!(
        lines[..3],
        ["Add: Person BM", "Delete BM", "Export to CSV… .."]
    );
    let texts = &state.texts().view_config;
    assert_eq!(
        (texts.toolbar.as_str(), texts.menu.as_str()),
        ("Toolbar", "Menu")
    );
}

/// Scenarios "Export créé" and "Export réutilisé".
#[test]
fn exports() {
    let (_dir, mut state) = directory();
    flip(&mut state, "personnes");
    tick(&mut state, "personnes", EXPORTS[0], ActionPlace::Toolbar);
    apply(&mut state, "personnes");
    assert_eq!(reasons(&mut state), [""; 0]);
    assert_eq!(
        actions(&state)[2..],
        [json!({ "_type_": "ExportCsv", "id": "exporter-csv" })]
    );
    assert_eq!(cited(&state, "personnes", "toolbar")[2], "exporter-csv");

    configure(&mut state, |json| {
        json["actions"]["items"][2]["separator"] = json!("tab");
    });
    add(&mut state, "proprietes", Side::Right);
    assert_eq!(hint(&state, "vue-1", 2), "Action existante : exporter-csv");
    tick(&mut state, "vue-1", EXPORTS[0], ActionPlace::Menu);
    apply(&mut state, "vue-1");
    assert_eq!(
        cited(&state, "personnes-2", "contextMenu"),
        ["exporter-csv"]
    );
    assert_eq!(actions(&state).len(), 3);
}

/// An action that the tree would hide does not keep another one from being cited.
#[test]
fn action_hidden_by_the_tree() {
    let (_dir, mut state) = directory();
    remodel(&mut state, |json| {
        let classes = json["packages"][0]["classes"].as_array_mut();
        let classes = classes.expect("classes");
        let directory = classes.iter_mut().find(|c| c["name"] == "Annuaire");
        directory.expect("Annuaire")["superClass"] = json!("Lieu");
        classes.push(json!({ "name": "Salle" }));
        classes.push(json!({ "name": "Lieu", "abstract": true, "references": [
            { "name": "salles", "type": "Salle", "upperBound": -1 }] }));
    });
    configure(&mut state, |json| {
        let presentations = json["presentations"]["items"].as_array_mut();
        presentations
            .expect("presentations")
            .push(json!({ "class": "Lieu", "tree": {} }));
        let actions = json["actions"]["items"].as_array_mut().expect("actions");
        for (id, owner) in [("cachee", "Lieu"), ("montree", "Annuaire")] {
            actions.push(json!({ "_type_": "Create", "id": id, "owner": owner,
                "reference": "salles", "label": "action-ajouter-personne" }));
        }
    });
    show_in_tree(&mut state, "salles");
    flip(&mut state, "arbre");
    assert_eq!(lines(&state, "arbre")[1], "Ajouter : Salle .");
    assert_eq!(hint(&state, "arbre", 1), "Action existante : montree");
}
