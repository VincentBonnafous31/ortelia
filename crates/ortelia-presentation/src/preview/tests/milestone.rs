//! The milestone of the design mode (specification `design-milestone`): the directory of
//! `test-data/` built again from an empty folder by the gestures of the user, then compared with it.

use std::collections::BTreeSet;

use ortelia_model::document::Target;
use ortelia_model::store::{ObjectId, Store};
use ortelia_service::builtin::{DESIGN_APP_SOURCE, DESIGN_MODEL_SOURCE};

use super::arrange::{add as add_view, release, resize, shown};
use super::configuration::{reasons, selected_in_the_tree};
use super::start::{begin, rows};
use super::view_actions::{tick, tick_all};
use super::view_config::{apply as apply_view, choose as choose_kind, flip, type_id};
use super::*;
use crate::form::FormCell;
use crate::test_support::{cells_of, entry_intent, file_names, outline, show_tab};
use crate::tests::column_icon::change;
use crate::tests::config_paths::{
    At, add as add_row, apply, choose_row, fill, holder, link, open, row, type_at,
};
use crate::tests::content::run;
use crate::tests::creator;
use crate::tests::design_config::{
    FORM_TAB, LABEL_ICON_TREE, TABLE, add_element, drop_element, select_element,
};
use crate::tests::image_chooser::choose as choose_image;
use crate::tests::image_chooser::library::open_library_at;
use crate::tests::label_editor::{row_of, row_with, type_code, type_label};
use crate::tests::model_editor::{
    FORM, attr, choose, create_in, problems, select, type_and_leave, unfold,
};
use crate::tests::presentation_editor::{check, open_class};
use crate::tree::tests::tree;
use crate::{ActionPlace, Side, ViewKind};

/// The window of design: the gestures, then the main window follows, as after each intent.
fn in_editor(state: &mut AppState, gestures: impl FnOnce(&mut AppState)) {
    let design = editor(state);
    design.prepare();
    gestures(design);
    crate::tests::config_paths::follow(state);
}

/// Types `text` in the field `label` of the object shown.
fn type_in(state: &mut AppState, label: &str, text: &str) {
    type_at(state, At::Shown, label, text);
}

/// Creates an element of the model under the node `parent`, by the action `action` of the menu.
fn element(state: &mut AppState, parent: &str, action: &str, class: &str, name: &str) {
    create_in(state, parent, action);
    let attr = attr(state, class, "name");
    type_and_leave(state, attr, name);
}

fn build_model(state: &mut AppState) {
    element(
        state,
        "Modèle",
        "nouveau-package-du-modele",
        "Package",
        "annuaire",
    );
    apply(state);
    let package = "Package : annuaire";
    for name in ["Racine", "Annuaire", "Personne"] {
        element(state, package, "nouvelle-classe", "Class", name);
        apply(state);
    }
    for (owner, name, class) in [
        ("Racine", "annuaire", "Annuaire"),
        ("Annuaire", "personnes", "Personne"),
    ] {
        element(
            state,
            &format!("Classe : {owner}"),
            "nouvelle-reference",
            "Reference",
            name,
        );
        choose(state, "Type", &format!("Classe : {class}"));
        if name == "personnes" {
            type_in(state, "Borne supérieure", "*");
        }
        apply(state);
    }
    element(
        state,
        package,
        "nouvel-enumere",
        "Enum",
        "SituationFamiliale",
    );
    apply(state);
    for name in ["CELIBATAIRE", "MARIE", "PACSE", "DIVORCE", "VEUF"] {
        let owner = "Énuméré : SituationFamiliale";
        element(state, owner, "nouveau-litteral", "EnumLiteral", name);
        apply(state);
    }
    element(
        state,
        package,
        "nouveau-type-de-donnee",
        "DataType",
        "TexteLong",
    );
    choose(state, "Type de base", "Type de base : String");
    apply(state);
    for (name, class) in [
        ("nom", "Type de base : String"),
        ("prenom", "Type de base : String"),
        ("date_naissance", "Type de base : Date"),
        ("nombre_enfants", "Type de base : Int"),
        ("taille", "Type de base : Float"),
        ("contact_autorise", "Type de base : Boolean"),
        ("situation", "Énuméré : SituationFamiliale"),
        ("inscription", "Type de base : DateTime"),
        ("notes", "Type de donnée : TexteLong"),
    ] {
        element(
            state,
            "Classe : Personne",
            "nouvel-attribut",
            "Attribute",
            name,
        );
        choose(state, "Type", class);
        match name {
            "nom" => type_in(state, "Borne inférieure", "1"),
            "taille" => type_in(state, "Unité", "m"),
            _ => {}
        }
        apply(state);
    }
}

