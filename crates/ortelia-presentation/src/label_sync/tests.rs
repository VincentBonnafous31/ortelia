//! Tests of the labels that follow the model, and of their synchronization (specifications
//! `label-sync`, `label-editor` and `configuration-editor`), in the window of design of a copy of
//! the directory.

use serde_json::{Value as Json, json};
use tempfile::TempDir;

use super::*;
use crate::chooser::tests::store;
use crate::form::FormIntent;
use crate::menu::MenuNode;
use crate::sync::{SyncGroup, SyncIntent, SyncSubject, applies};
use crate::test_support::{form, presentation_of};
use crate::tests::config_paths::{
    At, apply, content, design, directory_with, follow, model_edited, no_problem,
};
use crate::tests::content::revision;
use crate::tests::creator::create_text;
use crate::tests::icon_editor::remove_icon;
use crate::tests::label_editor::{
    edit_json, editor_with, row_of, to_translate, type_code, type_label,
};
use crate::tests::links::confirm;
use crate::tests::model_editor::{
    FORM, ask_deletion, attr, choose, create_in, field_problem_lines, form_intent, problems,
    rename, select, type_and_leave, unfold,
};
use crate::{AppState, Intent, LinkFate};

const LABELS: &str = "Libellés";

/// The texts of the labels of elements, by language, with the names of their elements.
fn labels(state: &AppState) -> Vec<(String, Vec<(String, String)>)> {
    let store = store(state);
    let Some(tree) = LabelTree::of(store) else {
        return Vec::new();
    };
    tree.element_labels(store)
        .map(|label| {
            let texts = (store.children(label, tree.texts).iter())
                .map(|&text| {
                    let lang = target(store, text, tree.lang).and_then(|l| store.identifier_of(l));
                    let Value::Str(written) = store.get(text, tree.text) else {
                        panic!("a text")
                    };
                    (lang.expect("a language").to_owned(), written.to_owned())
                })
                .collect();
            (label_name(store, tree, label), texts)
        })
        .collect()
}

/// The texts of the label of the element `name`, by language.
fn texts(state: &AppState, name: &str) -> Option<Vec<(String, String)>> {
    let mut found = labels(state).into_iter().filter(|(n, _)| n == name);
    let texts = found.next().map(|(_, texts)| texts);
    assert!(found.next().is_none(), "{name} twice");
    texts
}

fn pairs(texts: &[(&str, &str)]) -> Vec<(String, String)> {
    (texts.iter())
        .map(|&(lang, text)| (lang.to_owned(), text.to_owned()))
        .collect()
}

/// The window of design, its `app.json` and its model changed before.
fn editor_of(config: impl FnOnce(&mut Json), model: impl FnOnce(&mut Json)) -> (TempDir, AppState) {
    let (dir, mut state) = directory_with(|dir| {
        edit_json(&dir.join("app.json"), config);
        edit_json(&dir.join("annuaire.model.json"), model);
    });
    let mut state = state.design.take().expect("design mode").state;
    state.prepare();
    (dir, state)
}

fn editor() -> (TempDir, AppState) {
    editor_of(|_| {}, |_| {})
}

fn items(app: &mut Json) -> &mut Vec<Json> {
    app["labels"]["items"].as_array_mut().expect("labels")
}

fn classes(model: &mut Json) -> &mut Vec<Json> {
    (model["packages"][0]["classes"].as_array_mut()).expect("classes")
}

/// Creates in the node `parent` an element by the action `action`, and names it `name`.
fn create_named(state: &mut AppState, parent: &str, action: &str, name: &str) {
    create_in(state, parent, action);
    let class = {
        let store = store(state);
        let shown = form(state, FORM).object().expect("an object");
        store.model().class(store.class_of(shown)).name().to_owned()
    };
    let attr = attr(state, &class, "name");
    type_and_leave(state, attr, name);
    apply(state);
}

