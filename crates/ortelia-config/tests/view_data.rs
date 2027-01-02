//! What a view can show (specification `view-configuration`, "Données proposées", "Fichier des
//! données" and "Contenu remplacé annoncé"): the data proposed are those that the check accepts.

mod common;

use common::{check_with, compile, directory_model, test_file};
use ortelia_config::{
    ChartProposal, CheckedActionKind, CheckedApp, CheckedContent, CheckedView, ExportFormat,
    FilledBy, SetId, ViewData,
};
use ortelia_model::metamodel::Model;
use serde_json::{Value, json};

fn paths(model: &Model, root: &str, list: bool) -> Vec<String> {
    ViewData::all(model, model.class_id(root).expect("the root"))
        .into_iter()
        .filter(|data| data.is_list == list)
        .map(|data| format!("{} ({})", data.path, model.class(data.class).name()))
        .collect()
}

fn data(model: &Model, app: &CheckedApp, path: &str) -> ViewData {
    let all = ViewData::all(model, app.root.expect("a root"));
    (all.into_iter().find(|data| data.path == path)).unwrap_or_else(|| panic!("no data {path}"))
}

/// An application of the model `model`, of root `root`, with the sources and the content given.
fn app(root: &str, sources: Value, content: Value) -> Value {
    json!({
        "formatVersion": "0.73", "id": "a", "name": "A",
        "presentations": {}, "icons": {}, "styles": {}, "actions": {},
        "model": { "file": "a.model.json", "root": root },
        "sources": sources,
        "labels": { "languages": [{ "code": "fr" }] },
        "window": { "content": content }
    })
}

fn view(widget: Value) -> Value {
    json!({ "_type_": "View", "id": "v", "widget": widget })
}

fn source(id: &str, target: &str) -> Value {
    let file = format!("{id}.json");
    json!({ "_type_": "File", "id": id, "format": "json", "file": file, "target": target })
}

/// Contains itself by a list and by two single references, one of an abstract class.
const RECURSIVE: &str = r#"{
  "formatVersion": "0.13",
  "packages": [ { "name": "p", "classes": [
    { "name": "Dossier", "references": [
      { "name": "enfants", "type": "Dossier", "upperBound": -1 },
      { "name": "parent", "type": "Dossier" },
      { "name": "lien", "containment": false, "type": "Point" },
      { "name": "forme", "type": "Forme" } ] },
    { "name": "Forme", "abstract": true, "references": [
      { "name": "points", "type": "Point", "upperBound": -1 } ] },
    { "name": "Point", "attributes": [ { "name": "x", "type": "String", "identifier": true } ] }
  ] } ]
}"#;

/// Scenarios "Données de l'annuaire" and "Classe qui se contient".
#[test]
fn data_proposed() {
    let model = directory_model();
    assert_eq!(
        paths(&model, "Racine", true),
        ["/annuaire/personnes (Personne)"]
    );
    assert_eq!(
        paths(&model, "Racine", false),
        ["/ (Racine)", "/annuaire (Annuaire)"]
    );
    let model = compile(RECURSIVE);
    assert_eq!(
        paths(&model, "Dossier", true),
        [
            "/enfants (Dossier)",
            "/parent/enfants (Dossier)",
            "/parent/forme/points (Point)",
            "/forme/points (Point)",
        ]
    );
}

/// Scenario "Interventions de toutes les stations": each list once, by its shortest path; those that
/// a path without list reaches are left out.
#[test]
fn data_gathered() {
    let gathered = |model: &Model, root: &str| -> Vec<String> {
        let from_root = ViewData::all(model, model.class_id(root).expect("the root"));
        (ViewData::gathered(model, &from_root).into_iter())
            .map(|data| format!("{} ({})", data.path, model.class(data.class).name()))
            .collect()
    };
    let network = compile(&test_file("reseau-meteo/reseau.model.json"));
    let found = gathered(&network, "Reseau");
    assert_eq!(
        found[..2],
        [
            "/stations/equipements (Equipement)",
            "/stations/interventions (Intervention)"
        ]
    );
    assert_eq!(gathered(&compile(RECURSIVE), "Dossier"), [""; 0]);
}