/// The texts of the elements of the model, in French and in English.
const TEXTS: [(&str, &str, &str); 20] = [
    (
        "action-ajouter-personne",
        "Ajouter une personne",
        "Add a person",
    ),
    ("Classe : Racine", "Racine", "Root"),
    ("Classe : Annuaire", "Annuaire", "Directory"),
    ("Classe : Personne", "Personne", "Person"),
    ("Racine.annuaire", "Annuaire", "Directory"),
    ("Annuaire.personnes", "Personnes", "People"),
    ("Personne.nom", "Nom", "Last name"),
    ("Personne.prenom", "Prénom", "First name"),
    ("Personne.date_naissance", "Né le", "Born"),
    ("Personne.nombre_enfants", "Enfants", "Children"),
    ("Personne.taille", "Taille", "Height"),
    ("Personne.contact_autorise", "Contact", "Contact"),
    ("Personne.situation", "Situation", "Status"),
    ("Personne.inscription", "Inscription", "Registered"),
    ("Personne.notes", "Notes", "Notes"),
    ("SituationFamiliale.CELIBATAIRE", "Célibataire", "Single"),
    ("SituationFamiliale.MARIE", "Marié(e)", "Married"),
    ("SituationFamiliale.PACSE", "Pacsé(e)", "Civil union"),
    ("SituationFamiliale.DIVORCE", "Divorcé(e)", "Divorced"),
    ("SituationFamiliale.VEUF", "Veuf, veuve", "Widowed"),
];

fn build_labels(state: &mut AppState) {
    select(state, "Libellés");
    for (name, fr, en) in TEXTS {
        for (lang, text) in [("fr", fr), ("en", en)] {
            let row = row_of(state, name);
            type_label(state, row, lang, text);
        }
    }
    apply(state);
}

/// Creates the text `key` from the field `label` of the object shown.
fn new_text(state: &mut AppState, label: &str, key: &str, fr: &str, en: &str) {
    creator::open(state, At::Shown, label);
    for (field, text) in [("Clé", key), ("fr", fr), ("en", en)] {
        creator::type_only(state, field, text);
    }
    creator::create(state);
}

/// Opens the presentation of `class` from the table of the classes, and gives it for default icon
/// `name` of the library.
fn icon(state: &mut AppState, class: &str, name: &str) {
    in_editor(state, |state| {
        select(state, "Présentations");
        open_class(state, class);
        show_tab(state, FORM, LABEL_ICON_TREE);
    });
    open_library_at(state, At::Shown, "Icône par défaut");
    choose_image(state, name);
    in_editor(state, apply);
}

fn build_presentations(state: &mut AppState) {
    // The sections with nothing to choose, or almost, for every class at once.
    in_editor(state, |state| {
        select(state, "Présentations");
        for (class, sections) in [
            ("Racine", &["Arbre"][..]),
            ("Annuaire", &["Icône", "Arbre"]),
            ("Personne", &["Libellé", "Icône", "Formulaire", "Table"]),
        ] {
            for section in sections {
                check(state, class, section);
            }
        }
        apply(state);
    });
    icon(state, "Annuaire", "carnet");
    icon(state, "Personne", "personne");
    in_editor(state, |state| {
        select(state, "Icônes");
        let row = row_with(state, "Identifiant", "carnet");
        type_label(state, row, "Identifiant", "annuaire");
        apply(state);
        select(state, "Présentations");
        open_class(state, "Personne");
        show_tab(state, FORM, TABLE);
        build_table(state);
        show_tab(state, FORM, FORM_TAB);
        build_form(state);
        apply(state);
    });
}

