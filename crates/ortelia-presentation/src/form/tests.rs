//! Tests of the form view (specification `form-view`, and the missing labels of `labels`): the
//! form built at the opening, then the values of the object shown.

use ortelia_model::store::Position;
use tempfile::TempDir;

use super::*;
use crate::test_support::{
    annuaire, capture_log, click, directory_copy, directory_edited, directory_edited_with,
    directory_with, example, folder, form, lock_log_tests, open_dir, open_example, person,
};
use crate::{Align, AppState, Event, Intent, ObjectId, ViewRef};

/// The model of an open application.
fn model(state: &AppState) -> &Model {
    state
        .app
        .as_ref()
        .expect("an application")
        .context
        .document()
        .model()
}

/// A cell, as `(what, row, col, span)`: the text of a label, a title or a text, the attribute
/// and the kind of a widget, `---` for a separator.
type Described = (String, usize, usize, usize);

/// The cells of `grid` placed as if all were shown.
fn all_shown(grid: &FormGrid) -> Grid {
    FormLayout::of(grid, &mut |_| true).grid
}

fn describe(grid: &FormGrid, model: &Model) -> Vec<Described> {
    grid.cells
        .iter()
        .zip(all_shown(grid).cells())
        .map(|(cell, place)| {
            let what = match cell {
                FormCell::Label(text) => text.clone(),
                FormCell::Widget(field) => {
                    format!("{}:{:?}", model.attribute(field.attr).name(), field.kind)
                }
                FormCell::Link(cell) => format!("{}:Link", model.reference(cell.reference).name()),
                FormCell::Content(cell) => {
                    format!("{}:Content", model.reference(cell.reference()).name())
                }
                FormCell::Group { title, .. } => {
                    format!("Group({})", title.as_deref().unwrap_or(""))
                }
                FormCell::Separator => "---".to_owned(),
                FormCell::Text(text) => format!("Text({text})"),
            };
            (what, place.row, place.col, place.span)
        })
        .collect()
}

/// `(what, row, col, span)` with a `&str`.
fn cell(what: &str, row: usize, col: usize, span: usize) -> Described {
    (what.to_owned(), row, col, span)
}

/// The grid of the first group of a grid.
fn first_group(grid: &FormGrid) -> &FormGrid {
    grid.cells
        .iter()
        .find_map(|cell| match cell {
            FormCell::Group { grid, .. } => Some(&**grid),
            _ => None,
        })
        .expect("a group")
}

/// The widget of the first field of the attribute `name`, in the grid or its groups.
fn field<'a>(grid: &'a FormGrid, model: &Model, name: &str) -> Option<&'a FieldCell> {
    grid.cells.iter().find_map(|cell| match cell {
        FormCell::Widget(field) if model.attribute(field.attr).name() == name => Some(field),
        FormCell::Group { grid, .. } => self::field(grid, model, name),
        _ => None,
    })
}

/// The value of the field of the attribute `name` of the form view `proprietes`.
pub(crate) fn value(state: &AppState, name: &str) -> FieldValue {
    let form = form(state, "proprietes");
    let field = field(form.form().expect("a form"), model(state), name)
        .unwrap_or_else(|| panic!("no {name}"));
    form.value(field)
}

fn text(text: &str) -> FieldValue {
    FieldValue::Text(text.to_owned())
}

fn choice(selected: Option<usize>, text: &str) -> FieldValue {
    FieldValue::Choice {
        selected,
        text: text.to_owned(),
    }
}

/// The presentation of `Personne` in an `app.json`.
fn person_presentation(app: &mut serde_json::Value) -> &mut serde_json::Value {
    app["presentations"]
        .as_array_mut()
        .expect("presentations")
        .iter_mut()
        .find(|p| p["class"] == "Personne")
        .expect("presentation of Personne")
}

/// The elements of the form of `Personne` in an `app.json`.
fn elements(app: &mut serde_json::Value) -> &mut serde_json::Value {
    &mut person_presentation(app)["form"]["elements"]
}