/// Creates the attribute `surnom` of `Personne`.
fn add_nickname(state: &mut AppState) {
    create_in(state, "Classe : Personne", "nouvel-attribut");
    let name = attr(state, "Feature", "name");
    type_and_leave(state, name, "surnom");
    choose(state, "Type", "Type de base : String");
    apply(state);
}

// --- With the edition of the model ---

/// Scenarios "Attribut ajouté", "Attribut sans nom" and "Texte anglais absent".
#[test]
fn attribute_added() {
    let (_dir, mut state) = editor();
    let before = labels(&state).len();
    create_in(&mut state, "Classe : Personne", "nouvel-attribut");
    assert_eq!(labels(&state).len(), before);
    let revision_before = revision(&state);
    let name = attr(&state, "Feature", "name");
    type_and_leave(&mut state, name, "surnom");
    choose(&mut state, "Type", "Type de base : String");
    apply(&mut state);
    assert_eq!(revision(&state), revision_before + 1);
    let expected = pairs(&[("fr", "surnom"), ("en", "surnom")]);
    assert_eq!(texts(&state, "Personne.surnom"), Some(expected));
    assert_eq!(labels(&state).len(), before + 1);
    assert_eq!(to_translate(&state), ["en"]);

    // The French text given, the English one is still the name.
    select(&mut state, LABELS);
    let row = row_of(&state, "Personne.surnom");
    type_label(&mut state, row, "fr", "Surnom");
    apply(&mut state);
    assert_eq!(to_translate(&state), ["en"]);

    // Scenario "Texte donné".
    select(&mut state, LABELS);
    let row = row_of(&state, "Personne.surnom");
    type_label(&mut state, row, "en", "Nickname");
    apply(&mut state);
    no_problem(&state);
}

/// Scenario "Énuméré ajouté": an enum has no label, its literals have one.
#[test]
fn enum_added() {
    let (_dir, mut state) = editor();
    let before = labels(&state).len();
    create_named(
        &mut state,
        "Package : annuaire",
        "nouvel-enumere",
        "Civilite",
    );
    assert_eq!(labels(&state).len(), before);
    create_named(
        &mut state,
        "Énuméré : Civilite",
        "nouveau-litteral",
        "MADAME",
    );
    assert_eq!(labels(&state).len(), before + 1);
    let expected = pairs(&[("fr", "MADAME"), ("en", "MADAME")]);
    assert_eq!(texts(&state, "Civilite.MADAME"), Some(expected));
}

/// Scenario "Application sans configuration des libellés".
#[test]
fn no_labels_in_the_configuration() {
    // The models alone: the document has no configuration.
    let mut state = crate::tests::model_editor::open_editor();
    create_named(
        &mut state,
        "Package : annuaire",
        "nouvelle-classe",
        "Societe",
    );
    assert!(crate::tree::tests::labels(&state).contains(&"Classe : Societe".to_owned()));
    assert_eq!(labels(&state), []);
    assert!(!applicable(&state));
}

/// Scenarios "Texte jamais modifié" and "Texte écrit par l'utilisateur".
#[test]
fn texts_that_follow_a_renaming() {
    let (_dir, mut state) = editor();
    add_nickname(&mut state);
    let before = revision(&state);
    rename(
        &mut state,
        "Attribut surnom : String",
        "Feature",
        "pseudonyme",
    );
    assert_eq!(revision(&state), before + 1);
    let expected = pairs(&[("fr", "pseudonyme"), ("en", "pseudonyme")]);
    assert_eq!(texts(&state, "Personne.pseudonyme"), Some(expected));

    rename(&mut state, "Attribut prenom : String", "Feature", "prenoms");
    let expected = pairs(&[("fr", "Prénom"), ("en", "First name")]);
    assert_eq!(texts(&state, "Personne.prenoms"), Some(expected));
}