fn build_table(state: &mut AppState) {
    let column = |n| At::Row("columns", "Column", n);
    let (cell, notes) = row(state, ("columns", "Column", 8));
    let intent = holder(state, "columns").remove_intent(&cell, &notes);
    run(state, intent);
    type_at(state, column(0), "Largeur", "140");
    type_at(state, column(1), "Largeur", "120");
    type_at(state, column(2), "Format", "dd/MM/yyyy");
    show_tab(state, FORM, "Tri");
    for (n, name) in ["nom", "prenom"].into_iter().enumerate() {
        add_row(state, "sort", 0, "SortCriterion");
        let place = At::Row("sort", "SortCriterion", n);
        open(state, place, "Chemin");
        choose_row(state, &[name]);
    }
}

fn build_form(state: &mut AppState) {
    select_element(state, "Champ : nom");
    add_element(state, "Groupe");
    new_text(
        state,
        "Libellé",
        "personne-identite",
        "Identité",
        "Identity",
    );
    let group = "Groupe : personne-identite";
    for name in ["nom", "prenom", "date_naissance"] {
        drop_element(state, &format!("Champ : {name}"), group, 0.5, 1);
    }
    select_element(state, "Champ : date_naissance");
    type_at(
        state,
        At::Row("widget", "DateField", 0),
        "Format",
        "d MMMM yyyy",
    );
    select_element(state, "Champ : inscription");
    add_element(state, "Séparateur");
    select_element(state, "Champ : notes");
    fill(state, "widget", 0, "TextArea");
    type_at(state, At::Row("widget", "TextArea", 0), "Lignes", "5");
    fill(state, "labelCell", 0, "Cell");
    type_at(
        state,
        At::Row("labelCell", "Cell", 0),
        "Colonnes prises",
        "2",
    );
    fill(state, "cell", 0, "Cell");
    let cell = At::Row("cell", "Cell", 0);
    type_at(state, cell, "Colonnes prises", "2");
    change(state, cell, "Nouvelle ligne", |form, field| {
        form.toggle_intent(field)
    });
}

fn build_window(state: &mut AppState) {
    select(state, "Canal : selection");
    type_in(state, "Identifiant", "personne");
    apply(state);
    select(state, "Fenêtre");
    new_text(state, "Titre", "annuaire-titre", "Annuaire", "Directory");
    type_in(state, "Largeur", "1000");
    type_in(state, "Hauteur", "700");
    apply(state);
    unfold(state, "Fenêtre");
    for (id, name) in [("split-1", "general"), ("split-2", "principal")] {
        select(state, &format!("Split : {id}"));
        type_in(state, "Identifiant", name);
        apply(state);
    }
    select(state, "Vue : arbre");
    type_in(state, "Niveaux dépliés", "2");
    apply(state);
}

fn build_languages(state: &mut AppState) {
    select(state, "Libellés");
    add_row(state, "languages", 0, "Language");
    type_code(state, 1, "en");
    apply(state);
}

fn build_application(state: &mut AppState) {
    // Changed: a star is before its label.
    select(state, "* Application : annuaire");
    type_in(state, "Nom", "Annuaire des personnes");
    let section = At::Row("model", "ModelSection", 0);
    link(state, section, "Racine", "Classe : Racine");
    apply(state);
}