/// Adds the label `key` of text `text` to the French labels of an `app.json`.
fn add_french_label(app: &mut serde_json::Value, key: &str, text: &str) {
    app["labels"][0]["entries"]
        .as_array_mut()
        .expect("entries")
        .push(serde_json::json!({ "key": key, "text": text }));
}

// --- The form, built at the opening ---

/// Scenario "Vue de droite de l'annuaire" (`form-view`).
#[test]
fn form_view_of_the_directory() {
    let state = open_example();
    let Some(ViewRef::Form(form)) = state.view("proprietes") else {
        panic!("a form view")
    };
    assert_eq!(form.id(), "proprietes");
    let personne = model(&state).class_id("Personne").expect("Personne");
    assert!(matches!(form.view.forms, Forms::Declared(class, _) if class == personne));
    assert_eq!(form.object(), None);
}

/// Scenarios "Formulaire de l'annuaire", "Notes sous leur libellé", "Groupe de l'annuaire",
/// "Séparateur", "Libellé avec unité" and "Titre du groupe de l'annuaire".
#[test]
fn form_of_the_directory() {
    let state = open_example();
    let form = form(&state, "proprietes").form().expect("a form");
    let model = model(&state);
    assert_eq!(
        describe(form, model),
        [
            cell("Group(Identité)", 0, 0, 2),
            cell("Enfants", 1, 0, 1),
            cell("nombre_enfants:NumberField", 1, 1, 1),
            cell("Taille (m)", 2, 0, 1),
            cell("taille:NumberField", 2, 1, 1),
            cell("Contact", 3, 0, 1),
            cell("contact_autorise:CheckBox", 3, 1, 1),
            cell("Situation", 4, 0, 1),
            cell("situation:ComboBox", 4, 1, 1),
            cell("Inscription", 5, 0, 1),
            cell("inscription:DateTimeField", 5, 1, 1),
            cell("---", 6, 0, 2),
            cell("Notes", 7, 0, 2),
            cell("notes:TextArea { rows: 5 }", 8, 0, 2),
        ]
    );
    assert_eq!(all_shown(form).rows(), 9);
    assert_eq!(form.grow, [0.0, 1.0]);
    let group = first_group(form);
    assert_eq!(
        describe(group, model),
        [
            cell("Nom", 0, 0, 1),
            cell("nom:TextField", 0, 1, 1),
            cell("Prénom", 1, 0, 1),
            cell("prenom:TextField", 1, 1, 1),
            cell("Né le", 2, 0, 1),
            cell("date_naissance:DateField", 2, 1, 1),
        ]
    );
    assert_eq!(all_shown(group).columns(), 2);
    // Each widget knows the cell of its label.
    let notes = field(form, model, "notes").expect("notes");
    assert!(matches!(&form.cells[notes.label_cell()], FormCell::Label(l) if l == "Notes"));
    let situation = field(form, model, "situation").expect("situation");
    assert_eq!(situation.choices()[1], "Marié(e)");
    // The alignment of the type of the attribute, as in a table.
    for (name, align) in [
        ("nom", Align::Left),
        ("taille", Align::Right),
        ("date_naissance", Align::Center),
    ] {
        assert_eq!(
            field(form, model, name).expect(name).align(),
            align,
            "{name}"
        );
    }
}

/// The model and the `app.json` of an application where `Employe` inherits from `Personne`,
/// whose window shows the form of `Employe`; `presentations` is given as JSON.
fn inherited(presentations: &str) -> TempDir {
    let model = r#"{ "formatVersion": "0.6", "packages": [ { "name": "p", "classes": [
        { "name": "Racine", "references": [
            { "name": "employes", "type": "Employe", "upperBound": -1 } ] },
        { "name": "Personne", "attributes": [
            { "name": "nom", "type": "String" }, { "name": "prenom", "type": "String" } ] },
        { "name": "Employe", "superClass": "Personne",
          "attributes": [ { "name": "matricule", "type": "Int" } ] } ] } ] }"#;
    let app = format!(
        r#"{{ "formatVersion": "0.21", "id": "e", "name": "E", "languages": ["fr"],
             "model": {{ "files": ["m.model.json"], "root": "Racine" }},
             "presentations": {presentations},
             "window": {{ "content": {{ "_type_": "View", "id": "proprietes",
                 "widget": {{ "_type_": "Form", "class": "Employe" }} }} }} }}"#
    );
    folder(&[("app.json", &app), ("m.model.json", model)])
}