/// Scenarios "Attribut supprimé" and "Suppression annulée"; what the dialog says is tested with
/// the configuration.
#[test]
fn attribute_deleted() {
    let (_dir, mut state) = editor();
    unfold(&mut state, "Classe : Personne");
    let before = (labels(&state), revision(&state));
    ask_deletion(&mut state, "Attribut notes : TexteLong");
    state.dispatch(Intent::CloseDialog);
    assert_eq!((labels(&state), revision(&state)), before);
    ask_deletion(&mut state, "Attribut notes : TexteLong");
    confirm(&mut state, LinkFate::Keep);
    assert_eq!(texts(&state, "Personne.notes"), None);
    assert_eq!(labels(&state).len(), before.0.len() - 1);
    assert_eq!(revision(&state), before.1 + 1);
}

/// Scenario "Classe et son contenu".
#[test]
fn class_deleted() {
    let (_dir, mut state) = editor();
    ask_deletion(&mut state, "Classe : Personne");
    confirm(&mut state, LinkFate::Keep);
    let left = labels(&state);
    assert!(!left.is_empty());
    let of_the_class = |name: &str| name == "Personne" || name.starts_with("Personne.");
    assert!(!left.iter().any(|(name, _)| of_the_class(name)), "{left:?}");
    let unresolved = |p: &Problem| matches!(p.kind, ProblemKind::Unresolved { .. });
    assert!(problems(&state).iter().any(unresolved));
}

// --- Templates ---

/// Gives to the presentation of each class of `classes` the template `french`, `english`.
fn with_template(app: &mut Json, classes: &[&str], french: &str, english: &str) {
    for class in classes {
        presentation_of(app, class)["label"] = json!({ "text": "gabarit" });
    }
    items(app).push(json!({ "_type_": "TextLabel", "key": "gabarit", "texts": [
        { "lang": "fr", "text": french }, { "lang": "en", "text": english } ] }));
}

/// The texts of the text `gabarit`.
fn template(state: &AppState) -> Vec<String> {
    let store = store(state);
    let tree = LabelTree::of(store).expect("labels");
    let label = (tree.items(store).iter())
        .find(|&&item| store.identifier_of(item) == Some("gabarit"))
        .expect("the template");
    (store.children(*label, tree.texts).iter())
        .map(|&text| match store.get(text, tree.text) {
            Value::Str(text) => text.to_owned(),
            other => panic!("{other:?}"),
        })
        .collect()
}

/// Scenarios "Gabarit de l'annuaire" and "Accolades doublées".
#[test]
fn template_that_follows_a_renaming() {
    let (_dir, mut state) = editor_of(
        |app| {
            with_template(
                app,
                &["Personne"],
                "{{prenom}} {prenom} {nom}",
                "{nom}, {prenom}",
            )
        },
        |_| {},
    );
    no_problem(&state);
    unfold(&mut state, "Classe : Personne");
    let before = revision(&state);
    rename(&mut state, "Attribut prenom : String", "Feature", "prenoms");
    assert_eq!(
        template(&state),
        ["{{prenom}} {prenoms} {nom}", "{nom}, {prenoms}"]
    );
    assert_eq!(revision(&state), before + 1);
    // No error: the preview is not frozen.
    no_problem(&state);
}

/// Scenario "Gabarit partagé par deux classes".
#[test]
fn template_shared_by_two_classes() {
    let (_dir, mut state) = editor_of(
        |app| {
            let presentations = app["presentations"]["items"]
                .as_array_mut()
                .expect("presentations");
            presentations.push(json!({ "class": "Societe" }));
            with_template(app, &["Personne", "Societe"], "{nom}", "{nom}");
        },
        |model| {
            classes(model).push(json!({ "name": "Societe",
                "attributes": [ { "name": "nom", "type": "String" } ] }));
        },
    );
    unfold(&mut state, "Classe : Personne");
    rename(&mut state, "Attribut nom : String", "Feature", "patronyme");
    assert_eq!(template(&state), ["{nom}", "{nom}"]);
    let errors = |p: &Problem| p.severity == Severity::Error;
    assert!(problems(&state).iter().any(errors));
}

