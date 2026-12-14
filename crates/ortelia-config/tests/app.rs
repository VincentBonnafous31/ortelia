//! Tests of `app.json` (specification `app-config`): reading the file, then checking it against
//! its model.

use std::sync::Arc;

use ortelia_config::{
    AppFile, CheckedApp, CheckedCell, CheckedChannel, CheckedContent, CheckedElement, CheckedGrid,
    CheckedLabel, CheckedPiece, CheckedTemplate, CheckedTreeChild, CheckedTreeView, CheckedView,
    CheckedWidget, ConfigError, ConfigWarning, Content, Direction, Element, FieldDef, FormWidget,
    ItemDef, MenuEntryDef, PatternError, SetId, Shown, SortOrder, SourceFormat, SplitDef,
    TableDocument, TableWidget, TreeWidget, ViewDef, Widget,
};
use ortelia_model::builder::DataPath;
use ortelia_model::fragment::Shape;
use ortelia_model::json_error::{JsonError, JsonErrorKind};
use ortelia_model::metamodel::{ClassId, Model, ModelFile};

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

fn network_model() -> Arc<Model> {
    compile(&example("reseau-meteo/reseau.model.json"))
}

/// The entries `Item` of the actions `actions`, in their order.
fn items(actions: &[&str]) -> Vec<MenuEntryDef> {
    actions
        .iter()
        .map(|action| {
            MenuEntryDef::Item(ItemDef {
                action: (*action).to_owned(),
            })
        })
        .collect()
}

/// An `app.json` of root `root`, with one source per `(id, target)`, and a window that shows
/// a list of the model of this root.
fn app(root: &str, sources: &[(&str, &str)]) -> AppFile {
    let data = match root {
        "Reseau" => "/stations",
        _ => "/annuaire/personnes",
    };
    app_with(root, data, sources)
}

/// An `app.json` of root `root`, whose window shows `data`, with one source per `(id, target)`.
fn app_with(root: &str, data: &str, sources: &[(&str, &str)]) -> AppFile {
    let sources: Vec<String> = sources
        .iter()
        .map(|(id, target)| {
            format!(
                r#"{{ "_type_": "File", "id": "{id}", "format": "json", "file": "{id}.json", "target": "{target}" }}"#
            )
        })
        .collect();
    let text = format!(
        r#"{{ "formatVersion": "0.25", "id": "test", "name": "Test", "languages": ["fr"],
             "model": {{ "file": "m.model.json", "root": "{root}" }},
             "sources": [ {} ],
             "window": {{ "content": {{ "_type_": "View", "id": "v",
                 "widget": {{ "_type_": "Table", "data": "{data}" }} }} }} }}"#,
        sources.join(", ")
    );
    AppFile::parse(&text).unwrap_or_else(|e| panic!("{e}\n{text}"))
}

/// The errors of the check of an application.
fn check_errors(app: &AppFile, model: &Model) -> Vec<ConfigError> {
    app.check(model).expect_err("errors")
}

/// The error of reading a text of `app.json`, as displayed.
fn parse_error(text: &str) -> String {
    AppFile::parse(text).expect_err("refused").to_string()
}

/// The JSON error of reading a text of `app.json`.
fn json_error(text: &str) -> JsonError {
    match AppFile::parse(text).expect_err("refused") {
        ConfigError::Syntax(error) => error,
        other => panic!("not a JSON error: {other}"),
    }
}

/// A valid `app.json`, as a text to alter.
const VALID: &str = r#"{
  "formatVersion": "0.25",
  "id": "a",
  "name": "A",
  "model": { "file": "m.model.json", "root": "Racine" },
  "sources": [
    { "_type_": "File", "id": "s", "format": "json", "file": "s.json", "target": "/" }
  ],
  "languages": ["fr"],
  "window": { "content": { "_type_": "View", "id": "v", "widget": { "_type_": "Table",
                                                      "data": "/annuaire/personnes" } } }
}"#;

// --- Reading ---

/// Scenario "Application de l'annuaire", then "Cible de l'annuaire".
#[test]
fn application_of_the_directory() {
    let app = AppFile::parse(&example("annuaire/app.json")).expect("parse");
    assert_eq!(app.id, "annuaire");
    let icons: Vec<(&str, &str)> = app
        .icons
        .iter()
        .map(|i| (i.id.as_str(), i.file.as_str()))
        .collect();
    assert_eq!(
        icons,
        [
            ("annuaire", "icons/annuaire.svg"),
            ("personne", "icons/personne.svg")
        ]
    );
    assert_eq!(app.model.file, "annuaire.model.json");
    assert_eq!(app.model.root, "Racine");
    assert_eq!(app.sources.len(), 1);
    let source = app.sources[0].as_file().expect("a file source");
    assert_eq!(
        (
            source.id.as_str(),
            source.format,
            source.file.as_deref(),
            source.target.as_str()
        ),
        (
            "personnes",
            SourceFormat::Json,
            Some("personnes.json"),
            "/annuaire/personnes"
        )
    );
    assert!(!source.read_only);

    let model = directory_model();
    let checked = app.check(&model).expect("check");
    let racine = model.class_id("Racine").expect("Racine");
    let annuaire = model.class_id("Annuaire").expect("Annuaire");
    assert_eq!(checked.root, racine);
    let target = &checked.sources[0].target;
    let personnes = model.class(annuaire).reference("personnes").expect("ref");
    assert_eq!(
        target.refs,
        [
            model.class(racine).reference("annuaire").expect("ref"),
            personnes
        ]
    );
    assert_eq!(target.shape, Shape::of(&model, personnes));
    assert!(target.shape.many);
    assert_eq!(target.data_path(&model).to_string(), "/annuaire/personnes");

    assert_eq!(app.languages, ["fr", "en"]);
    // `Racine` and `Annuaire` declare their children in a tree, `Personne` its label, its table
    // and its form.
    let classes: Vec<&str> = app.presentations.iter().map(|p| p.class.as_str()).collect();
    assert_eq!(classes, ["Racine", "Annuaire", "Personne"]);
    let children = |index: usize| -> Vec<&str> {
        let tree = app.presentations[index].tree.as_ref().expect("tree");
        tree.children.iter().map(|c| c.path.as_str()).collect()
    };
    assert_eq!(children(0), ["annuaire"]);
    assert_eq!(children(1), ["personnes"]);
    let person = &app.presentations[2];
    assert_eq!(
        person.label.as_ref().and_then(|l| l.path.as_deref()),
        Some("nom")
    );
    assert!(person.tree.is_none());
    assert!(person.table.is_some());
    assert!(person.form.is_some());
    let Content::Split(general) = &app.window.content else {
        panic!("a split: {:?}", app.window.content)
    };
    assert_eq!(
        (
            general.id.as_str(),
            general.direction,
            general.weights.as_deref()
        ),
        ("general", Direction::Horizontal, Some(&[20.0, 80.0][..]))
    );
    assert_eq!(
        general.children[0],
        Content::View(ViewDef {
            id: "arbre".into(),
            widget: Widget::Tree(TreeWidget {
                data: "/".into(),
                expand_levels: Some(2),
                send: Some("personne".into()),
                receive: vec!["personne".into()],
                follow_selection: None,
                context_menu: items(&["ajouter-personne", "supprimer-personne"]),
                presentations: None
            }),
        })
    );
    let Content::Split(split) = &general.children[1] else {
        panic!("a split: {:?}", general.children[1])
    };
    assert_eq!(
        (split.id.as_str(), split.direction, split.weights.as_deref()),
        ("principal", Direction::Horizontal, Some(&[65.0, 35.0][..]))
    );
    assert_eq!(
        split.children,
        [
            Content::View(ViewDef {
                id: "personnes".into(),
                widget: Widget::Table(TableWidget {
                    document: None,
                    data: "/annuaire/personnes".into(),
                    send: Some("personne".into()),
                    receive: vec!["personne".into()],
                    toolbar: items(&["ajouter-personne", "supprimer-personne"]),
                    context_menu: items(&["ajouter-personne", "supprimer-personne"]),
                    presentations: None
                }),
            }),
            Content::View(ViewDef {
                id: "proprietes".into(),
                widget: Widget::Form(FormWidget {
                    class: Some("Personne".into()),
                    receive: vec!["personne".into()],
                    banner: None,
                    presentations: None
                }),
            })
        ]
    );
    let personne = model.class_id("Personne").expect("Personne");
    assert_eq!(
        checked.window.content.views()[2],
        &CheckedView::Form {
            id: "proprietes".into(),
            class: Some(personne),
            banner: true,
            set: SetId::DEFAULT
        }
    );
    // Scenario "Canal de l'annuaire": one channel, between the tree, the table and the form, in
    // the order of the window.
    assert_eq!(
        checked.channels,
        [CheckedChannel {
            id: "personne".into(),
            senders: vec!["arbre".into(), "personnes".into()],
            receivers: vec!["arbre".into(), "personnes".into(), "proprietes".into()]
        }]
    );
    let views = checked.window.content.table_views();
    assert_eq!(views.len(), 1);
    assert_eq!(views[0].id, "personnes");
    assert_eq!(views[0].class, personne);
    assert_eq!(views[0].data, target.refs);
    let table = checked.presentations()[&personne]
        .table
        .as_ref()
        .expect("table");
    // All the columns but `notes`, `date_naissance` with its format, and the sort.
    let names: Vec<&str> = table
        .columns
        .iter()
        .map(|c| {
            model
                .attribute(c.shown.attribute().expect("attribute"))
                .name()
        })
        .collect();
    assert_eq!(
        names,
        [
            "nom",
            "prenom",
            "date_naissance",
            "nombre_enfants",
            "taille",
            "contact_autorise",
            "situation",
            "inscription"
        ]
    );
    assert!(table.columns[2].format.is_some());
    let attr = |name| Shown::Attribute(model.class(personne).attribute(name).expect("attribute"));
    assert_eq!(
        table.sort,
        [
            (attr("nom"), SortOrder::Asc),
            (attr("prenom"), SortOrder::Asc)
        ]
    );
    assert!(checked.warnings.is_empty(), "{:?}", checked.warnings);
}

// --- Format 0.12: languages, window, content, presentations, labels ---