/// Scenarios "Formulaire hérité" and "Formulaire hérité malgré une présentation sans
/// formulaire": a presentation of the subclass without form does not hide the form of the super
/// class.
#[test]
fn inherited_form() {
    let dir = inherited(
        r#"[ { "class": "Personne", "form": { "elements": [
               { "_type_": "Field", "path": "prenom" } ] } } ]"#,
    );
    let state = open_dir(&dir);
    let fields: Vec<String> = describe(
        form(&state, "proprietes").form().expect("a form"),
        model(&state),
    )
    .into_iter()
    .map(|(what, ..)| what)
    .collect();
    assert_eq!(fields, ["#Employe.prenom#", "prenom:TextField"]);

    let dir = inherited(
        r#"[ { "class": "Personne", "form": { "elements": [
               { "_type_": "Field", "path": "prenom" } ] } },
             { "class": "Employe", "table": { "columns": [ { "path": "matricule" } ] } } ]"#,
    );
    let state = open_dir(&dir);
    let fields: Vec<String> = describe(
        form(&state, "proprietes").form().expect("a form"),
        model(&state),
    )
    .into_iter()
    .filter_map(|(what, ..)| what.contains(':').then_some(what))
    .collect();
    assert_eq!(fields, ["prenom:TextField"]);

    // Declared by no class: deduced from the model, inherited attributes first.
    let dir = inherited(r#"[ { "class": "Employe" } ]"#);
    let state = open_dir(&dir);
    let fields: Vec<String> = describe(
        form(&state, "proprietes").form().expect("a form"),
        model(&state),
    )
    .into_iter()
    .filter_map(|(what, ..)| what.contains(':').then_some(what))
    .collect();
    assert_eq!(
        fields,
        ["nom:TextField", "prenom:TextField", "matricule:NumberField"]
    );
}

/// Scenarios "Annuaire sans formulaire" and "Widgets de l'annuaire déduit".
#[test]
fn form_deduced_from_the_model() {
    let dir = directory_edited(|app| {
        person_presentation(app)
            .as_object_mut()
            .expect("presentation")
            .remove("form");
    });
    let state = open_dir(&dir);
    let form = form(&state, "proprietes").form().expect("a form");
    let described = describe(form, model(&state));
    let widgets: Vec<&str> = described
        .iter()
        .filter(|(what, ..)| what.contains(':'))
        .map(|(what, ..)| what.as_str())
        .collect();
    assert_eq!(
        widgets,
        [
            "nom:TextField",
            "prenom:TextField",
            "date_naissance:DateField",
            "nombre_enfants:NumberField",
            "taille:NumberField",
            "contact_autorise:CheckBox",
            "situation:ComboBox",
            "inscription:DateTimeField",
            "notes:TextField",
        ]
    );
    // Each field on its row: its label in column 0, its widget in column 1.
    for (index, (_, row, col, span)) in described.iter().enumerate() {
        assert_eq!(
            (*row, *col, *span),
            (index / 2, index % 2, 1),
            "{described:?}"
        );
    }
    // Scenario "Libellé et widget côte à côte".
    assert_eq!(described[0], cell("Nom", 0, 0, 1));
    assert_eq!(form.grow, [0.0, 1.0]);
}