/// A property that the class inherits is followed too, in the template of the subclass.
#[test]
fn template_of_a_subclass() {
    let (_dir, mut state) = editor_of(
        |app| {
            let presentations = app["presentations"]["items"]
                .as_array_mut()
                .expect("presentations");
            presentations.push(json!({ "class": "Employe" }));
            with_template(app, &["Employe"], "{prenom}", "{prenom}");
        },
        |model| classes(model).push(json!({ "name": "Employe", "superClass": "Personne" })),
    );
    unfold(&mut state, "Classe : Personne");
    rename(&mut state, "Attribut prenom : String", "Feature", "prenoms");
    assert_eq!(template(&state), ["{prenoms}", "{prenoms}"]);
}

// --- Problems ---

/// Scenario "Langue ajoutée": an information per label, and the preview follows.
#[test]
fn language_added() {
    let (_dir, mut state) = directory_with(|_| {});
    let editor = design(&mut state);
    editor.prepare();
    select(editor, LABELS);
    crate::tests::config_paths::add(editor, "languages", 0, "Language");
    type_code(editor, 2, "es");
    apply(editor);
    assert_eq!(to_translate(editor), ["es"; 21]);
    follow(&mut state);
    assert_eq!(state.preview_stale(), None);
    let languages = state
        .app
        .as_ref()
        .expect("app")
        .context
        .app()
        .languages
        .len();
    assert_eq!(languages, 3);
}

/// Scenarios "Texte absent" and "Texte créé".
#[test]
fn message_of_a_constraint() {
    let (_dir, mut state) = directory_with(|dir| {
        model_edited(
            dir,
            "\"name\": \"Personne\",",
            r#""name": "Personne", "constraints": [ { "name": "essai", "message": "age-positif",
                "condition": { "_type_": "IsSet", "path": "nom" } } ],"#,
        );
    });
    let editor = design(&mut state);
    editor.prepare();
    let found: Vec<Severity> = problems(editor).iter().map(|p| p.severity).collect();
    assert_eq!(found, [Severity::Warning]);
    unfold(editor, "Classe : Personne");
    select(editor, "Contrainte : essai");
    let lines = field_problem_lines(editor, "Message");
    assert!(lines[0].contains("age-positif"), "{lines:?}");

    create_text(editor, At::Shown, "Message", "age-positif");
    apply(editor);
    let warned = problems(editor)
        .iter()
        .any(|p| p.severity == Severity::Warning);
    assert!(!warned, "{:?}", problems(editor));
}

// --- The dialog ---

fn applicable(state: &AppState) -> bool {
    applies(SyncSubject::Labels, state.app.as_ref().expect("app"))
}

/// `true` if the button of the toolbar of the labels, selected, is active.
fn button_active(state: &AppState) -> bool {
    let cell = content(state, "items");
    let nodes = form(state, FORM).table_toolbar(&cell);
    let [
        MenuNode::Item {
            label,
            enabled,
            intent,
            ..
        },
    ] = &nodes[..]
    else {
        panic!("{nodes:?}")
    };
    assert_eq!(
        (*label, intent),
        ("Synchroniser…", &Intent::OpenSync(SyncSubject::Labels))
    );
    assert_eq!(*enabled, applicable(state));
    *enabled
}

/// The groups of the dialog open: their texts, whether they are checked, their lines.
fn groups(state: &AppState) -> Vec<(String, bool, Vec<String>)> {
    let sync = state.sync().expect("the dialog");
    (sync.groups().into_iter())
        .map(|g| {
            let lines = g.lines.into_iter().map(str::to_owned).collect();
            (g.text, g.checked, lines)
        })
        .collect()
}

fn send(state: &mut AppState, intent: SyncIntent) {
    state.dispatch(Intent::Sync(intent));
    state.prepare();
}