/// `VALID` with `languages` replaced.
fn with_languages(languages: &str) -> String {
    VALID.replace(
        r#""languages": ["fr"]"#,
        &format!(r#""languages": {languages}"#),
    )
}

/// `VALID` with the given `window`.
fn with_window(window: &str) -> String {
    let start = VALID.find(r#""window""#).expect("window");
    format!("{}\"window\": {window}\n}}", &VALID[..start])
}

/// Scenario "Liste vide".
#[test]
fn no_language() {
    let errors = check_errors(
        &AppFile::parse(&with_languages("[]")).expect("parse"),
        &directory_model(),
    );
    assert_eq!(errors, [ConfigError::NoLanguage]);
    assert!(errors[0].to_string().contains("languages"), "{}", errors[0]);
}

/// Scenario "Langue en double".
#[test]
fn duplicate_language() {
    let errors = check_errors(
        &AppFile::parse(&with_languages(r#"["fr", "fr"]"#)).expect("parse"),
        &directory_model(),
    );
    assert_eq!(
        errors,
        [ConfigError::DuplicateLanguage { lang: "fr".into() }]
    );
    assert!(errors[0].to_string().contains("`fr`"), "{}", errors[0]);
}

/// The languages and the window are required.
#[test]
fn languages_and_window_are_required() {
    let without_languages = VALID.replace(r#""languages": ["fr"],"#, "");
    assert!(parse_error(&without_languages).contains("`languages`"));
    let end = VALID.find(",\n  \"window\"").expect("window");
    let without_window = format!("{}\n}}", &VALID[..end]);
    let message = parse_error(&without_window);
    assert!(message.contains("`window`"), "{message}");
}

const TABLE_CONTENT: &str = r#"{ "_type_": "View", "id": "personnes",
    "widget": { "_type_": "Table", "data": "/annuaire/personnes" } }"#;

/// Scenario "Fenêtre de l'annuaire".
#[test]
fn window_of_the_directory() {
    let checked = AppFile::parse(&example("annuaire/app.json"))
        .expect("parse")
        .check(&directory_model())
        .expect("check");
    assert_eq!(checked.window.title.as_deref(), Some("annuaire.titre"));
    assert_eq!(
        checked.labels.text("fr", "annuaire.titre"),
        Some("Annuaire")
    );
    assert_eq!(
        (checked.window.width, checked.window.height),
        (Some(1000), Some(700))
    );
}

/// Scenario "Titre par défaut".
#[test]
fn default_title() {
    let text = with_window(&format!(r#"{{ "content": {TABLE_CONTENT} }}"#));
    let checked = AppFile::parse(&text)
        .expect("parse")
        .check(&directory_model())
        .expect("check");
    assert_eq!(checked.window.title, None);
    assert_eq!((checked.window.width, checked.window.height), (None, None));
}

/// Scenario "Taille hors limites", for the width and the height; the limits are accepted.
#[test]
fn window_size_out_of_range() {
    let check = |width: u32, height: u32| {
        let text = with_window(&format!(
            r#"{{ "width": {width}, "height": {height}, "content": {TABLE_CONTENT} }}"#
        ));
        AppFile::parse(&text)
            .expect("parse")
            .check(&directory_model())
    };
    let errors = check(50, 700).expect_err("50");
    assert_eq!(
        errors,
        [ConfigError::WindowSize {
            key: "width",
            value: 50
        }]
    );
    let message = errors[0].to_string();
    assert!(
        message.contains("width") && message.contains("50"),
        "{message}"
    );
    assert_eq!(
        check(1000, 10_001).expect_err("height"),
        [ConfigError::WindowSize {
            key: "height",
            value: 10_001
        }]
    );
    check(200, 10_000).expect("limits");
}

/// Scenario "Vue table".
#[test]
fn table_view() {
    let app = AppFile::parse(&with_window(&format!(
        r#"{{ "content": {TABLE_CONTENT} }}"#
    )))
    .expect("parse");
    assert_eq!(
        app.window.content,
        Content::View(ViewDef {
            id: "personnes".into(),
            widget: Widget::Table(TableWidget {
                document: None,
                data: "/annuaire/personnes".into(),
                send: None,
                receive: vec![],
                toolbar: vec![],
                context_menu: vec![],
                presentations: None
            }),
        })
    );
}

/// Scenarios "Conteneur inconnu" and "Widget inconnu".
#[test]
fn unknown_container() {
    let message = parse_error(&with_window(r#"{ "content": { "_type_": "Tabs" } }"#));
    assert!(message.contains("Tabs"), "{message}");
    let message = parse_error(&with_window(&format!(
        r#"{{ "content": {} }}"#,
        TABLE_CONTENT.replace(r#""Table""#, r#""Chart""#)
    )));
    assert!(message.contains("Chart"), "{message}");
}

const FORM_CONTENT: &str = r#"{ "_type_": "View", "id": "proprietes",
    "widget": { "_type_": "Form", "class": "Personne" } }"#;

/// Scenario "Vue formulaire".
#[test]
fn form_view() {
    let app = with_content(&split("", &[TABLE_CONTENT, FORM_CONTENT]));
    let Content::Split(split) = &app.window.content else {
        panic!("a split")
    };
    assert_eq!(
        split.children[1],
        Content::View(ViewDef {
            id: "proprietes".into(),
            widget: Widget::Form(FormWidget {
                class: Some("Personne".into()),
                receive: vec![],
                banner: None,
                presentations: None
            }),
        })
    );
    let model = directory_model();
    let checked = app.check(&model).expect("check");
    assert_eq!(
        checked.window.content.views()[1],
        &CheckedView::Form {
            id: "proprietes".into(),
            class: Some(model.class_id("Personne").expect("Personne")),
            banner: true,
            set: SetId::DEFAULT
        }
    );
    // A form is not a table view.
    assert_eq!(checked.window.content.table_views().len(), 1);
}

/// Scenario "Formulaire sans classe".
#[test]
fn form_without_class() {
    let without_class = FORM_CONTENT.replace(r#", "class": "Personne""#, "");
    let checked = with_content(&split("", &[TABLE_CONTENT, &without_class]))
        .check(&directory_model())
        .expect("check");
    assert_eq!(
        checked.window.content.views()[1],
        &CheckedView::Form {
            id: "proprietes".into(),
            class: None,
            banner: true,
            set: SetId::DEFAULT
        }
    );
}

/// Scenario "Classe inconnue" (form view); an abstract class is accepted.
#[test]
fn form_of_an_unknown_class() {
    let errors = content_errors(&split(
        "",
        &[TABLE_CONTENT, &FORM_CONTENT.replace("Personne", "Persone")],
    ));
    assert_eq!(
        errors,
        [ConfigError::UnknownFormClass {
            view: "proprietes".into(),
            class: "Persone".into()
        }]
    );
    let message = errors[0].to_string();
    assert!(
        message.contains("`proprietes`") && message.contains("`Persone`"),
        "{message}"
    );
    let abstract_form = r#"{ "_type_": "View", "id": "f",
        "widget": { "_type_": "Form", "class": "Forme" } }"#;
    let text = with_window(&format!(
        r#"{{ "content": {} }}"#,
        split("", &[TABLE_CONTENT, abstract_form]).replace("/annuaire/personnes", "/a/items")
    ));
    AppFile::parse(&text)
        .expect("parse")
        .check(&compile(SMALL_MODEL))
        .expect("abstract class");
}

/// Unknown keys are refused in a view and in a table, despite the internal tag (design.md,
/// Risks); the message names the key.
#[test]
fn unknown_keys_in_polymorphic_objects() {
    let in_view = TABLE_CONTENT.replace(r#""id""#, r#""titre": "x", "id""#);
    let message = parse_error(&with_window(&format!(r#"{{ "content": {in_view} }}"#)));
    assert!(message.contains("titre"), "{message}");
    let in_table = TABLE_CONTENT.replace(r#""_type_": "Table""#, r#""_type_": "Table", "x": 1"#);
    let message = parse_error(&with_window(&format!(r#"{{ "content": {in_table} }}"#)));
    assert!(message.contains("`x`"), "{message}");
    // A missing `_type_` is refused too.
    let untyped = TABLE_CONTENT.replace(r#""_type_": "View", "#, "");
    let message = parse_error(&with_window(&format!(r#"{{ "content": {untyped} }}"#)));
    assert!(message.contains("_type_"), "{message}");
}

/// Scenario "Données de l'annuaire" is in `application_of_the_directory`; scenario "Données
/// qui ne sont pas une liste", and the other errors of the data path.
#[test]
fn data_of_a_view() {
    let model = directory_model();
    let errors = check_errors(&app_with("Racine", "/annuaire", &[]), &model);
    assert_eq!(
        errors,
        [ConfigError::DataNotList {
            view: "v".into(),
            segment: "annuaire".into()
        }]
    );
    let message = errors[0].to_string();
    assert!(
        message.contains("`v`") && message.contains("`annuaire` is not a list"),
        "{message}"
    );
    assert_eq!(
        check_errors(&app_with("Racine", "/annuaire/persones", &[]), &model),
        [ConfigError::UnknownDataSegment {
            view: "v".into(),
            segment: "persones".into(),
            class: "Annuaire".into()
        }]
    );
    for data in ["/", "annuaire", "/annuaire/"] {
        assert_eq!(
            check_errors(&app_with("Racine", data, &[]), &model),
            [ConfigError::InvalidData {
                view: "v".into(),
                data: data.into()
            }],
            "{data}"
        );
    }
    let network = network_model();
    assert!(matches!(
        &check_errors(&app_with("Reseau", "/stations/equipements", &[]), &network)[..],
        [ConfigError::DataListTraversed { segment, .. }] if segment == "stations"
    ));
    // An abstract single reference can be traversed by a view.
    let checked = app_with("Racine", "/forme/sommets", &[])
        .check(&compile(SMALL_MODEL))
        .expect("abstract traversed");
    assert_eq!(checked.window.content.table_views()[0].data.len(), 2);
}

// --- Splits and empty views ---

const EMPTY_CONTENT: &str = r#"{ "_type_": "View", "id": "proprietes",
    "widget": { "_type_": "Empty" } }"#;

/// A split `principal`, horizontal, with the given extra keys (`"weights": [...], `) and
/// children.
fn split(extra: &str, children: &[&str]) -> String {
    format!(
        r#"{{ "_type_": "Split", "id": "principal", "direction": "horizontal", {extra}
             "children": [ {} ] }}"#,
        children.join(", ")
    )
}

/// The application `VALID` whose window has the given content.
fn with_content(content: &str) -> AppFile {
    let text = with_window(&format!(r#"{{ "content": {content} }}"#));
    AppFile::parse(&text).unwrap_or_else(|e| panic!("{e}\n{text}"))
}

/// The errors of the check of `VALID` whose window has the given content.
fn content_errors(content: &str) -> Vec<ConfigError> {
    check_errors(&with_content(content), &directory_model())
}

/// Scenario "Split de deux vues".
#[test]
fn split_of_two_views() {
    let app = with_content(&split(
        r#""weights": [65, 35],"#,
        &[TABLE_CONTENT, EMPTY_CONTENT],
    ));
    let Content::Split(SplitDef {
        id,
        direction,
        weights,
        children,
    }) = &app.window.content
    else {
        panic!("a split")
    };
    assert_eq!(
        (id.as_str(), *direction, weights.as_deref()),
        ("principal", Direction::Horizontal, Some(&[65.0, 35.0][..]))
    );
    let ids: Vec<&str> = children.iter().map(Content::id).collect();
    assert_eq!(ids, ["personnes", "proprietes"]);

    let checked = app.check(&directory_model()).expect("check");
    let CheckedContent::Split(checked_split) = &checked.window.content else {
        panic!("a checked split")
    };
    assert_eq!(checked_split.weights, [65.0, 35.0]);
    let views: Vec<&str> = checked
        .window
        .content
        .views()
        .iter()
        .map(|v| v.id())
        .collect();
    assert_eq!(views, ["personnes", "proprietes"]);
    assert_eq!(
        checked.window.content.views()[1],
        &CheckedView::Empty {
            id: "proprietes".into()
        }
    );
}

/// The error of reading `VALID` whose window has the given content, as displayed.
fn content_parse_error(content: &str) -> String {
    parse_error(&with_window(&format!(r#"{{ "content": {content} }}"#)))
}

/// `content` with `key` added at the start of its widget: `"widget": { key, ...`.
fn in_widget(content: &str, key: &str) -> String {
    content.replace(r#""widget": { "#, &format!(r#""widget": {{ {key}, "#))
}

/// `content` with `key` added to the view, beside its widget.
fn on_view(content: &str, key: &str) -> String {
    content.replace(r#""widget""#, &format!(r#"{key}, "widget""#))
}

/// Scenario "Table sans données".
#[test]
fn table_without_data() {
    let without_data = TABLE_CONTENT.replace(r#", "data": "/annuaire/personnes""#, "");
    let message = content_parse_error(&without_data);
    assert!(message.contains("`data`"), "{message}");
}

/// Scenarios "Vue vide avec des données", "Vue formulaire avec des données" and "Données sur
/// la vue".
#[test]
fn data_beside_a_table() {
    let data = r#""data": "/annuaire/personnes""#;
    for content in [
        in_widget(EMPTY_CONTENT, data),
        in_widget(FORM_CONTENT, data),
    ] {
        let message = content_parse_error(&split("", &[TABLE_CONTENT, &content]));
        assert!(message.contains("`data`"), "{message}");
    }
    // As in the format 0.6: the data on the view, beside a table without data.
    let without_data = TABLE_CONTENT.replace(r#", "data": "/annuaire/personnes""#, "");
    let message = content_parse_error(&on_view(&without_data, data));
    assert!(message.contains("`data`"), "{message}");
}

/// Scenarios "Formulaire qui envoie", "Widget vide qui reçoit" and "Canal déclaré sur la vue".
#[test]
fn channels_according_to_the_widget() {
    let send = r#""send": "personne""#;
    let message = content_parse_error(&split("", &[TABLE_CONTENT, &in_widget(FORM_CONTENT, send)]));
    assert!(message.contains("`send`"), "{message}");
    let receive = r#""receive": ["personne"]"#;
    let message = content_parse_error(&split(
        "",
        &[TABLE_CONTENT, &in_widget(EMPTY_CONTENT, receive)],
    ));
    assert!(message.contains("`receive`"), "{message}");
    let message = content_parse_error(&on_view(TABLE_CONTENT, send));
    assert!(message.contains("`send`"), "{message}");
}

/// A key refused in a widget is reported at a line of the object of this widget: serde reads
/// the whole widget before `_type_` (design.md, Risks).
#[test]
fn refused_key_reported_in_its_widget() {
    let content = r#"{ "_type_": "View", "id": "proprietes",
        "widget": {
            "_type_": "Form",
            "send": "personne",
            "class": "Personne"
        } }"#;
    let text = with_window(&format!(
        r#"{{ "content": {} }}"#,
        split("", &[TABLE_CONTENT, content])
    ));
    let line_of = |needle: &str| {
        let at = text.find(needle).expect(needle);
        text[..at].matches('\n').count() + 1
    };
    let first = line_of(r#""widget": {"#);
    let last = line_of(r#""class": "Personne""#) + 1;
    let JsonError { line, message, .. } = json_error(&text);
    assert!(message.contains("`send`"), "{message}");
    assert!(
        (first..=last).contains(&line),
        "line {line}, widget {first} to {last}"
    );
}

/// Scenario "Split d'un seul enfant", and a split without children.
#[test]
fn split_with_one_child() {
    let errors = content_errors(&split("", &[TABLE_CONTENT]));
    assert_eq!(
        errors,
        [ConfigError::SplitChildren {
            split: "principal".into(),
            count: 1
        }]
    );
    let message = errors[0].to_string();
    assert!(
        message.contains("`principal`") && message.contains("`children`"),
        "{message}"
    );
    assert_eq!(
        content_errors(&split("", &[])),
        [ConfigError::SplitChildren {
            split: "principal".into(),
            count: 0
        }]
    );
}

/// Scenario "Direction inconnue", and a missing direction.
#[test]
fn unknown_direction() {
    let diagonal = split("", &[TABLE_CONTENT, EMPTY_CONTENT]).replace("horizontal", "diagonal");
    let message = parse_error(&with_window(&format!(r#"{{ "content": {diagonal} }}"#)));
    assert!(message.contains("diagonal"), "{message}");
    let missing =
        split("", &[TABLE_CONTENT, EMPTY_CONTENT]).replace(r#""direction": "horizontal","#, "");
    let message = parse_error(&with_window(&format!(r#"{{ "content": {missing} }}"#)));
    assert!(message.contains("`direction`"), "{message}");
}

/// Scenario "Nombre de poids faux".
#[test]
fn wrong_weight_count() {
    let errors = content_errors(&split(
        r#""weights": [50, 30, 20],"#,
        &[TABLE_CONTENT, EMPTY_CONTENT],
    ));
    assert_eq!(
        errors,
        [ConfigError::SplitWeightCount {
            split: "principal".into(),
            children: 2,
            weights: 3
        }]
    );
    let message = errors[0].to_string();
    assert!(
        message.contains("`principal`") && message.contains("`weights`"),
        "{message}"
    );
}

/// Scenario "Poids nul", and a negative weight.
#[test]
fn zero_weight() {
    let errors = content_errors(&split(
        r#""weights": [100, 0],"#,
        &[TABLE_CONTENT, EMPTY_CONTENT],
    ));
    assert_eq!(
        errors,
        [ConfigError::SplitWeightValue {
            split: "principal".into(),
            index: 1
        }]
    );
    let message = errors[0].to_string();
    assert!(
        message.contains("`principal`") && message.contains("`weights`"),
        "{message}"
    );
    assert_eq!(
        content_errors(&split(
            r#""weights": [-1, 2],"#,
            &[TABLE_CONTENT, EMPTY_CONTENT]
        )),
        [ConfigError::SplitWeightValue {
            split: "principal".into(),
            index: 0
        }]
    );
}

/// Scenario "Poids absents": equal weights.
#[test]
fn split_without_weights() {
    let checked = with_content(&split("", &[TABLE_CONTENT, EMPTY_CONTENT]))
        .check(&directory_model())
        .expect("check");
    let CheckedContent::Split(split) = &checked.window.content else {
        panic!("a split")
    };
    assert_eq!(split.weights, [1.0, 1.0]);
}

/// Scenario "Deux vues de même identifiant", at two depths.
#[test]
fn two_views_with_the_same_identifier() {
    let errors = content_errors(&split("", &[TABLE_CONTENT, TABLE_CONTENT]));
    assert_eq!(
        errors,
        [ConfigError::DuplicateContentId {
            id: "personnes".into()
        }]
    );
    assert!(
        errors[0].to_string().contains("`personnes`"),
        "{}",
        errors[0]
    );
    let inner = split("", &[EMPTY_CONTENT, TABLE_CONTENT]).replace("principal", "droite");
    assert_eq!(
        content_errors(&split("", &[TABLE_CONTENT, &inner])),
        [ConfigError::DuplicateContentId {
            id: "personnes".into()
        }]
    );
}

/// Scenario "Une vue et un split de même identifiant".
#[test]
fn view_and_split_with_the_same_identifier() {
    let view = TABLE_CONTENT.replace(r#""id": "personnes""#, r#""id": "principal""#);
    let errors = content_errors(&split("", &[&view, EMPTY_CONTENT]));
    assert_eq!(
        errors,
        [ConfigError::DuplicateContentId {
            id: "principal".into()
        }]
    );
    assert!(
        errors[0].to_string().contains("`principal`"),
        "{}",
        errors[0]
    );
}

/// Scenario "Vue table dans un split imbriqué", with the errors of the whole tree gathered.
#[test]
fn table_view_in_a_nested_split() {
    let wrong = |id: &str, data: &str| {
        TABLE_CONTENT
            .replace(r#""id": "personnes""#, &format!(r#""id": "{id}""#))
            .replace("/annuaire/personnes", data)
    };
    let inner = split("", &[&wrong("b", "/annuaire/persones"), EMPTY_CONTENT])
        .replace("principal", "droite")
        .replace("horizontal", "vertical");
    let errors = content_errors(&split(
        r#""weights": [1, 0],"#,
        &[&wrong("a", "/annuaire"), &inner],
    ));
    assert_eq!(
        errors,
        [
            ConfigError::SplitWeightValue {
                split: "principal".into(),
                index: 1
            },
            ConfigError::DataNotList {
                view: "a".into(),
                segment: "annuaire".into()
            },
            ConfigError::UnknownDataSegment {
                view: "b".into(),
                segment: "persones".into(),
                class: "Annuaire".into()
            }
        ]
    );
    let message = errors[2].to_string();
    assert!(
        message.contains("`b`") && message.contains("`persones`"),
        "{message}"
    );
}

/// `VALID` with the given presentations.
fn with_presentations(presentations: &str) -> AppFile {
    let text = VALID.replace(
        r#""languages""#,
        &format!(r#""presentations": {presentations}, "languages""#),
    );
    AppFile::parse(&text).unwrap_or_else(|e| panic!("{e}\n{text}"))
}

/// The errors of `VALID` with the given presentations, against the directory model.
fn presentation_errors(presentations: &str) -> Vec<ConfigError> {
    check_errors(&with_presentations(presentations), &directory_model())
}

/// A presentation of `Personne` with the given columns and sort.
fn person_table(columns: &str, sort: &str) -> String {
    format!(r#"[ {{ "class": "Personne", "table": {{ "columns": {columns}, "sort": {sort} }} }} ]"#)
}

/// Scenario "Classe inconnue".
#[test]
fn presentation_of_an_unknown_class() {
    let errors = presentation_errors(r#"[ { "class": "Persone" } ]"#);
    assert_eq!(
        errors,
        [ConfigError::UnknownPresentationClass {
            class: "Persone".into()
        }]
    );
    assert!(errors[0].to_string().contains("Persone"));
}

/// Scenario "Deux présentations pour une classe".
#[test]
fn two_presentations_of_a_class() {
    let errors = presentation_errors(r#"[ { "class": "Personne" }, { "class": "Personne" } ]"#);
    assert_eq!(
        errors,
        [ConfigError::DuplicatePresentation {
            class: "Personne".into()
        }]
    );
    assert!(errors[0].to_string().contains("Personne"));
}

/// A presentation without table is valid: its columns will be deduced from the model.
#[test]
fn presentation_without_table() {
    let model = directory_model();
    let checked = with_presentations(r#"[ { "class": "Personne" } ]"#)
        .check(&model)
        .expect("check");
    let personne = model.class_id("Personne").expect("Personne");
    assert_eq!(checked.presentations()[&personne].table, None);
}

/// Scenario "Attribut inconnu".
#[test]
fn column_of_an_unknown_attribute() {
    let errors = presentation_errors(&person_table(r#"[ { "path": "prenon" } ]"#, "[]"));
    assert_eq!(
        errors,
        [ConfigError::UnknownColumn {
            class: "Personne".into(),
            path: "prenon".into()
        }]
    );
    let message = errors[0].to_string();
    assert!(
        message.contains("Personne") && message.contains("prenon"),
        "{message}"
    );
}

/// Scenario "Colonne en double", an empty table and a width out of range.
#[test]
fn wrong_columns() {
    let errors = presentation_errors(&person_table(
        r#"[ { "path": "nom" }, { "path": "nom" } ]"#,
        "[]",
    ));
    assert_eq!(
        errors,
        [ConfigError::DuplicateColumn {
            class: "Personne".into(),
            path: "nom".into()
        }]
    );
    assert!(errors[0].to_string().contains("nom"));
    assert_eq!(
        presentation_errors(&person_table("[]", "[]")),
        [ConfigError::NoColumn {
            class: "Personne".into()
        }]
    );
    assert_eq!(
        presentation_errors(&person_table(r#"[ { "path": "nom", "width": 10 } ]"#, "[]")),
        [ConfigError::ColumnWidth {
            class: "Personne".into(),
            path: "nom".into(),
            width: 10
        }]
    );
}

/// An inherited attribute can be a column of a subclass.
#[test]
fn column_of_an_inherited_attribute() {
    let model = compile(INHERITED_MODEL);
    let checked = with_presentations(
        r#"[ { "class": "Employe", "table": {
               "columns": [ { "path": "nom" }, { "path": "matricule" } ] } } ]"#,
    )
    .check(&model)
    .expect("check");
    let employe = model.class_id("Employe").expect("Employe");
    let personne = model.class_id("Personne").expect("Personne");
    let columns = &checked.presentations()[&employe]
        .table
        .as_ref()
        .expect("table")
        .columns;
    assert_eq!(
        columns[0].shown.attribute().expect("attribute").owner(),
        personne
    );
}

/// Scenario "Alignement inconnu".
#[test]
fn unknown_alignment() {
    let text = VALID.replace(
        r#""languages""#,
        &format!(
            r#""presentations": {}, "languages""#,
            person_table(r#"[ { "path": "nom", "align": "middle" } ]"#, "[]")
        ),
    );
    let message = parse_error(&text);
    assert!(message.contains("middle"), "{message}");
}

/// Scenario "Tri sur une colonne absente", and a column twice in the sort.
#[test]
fn sort_on_a_missing_column() {
    let columns = r#"[ { "path": "nom" }, { "path": "prenom" } ]"#;
    let errors = presentation_errors(&person_table(
        columns,
        r#"[ { "path": "date_naissance" } ]"#,
    ));
    assert_eq!(
        errors,
        [ConfigError::UnknownSortColumn {
            class: "Personne".into(),
            path: "date_naissance".into()
        }]
    );
    let message = errors[0].to_string();
    assert!(
        message.contains("Personne") && message.contains("date_naissance"),
        "{message}"
    );
    assert_eq!(
        presentation_errors(&person_table(
            columns,
            r#"[ { "path": "nom" }, { "path": "nom", "order": "desc" } ]"#
        )),
        [ConfigError::DuplicateSort {
            class: "Personne".into(),
            path: "nom".into()
        }]
    );
}

/// Scenario "Sens par défaut", and the descending order.
#[test]
fn default_sort_order() {
    let model = directory_model();
    let checked = with_presentations(&person_table(
        r#"[ { "path": "nom" }, { "path": "prenom" } ]"#,
        r#"[ { "path": "nom" }, { "path": "prenom", "order": "desc" } ]"#,
    ))
    .check(&model)
    .expect("check");
    let personne = model.class_id("Personne").expect("Personne");
    let orders: Vec<SortOrder> = checked.presentations()[&personne]
        .table
        .as_ref()
        .expect("table")
        .sort
        .iter()
        .map(|&(_, order)| order)
        .collect();
    assert_eq!(orders, [SortOrder::Asc, SortOrder::Desc]);
}

/// The error of a column of `Personne` with a format.
fn format_errors(path: &str, format: &str) -> Vec<ConfigError> {
    presentation_errors(&person_table(
        &format!(r#"[ {{ "path": "{path}", "format": "{format}" }} ]"#),
        "[]",
    ))
}

/// Scenario "Format sur un entier" (`value-formats`).
#[test]
fn format_on_an_integer() {
    let errors = format_errors("nombre_enfants", "dd");
    assert_eq!(
        errors,
        [ConfigError::FormatNotDate {
            class: "Personne".into(),
            path: "nombre_enfants".into()
        }]
    );
    assert!(errors[0].to_string().contains("nombre_enfants"));
}

/// Scenarios "Lettre inconnue" and "Heure pour une date" (`value-formats`), when checking the
/// application; a time in the format of a date-time is valid.
#[test]
fn invalid_patterns() {
    let errors = format_errors("date_naissance", "dd/MM/yyyy Q");
    assert!(
        matches!(&errors[..], [ConfigError::InvalidPattern { path, pattern, error: PatternError::UnknownField(run), .. }]
            if path == "date_naissance" && pattern == "dd/MM/yyyy Q" && run == "Q"),
        "{errors:?}"
    );
    let message = errors[0].to_string();
    assert!(
        message.contains("date_naissance") && message.contains("dd/MM/yyyy Q"),
        "{message}"
    );
    let errors = format_errors("date_naissance", "dd/MM/yyyy HH:mm");
    assert!(
        matches!(
            &errors[..],
            [ConfigError::InvalidPattern {
                error: PatternError::TimeInDate(_),
                ..
            }]
        ),
        "{errors:?}"
    );
    assert!(errors[0].to_string().contains("date_naissance"));
    assert!(matches!(
        &format_errors("inscription", "'à HH")[..],
        [ConfigError::InvalidPattern {
            error: PatternError::UnclosedQuote,
            ..
        }]
    ));
    with_presentations(&person_table(
        r#"[ { "path": "inscription", "format": "dd/MM/yyyy HH:mm" } ]"#,
        "[]",
    ))
    .check(&directory_model())
    .expect("a time in the format of a date-time");
}

/// A model where `Employe` inherits from `Personne`.
const INHERITED_MODEL: &str = r#"{ "formatVersion": "0.8", "packages": [ { "name": "p", "classes": [
    { "name": "Racine", "references": [ { "name": "annuaire", "type": "Annuaire" } ] },
    { "name": "Annuaire", "references": [
        { "name": "personnes", "type": "Personne", "upperBound": -1 } ] },
    { "name": "Personne", "attributes": [ { "name": "nom", "type": "String" } ] },
    { "name": "Employe", "superClass": "Personne",
      "attributes": [ { "name": "matricule", "type": "Int" } ] } ] } ] }"#;

/// `VALID` with the given label groups.
fn with_labels(labels: &str) -> AppFile {
    let text = VALID.replace(
        r#""languages": ["fr"]"#,
        &format!(r#""languages": ["fr", "en"], "labels": {labels}"#),
    );
    AppFile::parse(&text).unwrap_or_else(|e| panic!("{e}\n{text}"))
}

/// A group of labels of the language `lang`, with the entries `(key, text)`.
fn group(lang: &str, entries: &[(&str, &str)]) -> String {
    let entries: Vec<String> = entries
        .iter()
        .map(|(key, text)| format!(r#"{{ "key": "{key}", "text": "{text}" }}"#))
        .collect();
    format!(
        r#"{{ "lang": "{lang}", "entries": [ {} ] }}"#,
        entries.join(", ")
    )
}

/// Scenario "Libellés de l'annuaire" (`labels`).
#[test]
fn labels_of_the_directory() {
    let checked = AppFile::parse(&example("annuaire/app.json"))
        .expect("parse")
        .check(&directory_model())
        .expect("check");
    assert_eq!(checked.languages, ["fr", "en"]);
    assert_eq!(checked.labels.text("fr", "Personne.nom"), Some("Nom"));
    assert_eq!(checked.labels.text("en", "Personne.nom"), Some("Last name"));
    assert_eq!(checked.labels.text("de", "Personne.nom"), None);
}

/// Scenario "Libellé d'un littéral" (`labels`): the three forms of keys.
#[test]
fn forms_of_the_keys() {
    let checked = with_labels(&format!(
        "[ {} ]",
        group(
            "fr",
            &[
                ("Personne", "Personne"),
                ("Personne.nom", "Nom"),
                ("SituationFamiliale.MARIE", "Marié(e)")
            ]
        )
    ))
    .check(&directory_model())
    .expect("check");
    assert!(checked.warnings.is_empty(), "{:?}", checked.warnings);
    assert_eq!(
        checked.labels.text("fr", "SituationFamiliale.MARIE"),
        Some("Marié(e)")
    );
    // An inherited attribute, under the key of the subclass.
    let model = compile(INHERITED_MODEL);
    let checked = with_labels(&format!("[ {} ]", group("fr", &[("Employe.nom", "Nom")])))
        .check(&model)
        .expect("check");
    assert!(checked.warnings.is_empty(), "{:?}", checked.warnings);
}

/// Scenario "Faute de frappe" (`labels`): a warning, not an error; and other keys that name
/// nothing. A containment reference (`Annuaire.personnes`) names something: the label of its
/// content field.
#[test]
fn key_that_names_nothing() {
    let checked = with_labels(&format!(
        "[ {} ]",
        group(
            "fr",
            &[
                ("Personne.nmo", "Nom"),
                ("Personn", "x"),
                ("SituationFamiliale.MARIEE", "x"),
                ("SituationFamiliale", "x"),
                ("Annuaire.personnes", "x")
            ]
        )
    ))
    .check(&directory_model())
    .expect("opens");
    let keys: Vec<&str> = checked
        .warnings
        .iter()
        .map(|w| match w {
            ConfigWarning::UnknownLabelKey { lang, key } => {
                assert_eq!(lang, "fr");
                key.as_str()
            }
            other => panic!("{other}"),
        })
        .collect();
    assert_eq!(
        keys,
        [
            "Personne.nmo",
            "Personn",
            "SituationFamiliale.MARIEE",
            "SituationFamiliale",
        ]
    );
    let message = checked.warnings[0].to_string();
    assert!(
        message.contains("Personne.nmo") && message.contains("fr"),
        "{message}"
    );
}

/// Scenario "Doublon" (`labels`).
#[test]
fn duplicate_key() {
    let errors = check_errors(
        &with_labels(&format!(
            "[ {} ]",
            group("fr", &[("Personne.nom", "Nom"), ("Personne.nom", "Nom 2")])
        )),
        &directory_model(),
    );
    assert_eq!(
        errors,
        [ConfigError::DuplicateLabel {
            lang: "fr".into(),
            key: "Personne.nom".into()
        }]
    );
    let message = errors[0].to_string();
    assert!(
        message.contains("Personne.nom") && message.contains("fr"),
        "{message}"
    );
    // The same key in two languages is no duplicate.
    with_labels(&format!(
        "[ {}, {} ]",
        group("fr", &[("Personne.nom", "Nom")]),
        group("en", &[("Personne.nom", "Name")])
    ))
    .check(&directory_model())
    .expect("two languages");
}

/// Scenarios "Langue absente de la liste" and "Deux groupes pour une langue" (`labels`).
#[test]
fn undeclared_language() {
    let errors = check_errors(
        &with_labels(&format!("[ {} ]", group("de", &[("Personne.nom", "Name")]))),
        &directory_model(),
    );
    assert_eq!(
        errors,
        [ConfigError::UndeclaredLabelLanguage { lang: "de".into() }]
    );
    assert!(errors[0].to_string().contains("`de`"));
    let errors = check_errors(
        &with_labels(&format!(
            "[ {}, {} ]",
            group("fr", &[("Personne.nom", "Nom")]),
            // The same key: the group alone is reported, not each of its keys again.
            group(
                "fr",
                &[("Personne.nom", "Nom"), ("Personne.prenom", "Prénom")]
            )
        )),
        &directory_model(),
    );
    assert_eq!(
        errors,
        [ConfigError::DuplicateLabelGroup { lang: "fr".into() }]
    );
    assert!(errors[0].to_string().contains("`fr`"));
}

/// Errors of several sections are all reported.
#[test]
fn errors_of_several_sections() {
    let text = with_languages("[]").replace(
        r#""languages""#,
        r#""presentations": [ { "class": "Persone" } ], "languages""#,
    );
    let errors = check_errors(&AppFile::parse(&text).expect("parse"), &directory_model());
    assert_eq!(
        errors,
        [
            ConfigError::NoLanguage,
            ConfigError::UnknownPresentationClass {
                class: "Persone".into()
            }
        ]
    );
}

/// Scenario "Clé inconnue".
#[test]
fn unknown_key() {
    let text = VALID.replace(r#""sources""#, r#""sourcse""#);
    let message = parse_error(&text);
    assert!(message.contains("sourcse"), "{message}");
    assert!(message.starts_with("line 6, column "), "{message}");
    let JsonErrorKind::UnknownKey { key, expected } = json_error(&text).kind else {
        panic!("{message}")
    };
    assert_eq!(key, "sourcse");
    assert!(expected.contains(&"sources".to_owned()), "{expected:?}");
}

/// Scenario "Liste de fichiers de modèle refusée": `model.files` of format 0.23 is an unknown key.
#[test]
fn list_of_model_files_refused() {
    let text = VALID.replace(r#""file": "m.model.json""#, r#""files": ["m.model.json"]"#);
    assert_ne!(text, VALID);
    let JsonErrorKind::UnknownKey { key, .. } = json_error(&text).kind else {
        panic!("{}", parse_error(&text))
    };
    assert_eq!(key, "files");
}

/// Scenario "Clé obligatoire absente".
#[test]
fn missing_key() {
    let text = VALID.replace(r#", "target": "/""#, "");
    let message = parse_error(&text);
    assert!(message.contains("`target`"), "{message}");
    assert!(message.starts_with("line "), "{message}");
    assert_eq!(
        json_error(&text).kind,
        JsonErrorKind::MissingKey {
            key: "target".into()
        }
    );
}

/// Scenario "Format de source inconnu".
#[test]
fn unknown_source_format() {
    let text = VALID.replace(r#""format": "json""#, r#""format": "xml""#);
    let message = parse_error(&text);
    assert!(message.contains("xml"), "{message}");
    assert_eq!(
        json_error(&text).kind,
        JsonErrorKind::UnknownValue {
            value: "xml".into(),
            expected: vec!["json".into()]
        }
    );
}

/// Malformed JSON, and a value of the wrong type.
#[test]
fn malformed_file() {
    let error = AppFile::parse(r#"{ "formatVersion": "0.25", "id": "#).expect_err("truncated");
    assert!(
        matches!(error, ConfigError::Syntax(JsonError { line: 1, .. })),
        "{error}"
    );
    let message = parse_error(&VALID.replace(r#""id": "a""#, r#""id": 3"#));
    assert!(message.starts_with("line 3, column "), "{message}");
}

/// Requirement "Source en lecture seule déclarée": `false` by default, read and checked.
#[test]
fn read_only_source() {
    let app = AppFile::parse(VALID).expect("parse");
    assert!(!app.sources[0].as_file().expect("a file source").read_only);
    let read_only = VALID.replace(r#""target": "/" }"#, r#""target": "/", "readOnly": true }"#);
    let app = AppFile::parse(&read_only).expect("parse");
    assert!(app.sources[0].as_file().expect("a file source").read_only);
    let checked = app.check(&directory_model()).expect("check");
    assert!(checked.sources[0].read_only);
}

/// Scenario "Source sans fichier" (`app-config`): `file` is optional, and so is `label`.
#[test]
fn source_without_file() {
    let text = VALID.replace(r#""file": "s.json", "#, "");
    let app = AppFile::parse(&text).expect("parse");
    assert_eq!(app.sources[0].as_file().expect("a file source").file, None);
    assert_eq!(app.sources[0].as_file().expect("a file source").label, None);
    let checked = app.check(&directory_model()).expect("check");
    assert_eq!(checked.sources[0].file, None);
    assert_eq!(checked.sources[0].label, None);
}

/// Requirement "Genre d'une source": scenarios "Source sans genre" and "Genre inconnu".
#[test]
fn kind_of_a_source() {
    let message = parse_error(&VALID.replace(r#""_type_": "File", "id": "s""#, r#""id": "s""#));
    assert!(message.contains("_type_"), "{message}");
    let message = parse_error(&VALID.replace(
        r#""_type_": "File", "id": "s""#,
        r#""_type_": "Rest", "id": "s""#,
    ));
    assert!(message.contains("Rest"), "{message}");
    let message =
        parse_error(&VALID.replace(r#""target": "/" }"#, r#""target": "/", "url": "x" }"#));
    assert!(message.contains("url"), "{message}");
}

/// Scenario "Valeur qui n'est pas un booléen".
#[test]
fn read_only_must_be_a_boolean() {
    let text = VALID.replace(
        r#""target": "/" }"#,
        r#""target": "/", "readOnly": "oui" }"#,
    );
    // serde_json names the expected type and the position, not the key: the end of the source,
    // read whole before its `_type_` chooses the variant.
    let message = AppFile::parse(&text).expect_err("readOnly").to_string();
    assert!(message.contains("expected a boolean"), "{message}");
    assert!(message.starts_with("line 8, column "), "{message}");
}

/// Scenario "Ancienne version".
#[test]
fn old_version() {
    let error = AppFile::parse(&VALID.replace("\"0.25\"", "\"0.24\"")).expect_err("0.24");
    assert_eq!(
        error,
        ConfigError::Version {
            found: "0.24".into()
        }
    );
    let message = error.to_string();
    assert!(
        message.contains("`0.24`") && message.contains("`0.25`"),
        "{message}"
    );
}

/// A real `app.json` of format 0.9, which names its schema, is refused for its version, not
/// for its key `$schema`.
#[test]
fn file_of_format_0_9_is_refused_for_its_version() {
    let old = VALID.replace("\"0.25\"", "\"0.9\"").replacen(
        '{',
        r#"{ "$schema": "../../schemas/app.schema.json","#,
        1,
    );
    assert_eq!(
        AppFile::parse(&old),
        Err(ConfigError::Version {
            found: "0.9".into()
        })
    );
}

/// Scenario "Clé `$schema` refusée".
#[test]
fn schema_key_is_refused() {
    let with_schema = VALID.replacen('{', r#"{ "$schema": "../../schemas/app.schema.json","#, 1);
    let message = parse_error(&with_schema);
    assert!(message.contains("`$schema`"), "{message}");
}

// --- Checking against the model ---

/// Scenario "Racine introuvable".
#[test]
fn unknown_root() {
    let errors = check_errors(&app("Racinne", &[]), &directory_model());
    assert_eq!(
        errors,
        [ConfigError::UnknownRoot {
            class: "Racinne".into()
        }]
    );
    assert!(errors[0].to_string().contains("Racinne"));
}

/// Scenario "Racine abstraite".
#[test]
fn abstract_root() {
    let errors = check_errors(&app("Equipement", &[]), &network_model());
    assert_eq!(
        errors,
        [ConfigError::AbstractRoot {
            class: "Equipement".into()
        }]
    );
    assert!(errors[0].to_string().contains("Equipement"));
}

/// Scenario "Segment inconnu".
#[test]
fn unknown_segment() {
    let errors = check_errors(
        &app("Racine", &[("personnes", "/annuaire/persones")]),
        &directory_model(),
    );
    assert_eq!(
        errors,
        [ConfigError::UnknownSegment {
            source: "personnes".into(),
            segment: "persones".into(),
            class: "Annuaire".into()
        }]
    );
    let message = errors[0].to_string();
    for part in ["personnes", "persones", "Annuaire"] {
        assert!(message.contains(part), "{part}: {message}");
    }
}

/// Scenario "Segment intermédiaire multiple".
#[test]
fn list_traversed() {
    let errors = check_errors(
        &app("Reseau", &[("s", "/stations/equipements")]),
        &network_model(),
    );
    assert_eq!(
        errors,
        [ConfigError::ListTraversed {
            source: "s".into(),
            segment: "stations".into(),
            class: "Reseau".into()
        }]
    );
    assert!(errors[0].to_string().contains("is a list"), "{}", errors[0]);
}

/// A small model: a root with a single reference to an abstract class, and two classes that
/// each have a reference named `items`.
const SMALL_MODEL: &str = r#"{
  "formatVersion": "0.8",
  "packages": [ { "name": "p", "classes": [
    { "name": "Racine", "references": [
      { "name": "forme", "type": "Forme", "upperBound": 1 },
      { "name": "a", "type": "A", "upperBound": 1 },
      { "name": "b", "type": "B", "upperBound": 1 } ] },
    { "name": "Forme", "abstract": true, "references": [
      { "name": "sommets", "type": "Point", "upperBound": -1 } ] },
    { "name": "Cercle", "superClass": "Forme", "references": [
      { "name": "points", "type": "Point", "upperBound": -1 } ] },
    { "name": "A", "references": [ { "name": "items", "type": "Point", "upperBound": -1 } ] },
    { "name": "B", "references": [ { "name": "items", "type": "Point", "upperBound": -1 } ] },
    { "name": "Point" }
  ] } ]
}"#;

/// Scenario "Segment intermédiaire de type abstrait".
#[test]
fn abstract_class_traversed() {
    let errors = check_errors(
        &app_with("Racine", "/a/items", &[("s", "/forme/points")]),
        &compile(SMALL_MODEL),
    );
    assert_eq!(
        errors,
        [ConfigError::AbstractTraversed {
            source: "s".into(),
            segment: "forme".into(),
            class: "Forme".into()
        }]
    );
    let message = errors[0].to_string();
    assert!(
        message.contains("forme") && message.contains("Forme"),
        "{message}"
    );
    // The abstract single reference may be the branch itself: its object gives its class.
    let checked = app_with("Racine", "/a/items", &[("s", "/forme")])
        .check(&compile(SMALL_MODEL))
        .expect("abstract branch");
    assert!(!checked.sources[0].target.shape.many);
}

/// Scenario "Cible à la racine".
#[test]
fn target_at_the_root() {
    let model = network_model();
    let checked: CheckedApp = app("Reseau", &[("tout", "/")])
        .check(&model)
        .expect("check");
    let target = &checked.sources[0].target;
    assert!(target.refs.is_empty());
    assert_eq!(
        target.shape,
        Shape::root(model.class_id("Reseau").expect("Reseau"))
    );
    assert_eq!(target.data_path(&model), DataPath::default());
}

/// Targets that are not paths of names.
#[test]
fn invalid_targets() {
    for target in ["", "stations", "/stations/", "//stations"] {
        let errors = check_errors(&app("Reseau", &[("s", target)]), &network_model());
        assert_eq!(
            errors,
            [ConfigError::InvalidTarget {
                source: "s".into(),
                target: target.into()
            }],
            "{target}"
        );
    }
}

/// Scenario "Même branche".
#[test]
fn same_branch() {
    let errors = check_errors(
        &app("Reseau", &[("s1", "/stations"), ("s2", "/stations")]),
        &network_model(),
    );
    assert_eq!(
        errors,
        [ConfigError::SourceConflict {
            first: "s1".into(),
            second: "s2".into()
        }]
    );
    let message = errors[0].to_string();
    assert!(
        message.contains("s1") && message.contains("s2"),
        "{message}"
    );
}

/// Scenario "Branches imbriquées", in both orders, and the root that excludes any other
/// source.
#[test]
fn nested_branches() {
    let model = directory_model();
    for sources in [
        [("a", "/annuaire"), ("p", "/annuaire/personnes")],
        [("p", "/annuaire/personnes"), ("a", "/annuaire")],
        [("p", "/annuaire/personnes"), ("a", "/")],
    ] {
        let errors = check_errors(&app("Racine", &sources), &model);
        assert_eq!(
            errors,
            [ConfigError::SourceConflict {
                first: sources[0].0.into(),
                second: sources[1].0.into()
            }],
            "{sources:?}"
        );
    }
}

/// Scenario "Deux branches distinctes", and two references of the same name in two classes.
#[test]
fn distinct_branches() {
    let checked = app("Reseau", &[("s", "/stations"), ("z", "/zones")])
        .check(&network_model())
        .expect("distinct");
    assert_eq!(checked.sources.len(), 2);
    app_with(
        "Racine",
        "/a/items",
        &[("a", "/a/items"), ("b", "/b/items")],
    )
    .check(&compile(SMALL_MODEL))
    .expect("same names, other classes");
}

/// Scenario "Identifiant en double": reported once, even for three sources.
#[test]
fn duplicate_identifier() {
    let errors = check_errors(
        &app(
            "Reseau",
            &[
                ("personnes", "/stations"),
                ("personnes", "/zones"),
                ("personnes", "/nom"),
            ],
        ),
        &network_model(),
    );
    assert_eq!(
        errors[0],
        ConfigError::DuplicateSource {
            id: "personnes".into()
        }
    );
    assert!(errors[0].to_string().contains("personnes"));
    assert_eq!(
        errors
            .iter()
            .filter(|e| matches!(e, ConfigError::DuplicateSource { .. }))
            .count(),
        1,
        "{errors:?}"
    );
}

/// Scenario "Deux cibles fautives".
#[test]
fn two_wrong_targets() {
    let errors = check_errors(
        &app("Reseau", &[("s", "/statoins"), ("z", "/zonse")]),
        &network_model(),
    );
    let sources: Vec<&str> = errors
        .iter()
        .map(|e| match e {
            ConfigError::UnknownSegment { source, .. } => source.as_str(),
            other => panic!("{other}"),
        })
        .collect();
    assert_eq!(sources, ["s", "z"]);
}

// --- Forms ---

/// A presentation of `Personne` with a form of the given elements; `columns` is put before them
/// (`"columns": [...], `, or empty).
fn person_form(columns: &str, elements: &str) -> String {
    format!(r#"[ {{ "class": "Personne", "form": {{ {columns} "elements": [ {elements} ] }} }} ]"#)
}

/// The form of `Personne` of the application `VALID` with the given form, checked.
fn checked_form(columns: &str, elements: &str) -> CheckedGrid {
    let model = directory_model();
    let checked = with_presentations(&person_form(columns, elements))
        .check(&model)
        .unwrap_or_else(|e| panic!("{e:?}"));
    let personne = model.class_id("Personne").expect("Personne");
    checked.presentations()[&personne]
        .form
        .clone()
        .expect("form")
}

/// The errors of the application `VALID` with the given form.
fn form_errors(columns: &str, elements: &str) -> Vec<ConfigError> {
    presentation_errors(&person_form(columns, elements))
}

/// The error of reading the application `VALID` with the given form, as displayed.
fn form_parse_error(elements: &str) -> String {
    let text = VALID.replace(
        r#""languages""#,
        &format!(
            r#""presentations": {}, "languages""#,
            person_form("", elements)
        ),
    );
    parse_error(&text)
}

const FIELD_NOM: &str = r#"{ "_type_": "Field", "path": "nom" }"#;

/// Scenario "Présentation avec formulaire seul".
#[test]
fn presentation_with_a_form_only() {
    let model = directory_model();
    let checked = with_presentations(&person_form("", FIELD_NOM))
        .check(&model)
        .expect("check");
    let personne = model.class_id("Personne").expect("Personne");
    let presentation = &checked.presentations()[&personne];
    assert_eq!(presentation.table, None);
    assert!(presentation.form.is_some());
}

/// Scenario "Formulaire de l'annuaire".
#[test]
fn form_of_the_directory() {
    let app = AppFile::parse(&example("annuaire/app.json")).expect("parse");
    let person = app.presentations.iter().find(|p| p.class == "Personne");
    let form = person.and_then(|p| p.form.as_ref()).expect("form");
    let kinds: Vec<&str> = form
        .elements
        .iter()
        .map(|element| match element {
            Element::Field(_) => "Field",
            Element::Group(_) => "Group",
            Element::Separator(_) => "Separator",
            Element::Text(_) => "Text",
        })
        .collect();
    assert_eq!(
        kinds,
        [
            "Group",
            "Field",
            "Field",
            "Field",
            "Field",
            "Field",
            "Separator",
            "Field"
        ]
    );
    let Element::Group(group) = &form.elements[0] else {
        panic!("a group")
    };
    assert_eq!(group.label.as_deref(), Some("Personne.identite"));
    assert_eq!(group.elements.len(), 3);
    let Element::Field(notes) = &form.elements[7] else {
        panic!("a field")
    };
    assert_eq!(notes.path, "notes");

    let model = directory_model();
    let checked = app.check(&model).expect("check");
    let personne = model.class_id("Personne").expect("Personne");
    let grid = checked.presentations()[&personne]
        .form
        .as_ref()
        .expect("form");
    let CheckedElement::Field(notes) = &grid.elements[7] else {
        panic!("a field")
    };
    assert_eq!(notes.widget, CheckedWidget::TextArea { rows: 5 });
    assert_eq!(notes.label_cell.span, 2);
    assert_eq!(
        notes.cell,
        CheckedCell {
            span: 2,
            new_row: true
        }
    );
}

/// Scenario "Élément inconnu", and an unknown widget of a field.
#[test]
fn unknown_element() {
    let message = form_parse_error(r#"{ "_type_": "Button" }"#);
    assert!(message.contains("Button"), "{message}");
    let message = form_parse_error(
        r#"{ "_type_": "Field", "path": "nom", "widget": { "_type_": "Slider" } }"#,
    );
    assert!(message.contains("Slider"), "{message}");
    // A key of too many in an element, a cell and a widget.
    for element in [
        r#"{ "_type_": "Separator", "titre": "x" }"#,
        r#"{ "_type_": "Separator", "cell": { "rowSpan": 2 } }"#,
        r#"{ "_type_": "Field", "path": "nom", "widget": { "_type_": "TextField", "rows": 2 } }"#,
    ] {
        let message = form_parse_error(element);
        assert!(message.contains("unknown field"), "{element}: {message}");
    }
}

/// Scenarios "Champ sans attribut" and "Champ minimal".
#[test]
fn keys_of_a_field() {
    let message = form_parse_error(r#"{ "_type_": "Field" }"#);
    assert!(message.contains("`path`"), "{message}");
    let app = with_presentations(&person_form("", FIELD_NOM));
    let form = app.presentations[0].form.as_ref().expect("form");
    let Element::Field(field) = &form.elements[0] else {
        panic!("a field")
    };
    assert_eq!(
        field,
        &FieldDef {
            path: "nom".into(),
            widget: None,
            label: None,
            label_cell: None,
            cell: None,
            visible: None
        }
    );
}

/// Scenarios "Groupe imbriqué" and "Texte sans clé"; a group without elements, a separator.
#[test]
fn keys_of_a_group_a_separator_and_a_text() {
    let nested = format!(
        r#"{{ "_type_": "Group", "elements": [ {FIELD_NOM},
             {{ "_type_": "Group", "label": "Personne.adresse", "elements": [ {FIELD_NOM} ] }} ] }}"#
    );
    let grid = checked_form("", &nested);
    let CheckedElement::Group { label, grid, .. } = &grid.elements[0] else {
        panic!("a group")
    };
    assert_eq!(label, &None);
    assert!(matches!(grid.elements[0], CheckedElement::Field(_)));
    let CheckedElement::Group { label, grid, .. } = &grid.elements[1] else {
        panic!("a group in the group")
    };
    assert_eq!(label.as_deref(), Some("Personne.adresse"));
    assert_eq!(grid.elements.len(), 1);

    let message = form_parse_error(r#"{ "_type_": "Text" }"#);
    assert!(message.contains("`label`"), "{message}");
    let grid = checked_form(
        "",
        r#"{ "_type_": "Group" }, { "_type_": "Separator" },
           { "_type_": "Text", "label": "Personne.aide" }"#,
    );
    let CheckedElement::Group { grid: inner, .. } = &grid.elements[0] else {
        panic!("a group")
    };
    assert!(inner.elements.is_empty());
    assert_eq!(
        grid.elements[2],
        CheckedElement::Text {
            label: "Personne.aide".into(),
            cell: CheckedCell::ONE,
            visible: None
        }
    );
}

/// Scenarios "Grille par défaut", "Grille vide" and "Poids négatif"; the default spans.
#[test]
fn grid_of_a_form() {
    let grid = checked_form(
        "",
        r#"{ "_type_": "Group" }, { "_type_": "Separator" }, { "_type_": "Field", "path": "nom" }"#,
    );
    assert_eq!(grid.grow, [0.0, 1.0]);
    let full_row = CheckedCell {
        span: 2,
        new_row: false,
    };
    let CheckedElement::Group {
        grid: inner, cell, ..
    } = &grid.elements[0]
    else {
        panic!("a group")
    };
    assert_eq!((inner.grow.as_slice(), *cell), (&[0.0, 1.0][..], full_row));
    assert_eq!(
        grid.elements[1],
        CheckedElement::Separator {
            cell: full_row,
            visible: None
        }
    );
    let CheckedElement::Field(field) = &grid.elements[2] else {
        panic!("a field")
    };
    assert_eq!(
        (field.label_cell, field.cell),
        (CheckedCell::ONE, CheckedCell::ONE)
    );
    // A separator takes the whole row of a grid of four columns.
    let grid = checked_form(
        r#""columns": [ {}, { "grow": 1 }, {}, { "grow": 2.5 } ],"#,
        r#"{ "_type_": "Separator" }"#,
    );
    assert_eq!(grid.grow, [0.0, 1.0, 0.0, 2.5]);
    assert_eq!(
        grid.elements[0],
        CheckedElement::Separator {
            cell: CheckedCell {
                span: 4,
                new_row: false
            },
            visible: None
        }
    );

    let errors = form_errors(r#""columns": [],"#, FIELD_NOM);
    assert_eq!(
        errors,
        [ConfigError::NoGridColumn {
            class: "Personne".into(),
            location: "form".into()
        }]
    );
    assert!(errors[0].to_string().contains("`columns`"), "{}", errors[0]);

    let errors = form_errors(
        "",
        r#"{ "_type_": "Group", "columns": [ {}, { "grow": -1 } ] }"#,
    );
    assert_eq!(
        errors,
        [ConfigError::GrowValue {
            class: "Personne".into(),
            location: "form.elements[0]".into(),
            index: 1
        }]
    );
    assert!(errors[0].to_string().contains("`grow`"), "{}", errors[0]);
    // Finite, but beyond the range of the weights the grid computes with.
    let errors = form_errors(
        "",
        r#"{ "_type_": "Group", "columns": [ {}, { "grow": 1e39 } ] }"#,
    );
    assert!(
        matches!(&errors[..], [ConfigError::GrowValue { index: 1, .. }]),
        "{errors:?}"
    );
}

/// Scenarios "Étendue trop grande" and "Étendue nulle"; the span of a cell within a group.
#[test]
fn span_of_a_cell() {
    let errors = form_errors(
        "",
        r#"{ "_type_": "Field", "path": "nom", "cell": { "span": 3 } }"#,
    );
    assert_eq!(
        errors,
        [ConfigError::SpanOutOfGrid {
            class: "Personne".into(),
            location: "form.elements[0].cell".into(),
            span: 3,
            columns: 2
        }]
    );
    let message = errors[0].to_string();
    assert!(message.contains('3') && message.contains('2'), "{message}");
    let errors = form_errors("", r#"{ "_type_": "Separator", "cell": { "span": 0 } }"#);
    assert!(
        matches!(&errors[..], [ConfigError::SpanOutOfGrid { span: 0, .. }]),
        "{errors:?}"
    );
    assert!(errors[0].to_string().contains("`span`"), "{}", errors[0]);
    // The span of an element is checked against the grid that holds it: three columns in the
    // group, two in the form.
    let grid = checked_form(
        "",
        r#"{ "_type_": "Group", "columns": [ {}, {}, {} ], "elements": [
             { "_type_": "Separator", "cell": { "span": 3 } } ] }"#,
    );
    assert_eq!(grid.elements.len(), 1);
}

/// Scenarios "Attribut inconnu" and "Attribut montré deux fois"; an inherited attribute.
#[test]
fn fields_checked_against_the_model() {
    let errors = form_errors("", r#"{ "_type_": "Field", "path": "prenon" }"#);
    assert_eq!(
        errors,
        [ConfigError::UnknownField {
            class: "Personne".into(),
            location: "form.elements[0]".into(),
            path: "prenon".into()
        }]
    );
    let message = errors[0].to_string();
    assert!(
        message.contains("Personne") && message.contains("prenon"),
        "{message}"
    );
    let grid = checked_form(
        "",
        &format!(r#"{FIELD_NOM}, {{ "_type_": "Group", "elements": [ {FIELD_NOM} ] }}"#),
    );
    assert_eq!(grid.elements.len(), 2);

    let model = compile(INHERITED_MODEL);
    let checked = with_presentations(
        r#"[ { "class": "Employe", "form": { "elements": [
               { "_type_": "Field", "path": "nom" } ] } } ]"#,
    )
    .check(&model)
    .expect("check");
    let employe = model.class_id("Employe").expect("Employe");
    let form = checked.presentations()[&employe]
        .form
        .as_ref()
        .expect("form");
    let CheckedElement::Field(field) = &form.elements[0] else {
        panic!("a field")
    };
    assert_eq!(
        field.shown.attribute().expect("attribute").owner(),
        model.class_id("Personne").expect("Personne")
    );
}

/// A field of `path` with the given widget.
fn field_with(path: &str, widget: &str) -> String {
    format!(r#"{{ "_type_": "Field", "path": "{path}", "widget": {widget} }}"#)
}

/// The widget of the only field of a form of `Personne`, checked.
fn checked_widget(path: &str, widget: &str) -> CheckedWidget {
    match &checked_form("", &field_with(path, widget)).elements[0] {
        CheckedElement::Field(field) => field.widget.clone(),
        other => panic!("a field: {other:?}"),
    }
}

/// Scenarios "Zone de texte", "Nombre de lignes hors limites", "Motif de date invalide" and
/// "Heure dans un champ de date"; the defaults.
#[test]
fn widgets_of_a_field() {
    assert_eq!(
        checked_widget("notes", r#"{ "_type_": "TextArea", "rows": 6 }"#),
        CheckedWidget::TextArea { rows: 6 }
    );
    assert_eq!(
        checked_widget("notes", r#"{ "_type_": "TextArea" }"#),
        CheckedWidget::TextArea { rows: 4 }
    );
    checked_widget("notes", r#"{ "_type_": "TextArea", "rows": 50 }"#);
    for rows in [0, 51] {
        let widget = format!(r#"{{ "_type_": "TextArea", "rows": {rows} }}"#);
        let errors = form_errors("", &field_with("notes", &widget));
        assert_eq!(
            errors,
            [ConfigError::TextAreaRows {
                class: "Personne".into(),
                location: "form.elements[0]".into(),
                rows
            }]
        );
        let message = errors[0].to_string();
        assert!(
            message.contains("`rows`") && message.contains(&rows.to_string()),
            "{message}"
        );
    }

    let errors = form_errors(
        "",
        &field_with(
            "date_naissance",
            r#"{ "_type_": "DateField", "format": "dd/QQ/yyyy" }"#,
        ),
    );
    assert!(
        matches!(&errors[..], [ConfigError::FieldPattern { path, pattern, error, .. }]
            if path == "date_naissance" && pattern == "dd/QQ/yyyy"
                && matches!(**error, PatternError::UnknownField(_))),
        "{errors:?}"
    );
    let message = errors[0].to_string();
    assert!(
        message.contains("date_naissance") && message.contains("dd/QQ/yyyy"),
        "{message}"
    );
    let errors = form_errors(
        "",
        &field_with(
            "date_naissance",
            r#"{ "_type_": "DateField", "format": "dd/MM/yyyy HH:mm" }"#,
        ),
    );
    assert!(
        matches!(
            &errors[..],
            [ConfigError::FieldPattern { error, .. }] if matches!(**error, PatternError::TimeInDate(_))
        ),
        "{errors:?}"
    );
    assert!(errors[0].to_string().contains("date_naissance"));
    // A time in the pattern of a date-time field, and the default patterns.
    assert!(matches!(
        checked_widget(
            "inscription",
            r#"{ "_type_": "DateTimeField", "format": "dd/MM/yyyy HH:mm" }"#
        ),
        CheckedWidget::DateTime(Some(_))
    ));
    assert_eq!(
        checked_widget("date_naissance", r#"{ "_type_": "DateField" }"#),
        CheckedWidget::Date(None)
    );
}

/// Scenarios "Case pour un texte" and "Boutons radio pour un énuméré"; each widget with a type
/// it suits, and the default widgets.
#[test]
fn widget_suits_its_attribute() {
    let errors = form_errors("", &field_with("nom", r#"{ "_type_": "CheckBox" }"#));
    assert_eq!(
        errors,
        [ConfigError::WidgetMismatch {
            class: "Personne".into(),
            location: "form.elements[0]".into(),
            path: "nom".into(),
            widget: "CheckBox",
            attr_type: "String".into()
        }]
    );
    let message = errors[0].to_string();
    for part in ["nom", "CheckBox", "String"] {
        assert!(message.contains(part), "{part}: {message}");
    }
    assert_eq!(
        checked_widget("situation", r#"{ "_type_": "RadioGroup" }"#),
        CheckedWidget::RadioGroup
    );
    for (path, widget) in [
        ("nom", "TextField"),
        ("notes", "TextArea"),
        ("nombre_enfants", "NumberField"),
        ("taille", "NumberField"),
        ("contact_autorise", "CheckBox"),
        ("situation", "ComboBox"),
        ("date_naissance", "DateField"),
        ("inscription", "DateTimeField"),
    ] {
        checked_widget(path, &format!(r#"{{ "_type_": "{widget}" }}"#));
    }
    // A situation in a number field: the name of the enum.
    assert!(matches!(
        &form_errors("", &field_with("situation", r#"{ "_type_": "NumberField" }"#))[..],
        [ConfigError::WidgetMismatch { attr_type, .. }] if attr_type == "SituationFamiliale"
    ));
    // Without widget, the default of the type.
    let grid = checked_form(
        "",
        r#"{ "_type_": "Field", "path": "taille" }, { "_type_": "Field", "path": "situation" }"#,
    );
    let widgets: Vec<&CheckedWidget> = grid
        .elements
        .iter()
        .map(|element| match element {
            CheckedElement::Field(field) => &field.widget,
            other => panic!("a field: {other:?}"),
        })
        .collect();
    assert_eq!(
        widgets,
        [&CheckedWidget::NumberField, &CheckedWidget::ComboBox]
    );
}

/// Scenarios "Erreur dans un groupe" and "Deux erreurs".
#[test]
fn errors_of_a_form_are_located() {
    let errors = form_errors(
        "",
        r#"{ "_type_": "Group", "elements": [
             { "_type_": "Field", "path": "nom" }, { "_type_": "Field", "path": "nom" },
             { "_type_": "Field", "path": "prenon" } ] }"#,
    );
    assert_eq!(
        errors,
        [ConfigError::UnknownField {
            class: "Personne".into(),
            location: "form.elements[0].elements[2]".into(),
            path: "prenon".into()
        }]
    );
    let message = errors[0].to_string();
    for part in ["Personne", "form.elements[0].elements[2]", "prenon"] {
        assert!(message.contains(part), "{part}: {message}");
    }
    let errors = form_errors(
        "",
        r#"{ "_type_": "Field", "path": "x" }, { "_type_": "Separator", "cell": { "span": 5 } }"#,
    );
    assert_eq!(errors.len(), 2, "{errors:?}");
    assert!(matches!(errors[0], ConfigError::UnknownField { .. }));
    assert!(matches!(
        errors[1],
        ConfigError::SpanOutOfGrid {
            span: 5,
            columns: 2,
            ..
        }
    ));
}

/// `VALID` with the given label groups and presentations.
fn with_labels_and_presentations(labels: &str, presentations: &str) -> AppFile {
    let text = VALID.replace(
        r#""languages": ["fr"]"#,
        &format!(
            r#""languages": ["fr", "en"], "labels": {labels}, "presentations": {presentations}"#
        ),
    );
    AppFile::parse(&text).unwrap_or_else(|e| panic!("{e}\n{text}"))
}

/// The keys of the warnings `UnknownLabelKey`.
fn unknown_keys(warnings: &[ConfigWarning]) -> Vec<&str> {
    warnings
        .iter()
        .map(|w| match w {
            ConfigWarning::UnknownLabelKey { key, .. } => key.as_str(),
            other => panic!("{other}"),
        })
        .collect()
}

/// Scenarios "Clé libre d'un formulaire" and "Clé citée par un formulaire" (`labels`): the
/// title of a group, a fixed text and the label of a field may be free keys; a free key that
/// no form cites is still reported.
#[test]
fn free_keys_of_a_form() {
    let labels = format!(
        "[ {} ]",
        group(
            "fr",
            &[
                ("Personne.identite", "Identité"),
                ("Personne.aide", "Aide"),
                ("Personne.nom_usage", "Nom d'usage"),
                ("Personne.libre", "x")
            ]
        )
    );
    let form = person_form(
        "",
        r#"{ "_type_": "Group", "label": "Personne.identite", "elements": [
             { "_type_": "Field", "path": "nom", "label": "Personne.nom_usage" } ] },
           { "_type_": "Text", "label": "Personne.aide" }"#,
    );
    let checked = with_labels_and_presentations(&labels, &form)
        .check(&directory_model())
        .expect("check");
    assert_eq!(unknown_keys(&checked.warnings), ["Personne.libre"]);
    assert_eq!(
        checked.labels.text("fr", "Personne.identite"),
        Some("Identité")
    );

    // The same key, cited by no form: it names nothing.
    let labels = format!("[ {} ]", group("fr", &[("Personne.identite", "Identité")]));
    let checked = with_labels_and_presentations(&labels, &person_form("", FIELD_NOM))
        .check(&directory_model())
        .expect("check");
    assert_eq!(unknown_keys(&checked.warnings), ["Personne.identite"]);
}

/// The labels of the directory: none names nothing, `Personne.identite` included.
#[test]
fn directory_opens_without_label_warning() {
    let checked = AppFile::parse(&example("annuaire/app.json"))
        .expect("parse")
        .check(&directory_model())
        .expect("check");
    assert!(checked.warnings.is_empty(), "{:?}", checked.warnings);
    assert_eq!(
        checked.labels.text("en", "Personne.identite"),
        Some("Identity")
    );
}

/// Scenario "Clé du titre de la fenêtre" (`labels`): the key of the title may be free; the
/// same key, when the window has no title, names nothing.
#[test]
fn free_key_of_the_window_title() {
    let labels = format!("[ {} ]", group("fr", &[("annuaire.titre", "Annuaire")]));
    let text = VALID.replace(
        r#""languages": ["fr"]"#,
        &format!(r#""languages": ["fr", "en"], "labels": {labels}"#),
    );
    let titled = text.replace(
        r#""window": {"#,
        r#""window": { "title": "annuaire.titre","#,
    );
    let checked = AppFile::parse(&titled)
        .expect("parse")
        .check(&directory_model())
        .expect("check");
    assert!(checked.warnings.is_empty(), "{:?}", checked.warnings);
    assert_eq!(checked.window.title.as_deref(), Some("annuaire.titre"));

    let checked = AppFile::parse(&text)
        .expect("parse")
        .check(&directory_model())
        .expect("check");
    assert_eq!(unknown_keys(&checked.warnings), ["annuaire.titre"]);
}

// --- Channels ---

/// The application `VALID` with the given channels, and whose window has the given content.
fn with_channels(channels: &[&str], content: &str) -> AppFile {
    let channels: Vec<String> = channels
        .iter()
        .map(|id| format!(r#"{{ "id": "{id}" }}"#))
        .collect();
    let text = with_window(&format!(r#"{{ "content": {content} }}"#)).replace(
        r#""languages": ["fr"],"#,
        &format!(
            r#""languages": ["fr"], "channels": [ {} ],"#,
            channels.join(", ")
        ),
    );
    AppFile::parse(&text).unwrap_or_else(|e| panic!("{e}\n{text}"))
}

/// The table of the persons, sending on `send` if given, and receiving `receive`.
fn channel_table(id: &str, send: Option<&str>, receive: &[&str]) -> String {
    let send = send.map_or(String::new(), |c| format!(r#", "send": "{c}""#));
    let receive: Vec<String> = receive.iter().map(|c| format!(r#""{c}""#)).collect();
    format!(
        r#"{{ "_type_": "View", "id": "{id}", "widget": {{ "_type_": "Table",
             "data": "/annuaire/personnes"{send}, "receive": [ {} ] }} }}"#,
        receive.join(", ")
    )
}

/// The form of `Personne`, receiving `receive`.
fn channel_form(id: &str, receive: &[&str]) -> String {
    let receive: Vec<String> = receive.iter().map(|c| format!(r#""{c}""#)).collect();
    format!(
        r#"{{ "_type_": "View", "id": "{id}", "widget": {{ "_type_": "Form",
             "class": "Personne", "receive": [ {} ] }} }}"#,
        receive.join(", ")
    )
}

/// Scenario "Canal en double".
#[test]
fn duplicate_channel() {
    let app = with_channels(
        &["personne", "personne", "personne"],
        &split(
            "",
            &[
                &channel_table("personnes", Some("personne"), &[]),
                &channel_form("proprietes", &["personne"]),
            ],
        ),
    );
    let errors = check_errors(&app, &directory_model());
    assert_eq!(
        errors,
        [ConfigError::DuplicateChannel {
            channel: "personne".into()
        }]
    );
    assert!(
        errors[0].to_string().contains("`personne`"),
        "{}",
        errors[0]
    );
}

/// Scenario "Canal du nom d'une vue".
#[test]
fn channel_named_like_a_view() {
    let app = with_channels(
        &["personnes"],
        &split(
            "",
            &[
                &channel_table("personnes", Some("personnes"), &[]),
                &channel_form("proprietes", &["personnes"]),
            ],
        ),
    );
    let checked = app.check(&directory_model()).expect("check");
    assert!(checked.warnings.is_empty(), "{:?}", checked.warnings);
}

/// Scenario "Canal inconnu", for a sent and a received channel.
#[test]
fn unknown_channel() {
    let app = with_channels(
        &["personne"],
        &split(
            "",
            &[
                &channel_table("personnes", Some("persone"), &[]),
                &channel_form("proprietes", &["personne", "personnes"]),
            ],
        ),
    );
    let errors = check_errors(&app, &directory_model());
    assert_eq!(
        errors,
        [
            ConfigError::UnknownChannel {
                view: "personnes".into(),
                channel: "persone".into()
            },
            ConfigError::UnknownChannel {
                view: "proprietes".into(),
                channel: "personnes".into()
            }
        ]
    );
    let message = errors[0].to_string();
    assert!(
        message.contains("`personnes`") && message.contains("`persone`"),
        "{message}"
    );
}

/// Scenario "Canal reçu deux fois".
#[test]
fn channel_received_twice() {
    let app = with_channels(
        &["personne"],
        &split(
            "",
            &[
                &channel_table("personnes", Some("personne"), &[]),
                &channel_form("proprietes", &["personne", "personne", "personne"]),
            ],
        ),
    );
    let errors = check_errors(&app, &directory_model());
    assert_eq!(
        errors,
        [ConfigError::DuplicateReceive {
            view: "proprietes".into(),
            channel: "personne".into()
        }]
    );
    let message = errors[0].to_string();
    assert!(
        message.contains("`proprietes`") && message.contains("`personne`"),
        "{message}"
    );
}

/// Scenarios "Canaux lus" and "Widget sans canal": the routing table, in the order of the
/// channels, then of the window.
#[test]
fn channels_read() {
    let app = with_channels(
        &["c1", "c2"],
        &split(
            "",
            &[
                &channel_table("t", Some("c1"), &["c1", "c2"]),
                &channel_table("u", Some("c2"), &[]),
                &channel_table("sans", None, &[]),
            ],
        ),
    );
    let Content::Split(split) = &app.window.content else {
        panic!("a split")
    };
    let Content::View(t) = &split.children[0] else {
        panic!("a view")
    };
    assert_eq!(t.widget.send(), Some("c1"));
    assert_eq!(t.widget.receive(), ["c1", "c2"]);
    let Content::View(without) = &split.children[2] else {
        panic!("a view")
    };
    assert_eq!(without.widget.send(), None);
    assert!(without.widget.receive().is_empty());

    let checked = app.check(&directory_model()).expect("check");
    assert_eq!(
        checked.channels,
        [
            CheckedChannel {
                id: "c1".into(),
                senders: vec!["t".into()],
                receivers: vec!["t".into()]
            },
            CheckedChannel {
                id: "c2".into(),
                senders: vec!["u".into()],
                receivers: vec!["t".into()]
            }
        ]
    );
    assert!(checked.warnings.is_empty(), "{:?}", checked.warnings);
}

/// Scenarios "Canal sans émetteur", "Canal inutilisé" and "Canal sans récepteur".
#[test]
fn unused_channels() {
    let app = with_channels(
        &["personne", "station", "export"],
        &split(
            "",
            &[
                &channel_table("personnes", Some("export"), &[]),
                &channel_form("proprietes", &["personne"]),
            ],
        ),
    );
    let checked = app.check(&directory_model()).expect("opens");
    assert_eq!(
        checked.warnings,
        [
            ConfigWarning::ChannelWithoutSender {
                channel: "personne".into()
            },
            ConfigWarning::UnusedChannel {
                channel: "station".into()
            }
        ]
    );
    for (warning, channel) in checked.warnings.iter().zip(["`personne`", "`station`"]) {
        assert!(warning.to_string().contains(channel), "{warning}");
    }
}

// --- Trees: the label and the children of a presentation, the tree widget ---

/// A tree view `arbre` with the given widget keys, after `_type_`.
fn tree_content(keys: &str) -> String {
    format!(r#"{{ "_type_": "View", "id": "arbre", "widget": {{ "_type_": "Tree"{keys} }} }}"#)
}

/// The first tree view of a checked application.
fn checked_tree(checked: &CheckedApp) -> &CheckedTreeView {
    checked.window.content.tree_views()[0]
}

/// A split of the given identifier, vertical, with the given children.
fn split_with_id(id: &str, children: &[&str]) -> String {
    format!(
        r#"{{ "_type_": "Split", "id": "{id}", "direction": "vertical",
             "children": [ {} ] }}"#,
        children.join(", ")
    )
}

/// Scenario "Vue arbre".
#[test]
fn tree_view() {
    let app = with_content(&tree_content(r#", "data": "/", "expandLevels": 2"#));
    let Content::View(view) = &app.window.content else {
        panic!("a view")
    };
    assert_eq!(
        view.widget,
        Widget::Tree(TreeWidget {
            data: "/".into(),
            expand_levels: Some(2),
            send: None,
            receive: vec![],
            follow_selection: None,
            context_menu: vec![],
            presentations: None
        })
    );
    let model = directory_model();
    let checked = app.check(&model).expect("check");
    assert_eq!(
        checked.window.content.views()[0],
        &CheckedView::Tree(CheckedTreeView {
            id: "arbre".into(),
            data: vec![],
            class: model.class_id("Racine").expect("Racine"),
            expand_levels: 2,
            follow_selection: None,
            context_menu: vec![],
            set: SetId::DEFAULT
        })
    );
}

/// Scenario "Arbre sans données".
#[test]
fn tree_without_data() {
    let message = content_parse_error(&tree_content(""));
    assert!(message.contains("`data`"), "{message}");
}

/// Scenario "Arbre qui envoie et reçoit".
#[test]
fn tree_sends_and_receives() {
    let tree = tree_content(r#", "data": "/", "send": "personne", "receive": ["personne"]"#);
    let checked = with_channels(&["personne"], &tree)
        .check(&directory_model())
        .expect("check");
    assert_eq!(
        checked.channels,
        [CheckedChannel {
            id: "personne".into(),
            senders: vec!["arbre".into()],
            receivers: vec!["arbre".into()]
        }]
    );
}

/// Scenarios "Départ à la racine" and "Départ sur l'annuaire".
#[test]
fn start_of_a_tree() {
    let model = directory_model();
    let racine = model.class_id("Racine").expect("Racine");
    let annuaire = model.class_id("Annuaire").expect("Annuaire");
    let checked = with_content(&tree_content(r#", "data": "/""#))
        .check(&model)
        .expect("root");
    assert!(checked_tree(&checked).data.is_empty());
    assert_eq!(checked_tree(&checked).class, racine);
    let checked = with_content(&tree_content(r#", "data": "/annuaire""#))
        .check(&model)
        .expect("annuaire");
    let reference = model.class(racine).reference("annuaire").expect("ref");
    assert_eq!(checked_tree(&checked).data, [reference]);
    assert_eq!(checked_tree(&checked).class, annuaire);
}

/// Scenarios "Départ sur une liste" and "Segment inconnu"; a tree view nested in the splits is
/// checked too.
#[test]
fn wrong_start_of_a_tree() {
    let list = tree_content(r#", "data": "/annuaire/personnes""#);
    let errors = content_errors(&split("", &[TABLE_CONTENT, &list]));
    assert_eq!(
        errors,
        [ConfigError::TreeDataList {
            view: "arbre".into(),
            segment: "personnes".into()
        }]
    );
    let message = errors[0].to_string();
    assert!(
        message.contains("`arbre`") && message.contains("`personnes` is a list"),
        "{message}"
    );
    let unknown = tree_content(r#", "data": "/anuaire""#);
    let nested = split(
        "",
        &[
            TABLE_CONTENT,
            &split_with_id("droite", &[EMPTY_CONTENT, &unknown]),
        ],
    );
    let errors = content_errors(&nested);
    assert!(
        matches!(&errors[..], [ConfigError::UnknownDataSegment { view, segment, .. }]
            if view == "arbre" && segment == "anuaire"),
        "{errors:?}"
    );
}

/// Scenarios "Trop de niveaux" and "Valeur par défaut".
#[test]
fn levels_of_a_tree() {
    let errors = content_errors(&tree_content(r#", "data": "/", "expandLevels": 11"#));
    assert_eq!(
        errors,
        [ConfigError::ExpandLevels {
            view: "arbre".into(),
            value: 11
        }]
    );
    let message = errors[0].to_string();
    assert!(
        message.contains("`arbre`") && message.contains("`expandLevels` 11"),
        "{message}"
    );
    let checked = with_content(&tree_content(r#", "data": "/", "expandLevels": 10"#))
        .check(&directory_model())
        .expect("10 levels");
    assert_eq!(checked_tree(&checked).expand_levels, 10);
    let checked = with_content(&tree_content(r#", "data": "/""#))
        .check(&directory_model())
        .expect("default");
    assert_eq!(checked_tree(&checked).expand_levels, 1);
    // Both errors of a tree are reported.
    let errors = content_errors(&tree_content(r#", "data": "/anuaire", "expandLevels": 12"#));
    assert_eq!(errors.len(), 2, "{errors:?}");
}

/// The children of a tree, as paths of reference names.
fn child_paths(model: &Model, tree: Option<&Vec<CheckedTreeChild>>) -> Vec<Vec<String>> {
    tree.expect("tree")
        .iter()
        .map(|child| {
            assert!(!child.inline && child.when.is_none());
            child
                .links
                .iter()
                .map(|&link| model.reference(link).name().to_owned())
                .collect()
        })
        .collect()
}

/// Scenario "Présentation avec arbre seul", and the presentations of the directory.
#[test]
fn presentation_with_a_tree_only() {
    let model = directory_model();
    let checked = with_presentations(
        r#"[ { "class": "Racine", "tree": { "children": [ { "path": "annuaire" } ] } } ]"#,
    )
    .check(&model)
    .expect("check");
    let racine = model.class_id("Racine").expect("Racine");
    let presentation = &checked.presentations()[&racine];
    assert_eq!(
        child_paths(&model, presentation.tree.as_ref()),
        [["annuaire"]]
    );
    assert_eq!(presentation.label, None);
    assert_eq!(presentation.table, None);
    assert_eq!(presentation.form, None);

    let checked = AppFile::parse(&example("annuaire/app.json"))
        .expect("parse")
        .check(&model)
        .expect("check");
    let annuaire = model.class_id("Annuaire").expect("Annuaire");
    let personne = model.class_id("Personne").expect("Personne");
    assert_eq!(
        child_paths(&model, checked.presentations()[&annuaire].tree.as_ref()),
        [["personnes"]]
    );
    assert_eq!(
        checked.tree_children(&model, SetId::DEFAULT, annuaire),
        [model.class(annuaire).reference("personnes").expect("ref")]
    );
    assert_eq!(
        checked.presentations()[&personne].label,
        model
            .class(personne)
            .attribute("nom")
            .map(|attr| CheckedLabel::Value(Shown::Attribute(attr)))
    );
}

/// Scenario "Aucun enfant".
#[test]
fn tree_without_children() {
    let model = directory_model();
    let checked = with_presentations(r#"[ { "class": "Annuaire", "tree": { "children": [] } } ]"#)
        .check(&model)
        .expect("check");
    let annuaire = model.class_id("Annuaire").expect("Annuaire");
    assert_eq!(checked.presentations()[&annuaire].tree, Some(vec![]));
}

/// Scenarios "Référence inconnue", "Attribut cité comme enfant" and "Référence en double".
#[test]
fn wrong_children_of_a_tree() {
    let errors = presentation_errors(
        r#"[ { "class": "Annuaire", "tree": { "children": [ { "path": "personne" } ] } },
             { "class": "Personne", "tree": { "children": [ { "path": "nom" } ] } } ]"#,
    );
    assert_eq!(
        errors,
        [
            ConfigError::UnknownTreeChild {
                class: "Annuaire".into(),
                path: "personne".into(),
                segment: "personne".into(),
                owner: "Annuaire".into()
            },
            ConfigError::UnknownTreeChild {
                class: "Personne".into(),
                path: "nom".into(),
                segment: "nom".into(),
                owner: "Personne".into()
            }
        ]
    );
    let message = errors[0].to_string();
    assert!(
        message.contains("`Annuaire`") && message.contains("`personne`"),
        "{message}"
    );
    let errors = presentation_errors(
        r#"[ { "class": "Annuaire", "tree": { "children": [
               { "path": "personnes" }, { "path": "personnes" } ] } } ]"#,
    );
    assert_eq!(
        errors,
        [ConfigError::DuplicateTreeChild {
            class: "Annuaire".into(),
            path: "personnes".into()
        }]
    );
    let message = errors[0].to_string();
    assert!(
        message.contains("`Annuaire`") && message.contains("`personnes`"),
        "{message}"
    );
}

/// Scenario "Liste avant le dernier maillon", then a path of several links, and a link unknown
/// in the class reached.
#[test]
fn path_of_a_tree_child() {
    let errors = presentation_errors(
        r#"[ { "class": "Racine", "tree": { "children": [
               { "path": "annuaire.personnes.nom" } ] } } ]"#,
    );
    assert_eq!(
        errors,
        [ConfigError::TreeChildList {
            class: "Racine".into(),
            path: "annuaire.personnes.nom".into(),
            segment: "personnes".into()
        }]
    );
    let message = errors[0].to_string();
    assert!(
        message.contains("`Racine`") && message.contains("`annuaire.personnes.nom`"),
        "{message}"
    );

    // No tree view in `VALID`: a path of several links is accepted.
    let model = directory_model();
    let checked = with_presentations(
        r#"[ { "class": "Racine", "tree": { "children": [ { "path": "annuaire.personnes" } ] } } ]"#,
    )
    .check(&model)
    .expect("check");
    let racine = model.class_id("Racine").expect("Racine");
    assert_eq!(
        child_paths(&model, checked.presentations()[&racine].tree.as_ref()),
        [["annuaire", "personnes"]]
    );

    let errors = presentation_errors(
        r#"[ { "class": "Racine", "tree": { "children": [ { "path": "annuaire.personne" } ] } } ]"#,
    );
    assert_eq!(
        errors,
        [ConfigError::UnknownTreeChild {
            class: "Racine".into(),
            path: "annuaire.personne".into(),
            segment: "personne".into(),
            owner: "Annuaire".into()
        }]
    );
}

/// Scenario "Ancienne clé": the key `reference` of a child, as in format 0.20, is refused.
#[test]
fn old_key_of_a_tree_child() {
    let message = AppFile::parse(&VALID.replace(
        r#""languages""#,
        r#""presentations": [ { "class": "Annuaire",
               "tree": { "children": [ { "reference": "personnes" } ] } } ], "languages""#,
    ))
    .expect_err("reference")
    .to_string();
    assert!(message.contains("`reference`"), "{message}");
}

/// Scenarios "Attribut inconnu" and "Attribut booléen" of the label.
#[test]
fn wrong_label() {
    let errors = presentation_errors(
        r#"[ { "class": "Personne", "label": { "path": "nmo" } },
             { "class": "Annuaire", "label": { "path": "nom" } } ]"#,
    );
    assert_eq!(
        errors,
        [
            ConfigError::UnknownLabelAttribute {
                class: "Personne".into(),
                path: "nmo".into()
            },
            ConfigError::UnknownLabelAttribute {
                class: "Annuaire".into(),
                path: "nom".into()
            }
        ]
    );
    let message = errors[0].to_string();
    assert!(
        message.contains("`Personne`") && message.contains("`nmo`"),
        "{message}"
    );
    let errors = presentation_errors(
        r#"[ { "class": "Personne", "label": { "path": "contact_autorise" } } ]"#,
    );
    assert_eq!(
        errors,
        [ConfigError::BooleanLabel {
            class: "Personne".into(),
            path: "contact_autorise".into()
        }]
    );
    let message = errors[0].to_string();
    assert!(
        message.contains("`Personne`") && message.contains("`contact_autorise`"),
        "{message}"
    );
}

/// Scenarios "Libellé sans attribut" and "Attribut et gabarit à la fois".
#[test]
fn label_without_attribute() {
    for label in ["{}", r#"{ "path": "nom", "text": "libelle.personne" }"#] {
        let errors = presentation_errors(&format!(
            r#"[ {{ "class": "Personne", "label": {label} }} ]"#
        ));
        assert_eq!(
            errors,
            [ConfigError::LabelPathOrText {
                class: "Personne".into()
            }],
            "{label}"
        );
        let message = errors[0].to_string();
        assert!(
            message.contains("`Personne`")
                && message.contains("`path`")
                && message.contains("`text`"),
            "{message}"
        );
    }
}

/// `VALID` in French and English, whose presentation of `Personne` has the label template
/// `libelle.personne`, of text `fr` in French and `en` in English (`None`: no text).
fn with_template(fr: Option<&str>, en: Option<&str>) -> AppFile {
    let group_of = |lang: &str, text: Option<&str>| match text {
        Some(text) => group(lang, &[("libelle.personne", text)]),
        None => group(lang, &[]),
    };
    let mut app = with_labels(&format!(
        "[ {}, {} ]",
        group_of("fr", fr),
        group_of("en", en)
    ));
    app.presentations = with_presentations(
        r#"[ { "class": "Personne", "label": { "text": "libelle.personne" } } ]"#,
    )
    .presentations;
    app
}

/// The errors of the check of [`with_template`], against the model of the directory.
fn template_errors(fr: Option<&str>, en: Option<&str>) -> Vec<ConfigError> {
    check_errors(&with_template(fr, en), &directory_model())
}

/// Scenario "Gabarit valide", and the template part of the scenario "Clé d'un gabarit et clé du
/// texte d'une valeur" of `labels`: the key of a template is free.
#[test]
fn valid_template() {
    let model = directory_model();
    let checked = with_template(Some("{prenom} {nom}"), Some("{prenom} {nom}"))
        .check(&model)
        .expect("check");
    assert!(checked.warnings.is_empty(), "{:?}", checked.warnings);
    let personne = model.class_id("Personne").expect("Personne");
    let attr = |name| {
        CheckedPiece::Value(Shown::Attribute(
            model.class(personne).attribute(name).expect(name),
        ))
    };
    let expected = vec![attr("prenom"), CheckedPiece::Text(" ".into()), attr("nom")];
    assert_eq!(
        checked.presentations()[&personne].label,
        Some(CheckedLabel::Template(CheckedTemplate {
            key: "libelle.personne".into(),
            by_language: vec![Some(expected.clone()), Some(expected)],
        }))
    );
    // Without a text in a language: nothing to check there, nothing to show.
    let checked = with_template(Some("{nom}"), None)
        .check(&model)
        .expect("check");
    let Some(CheckedLabel::Template(template)) = &checked.presentations()[&personne].label else {
        panic!("a template");
    };
    assert_eq!(template.by_language[1], None);
}

/// Scenario "Attribut inconnu dans une langue".
#[test]
fn unknown_attribute_in_a_language() {
    let errors = template_errors(Some("{prenom} {nom}"), Some("{first} {nom}"));
    assert_eq!(
        errors,
        [ConfigError::UnknownTemplateAttribute {
            class: "Personne".into(),
            key: "libelle.personne".into(),
            lang: "en".into(),
            path: "first".into(),
        }]
    );
    let message = errors[0].to_string();
    for cited in ["`Personne`", "`libelle.personne`", "(en)", "`first`"] {
        assert!(message.contains(cited), "{message}");
    }
}

/// Scenario "Attribut booléen cité".
#[test]
fn boolean_attribute_in_a_template() {
    let errors = template_errors(Some("{nom} {contact_autorise}"), None);
    assert_eq!(
        errors,
        [ConfigError::BooleanTemplateAttribute {
            class: "Personne".into(),
            key: "libelle.personne".into(),
            lang: "fr".into(),
            path: "contact_autorise".into(),
        }]
    );
    let message = errors[0].to_string();
    for cited in [
        "`Personne`",
        "`libelle.personne`",
        "(fr)",
        "`contact_autorise`",
    ] {
        assert!(message.contains(cited), "{message}");
    }
}

/// Scenarios "Accolade seule" and "Accolades doublées".
#[test]
fn braces_of_a_template() {
    let errors = template_errors(Some("{nom"), None);
    assert_eq!(
        errors,
        [ConfigError::InvalidTemplate {
            class: "Personne".into(),
            key: "libelle.personne".into(),
            lang: "fr".into(),
            text: "{nom".into(),
        }]
    );
    let message = errors[0].to_string();
    for cited in ["`Personne`", "`libelle.personne`", "(fr)", "`{nom`"] {
        assert!(message.contains(cited), "{message}");
    }
    // Each language is checked: both errors are reported.
    assert_eq!(template_errors(Some("}"), Some("{}")).len(), 2);
    with_template(Some("{{{nom}}}"), None)
        .check(&directory_model())
        .expect("doubled braces");
}

/// Scenario "Attribut hérité" of the label.
#[test]
fn inherited_label() {
    let model = compile(INHERITED_MODEL);
    let checked = with_presentations(r#"[ { "class": "Employe", "label": { "path": "nom" } } ]"#)
        .check(&model)
        .expect("check");
    let employe = model.class_id("Employe").expect("Employe");
    let personne = model.class_id("Personne").expect("Personne");
    let Some(CheckedLabel::Value(Shown::Attribute(label))) =
        checked.presentations()[&employe].label
    else {
        panic!("an attribute");
    };
    assert_eq!(label.owner(), personne);
}

// --- Sections inherited one by one (specification `class-presentations`) ---

/// The application `VALID` with the given presentations, checked against the model where
/// `Employe` inherits from `Personne`; and the classes `Personne` and `Employe`.
fn inherited_sections(presentations: &str) -> (Arc<Model>, CheckedApp, ClassId, ClassId) {
    let model = compile(INHERITED_MODEL);
    let checked = with_presentations(presentations)
        .check(&model)
        .expect("check");
    let personne = model.class_id("Personne").expect("Personne");
    let employe = model.class_id("Employe").expect("Employe");
    (model, checked, personne, employe)
}

/// A form of one field, for the attribute `path`.
fn one_field_form(path: &str) -> String {
    format!(r#"{{ "elements": [ {{ "_type_": "Field", "path": "{path}" }} ] }}"#)
}

/// Scenario "Sous-classe qui ne déclare qu'une table".
#[test]
fn subclass_that_declares_only_a_table() {
    let (model, checked, personne, employe) = inherited_sections(&format!(
        r#"[ {{ "class": "Personne", "label": {{ "path": "nom" }}, "form": {} }},
             {{ "class": "Employe", "table": {{ "columns": [ {{ "path": "matricule" }} ] }} }} ]"#,
        one_field_form("nom")
    ));
    assert_eq!(
        checked.table_of(&model, SetId::DEFAULT, employe),
        checked.presentations()[&employe].table.as_ref()
    );
    assert!(checked.table_of(&model, SetId::DEFAULT, employe).is_some());
    assert_eq!(
        checked.label_of(&model, SetId::DEFAULT, employe),
        model
            .class(personne)
            .attribute("nom")
            .map(|attr| CheckedLabel::Value(Shown::Attribute(attr)))
            .as_ref()
    );
    assert_eq!(
        checked.form_of(&model, SetId::DEFAULT, employe),
        checked.presentations()[&personne].form.as_ref()
    );
    assert!(checked.form_of(&model, SetId::DEFAULT, employe).is_some());
}

/// Scenario "Section redéclarée".
#[test]
fn section_declared_again() {
    let (model, checked, personne, employe) = inherited_sections(&format!(
        r#"[ {{ "class": "Personne", "form": {} }}, {{ "class": "Employe", "form": {} }} ]"#,
        one_field_form("nom"),
        one_field_form("matricule")
    ));
    let form = checked
        .form_of(&model, SetId::DEFAULT, employe)
        .expect("form");
    assert_eq!(Some(form), checked.presentations()[&employe].form.as_ref());
    assert_ne!(Some(form), checked.presentations()[&personne].form.as_ref());
}

/// Scenario "Classe sans présentation".
#[test]
fn class_without_presentation() {
    let (model, checked, personne, employe) = inherited_sections(
        r#"[ { "class": "Personne", "table": { "columns": [ { "path": "nom" } ] } } ]"#,
    );
    assert!(!checked.presentations().contains_key(&employe));
    let table = checked
        .table_of(&model, SetId::DEFAULT, employe)
        .expect("table");
    assert_eq!(
        Some(table),
        checked.presentations()[&personne].table.as_ref()
    );
}

/// Scenario "Section déclarée par aucune classe".
#[test]
fn section_declared_by_no_class() {
    let (model, checked, _, employe) = inherited_sections(
        r#"[ { "class": "Personne", "table": { "columns": [ { "path": "nom" } ] } },
             { "class": "Employe", "label": { "path": "nom" } } ]"#,
    );
    assert_eq!(checked.form_of(&model, SetId::DEFAULT, employe), None);
}

/// Scenarios "Bandeau retiré" and "Bandeau par défaut" (`app-config`, « Bandeau d'un formulaire
/// déclaré »).
#[test]
fn banner_of_a_form() {
    let model = directory_model();
    let form = |content: &str| {
        let checked = with_content(&split("", &[TABLE_CONTENT, content]))
            .check(&model)
            .expect("check");
        match checked.window.content.views()[1] {
            CheckedView::Form { banner, .. } => *banner,
            other => panic!("{other:?}"),
        }
    };
    assert!(form(FORM_CONTENT));
    let without = FORM_CONTENT.replace(
        r#""class": "Personne""#,
        r#""class": "Personne", "banner": false"#,
    );
    assert_ne!(without, FORM_CONTENT);
    assert!(!form(&without));
}

/// Scenario "Clé citée par une source" (`labels`): the label of a source is a key used.
#[test]
fn key_cited_by_a_source() {
    let mut app = with_labels(&format!(
        "[ {}, {} ]",
        group("fr", &[("source.s", "Personnes")]),
        group("en", &[("source.s", "Persons")])
    ));
    let ortelia_config::SourceDef::File(file) = &mut app.sources[0] else {
        panic!("a file source")
    };
    file.label = Some("source.s".to_owned());
    let checked = app.check(&directory_model()).expect("check");
    assert!(
        unknown_keys(&checked.warnings).is_empty(),
        "{:?}",
        checked.warnings
    );
    assert_eq!(checked.sources[0].label.as_deref(), Some("source.s"));
}

// --- Visibility of the elements of a form ---

/// Scenarios "Groupe visible selon le type de base" (on the directory: a group shown by a
/// comparison through no reference) and "Élément sans condition".
#[test]
fn visible_condition_of_an_element() {
    let form = checked_form(
        "",
        r#"{ "_type_": "Group",
             "visible": { "_type_": "Compare", "path": "nom", "op": "EQ", "value": "Dupont" },
             "elements": [ { "_type_": "Field", "path": "prenom",
                             "visible": { "_type_": "IsSet", "path": "nom" } } ] },
           { "_type_": "Separator" },
           { "_type_": "Text", "label": "aide",
             "visible": { "_type_": "Not", "condition": { "_type_": "IsSet", "path": "nom" } } }"#,
    );
    let CheckedElement::Group { visible, grid, .. } = &form.elements[0] else {
        panic!("group");
    };
    assert!(visible.is_some());
    let CheckedElement::Field(field) = &grid.elements[0] else {
        panic!("field");
    };
    assert!(field.visible.is_some());
    assert!(matches!(
        form.elements[1],
        CheckedElement::Separator { visible: None, .. }
    ));
    assert!(matches!(
        form.elements[2],
        CheckedElement::Text {
            visible: Some(_),
            ..
        }
    ));
}

/// Scenario "Condition mal formée": refused by the reading, which cites the missing key.
#[test]
fn malformed_visible_condition() {
    let message = form_parse_error(
        r#"{ "_type_": "Field", "path": "nom", "visible": { "_type_": "Compare", "path": "nom" } }"#,
    );
    assert!(message.contains("op"), "{message}");
}

/// The location of the only condition error of `errors`.
fn condition_location(errors: &[ConfigError]) -> &str {
    match errors {
        [ConfigError::Condition { class, error }] => {
            assert_eq!(class, "Personne");
            &error.location
        }
        other => panic!("{other:?}"),
    }
}

/// Scenarios "Chemin inconnu" and "Condition dans un groupe".
#[test]
fn visible_condition_checked_against_the_class() {
    let errors = form_errors(
        "",
        r#"{ "_type_": "Field", "path": "nom" },
           { "_type_": "Separator", "visible": { "_type_": "IsSet", "path": "prenon" } }"#,
    );
    assert_eq!(condition_location(&errors), "form.elements[1].visible");
    let message = errors[0].to_string();
    for part in ["Personne", "form.elements[1].visible", "prenon"] {
        assert!(message.contains(part), "{part}: {message}");
    }
    let errors = form_errors(
        "",
        r#"{ "_type_": "Group", "elements": [ { "_type_": "Field", "path": "nom" },
             { "_type_": "Field", "path": "nom" },
             { "_type_": "Field", "path": "prenom", "visible":
               { "_type_": "Compare", "path": "nombre_enfants", "op": "EQ", "value": "beaucoup" } } ] }"#,
    );
    assert_eq!(
        condition_location(&errors),
        "form.elements[0].elements[2].visible"
    );
}

/// Scenario "Erreur de condition et erreur d'étendue", and both errors of a field whose
/// condition and attribute are wrong.
#[test]
fn every_error_of_a_visible_condition_is_reported() {
    let errors = form_errors(
        "",
        r#"{ "_type_": "Field", "path": "nom", "visible": { "_type_": "IsSet", "path": "x" } },
           { "_type_": "Separator", "cell": { "span": 5 } }"#,
    );
    assert_eq!(errors.len(), 2, "{errors:?}");
    assert!(matches!(errors[0], ConfigError::Condition { .. }));
    assert!(matches!(errors[1], ConfigError::SpanOutOfGrid { .. }));
    let errors = form_errors(
        "",
        r#"{ "_type_": "Field", "path": "prenon", "visible": { "_type_": "IsSet", "path": "x" } }"#,
    );
    assert_eq!(errors.len(), 2, "{errors:?}");
}

/// The form of `Annuaire` with the given elements, checked against the directory model.
fn directory_form(elements: &str) -> Result<CheckedGrid, Vec<ConfigError>> {
    let model = directory_model();
    let app = with_presentations(&format!(
        r#"[ {{ "class": "Annuaire", "form": {{ "elements": [ {elements} ] }} }} ]"#
    ));
    let annuaire = model.class_id("Annuaire").expect("Annuaire");
    app.check(&model).map(|checked| {
        checked.presentations()[&annuaire]
            .form
            .clone()
            .expect("form")
    })
}

/// Scenario "Champ d'une référence de contenance".
#[test]
fn field_of_a_containment_reference() {
    let grid = directory_form(r#"{ "_type_": "Field", "path": "personnes" }"#)
        .unwrap_or_else(|e| panic!("{e:?}"));
    let model = directory_model();
    let annuaire = model.class(model.class_id("Annuaire").expect("Annuaire"));
    let [CheckedElement::Content(content)] = grid.elements.as_slice() else {
        panic!("{:?}", grid.elements);
    };
    assert_eq!(Some(content.reference), annuaire.reference("personnes"));
    assert_eq!(content.label, None);
}

/// Scenario "Widget d'un contenu".
#[test]
fn widget_of_a_content_is_refused() {
    let errors = directory_form(
        r#"{ "_type_": "Field", "path": "personnes", "widget": { "_type_": "TextField" } }"#,
    )
    .expect_err("refused");
    assert_eq!(
        errors,
        [ConfigError::ContentWidget {
            class: "Annuaire".into(),
            location: "form.elements[0]".into(),
            path: "personnes".into()
        }]
    );
    let message = errors[0].to_string();
    for part in ["Annuaire", "form.elements[0]", "personnes"] {
        assert!(message.contains(part), "{part}: {message}");
    }
}

// --- Document of a table, and following the selection in a tree ---

/// The table `problemes` of the document of the problems, with the given extra keys.
fn problems_table(keys: &str) -> String {
    format!(
        r#"{{ "_type_": "View", "id": "problemes", "widget": {{ "_type_": "Table",
             "document": "ortelia:problems", "data": "/problems"{keys} }} }}"#
    )
}

/// Scenario "Table des problèmes": the class shown is `Problem` of the model of the problems.
#[test]
fn table_of_the_problems() {
    let checked = with_content(&split("", &[TABLE_CONTENT, &problems_table("")]))
        .check(&directory_model())
        .expect("check");
    let table = checked.window.content.table_views()[1];
    let problems = ortelia_model::metamodel::builtin::problems_model();
    assert_eq!(table.id, "problemes");
    assert_eq!(table.document, TableDocument::Problems);
    assert_eq!(problems.class(table.class).name(), "Problem");
    // The table of the persons shows the document of the application.
    assert_eq!(
        checked.window.content.table_views()[0].document,
        TableDocument::App
    );
}

/// Scenario "Classe de même nom dans l'application" (problems-view): a class `Problem` of the
/// application does not hide that of the document of the problems.
#[test]
fn class_problem_of_the_application() {
    let model = compile(
        r#"{ "formatVersion": "0.8", "packages": [ { "name": "p", "classes": [
            { "name": "Racine", "references": [
                { "name": "annuaire", "type": "Problem" } ] },
            { "name": "Problem", "references": [
                { "name": "personnes", "type": "Problem", "upperBound": -1 } ] } ] } ] }"#,
    );
    let checked = with_content(&split("", &[TABLE_CONTENT, &problems_table("")]))
        .check(&model)
        .expect("check");
    let views = checked.window.content.table_views();
    assert_eq!(views[0].class, model.class_id("Problem").expect("Problem"));
    let problems = ortelia_model::metamodel::builtin::problems_model();
    assert_eq!(
        views[1].class,
        problems.class_id("Problem").expect("Problem")
    );
    assert_eq!(problems.class(views[1].class).attributes().len(), 5);
}

/// Scenario "Document inconnu".
#[test]
fn unknown_document() {
    let content = problems_table("").replace("ortelia:problems", "ortelia:sources");
    let errors = content_errors(&content);
    assert_eq!(
        errors,
        [ConfigError::UnknownDocument {
            view: "problemes".into(),
            document: "ortelia:sources".into()
        }]
    );
    let message = errors[0].to_string();
    assert!(
        message.contains("problemes") && message.contains("ortelia:sources"),
        "{message}"
    );
}

/// Scenario "Chemin hors du document des problèmes".
#[test]
fn data_outside_the_document_of_the_problems() {
    let content = problems_table("").replace("\"/problems\"", "\"/annuaire/personnes\"");
    let errors = content_errors(&content);
    assert_eq!(errors.len(), 1, "{errors:?}");
    let message = errors[0].to_string();
    assert!(
        message.contains("problemes") && message.contains("annuaire"),
        "{message}"
    );
}

/// Scenario "Arbre d'un autre document", and the other widgets and the view.
#[test]
fn document_only_on_a_table() {
    let document = r#""document": "ortelia:problems""#;
    for content in [
        in_widget(&tree_content(r#", "data": "/""#), document),
        in_widget(FORM_CONTENT, document),
        in_widget(EMPTY_CONTENT, document),
        on_view(TABLE_CONTENT, document),
    ] {
        let message = content_parse_error(&content);
        assert!(message.contains("`document`"), "{message}");
    }
}

/// Scenarios "Table des problèmes qui reçoit" and "Bandeau d'une table des problèmes", and the
/// context menu and the set of presentations.
#[test]
fn keys_refused_on_a_table_of_the_problems() {
    let check = |keys: &str, key: &str| {
        let app = with_channels(&["selection"], &problems_table(keys));
        let errors = check_errors(&app, &directory_model());
        let expected = ConfigError::ProblemsTableKey {
            view: "problemes".into(),
            key: key.into(),
        };
        assert!(errors.contains(&expected), "{key}: {errors:?}");
        let message = expected.to_string();
        assert!(
            message.contains("problemes") && message.contains(key),
            "{message}"
        );
    };
    check(r#", "receive": ["selection"]"#, "receive");
    let item = r#"[ { "_type_": "Item", "action": "a" } ]"#;
    check(&format!(r#", "toolbar": {item}"#), "toolbar");
    check(&format!(r#", "contextMenu": {item}"#), "contextMenu");
    check(r#", "presentations": "choix""#, "presentations");
}

/// Scenario "Table des problèmes qui envoie".
#[test]
fn table_of_the_problems_that_sends() {
    let checked = with_channels(
        &["selection"],
        &split(
            "",
            &[
                &problems_table(r#", "send": "selection""#),
                &channel_form("proprietes", &["selection"]),
            ],
        ),
    )
    .check(&directory_model())
    .expect("check");
    assert_eq!(
        checked.channels,
        [CheckedChannel {
            id: "selection".into(),
            senders: vec!["problemes".into()],
            receivers: vec!["proprietes".into()],
        }]
    );
}

/// Scenario "Arbre qui suit la sélection".
#[test]
fn tree_that_follows_the_selection() {
    let tree = tree_content(r#", "data": "/", "receive": ["selection"], "followSelection": true"#);
    let app = with_channels(
        &["selection"],
        &split(
            "",
            &[&tree, &channel_table("personnes", Some("selection"), &[])],
        ),
    );
    let Content::Split(split) = &app.window.content else {
        panic!("a split")
    };
    let Content::View(view) = &split.children[0] else {
        panic!("a view")
    };
    let Widget::Tree(widget) = &view.widget else {
        panic!("a tree")
    };
    assert_eq!(widget.follow_selection, Some(true));
    let checked = app.check(&directory_model()).expect("check");
    assert_eq!(checked_tree(&checked).follow_selection, Some(true));
}

/// Scenario "Suivi sans canal reçu".
#[test]
fn follow_without_a_channel_received() {
    let errors = content_errors(&tree_content(r#", "data": "/", "followSelection": true"#));
    assert_eq!(
        errors,
        [ConfigError::FollowWithoutReceive {
            view: "arbre".into()
        }]
    );
    let message = errors[0].to_string();
    assert!(
        message.contains("arbre") && message.contains("followSelection"),
        "{message}"
    );
}

/// Scenario "Suivi sur une table", and on a form, an empty view and the view.
#[test]
fn follow_only_on_a_tree() {
    let follow = r#""followSelection": true"#;
    for content in [
        in_widget(TABLE_CONTENT, follow),
        in_widget(FORM_CONTENT, follow),
        in_widget(EMPTY_CONTENT, follow),
        on_view(&tree_content(r#", "data": "/""#), follow),
    ] {
        let message = content_parse_error(&content);
        assert!(message.contains("`followSelection`"), "{message}");
    }
}

/// Scenario "Arbre sans la clé".
#[test]
fn tree_of_the_directory_without_follow() {
    let checked = AppFile::parse(&example("annuaire/app.json"))
        .expect("parse")
        .check(&directory_model())
        .expect("check");
    assert_eq!(checked_tree(&checked).follow_selection, None);
}