/// Every path proposed is accepted by the check, for the models of `test-data` too.
#[test]
fn data_accepted() {
    let models = [
        (directory_model(), "Racine"),
        (compile(RECURSIVE), "Dossier"),
        (
            compile(&test_file("reseau-meteo/reseau.model.json")),
            "Reseau",
        ),
    ];
    for (model, root) in models {
        let mut all = ViewData::all(&model, model.class_id(root).expect("the root"));
        assert!(all.len() > 1);
        all.extend(ViewData::gathered(&model, &all));
        for data in all {
            let kind = if data.is_list { "Table" } else { "Tree" };
            let content = view(json!({ "_type_": kind, "data": data.path }));
            let checked = check_with(&app(root, json!([]), content), &model).expect("accepted");
            let (refs, class) = match checked.window.content {
                Some(CheckedContent::View(CheckedView::Table(table))) => (table.data, table.class),
                Some(CheckedContent::View(CheckedView::Tree(tree))) => (tree.data, tree.class),
                other => panic!("{other:?}"),
            };
            assert_eq!((refs, class), (data.refs, data.class));
        }
    }
}

/// Scenario "Mesures proposées": the lists that no path from the root reaches, each from the class
/// that declares it, are accepted by the check, with the actions proposed for them.
#[test]
fn data_of_an_object_received() {
    let network = compile(&test_file("reseau-meteo/reseau.model.json"));
    let received = |model: &Model, root: &str| {
        let from_root = ViewData::all(model, model.class_id(root).expect("the root"));
        ViewData::of_received(model, &from_root)
    };
    let written = |model: &Model, root: &str| -> Vec<String> {
        (received(model, root).iter())
            .map(|data| {
                let from = data.from.expect("a class");
                let (from, class) = (model.class_name(from), model.class_name(data.class));
                format!("{from}: {} ({class})", data.path)
            })
            .collect()
    };
    let lists = written(&network, "Reseau");
    assert!(
        lists.contains(&"Capteur: /mesures (Mesure)".to_owned()),
        "{lists:?}"
    );
    assert!(
        !lists.iter().any(|list| list.contains("/stations")),
        "{lists:?}"
    );
    // The lists inherited are those of the class above.
    let model = compile(LISTS);
    assert_eq!(
        written(&model, "Racine"),
        [
            "Groupe: /membres (Personne)",
            "Service: /services (Service)"
        ]
    );
    assert_eq!(written(&directory_model(), "Racine"), [""; 0]);

    for data in received(&network, "Reseau") {
        let from = network.class_name(data.from.expect("a class"));
        let mut app = app(
            "Reseau",
            json!([]),
            view(json!({ "_type_": "Table", "from": from, "data": data.path, "receive": ["c"] })),
        );
        app["channels"] = json!([ { "id": "c" } ]);
        let checked = check_with(&app, &network).expect("accepted");
        assert_eq!(checked.filled_by(&network, &data), FilledBy::Nothing);
        let proposed = checked.proposed_actions(&network, &data, SetId::DEFAULT, &[]);
        let is_creation = |kind| {
            matches!(kind, CheckedActionKind::Create { reference, .. }
            if Some(&reference) == data.refs.last())
        };
        assert!(proposed.iter().any(|proposed| is_creation(proposed.kind)));
        let Some(CheckedContent::View(CheckedView::Table(table))) = checked.window.content else {
            panic!("a table");
        };
        assert_eq!((table.data, table.class), (data.refs, data.class));
    }
}