/// Scenarios "Annuaire", "Boîte ouverte", "Boîte en français", "Libellés manquants créés" and
/// "Rien à faire".
#[test]
fn directory_synchronized() {
    let (_dir, mut state) = editor();
    let before = revision(&state);
    state.dispatch(Intent::OpenSync(SyncSubject::Labels));
    let missing = ["Racine.annuaire", "Annuaire.personnes"].map(str::to_owned);
    let expected = (
        "Créer 2 libellés manquants".to_owned(),
        true,
        missing.to_vec(),
    );
    assert_eq!(groups(&state), [expected]);
    let sync = state.sync().expect("the dialog");
    assert_eq!(
        (sync.title(), sync.up_to_date()),
        ("Synchroniser les libellés", None)
    );
    assert_eq!(
        (sync.apply_text(), sync.cancel_text()),
        ("Synchroniser", "Annuler")
    );
    assert_eq!(revision(&state), before);

    send(&mut state, SyncIntent::Apply);
    assert!(state.sync().is_none());
    assert_eq!(revision(&state), before + 1);
    let expected = pairs(&[("fr", "personnes"), ("en", "personnes")]);
    assert_eq!(texts(&state, "Annuaire.personnes"), Some(expected));
    let tree = LabelTree::of(store(&state)).expect("labels");
    assert_eq!(tree.items(store(&state)).len(), 23);

    state.dispatch(Intent::OpenSync(SyncSubject::Labels));
    let sync = state.sync().expect("the dialog");
    assert_eq!(sync.up_to_date(), Some("Les libellés sont à jour."));
    assert_eq!(sync.cancel_text(), "Fermer");
    assert!(sync.groups().is_empty() && !sync.can_apply());
    send(&mut state, SyncIntent::Apply);
    assert!(state.sync().is_some());
    send(&mut state, SyncIntent::Cancel);
    assert!(state.sync().is_none());
    assert_eq!(revision(&state), before + 1);
}

/// Scenario "Un seul libellé" (`ui-texts`).
#[test]
fn one_label_in_english() {
    let (_dir, mut state) = editor_with(|app| {
        items(app).push(
            json!({ "_type_": "ElementLabel", "element": "Racine.annuaire",
            "texts": [] }),
        );
    });
    state.dispatch(Intent::SetLanguage("en".into()));
    state.prepare();
    state.dispatch(Intent::OpenSync(SyncSubject::Labels));
    assert_eq!(groups(&state)[0].0, "Create 1 missing label");
}

/// Scenarios "Libellé sans élément", "Textes inutilisés gardés", and a label twice; the boxes.
#[test]
fn stray_labels_and_unused_texts() {
    let (_dir, mut state) = editor_with(|app| {
        let texts = json!([ { "lang": "fr", "text": "T" }, { "lang": "en", "text": "T" } ]);
        for element in ["Personne.age", "Personne.nom"] {
            items(app).push(json!({ "_type_": "ElementLabel", "element": element,
                "texts": texts }));
        }
        items(app).push(json!({ "_type_": "TextLabel", "key": "essai", "texts": texts }));
    });
    state.dispatch(Intent::OpenSync(SyncSubject::Labels));
    let found = groups(&state);
    let lines = |lines: &[&str]| lines.iter().map(|l| (*l).to_owned()).collect::<Vec<_>>();
    let stray = lines(&["Personne.age", "Personne.nom"]);
    assert_eq!(
        found[1],
        ("Supprimer 2 libellés sans élément".into(), true, stray)
    );
    let unused = lines(&["essai"]);
    assert_eq!(
        found[2],
        ("Supprimer 1 texte inutilisé".into(), false, unused)
    );

    // No box checked: nothing to apply.
    send(&mut state, SyncIntent::Toggle(SyncGroup::Missing));
    assert!(state.sync().expect("the dialog").can_apply());
    send(&mut state, SyncIntent::Toggle(SyncGroup::Stray));
    assert!(!state.sync().expect("the dialog").can_apply());
    send(&mut state, SyncIntent::Toggle(SyncGroup::Stray));
    send(&mut state, SyncIntent::Apply);
    // The first label of `Personne.nom` stays, with its texts; `essai` too.
    let name = pairs(&[("fr", "Nom"), ("en", "Last name")]);
    assert_eq!(texts(&state, "Personne.nom"), Some(name));
    assert_eq!(texts(&state, "Annuaire.personnes"), None);
    state.dispatch(Intent::OpenSync(SyncSubject::Labels));
    let left: Vec<String> = groups(&state).into_iter().map(|(text, ..)| text).collect();
    assert_eq!(
        left,
        ["Créer 2 libellés manquants", "Supprimer 1 texte inutilisé"]
    );
    send(&mut state, SyncIntent::Toggle(SyncGroup::Doubtful));
    send(&mut state, SyncIntent::Apply);
    state.dispatch(Intent::OpenSync(SyncSubject::Labels));
    let up_to_date = state.sync().expect("the dialog").up_to_date();
    assert!(up_to_date.is_some());
}