/// Scenario "Deux groupes côte à côte".
#[test]
fn two_groups_side_by_side() {
    let dir = directory_edited(|app| {
        person_presentation(app)["form"] = serde_json::json!({
            "columns": [ {}, { "grow": 1 }, {}, { "grow": 1 } ],
            "elements": [
                { "_type_": "Group", "cell": { "span": 2 }, "elements": [
                    { "_type_": "Field", "path": "nom" } ] },
                { "_type_": "Group", "cell": { "span": 2 }, "elements": [
                    { "_type_": "Field", "path": "prenom" } ] }
            ]
        });
    });
    let state = open_dir(&dir);
    assert_eq!(
        describe(
            form(&state, "proprietes").form().expect("a form"),
            model(&state)
        ),
        [cell("Group()", 0, 0, 2), cell("Group()", 0, 2, 2)]
    );
}

/// Scenarios "Clé déclarée par le champ" and "Texte sans libellé"; a group without key has no
/// title.
#[test]
fn keys_declared_by_the_form() {
    let _lock = lock_log_tests();
    let dir = directory_edited(|app| {
        add_french_label(app, "Personne.nom_usage", "Nom d'usage");
        person_presentation(app)["form"]["elements"] = serde_json::json!([
            { "_type_": "Field", "path": "nom", "label": "Personne.nom_usage" },
            { "_type_": "Field", "path": "taille", "label": "Personne.nom_usage" },
            { "_type_": "Text", "label": "Personne.aide" },
            { "_type_": "Group" },
            { "_type_": "Group", "label": "Personne.identite" }
        ]);
    });
    let state = open_dir(&dir);
    let described = describe(
        form(&state, "proprietes").form().expect("a form"),
        model(&state),
    );
    let whats: Vec<&str> = described.iter().map(|(what, ..)| what.as_str()).collect();
    assert_eq!(
        whats,
        [
            "Nom d'usage",
            "nom:TextField",
            // The unit follows a declared key too.
            "Nom d'usage (m)",
            "taille:NumberField",
            "Text(#Personne.aide#)",
            "Group()",
            "Group(Identité)"
        ]
    );
    let FormCell::Group { title, .. } =
        &form(&state, "proprietes").form().expect("a form").cells[5]
    else {
        panic!("a group")
    };
    assert_eq!(title, &None);
    assert_eq!(state.warnings, ["libellé manquant : `Personne.aide` (fr)"]);
}

/// Scenario "Annuaire au lancement": the labels and titles, and widgets without value.
#[test]
fn empty_form() {
    let state = open_example();
    let form = form(&state, "proprietes");
    let model = model(&state);
    let whats: Vec<String> = describe(first_group(form.form().expect("a form")), model)
        .into_iter()
        .chain(describe(form.form().expect("a form"), model))
        .map(|(what, ..)| what)
        .collect();
    for expected in [
        "Nom",
        "Prénom",
        "Taille (m)",
        "Group(Identité)",
        "---",
        "Notes",
    ] {
        assert!(whats.iter().any(|w| w == expected), "{expected}: {whats:?}");
    }
    for name in ["nom", "date_naissance", "taille", "inscription", "notes"] {
        assert_eq!(value(&state, name), text(""), "{name}");
    }
    assert_eq!(value(&state, "contact_autorise"), FieldValue::Check(None));
    assert_eq!(value(&state, "situation"), choice(None, ""));
}

/// Scenarios "Titre de groupe manquant" and "Libellé manquant dans la table et le formulaire"
/// (`labels`): each missing key once, logged at the `WARN` level.
#[test]
fn missing_labels_of_a_form() {
    let _lock = lock_log_tests();
    let without = |key: &'static str| {
        directory_edited(move |app| {
            let entries = app["labels"][0]["entries"].as_array_mut().expect("entries");
            entries.retain(|entry| entry["key"] != key);
        })
    };
    let dir = without("Personne.identite");
    let (state, log) = capture_log(|| open_dir(&dir));
    assert_eq!(
        state.warnings,
        ["libellé manquant : `Personne.identite` (fr)"]
    );
    assert_eq!(log.matches("missing label").count(), 1, "{log}");
    assert!(
        log.contains(" WARN ") && log.contains("Personne.identite"),
        "{log}"
    );
    let FormCell::Group { title, .. } =
        &form(&state, "proprietes").form().expect("a form").cells[0]
    else {
        panic!("a group")
    };
    assert_eq!(title.as_deref(), Some("#Personne.identite#"));

    // Shown by the table and by the form: one warning.
    let dir = without("Personne.nom");
    let state = open_dir(&dir);
    assert_eq!(state.warnings, ["libellé manquant : `Personne.nom` (fr)"]);
    assert_eq!(
        state.status_bar(),
        Some("⚠ 1 avertissement de configuration")
    );
}