/// The three views, configured in their places, and the shares of the splits.
fn build_layout(state: &mut AppState) {
    let first = state.first_view_button(None).expect("a button").intent;
    state.dispatch(first);
    choose_kind(state, "vue-1", ViewKind::Tree);
    apply_view(state, "vue-1");
    add_view(state, "arbre", Side::Right);
    // A table of the persons in a new file, whose selection is shared with the tree.
    tick_all(state, "vue-1", &["Ajouter : Personne", "Supprimer"]);
    apply_view(state, "vue-1");
    flip(state, "arbre");
    for label in ["Ajouter : Personne", "Supprimer"] {
        tick(state, "arbre", label, ActionPlace::Menu);
    }
    apply_view(state, "arbre");
    add_view(state, "personnes", Side::Right);
    choose_kind(state, "vue-1", ViewKind::Form);
    type_id(state, "vue-1", "proprietes");
    apply_view(state, "vue-1");
    for (split, shares) in [("split-1", [0.2, 0.8]), ("split-2", [0.65, 0.35])] {
        resize(state, split, &shares);
        release(state, split);
    }
    assert_eq!(
        shown(state),
        "split-1 h(arbre 200, split-2 h(personnes 650, proprietes 350) 800)"
    );
}

/// Builds the directory in `folder`, empty, by the gestures of the walkthrough
/// (`docs/guide-utilisation.md`), in its order: a step changed here changes there.
fn build(folder: &Path) -> AppState {
    let mut built = begin(folder);
    let state = &mut built;
    in_editor(state, build_languages);
    in_editor(state, build_model);
    in_editor(state, build_application);
    build_layout(state);
    in_editor(state, build_labels);
    build_presentations(state);
    in_editor(state, build_window);
    assert_eq!(reasons(state), [""; 0]);
    assert_eq!(problems(editor(state)), []);
    built
}

// --- The comparison ---

/// What names `object` in a list without order: its identifier, else what it designates.
fn key(store: &Store, object: ObjectId) -> String {
    if let Some(id) = store.identifier_of(object) {
        return id.to_owned();
    }
    let class = store.model().class(store.class_of(object));
    let mut names = (class.references().iter())
        .filter(|reference| !reference.is_containment())
        .flat_map(|reference| store.link_names(object, reference.id()));
    names.next().expect("a name").into_owned()
}

/// Adds the values of `object` and of its contents, a line for each. A value that is the default
/// one of its attribute is left out: writing it or not is the same. The rank of an object counts
/// only in a list with an order.
fn add_lines(store: &Store, object: ObjectId, path: &str, lines: &mut BTreeSet<String>) {
    let model = store.model();
    let class = model.class(store.class_of(object));
    lines.insert(format!("{path}: {}", class.name()));
    for attr in class.attributes() {
        let value = store.get(object, attr.id());
        let default = model
            .default_value(attr.id())
            .map(|default| default.as_value());
        if value != Value::Unset && Some(value) != default {
            lines.insert(format!("{path}.{} = {value:?}", attr.name()));
        }
    }
    for reference in class.references() {
        let name = reference.name();
        if !reference.is_containment() {
            for target in store.link_names(object, reference.id()) {
                lines.insert(format!("{path}.{name} -> {target}"));
            }
            continue;
        }
        for (rank, &child) in store.children(object, reference.id()).iter().enumerate() {
            let place = if reference.is_ordered() {
                rank.to_string()
            } else {
                key(store, child)
            };
            add_lines(store, child, &format!("{path}.{name}[{place}]"), lines);
        }
    }
}

/// The model and the configuration of the application of `folder`, read by the window of design.
fn files(folder: &Path) -> BTreeSet<String> {
    let mut state = AppState::open(&folder.join("app.json"));
    state.dispatch(Intent::ToggleDesign);
    let context = &editor(&mut state).app.as_ref().expect("opened").context;
    let store = context.document().store();
    let mut lines = BTreeSet::new();
    for id in [DESIGN_MODEL_SOURCE, DESIGN_APP_SOURCE] {
        let source = context.sources().iter().find(|s| s.id == id);
        let Target::Reference { parent, reference } = source.expect("a source").target else {
            panic!("a branch")
        };
        for &object in store.children(parent, reference) {
            add_lines(store, object, id, &mut lines);
        }
    }
    lines
}