/// Scenario "Libellé qui attendait son élément": it is linked to the element named, and no other
/// is created.
#[test]
fn label_that_waited_for_its_element() {
    let (_dir, mut state) = editor_with(|app| {
        items(app).push(
            json!({ "_type_": "ElementLabel", "element": "Personne.surnom", "texts": [
            { "lang": "fr", "text": "Surnom" }, { "lang": "en", "text": "Nickname" } ] }),
        );
    });
    add_nickname(&mut state);
    let expected = pairs(&[("fr", "Surnom"), ("en", "Nickname")]);
    assert_eq!(texts(&state, "Personne.surnom"), Some(expected));
    no_problem(&state);
}

/// Scenario "Nom ambigu": the label is neither deleted nor hidden behind "up to date".
#[test]
fn ambiguous_label_kept() {
    let (_dir, mut state) = editor_of(
        |app| {
            items(app).push(json!({ "_type_": "ElementLabel", "element": "Site.ville",
                "texts": [ { "lang": "fr", "text": "Ville" } ] }));
        },
        |model| {
            let packages = model["packages"].as_array_mut().expect("packages");
            for package in ["nord", "sud"] {
                packages.push(json!({ "name": package, "classes": [ { "name": "Site",
                    "attributes": [ { "name": "ville", "type": "String" } ] } ] }));
            }
        },
    );
    state.dispatch(Intent::OpenSync(SyncSubject::Labels));
    let found = groups(&state);
    assert_eq!(found.len(), 1, "{found:?}");
    send(&mut state, SyncIntent::Apply);
    let expected = pairs(&[("fr", "Ville")]);
    assert_eq!(texts(&state, "Site.ville"), Some(expected));
}

/// Scenario "Configuration en erreur": the unused texts are found all the same.
#[test]
fn unused_text_with_a_configuration_in_error() {
    let (_dir, mut state) = editor_with(|app| {
        items(app).push(json!({ "_type_": "TextLabel", "key": "essai", "texts": [] }));
    });
    remove_icon(&mut state, "personne");
    state.dispatch(Intent::OpenSync(SyncSubject::Labels));
    let found = groups(&state);
    assert_eq!(found.last().expect("a group").2, ["essai"]);
}

/// Scenario "Attribut hérité": an inherited property has the label of its declaration; a label
/// for the subclass is kept, and one for a class that has not the property is not.
#[test]
fn inherited_attribute() {
    let (_dir, mut state) = editor_of(
        |app| {
            for class in ["Employe", "Annuaire"] {
                items(app).push(json!({ "_type_": "ElementLabel", "element": "Personne.nom",
                    "class": class, "texts": [] }));
            }
        },
        |model| classes(model).push(json!({ "name": "Employe", "superClass": "Personne" })),
    );
    state.dispatch(Intent::OpenSync(SyncSubject::Labels));
    let found = groups(&state);
    assert_eq!(
        found[0].2,
        ["Racine.annuaire", "Annuaire.personnes", "Employe"]
    );
    assert_eq!(found[1].2, ["Personne.nom (Annuaire)"]);
    assert_eq!(found.len(), 2);
}