/// The lists that a chart can draw, with the class and the attributes of its series, then those of
/// its gap.
fn charts(model: &Model, root: &str) -> Vec<String> {
    let mut all = ViewData::all(model, model.class_id(root).expect("the root"));
    let received = ViewData::of_received(model, &all);
    all.extend(ViewData::gathered(model, &all));
    all.extend(received);
    let class = |id| model.class(id).name();
    let attribute = |id| model.attribute(id).name();
    (ViewData::of_charts(model, &all).into_iter())
        .map(|data| {
            let from = data.from.map(class).unwrap_or_default();
            let proposal = ChartProposal::of(model, data.class).expect("a proposal");
            let series = proposal.series;
            let gap = proposal.gap.map_or_else(String::new, |gap| {
                let end = gap.end.map(attribute).unwrap_or_default();
                format!(" - {}.{}.{end}", class(gap.class), attribute(gap.start))
            });
            let series = [
                attribute(series.x),
                attribute(series.y),
                class(series.class),
            ];
            format!("{from}{}: {}{gap}", data.path, series.join(" "))
        })
        .collect()
}

/// Scenarios "Réseau de stations météo", "Courbe des mesures" and "Lacunes des mesures": the lists
/// with an instant and a decimal number first; not the areas of alert, without number, nor the
/// interventions of all the stations.
#[test]
fn data_of_a_chart() {
    let network = compile(&test_file("reseau-meteo/reseau.model.json"));
    let found = charts(&network, "Reseau");
    assert_eq!(
        found[0],
        "Capteur/mesures: instant valeur Releve - Lacune.instant.fin"
    );
    assert!(
        !found.iter().any(|list| list.starts_with("/zones")),
        "{found:?}"
    );
    assert!(
        !found.iter().any(|list| list.contains("/stations/")),
        "{found:?}"
    );
    assert_eq!(
        charts(&directory_model(), "Racine"),
        ["/annuaire/personnes: inscription taille Personne"]
    );
    assert_eq!(charts(&compile(RECURSIVE), "Dossier"), [""; 0]);
}

/// The class of a gap is not a super class of the readings, for each of them would be a gap.
#[test]
fn gap_apart_from_the_readings() {
    let model = compile(
        r#"{ "formatVersion": "0.13", "packages": [ { "name": "r", "classes": [
            { "name": "Capteur", "references": [
                { "name": "mesures", "type": "Mesure", "upperBound": -1 } ] },
            { "name": "Mesure", "abstract": true, "attributes": [
                { "name": "debut", "type": "DateTime" }, { "name": "fin", "type": "DateTime" } ] },
            { "name": "Releve", "superClass": "Mesure", "attributes": [
                { "name": "valeur", "type": "Float" } ] },
            { "name": "Lacune", "superClass": "Mesure" } ] } ] }"#,
    );
    assert_eq!(
        charts(&model, "Capteur"),
        ["/mesures: debut valeur Releve - Lacune.debut.fin"]
    );
}

/// A chart proposed is accepted by the check.
#[test]
fn chart_accepted() {
    let network = compile(&test_file("reseau-meteo/reseau.model.json"));
    let all = ViewData::all(&network, network.class_id("Reseau").expect("the root"));
    let received = ViewData::of_received(&network, &all);
    for data in ViewData::of_charts(&network, &[all, received].concat()) {
        let ChartProposal { series, gap } =
            ChartProposal::of(&network, data.class).expect("a proposal");
        let class = |id| network.class_name(id);
        let attribute = |id| network.attribute(id).name();
        let gaps: Vec<Value> = (gap.iter())
            .map(|gap| {
                json!({ "class": class(gap.class), "start": attribute(gap.start),
                    "end": gap.end.map(attribute) })
            })
            .collect();
        let mut widget = json!({ "_type_": "Chart", "data": data.path, "receive": ["c"],
            "series": [ { "class": class(series.class), "x": attribute(series.x),
                "y": attribute(series.y) } ],
            "gaps": gaps });
        if let Some(from) = data.from {
            widget["from"] = json!(class(from));
        }
        let mut app = app("Reseau", json!([]), view(widget));
        app["channels"] = json!([ { "id": "c" } ]);
        check_with(&app, &network).expect("accepted");
    }
}