// --- The object shown ---

/// The directory opened, its form showing the person `name`.
fn showing(name: &str) -> AppState {
    let mut state = open_example();
    show(&mut state, name);
    state
}

/// Shows the person `name` in the form view `proprietes` of `state`, by a click on her row in
/// the table `personnes`, whose channel the form receives; gives the person.
fn show(state: &mut AppState, name: &str) -> ObjectId {
    let person = person(state, name);
    click(state, "personnes", name);
    person
}

/// Scenarios "Personne Dupont", "Contact autorisé" and "Situation en liste".
#[test]
fn values_of_dupont() {
    let state = showing("Dupont");
    assert_eq!(value(&state, "nom"), text("Dupont"));
    assert_eq!(value(&state, "prenom"), text("Marie"));
    assert_eq!(value(&state, "date_naissance"), text("12 mars 1985"));
    assert_eq!(value(&state, "nombre_enfants"), text("2"));
    assert_eq!(value(&state, "taille"), text("1,68"));
    assert_eq!(value(&state, "inscription"), text("15/01/2024 09:30:00"));
    assert_eq!(
        value(&state, "contact_autorise"),
        FieldValue::Check(Some(true))
    );
    assert_eq!(value(&state, "situation"), choice(Some(1), "Marié(e)"));
    let form = form(&state, "proprietes");
    let situation =
        field(form.form().expect("a form"), model(&state), "situation").expect("situation");
    assert_eq!(situation.choices()[1], "Marié(e)");
}