/// What the user sees of the application of `folder`, a person selected: the title, the menus, the
/// tree, the table and the form, in the language `language`.
fn seen(folder: &Path, language: &str) -> Vec<String> {
    let mut state = AppState::open(&folder.join("app.json"));
    assert!(state.dialog().is_none(), "{:?}", state.open_errors());
    assert!(state.warnings.is_empty(), "{:?}", state.warnings);
    state.dispatch(Intent::SetLanguage(language.into()));
    state.prepare();
    click(&mut state, "personnes", "Dupont");
    let mut seen = vec![state.window().title.clone(), shown(&state)];
    seen.extend(outline(&state.toolbar("personnes")));
    for view in ["arbre", "personnes"] {
        seen.extend(outline(&state.context_menu(view, None)));
    }
    seen.extend(selected_in_the_tree(&state));
    seen.extend(selected_names(&state, "personnes"));
    let tree = tree(&state);
    for row in 0..tree.row_count() {
        let icon = tree.icon(row).is_some();
        seen.push(format!("{} {icon}", tree.label(row)));
    }
    let table = table(&state);
    for (place, column) in table.columns().iter().enumerate() {
        let (header, width) = (column.header(), column.width());
        seen.push(format!(
            "{header} {width} {:?}",
            table.sort_indicator(place)
        ));
        for row in 0..table.row_count() {
            seen.push(format!("{:?}", table.cell(row, place)));
        }
    }
    let form = form(&state, "proprietes");
    seen.extend(shown_labels(&form));
    for (form, cell) in cells_of(form) {
        if let FormCell::Widget(widget) = cell {
            seen.push(format!("{:?}", form.value(widget)));
        }
    }
    seen
}

/// Scenarios "Mêmes modèle et configuration", "Même comportement" and "Première personne".
#[test]
fn directory_from_an_empty_folder() {
    let dir = tempfile::tempdir().expect("temporary folder");
    let built = dir.path().join("annuaire");
    fs::create_dir(&built).expect("created");
    let mut state = build(&built);
    assert_eq!(file_names(&built), ["icons"]);

    // The first person, by the button of the table, then everything is saved.
    state.prepare();
    let add = entry_intent(&state.toolbar("personnes"), "Ajouter une personne");
    state.dispatch(add);
    state.prepare();
    type_in(&mut state, "Nom", "Martin");
    apply(&mut state);
    assert_eq!(rows(&state, "personnes"), 1);
    state.dispatch(Intent::Save);
    state.dispatch(Intent::SaveModelAndData);
    assert!(state.dialog().is_none(), "{:?}", state.dialog());
    assert_eq!(
        file_names(&built),
        ["annuaire.model.json", "app.json", "icons", "personnes.json"]
    );
    let persons = fs::read_to_string(built.join(PERSONS)).expect("read");
    assert!(persons.contains("Martin"));

    let directory_copy = directory_copy();
    let wanted = directory_copy.path();
    let (ours, theirs) = (files(&built), files(wanted));
    let only = |a: &BTreeSet<String>, b: &BTreeSet<String>| -> Vec<String> {
        a.difference(b).cloned().collect()
    };
    let icon = |file: &str| format!("application.icons[0].items[annuaire].file = Str({file:?})");
    // The form view shows the form of the object received: its class is not needed.
    let class = "application.window[0].content[0].children[1].children[1].widget[0].class";
    assert_eq!(
        only(&theirs, &ours),
        [icon("icons/annuaire.svg"), format!("{class} -> Personne"),]
    );
    // The references of the model have a label too, that nothing shows.
    let mut others = only(&ours, &theirs);
    for name in ["Racine.annuaire", "Annuaire.personnes"] {
        let label = format!("application.labels[0].items[{name}]");
        assert!(others.contains(&format!("{label}: ElementLabel")));
        others.retain(|line| !line.starts_with(&label));
    }
    // The widget of a date and time is written with its field.
    let widget = "application.presentations[0].items[Personne].form[0].elements[5].widget[0]";
    assert_eq!(
        others,
        [icon("icons/carnet.svg"), format!("{widget}: DateTimeField")]
    );

    fs::write(built.join(PERSONS), test_file("annuaire/personnes.json")).expect("written");
    for language in ["fr", "en"] {
        assert_eq!(seen(&built, language), seen(wanted, language));
    }
}