/// A model with too many paths to count: the longest are left out, and quickly.
#[test]
fn data_without_end() {
    let mut references: Vec<Value> = (0..30)
        .map(|i| json!({ "name": format!("r{i}"), "type": "A" }))
        .collect();
    references.push(json!({ "name": "items", "type": "A", "upperBound": -1 }));
    let model = compile(
        &json!({ "formatVersion": "0.13", "packages": [ { "name": "p", "classes": [
            { "name": "A", "references": references } ] } ] })
        .to_string(),
    );
    let (objects, lists) = (paths(&model, "A", false), paths(&model, "A", true));
    assert_eq!(objects.len() + lists.len(), 500);
    assert!(lists.iter().any(|path| path == "/items (A)"), "{lists:?}");
    assert!(objects.iter().any(|path| path == "/r29 (A)"));
}

/// Scenarios "Données déjà remplies", "Données remplies en partie" and "Données sans source"; a
/// path through an abstract class cannot be filled.
#[test]
fn data_filled() {
    let model = compile(RECURSIVE);
    let checked = |sources| {
        let content = view(json!({ "_type_": "Empty" }));
        check_with(&app("Dossier", sources, content), &model).expect("valid")
    };
    let filled =
        |app: &CheckedApp, path: &str| match app.filled_by(&model, &data(&model, app, path)) {
            FilledBy::Source(id) => id.to_owned(),
            other => format!("{other:?}"),
        };
    let none = checked(json!([]));
    assert_eq!(filled(&none, "/"), "Addable");
    assert_eq!(filled(&none, "/enfants"), "Addable");
    assert_eq!(filled(&none, "/forme"), "Addable");
    assert_eq!(filled(&none, "/forme/points"), "Nothing");
    let parent = checked(json!([source("s", "/parent")]));
    assert_eq!(filled(&parent, "/"), "Nothing");
    assert_eq!(filled(&parent, "/parent"), "s");
    assert_eq!(filled(&parent, "/parent/enfants"), "s");
    assert_eq!(filled(&parent, "/enfants"), "Addable");
    let root = checked(json!([source("tout", "/")]));
    assert_eq!(filled(&root, "/forme/points"), "tout");
}

/// Scenario "Action qui ne convient plus": a creation in the former list, a deletion of its class;
/// not the actions of the window.
#[test]
fn actions_lost_with_other_data() {
    let mut text: Value =
        serde_json::from_str(&test_file("annuaire/annuaire.model.json")).expect("JSON");
    let classes = text["packages"][0]["classes"]
        .as_array_mut()
        .expect("classes");
    classes.push(json!({ "name": "Service" }));
    let directory = classes.iter_mut().find(|c| c["name"] == "Annuaire");
    let references = directory.expect("Annuaire")["references"].as_array_mut();
    let services = json!({ "name": "services", "type": "Service", "upperBound": -1 });
    references.expect("references").push(services);
    let model = compile(&text.to_string());
    let mut app: Value = serde_json::from_str(&test_file("annuaire/app.json")).expect("JSON");
    let actions = app["actions"]["items"].as_array_mut().expect("actions");
    actions.push(json!({ "_type_": "SaveAll", "id": "tout" }));
    let widget = &mut app["window"]["content"]["children"][1]["children"][0]["widget"];
    let toolbar = widget["toolbar"].as_array_mut().expect("a toolbar");
    toolbar.push(json!({ "_type_": "Item", "action": "tout" }));
    let app = check_with(&app, &model).expect("valid");
    let Some(CheckedContent::Split(general)) = &app.window.content else {
        panic!("a split");
    };
    let CheckedContent::Split(main) = &general.children[1] else {
        panic!("a split");
    };
    let CheckedContent::View(CheckedView::Table(table)) = &main.children[0] else {
        panic!("a table");
    };
    let lost = |path: &str| -> Vec<&str> {
        let lost = app.actions_lost(&model, table, &data(&model, &app, path));
        lost.iter().map(|&i| app.actions[i].id.as_str()).collect()
    };
    assert_eq!(lost("/annuaire/personnes"), [""; 0]);
    assert_eq!(
        lost("/annuaire/services"),
        ["ajouter-personne", "supprimer-personne"]
    );
}