/// Scenario "Libellés de l'annuaire refaits", saved then opened again.
#[test]
fn labels_of_the_directory_made_again() {
    let (dir, mut state) = editor_with(|app| {
        items(app).retain(|label| label["_type_"] == "TextLabel");
    });
    assert_eq!(labels(&state), []);
    state.dispatch(Intent::OpenSync(SyncSubject::Labels));
    assert_eq!(groups(&state)[0].0, "Créer 19 libellés manquants");
    send(&mut state, SyncIntent::Apply);
    assert_eq!(to_translate(&state), ["en"; 19]);
    state.dispatch(Intent::Save);
    assert!(state.dialog().is_none(), "{:?}", state.dialog());
    let mut again = AppState::open(&dir.path().join("annuaire/app.json"));
    assert!(again.open_errors().is_empty(), "{:?}", again.open_errors());
    again.prepare();
    assert_eq!(again.status_bar(), None);
}

/// Scenario "Modèle en erreur".
#[test]
fn not_with_a_model_in_error() {
    let (_dir, mut state) = editor();
    select(&mut state, LABELS);
    assert!(button_active(&state));
    create_named(&mut state, "Classe : Personne", "nouvel-attribut", "nom");
    select(&mut state, LABELS);
    assert!(!button_active(&state));
    state.dispatch(Intent::OpenSync(SyncSubject::Labels));
    assert!(state.sync().is_none());
}

/// Scenario "Libellés en cours de saisie".
#[test]
fn not_during_a_typing() {
    let (_dir, mut state) = editor_with(|_| {});
    let row = row_of(&state, "Personne.nom");
    type_label(&mut state, row, "fr", "Patronyme");
    assert!(!button_active(&state));
    form_intent(&mut state, FormIntent::Apply);
    assert!(button_active(&state));
}

/// Scenario "Hors de la fenêtre de design": greyed out in an ordinary application.
#[test]
fn greyed_out_in_an_application() {
    let (_dir, mut state) = directory_with(|dir| {
        edit_json(&dir.join("app.json"), |app| {
            let actions = app["actions"]["items"].as_array_mut().expect("actions");
            actions.push(json!({ "_type_": "SyncLabels", "id": "synchroniser" }));
            app["window"]["menu"] = json!([ { "_type_": "Menu", "label": "annuaire-titre",
                "entries": [ { "_type_": "Languages" },
                             { "_type_": "Item", "action": "synchroniser" } ] } ]);
        });
    });
    let bar = state.menu_bar().expect("menu bar");
    let [MenuNode::Menu { entries, .. }] = &bar[..] else {
        panic!("{bar:?}")
    };
    let Some(MenuNode::Item { label, enabled, .. }) = entries.last() else {
        panic!("{entries:?}")
    };
    assert_eq!((*label, *enabled), ("Synchroniser les libellés…", false));
    state.dispatch(Intent::OpenSync(SyncSubject::Labels));
    assert!(state.sync().is_none());
}

/// Nothing else opens nor changes while the dialog is open.
#[test]
fn alone_while_it_is_open() {
    let (_dir, mut state) = editor();
    state.dispatch(Intent::OpenSync(SyncSubject::Labels));
    assert!(state.window_shortcuts(false).is_empty());
    let before = revision(&state);
    let shown = form(&state, FORM).object();
    state.dispatch(Intent::tree("arbre", crate::tree::TreeIntent::SelectNext));
    assert_eq!(form(&state, FORM).object(), shown);
    assert_eq!(revision(&state), before);
    assert!(state.sync().is_some());
}