/// The persons of a `personnes.json`: one, with the given extra keys.
fn one_person(keys: &str) -> String {
    format!(r#"[ {{ "nom": "Seul" {keys} }} ]"#)
}

/// Scenarios "Notes sur plusieurs lignes" and "Texte sur une ligne".
#[test]
fn notes_on_several_lines() {
    let persons = one_person(r#", "notes": "Ligne 1\nLigne 2""#);
    let dir = directory_with(&example("annuaire/app.json"), &persons);
    let mut state = open_dir(&dir);
    show(&mut state, "Seul");
    assert_eq!(value(&state, "notes"), text("Ligne 1\nLigne 2"));

    let dir = directory_edited_with(
        |app| elements(app)[7]["widget"] = serde_json::json!({ "_type_": "TextField" }),
        &persons,
    );
    let mut state = open_dir(&dir);
    show(&mut state, "Seul");
    assert_eq!(value(&state, "notes"), text("Ligne 1 Ligne 2"));
}

/// Scenario "Booléen absent", and the other values absent.
#[test]
fn absent_values() {
    let dir = directory_with(&example("annuaire/app.json"), &one_person(""));
    let mut state = open_dir(&dir);
    show(&mut state, "Seul");
    assert_eq!(value(&state, "nom"), text("Seul"));
    assert_eq!(value(&state, "contact_autorise"), FieldValue::Check(None));
    assert_eq!(value(&state, "situation"), choice(None, ""));
    assert_eq!(value(&state, "taille"), text(""));
}

/// Scenario "Situation en boutons radio".
#[test]
fn situation_in_radio_buttons() {
    let dir = directory_edited_with(
        |app| elements(app)[4]["widget"] = serde_json::json!({ "_type_": "RadioGroup" }),
        &example("annuaire/personnes.json"),
    );
    let mut state = open_dir(&dir);
    show(&mut state, "Dupont");
    let form = form(&state, "proprietes");
    let situation =
        field(form.form().expect("a form"), model(&state), "situation").expect("situation");
    assert_eq!(situation.kind(), FieldKind::RadioGroup);
    assert_eq!(
        situation.choices(),
        [
            "Célibataire",
            "Marié(e)",
            "Pacsé(e)",
            "Divorcé(e)",
            "Veuf, veuve"
        ]
    );
    assert_eq!(form.value(situation), choice(Some(1), "Marié(e)"));
}

/// Scenario "Changement d'objet".
#[test]
fn change_of_object() {
    let mut state = showing("Dupont");
    let martin = person(&state, "Martin");
    state.publish_on("personne", &Event::select(vec![martin]));
    assert_eq!(value(&state, "nom"), text("Martin"));
    assert_eq!(value(&state, "prenom"), text("Lucas"));
}

/// Scenarios "Plusieurs objets" and "Sélection effacée".
#[test]
fn several_objects_or_none() {
    let mut state = showing("Dupont");
    let dupont = person(&state, "Dupont");
    let martin = person(&state, "Martin");
    state.publish_on("personne", &Event::select(vec![dupont, martin]));
    assert_eq!(form(&state, "proprietes").object(), None);
    assert_eq!(value(&state, "nom"), text(""));

    let mut state = showing("Dupont");
    assert_eq!(value(&state, "nom"), text("Dupont"));
    state.publish_on("personne", &Event::select(vec![]));
    assert_eq!(form(&state, "proprietes").object(), None);
    assert_eq!(value(&state, "nom"), text(""));
}

/// Scenario "Objet d'une autre classe".
#[test]
fn object_of_another_class() {
    let mut state = open_example();
    let document = state.app.as_ref().expect("app").context.document();
    let store = document.store();
    let racine = store.class_of(document.root());
    let annuaire_ref = model(&state)
        .class(racine)
        .reference("annuaire")
        .expect("ref");
    let annuaire = store.children(document.root(), annuaire_ref)[0];
    state.publish_on("personne", &Event::select(vec![annuaire]));
    assert_eq!(form(&state, "proprietes").object(), None);
    assert_eq!(value(&state, "nom"), text(""));
}

/// Scenario "Objet retiré": the list of the persons replaced by another one, by a transaction
/// of the document of a copy of the directory. The new objects get new identifiers.
#[test]
fn object_removed() {
    let dir = directory_copy();
    let mut state = open_dir(&dir);
    let dupont = show(&mut state, "Dupont");
    assert_eq!(value(&state, "nom"), text("Dupont"));

    let document = state.app.as_mut().expect("app").context.document_mut();
    let personne = document.model().class_id("Personne").expect("Personne");
    let nom = document
        .model()
        .class(personne)
        .attribute("nom")
        .expect("nom");
    let (annuaire, personnes) = document.store().container(dupont).expect("container");
    let persons = document.store().children(annuaire, personnes).to_vec();
    let mut edit = document.edit();
    edit.delete_many(&persons).expect("delete");
    let other = edit
        .create_child(annuaire, personnes, Position::End, personne)
        .expect("create");
    edit.set(other, nom, Value::Str("Autre")).expect("set");
    drop(edit);
    state.prepare();
    assert_eq!(form(&state, "proprietes").object(), None);
    assert_eq!(value(&state, "nom"), text(""));
}

/// Scenario "Prénom modifié", on a copy of the directory.
#[test]
fn values_up_to_date() {
    let dir = directory_copy();
    let mut state = open_dir(&dir);
    let dupont = show(&mut state, "Dupont");
    let document = state.app.as_mut().expect("app").context.document_mut();
    let personne = document.model().class_id("Personne").expect("Personne");
    let prenom = document
        .model()
        .class(personne)
        .attribute("prenom")
        .expect("prenom");
    document
        .edit()
        .set(dupont, prenom, Value::Str("Marie-Anne"))
        .expect("set");
    state.prepare();
    assert_eq!(value(&state, "prenom"), text("Marie-Anne"));
}

// --- A form of another set of presentations ---

/// The directory whose view `proprietes` uses the set `compact`, which declares for `Personne` a
/// form of the fields `nom` and `nombre_enfants`; the default set describes `nombre_enfants`,
/// whose value 0 is shown by `Aucun` (`None` in English).
fn directory_with_compact_form() -> TempDir {
    directory_edited(|app| {
        app["presentationSets"] = serde_json::json!([ { "name": "compact", "presentations": [
            { "class": "Personne", "form": { "elements": [
                { "_type_": "Field", "path": "nom" },
                { "_type_": "Field", "path": "nombre_enfants" } ] } } ] } ]);
        app["window"]["content"]["children"][1]["children"][1]["widget"]["presentations"] =
            "compact".into();
        person_presentation(app)["features"] = serde_json::json!([ { "path": "nombre_enfants",
            "values": [ { "value": "0", "label": "enfants.aucun" } ] } ]);
        add_french_label(app, "enfants.aucun", "Aucun");
        app["labels"][1]["entries"]
            .as_array_mut()
            .expect("entries")
            .push(serde_json::json!({ "key": "enfants.aucun", "text": "None" }));
    })
}

/// Scenarios "Formulaire d'un autre jeu" and "Descripteur pris au jeu parent"
/// (`class-presentations`): the form of the set, the description of the default set, and the
/// table, of the default set, keeps its columns; all kept at a change of language.
#[test]
fn form_of_another_set() {
    let dir = directory_with_compact_form();
    let mut state = open_dir(&dir);
    assert!(state.warnings.is_empty(), "{:?}", state.warnings);
    let columns = crate::test_support::table(&state).columns().len();
    show(&mut state, "Martin");
    let shown = |state: &AppState| -> Vec<String> {
        let grid = form(state, "proprietes").form().expect("form");
        describe(grid, model(state))
            .into_iter()
            .map(|d| d.0)
            .collect()
    };
    assert_eq!(
        shown(&state),
        [
            "Nom",
            "nom:TextField",
            "Enfants",
            "nombre_enfants:NumberField"
        ]
    );
    assert_eq!(value(&state, "nombre_enfants"), text("Aucun"));
    let directory = open_example();
    assert_eq!(
        columns,
        crate::test_support::table(&directory).columns().len()
    );

    state.dispatch(Intent::SetLanguage("en".into()));
    assert_eq!(
        shown(&state),
        [
            "Last name",
            "nom:TextField",
            "Children",
            "nombre_enfants:NumberField"
        ]
    );
    assert_eq!(value(&state, "nombre_enfants"), text("None"));
}

// --- A form view without class ---

/// The directory whose view `proprietes` declares no class.
fn directory_without_class() -> TempDir {
    directory_edited(|app| {
        let widget = &mut app["window"]["content"]["children"][1]["children"][1]["widget"];
        widget.as_object_mut().expect("widget").remove("class");
    })
}

/// Scenario "Vue sans classe et sans objet".
#[test]
fn view_without_class_nor_object() {
    let dir = directory_without_class();
    let state = open_dir(&dir);
    let form = form(&state, "proprietes");
    assert!(form.form().is_none());
    assert_eq!(form.object(), None);
    // The forms of the concrete classes, built at the opening: `Racine`, `Annuaire`,
    // `Personne`.
    let Forms::PerClass(forms) = &form.view.forms else {
        panic!("no class declared")
    };
    assert_eq!(forms.len(), 3);
    assert!(state.warnings.is_empty(), "{:?}", state.warnings);
}

/// Scenario "Personne, puis annuaire".
#[test]
fn form_of_the_class_of_the_object() {
    let dir = directory_without_class();
    let mut state = open_dir(&dir);
    show(&mut state, "Dupont");
    let grid = form(&state, "proprietes")
        .form()
        .expect("the form of Personne");
    let FormCell::Group { title, .. } = &grid.cells[0] else {
        panic!("a group")
    };
    assert_eq!(title.as_deref(), Some("Identité"));
    assert_eq!(value(&state, "nom"), text("Dupont"));

    let annuaire = annuaire(&state);
    state.publish_on("personne", &Event::select(vec![annuaire]));
    let form = form(&state, "proprietes");
    assert_eq!(form.object(), Some(annuaire));
    // The form deduced from `Annuaire`: no attribute, no field.
    assert!(form.form().expect("the form of Annuaire").cells.is_empty());
}

/// Scenario "Libellé manquant signalé au lancement": the only view is a form without class, so
/// that no table cites the key.
#[test]
fn labels_of_the_forms_of_every_class() {
    let _lock = lock_log_tests();
    let dir = directory_edited(|app| {
        app.as_object_mut().expect("app").remove("channels");
        app["window"]["content"] = serde_json::json!({
            "_type_": "View", "id": "proprietes", "widget": { "_type_": "Form" }
        });
        let entries = app["labels"][0]["entries"].as_array_mut().expect("entries");
        entries.retain(|entry| entry["key"] != "Personne.prenom");
    });
    let state = open_dir(&dir);
    assert_eq!(
        state.warnings,
        ["libellé manquant : `Personne.prenom` (fr)"]
    );
}

/// Scenario "Formulaire traduit" (`ui-language`): the same person, in the form of the new
/// language.
#[test]
fn form_translated() {
    let mut state = showing("Dupont");
    state.dispatch(Intent::SetLanguage("en".into()));
    state.prepare();
    let shown = form(&state, "proprietes");
    let grid = shown.form().expect("a form");
    let FormCell::Group { title, .. } = &grid.cells[0] else {
        panic!("a group")
    };
    assert_eq!(title.as_deref(), Some("Identity"));
    assert_eq!(value(&state, "nom"), text("Dupont"));
    assert_eq!(value(&state, "date_naissance"), text("12 March 1985"));
    assert_eq!(value(&state, "taille"), text("1.68"));
}

mod editing;
mod visibility;

/// The banner of the view `proprietes`: the identifier of its icon and its label.
fn banner(state: &AppState) -> Option<(Option<String>, Option<String>)> {
    let banner = form(state, "proprietes").banner()?;
    let icon = banner.icon.map(|icon| {
        assert!(icon.decorations.is_empty(), "{icon:?}");
        state.icons()[icon.icon.expect("icon").0].id.clone()
    });
    Some((icon, banner.label))
}

/// Scenarios "Personne montrée" and "Sans objet" of « Bandeau du formulaire ».
#[test]
fn banner_of_a_person() {
    let mut state = open_example();
    assert_eq!(banner(&state), Some((None, None)));
    show(&mut state, "Dupont");
    assert_eq!(
        banner(&state),
        Some((Some("personne".to_owned()), Some("Dupont".to_owned())))
    );
}

/// Scenario "Copie de travail modifiée": the banner shows the document, not the copy.
#[test]
fn banner_of_the_document() {
    let mut state = showing("Dupont");
    let nom = model(&state)
        .class(model(&state).class_id("Personne").unwrap())
        .attribute("nom")
        .unwrap();
    let intent = |intent| Intent::form("proprietes", intent);
    state.dispatch(intent(FormIntent::Type {
        attr: nom,
        text: "Durand".to_owned(),
    }));
    state.prepare();
    let label = |state: &AppState| banner(state).and_then(|(_, label)| label);
    assert_eq!(label(&state), Some("Dupont".to_owned()));
    state.dispatch(intent(FormIntent::Apply));
    state.prepare();
    assert_eq!(label(&state), Some("Durand".to_owned()));
}

/// Scenario "Bandeau retiré".
#[test]
fn banner_removed() {
    let dir = directory_edited(|app| {
        app["window"]["content"]["children"][1]["children"][1]["widget"]["banner"] = false.into();
    });
    let mut state = open_dir(&dir);
    state.prepare();
    show(&mut state, "Dupont");
    assert_eq!(banner(&state), None);
    // The form is still there.
    assert!(form(&state, "proprietes").object().is_some());
}