/// What is proposed in an application without action.
fn proposed_kinds(app: &CheckedApp, model: &Model, data: &ViewData) -> Vec<CheckedActionKind> {
    let proposed = app.proposed_actions(model, data, SetId::DEFAULT, &[]);
    assert!(proposed.iter().all(|proposed| proposed.action.is_none()));
    proposed.iter().map(|proposed| proposed.kind).collect()
}

fn written(model: &Model, kinds: &[CheckedActionKind]) -> Vec<String> {
    let name = |class| model.class(class).name();
    (kinds.iter())
        .map(|kind| match *kind {
            CheckedActionKind::Create {
                owner,
                reference,
                class,
            } => {
                let list = model.reference(reference).name();
                format!("{}.{list} + {}", name(owner), name(class))
            }
            CheckedActionKind::Delete { class } => format!("- {}", class.map_or("*", name)),
            CheckedActionKind::Export(format) => format!("> {}", format.extension()),
            other => panic!("{other:?}"),
        })
        .collect()
}

/// Lists inherited, of several classes, and a class that contains itself.
const LISTS: &str = r#"{
  "formatVersion": "0.13",
  "packages": [ { "name": "p", "classes": [
    { "name": "Racine", "references": [
      { "name": "groupes", "type": "Groupe", "upperBound": -1 },
      { "name": "chef", "type": "Personne" } ] },
    { "name": "Groupe", "abstract": true, "references": [
      { "name": "membres", "type": "Personne", "upperBound": -1 } ] },
    { "name": "Service", "superClass": "Groupe", "references": [
      { "name": "services", "type": "Service", "upperBound": -1 } ] },
    { "name": "Club", "superClass": "Groupe" },
    { "name": "Personne" } ] } ]
}"#;

/// Scenarios "Actions de l'annuaire" and "Plusieurs classes et plusieurs listes"
/// (`view-configuration`, "Actions proposées"); each action proposed is accepted by the check.
#[test]
fn actions_proposed() {
    let proposed = |model: &Model, root: &str, path: &str| {
        let content = view(json!({ "_type_": "Empty" }));
        let checked = check_with(&app(root, json!([]), content), model).expect("valid");
        let shown = data(model, &checked, path);
        let kinds = proposed_kinds(&checked, model, &shown);

        // Declared, then cited by a view of these data.
        let name = |class| model.class(class).name();
        let actions: Vec<Value> = (kinds.iter().enumerate())
            .map(|(i, kind)| match *kind {
                CheckedActionKind::Create {
                    owner,
                    reference,
                    class,
                } => json!({
                    "_type_": "Create", "id": format!("a{i}"), "label": "l", "owner": name(owner),
                    "reference": model.reference(reference).name(), "class": name(class) }),
                CheckedActionKind::Delete { class } => match class {
                    Some(class) => json!({ "_type_": "Delete", "id": format!("a{i}"),
                        "label": "l", "class": name(class) }),
                    None => json!({ "_type_": "Delete", "id": format!("a{i}"), "label": "l" }),
                },
                CheckedActionKind::Export(format) => json!({
                    "_type_": match format {
                        ExportFormat::Csv { .. } => "ExportCsv",
                        ExportFormat::Json => "ExportJson",
                        ExportFormat::Xml => "ExportXml",
                    },
                    "id": format!("a{i}") }),
                other => panic!("{other:?}"),
            })
            .collect();
        let entries: Vec<Value> = (0..actions.len())
            .map(|i| json!({ "_type_": "Item", "action": format!("a{i}") }))
            .collect();
        let kind = if shown.is_list { "Table" } else { "Tree" };
        let widget = json!({ "_type_": kind, "data": path, "contextMenu": entries });
        let mut declared = app(root, json!([]), view(widget));
        declared["actions"] = json!({ "items": actions });
        check_with(&declared, model).expect("accepted");
        written(model, &kinds)
    };
    let model = directory_model();
    let persons = ["Annuaire.personnes + Personne", "- Personne"];
    for path in ["/", "/annuaire"] {
        assert_eq!(proposed(&model, "Racine", path), persons);
    }
    let exports = ["> csv", "> json", "> xml"];
    let of_table = [&persons[..], &exports].concat();
    assert_eq!(proposed(&model, "Racine", "/annuaire/personnes"), of_table);
    let model = compile(LISTS);
    assert_eq!(
        proposed(&model, "Racine", "/groupes"),
        [
            "Racine.groupes + Service",
            "Racine.groupes + Club",
            "- Groupe",
            "> csv",
            "> json",
            "> xml"
        ]
    );
    assert_eq!(
        proposed(&model, "Racine", "/"),
        [
            "Racine.groupes + Service",
            "Racine.groupes + Club",
            "Groupe.membres + Personne",
            "Service.services + Service",
            "- *"
        ]
    );
    assert_eq!(proposed(&model, "Racine", "/chef"), [""; 0]);
}

/// Specification `app-config`, "Création dans un enfant remplacé": no creation in a list whose objects
/// have no row, but those of their own lists.
#[test]
fn no_creation_in_a_list_replaced() {
    let model = directory_model();
    let mut declared = app("Racine", json!([]), view(json!({ "_type_": "Empty" })));
    declared["presentations"] = json!({ "items": [ { "class": "Annuaire", "tree": {
        "children": [ { "path": "personnes", "inline": true } ] } } ] });
    let checked = check_with(&declared, &model).expect("valid");
    let shown = data(&model, &checked, "/");
    let kinds = proposed_kinds(&checked, &model, &shown);
    let creations = written(&model, &kinds);
    assert!(
        !creations.contains(&"Annuaire.personnes + Personne".to_owned()),
        "{creations:?}"
    );
}

/// Specification `view-configuration`, "Création sans contenant à sélectionner": in the list of
/// objects without row, a deletion, and a creation only under its intermediate node.
#[test]
fn creation_in_an_object_without_row() {
    let model = compile(LISTS);
    let proposed = |group: bool| {
        let mut declared = app("Racine", json!([]), view(json!({ "_type_": "Empty" })));
        declared["presentations"] = json!({ "items": [
            { "class": "Racine", "tree": { "children": [ { "path": "groupes", "inline": true } ] } },
            { "class": "Groupe", "tree": { "children": [ { "path": "membres", "group": group } ] } } ] });
        let checked = check_with(&declared, &model).expect("valid");
        let shown = data(&model, &checked, "/");
        written(&model, &proposed_kinds(&checked, &model, &shown))
    };
    assert_eq!(proposed(false), ["- Personne"]);
    assert_eq!(proposed(true), ["Groupe.membres + Personne", "- Personne"]);
}

/// A list hidden by the class that declares it is held by the highest class that shows it, which
/// its subclasses share.
#[test]
fn owner_of_a_list_shared() {
    let model = compile(
        r#"{ "formatVersion": "0.13", "packages": [ { "name": "p", "classes": [
            { "name": "Racine", "references": [
              { "name": "bases", "type": "Base", "upperBound": -1 } ] },
            { "name": "Base", "abstract": true, "references": [
              { "name": "membres", "type": "Membre", "upperBound": -1 } ] },
            { "name": "Mid", "superClass": "Base", "abstract": true },
            { "name": "A", "superClass": "Mid" },
            { "name": "B", "superClass": "Mid" },
            { "name": "Membre" } ] } ] }"#,
    );
    let mut declared = app("Racine", json!([]), view(json!({ "_type_": "Empty" })));
    declared["presentations"] = json!({ "items": [
        { "class": "Base", "tree": {} },
        { "class": "Mid", "tree": { "children": [{ "path": "membres" }] } } ] });
    let checked = check_with(&declared, &model).expect("valid");
    let shown = data(&model, &checked, "/");
    let kinds = proposed_kinds(&checked, &model, &shown);
    assert_eq!(
        written(&model, &kinds),
        [
            "Racine.bases + A",
            "Racine.bases + B",
            "Mid.membres + Membre",
            "- *"
        ]
    );
}
