//! The place of every error and every warning of the check (specification `app-config`, « Erreurs
//! et avertissements situés dans la configuration »): each case changes a valid application, and
//! gives the places expected. The last test fails for a message without a tested place.

use std::collections::BTreeSet;

use ortelia_model::message::ToUserMessage;
use ortelia_model::metamodel::{Model, ModelFile};
use serde_json::{Value, json};

use super::*;
use crate::AppFile;

const MODEL: &str = r#"{ "formatVersion": "0.14", "packages": [
    { "name": "p", "classes": [
        { "name": "Racine", "references": [
            { "name": "annuaire", "type": "Annuaire" },
            { "name": "forme", "type": "Forme" } ] },
        { "name": "Annuaire", "attributes": [ { "name": "unite", "type": "String" } ], "references": [
            { "name": "personnes", "type": "Personne", "upperBound": -1 },
            { "name": "chef", "type": "Personne" },
            { "name": "doyen", "type": "Personne", "containment": false },
            { "name": "formes", "type": "Forme", "upperBound": -1 },
            { "name": "figures", "type": "Figure", "upperBound": -1 },
            { "name": "amis", "type": "Personne", "upperBound": -1, "ordered": false },
            { "name": "temoins", "type": "Personne", "upperBound": 2, "ordered": false },
            { "name": "etiquettes", "type": "Etiquette", "upperBound": -1 } ] },
        { "name": "Forme", "abstract": true, "references": [
            { "name": "points", "type": "Point", "upperBound": -1 } ] },
        { "name": "Etiquette", "abstract": true },
        { "name": "Figure", "abstract": true },
        { "name": "Cercle", "superClass": "Figure" },
        { "name": "Carre", "superClass": "Figure" },
        { "name": "Note", "superClass": "Etiquette" },
        { "name": "Point", "attributes": [ { "name": "x", "type": "Int", "unit": "m" },
            { "name": "jour", "type": "Date" },
            { "name": "y", "type": "Float", "unitFrom": { "of": "Annuaire", "path": "unite" } } ] },
        { "name": "Personne",
          "attributes": [
            { "name": "nom", "type": "String", "identifier": true },
            { "name": "age", "type": "Int" },
            { "name": "actif", "type": "Boolean" },
            { "name": "naissance", "type": "Date" },
            { "name": "surnoms", "type": "String", "upperBound": -1 },
            { "name": "notes", "type": "Float", "upperBound": -1 } ],
          "references": [
            { "name": "parent", "type": "Personne", "containment": false },
            { "name": "adresse", "type": "Point" } ] },
        { "name": "Double" } ] },
    { "name": "q", "classes": [ { "name": "Double" } ] } ] }"#;

/// An application without error nor warning.
fn app() -> Value {
    json!({ "formatVersion": "0.73", "id": "a", "name": "A",
        "labels": { "languages": [ { "code": "fr" }, { "code": "en" } ], "items": [
            { "_type_": "TextLabel", "key": "titre", "texts": [ { "lang": "fr", "text": "T" } ] },
            { "_type_": "ElementLabel", "element": "Personne",
              "texts": [ { "lang": "fr", "text": "P" } ] } ] },
        "styles": {}, "icons": { "items": [ { "id": "i", "file": "i.svg" } ] },
        "model": { "file": "m.model.json", "root": "Racine" },
        "sources": [ { "_type_": "File", "id": "s", "format": "json", "target": "/annuaire" } ],
        "channels": [ { "id": "c" } ],
        "actions": { "items": [
            { "_type_": "Create", "id": "creer", "label": "titre", "owner": "Annuaire",
              "reference": "personnes", "shortcut": "Ctrl+N" },
            { "_type_": "Delete", "id": "supprimer", "label": "titre" },
            { "_type_": "Quit", "id": "quitter" } ] },
        "presentations": { "items": [
            { "class": "Annuaire", "tree": { "children": [ { "path": "personnes" } ] } },
            { "class": "Personne", "label": { "path": "nom" }, "icon": { "default": "i" },
              "table": { "columns": [ { "path": "nom" }, { "path": "age" } ],
                         "sort": [ { "path": "nom" } ] },
              "form": { "elements": [ { "_type_": "Field", "path": "nom" },
                  { "_type_": "Group", "elements": [ { "_type_": "Field", "path": "age" } ] } ] },
              "features": [ { "path": "age", "values": [
                  { "value": "-1", "label": "titre" } ] } ] } ] },
        "presentationSets": [ { "name": "a", "presentations": [ { "class": "Personne" } ] },
            { "name": "b", "extends": "a" } ],
        "choosers": [ { "_type_": "TreeChooser", "id": "ch", "source": "/annuaire", "result": "Objects",
            "selectable": [ { "class": "Personne" } ] } ],
        "creators": [ { "id": "cr", "label": "titre", "target": "/annuaire/personnes",
            "class": "Personne" } ],
        "window": { "title": "titre",
            "menu": [ { "_type_": "Menu", "label": "titre", "entries": [
                { "_type_": "Item", "action": "quitter" } ] } ],
            "content": { "_type_": "Split", "id": "sp", "direction": "horizontal", "children": [
                { "_type_": "View", "id": "table", "widget": { "_type_": "Table",
                    "data": "/annuaire/personnes", "send": "c", "receive": [ "c" ],
                    "toolbar": [ { "_type_": "Item", "action": "creer" } ],
                    "contextMenu": [ { "_type_": "Item", "action": "supprimer" } ] } },
                { "_type_": "View", "id": "arbre", "widget": { "_type_": "Tree", "data": "/" } },
                { "_type_": "View", "id": "form", "widget": { "_type_": "Form",
                    "class": "Personne" } } ] } } })
}

/// Sets the value at `pointer` (`/sources/0/id`); the last segment `-` adds to a list. A `null`
/// removes the key.
fn set(app: &mut Value, pointer: &str, value: Value) {
    let (parent, last) = pointer.rsplit_once('/').expect("a pointer");
    let parent = app
        .pointer_mut(parent)
        .unwrap_or_else(|| panic!("{pointer}"));
    match parent {
        Value::Array(list) if last == "-" => list.push(value),
        Value::Array(list) => list[last.parse::<usize>().expect("an index")] = value,
        Value::Object(object) if value.is_null() => {
            object.remove(last);
        }
        Value::Object(object) => {
            object.insert(last.to_owned(), value);
        }
        _ => panic!("{pointer}"),
    }
}

/// A chart of the people, received by the channel `c`, whose key `key` is `value`.
fn chart(key: &str, value: Value) -> Value {
    let mut widget = json!({ "_type_": "Chart", "data": "/annuaire/personnes", "receive": [ "c" ],
        "series": [ { "class": "Personne", "x": "naissance", "y": "age" } ] });
    widget[key] = value;
    widget
}

/// The form of the directory with the tree of its people, and its key `fill`.
fn filled(class: &str, attribute: &str, chooser: &str) -> Value {
    filled_in("personnes", class, attribute, chooser)
}

fn filled_in(path: &str, class: &str, attribute: &str, chooser: &str) -> Value {
    let fill = json!({ "label": "titre", "class": class, "attribute": attribute,
        "chooser": chooser });
    json!({ "elements": [ { "_type_": "Field", "path": path,
        "widget": { "_type_": "ContentTree", "fill": fill } } ] })
}

type Case = (Vec<(&'static str, Value)>, &'static [&'static str]);

/// The cases: the changes, then `place message` for each error, or each warning without error.
#[rustfmt::skip]
fn cases() -> Vec<Case> {
    let field = |path: &str| json!({ "_type_": "Field", "path": path });
    let point = |columns: Value| json!({ "class": "Point", "table": { "columns": columns } });
    let widget = |path: &str, widget: Value| json!({ "_type_": "Field", "path": path, "widget": widget });
    let item = |action: &str| json!({ "_type_": "Item", "action": action });
    let toolbar = |entries: Value| json!({ "elements": [ widget("personnes", json!({ "_type_": "ContentTable", "toolbar": entries })) ] });
    let row_per = |path: &str, by: &str| json!({ "elements": [ widget(path,
        json!({ "_type_": "ContentTable", "rowPer": by })) ] });
    let prefilled = |prefill: &str| json!({ "elements": [ widget("chef",
        json!({ "_type_": "ContentForm", "prefill": prefill })) ] });
    let images = |changes: Value| {
        let mut chooser = json!({ "_type_": "ImageChooser", "id": "im", "target": "/annuaire/personnes",
            "class": "Personne", "file": "nom", "folder": "images" });
        for (key, value) in changes.as_object().expect("changes") {
            chooser[key] = value.clone();
        }
        chooser
    };
    let condition = |path: &str| json!({ "_type_": "IsSet", "path": path });
    let prepared = |name: &str| {
        json!({ "name": name, "label": "titre", "active": true, "when": condition("nom") })
    };
    let element = |name: &str| json!({ "_type_": "ElementLabel", "element": name, "texts": [] });
    let text = |key: &str, text: &str| {
        json!({ "_type_": "TextLabel", "key": key, "texts": [ { "lang": "fr", "text": text } ] })
    };
    vec![
        // The model, the languages, the sources and the channels.
        (vec![("/model/root", json!("X"))], &["model.root config-unknown-root"]),
        (vec![("/model/root", json!("Double"))], &["model.root config-ambiguous-class"]),
        (vec![("/model/root", json!("Forme"))], &["model.root config-abstract-root"]),
        (vec![("/labels/languages", json!([])), ("/labels/items", json!([])), ("/window/title", Value::Null)],
         &["labels.languages config-no-language"]),
        (vec![("/labels/languages/-", json!({ "code": "fr" }))],
         &["labels.languages[2].code config-duplicate-language"]),
        (vec![("/sources/0/target", json!("annuaire"))], &["sources[0].target config-invalid-target"]),
        (vec![("/sources/0/target", json!("/x"))], &["sources[0].target config-unknown-segment"]),
        (vec![("/sources/0/target", json!("/annuaire/personnes/adresse"))],
         &["sources[0].target config-list-traversed"]),
        (vec![("/sources/0/target", json!("/forme/points"))],
         &["sources[0].target config-abstract-traversed"]),
        (vec![("/sources/0/target", json!("/annuaire/doyen"))],
         &["sources[0].target config-not-containment"]),
        (vec![("/sources/-", json!({ "_type_": "File", "id": "s", "format": "json",
            "target": "/annuaire/personnes" }))],
         &["sources[1].id config-duplicate-source", "sources[1].target config-source-conflict"]),
        (vec![("/sources/-", json!({ "_type_": "ModelImports", "id": "m", "of": "x",
            "target": "/forme" }))],
         &["sources[1].of config-model-imports-of", "sources[1].target config-model-imports-target"]),
        (vec![("/channels/-", json!({ "id": "c" }))], &["channels[1].id config-duplicate-channel"]),
        // The actions.
        (vec![("/actions/items/-", json!({ "_type_": "Quit", "id": "creer" }))],
         &["actions.items[3].id config-duplicate-action"]),
        (vec![("/actions/items/1/class", json!("X"))], &["actions.items[1].class config-unknown-action-class"]),
        (vec![("/actions/items/0/owner", json!("X"))], &["actions.items[0].owner config-unknown-action-class"]),
        (vec![("/actions/items/0/reference", json!("x"))],
         &["actions.items[0].reference config-unknown-action-reference"]),
        (vec![("/actions/items/0/class", json!("Point"))], &["actions.items[0].class config-action-class-mismatch"]),
        (vec![("/actions/items/-", json!({ "_type_": "Create", "id": "f", "label": "titre",
            "owner": "Racine", "reference": "forme" }))],
         &["actions.items[3].class config-abstract-action-class"]),
        (vec![("/actions/items/0/shortcut", json!("Ctrl+"))], &["actions.items[0].shortcut config-invalid-shortcut"]),
        (vec![("/actions/items/2/shortcut", json!("Ctrl+N"))],
         &["actions.items[2].shortcut config-window-shortcut-taken"]),
        (vec![("/actions/items/1/shortcut", json!("Ctrl+N"))],
         &["actions.items[1].shortcut config-duplicate-shortcut"]),
        (vec![("/actions/items/-", json!({ "_type_": "SaveSource", "id": "x", "label": "titre", "source": "x" }))],
         &["actions.items[3].source config-unknown-action-source"]),
        (vec![("/actions/items/-", json!({ "_type_": "SaveSource", "id": "x", "label": "titre", "source": "m" })),
              ("/sources/-", json!({ "_type_": "ModelImports", "id": "m", "of": "s", "target": "/forme" }))],
         &["sources[1].of config-model-imports-of", "sources[1].target config-model-imports-target",
           "actions.items[3].source config-action-source-not-file"]),
        (vec![("/actions/items/-", json!({ "_type_": "OpenWindow", "id": "x", "window": "x" }))],
         &["actions.items[3].window config-unknown-action-window"]),
        // The other windows. Nothing opens them: a warning, which an error hides.
        (vec![("/windows", json!([ { "id": "f" } ]))], &["windows[0].id config-window-never-opened"]),
        (vec![("/windows", json!([ { "id": "f", "height": 1 }, { "id": "f" } ]))],
         &["windows[0].height config-secondary-window-size", "windows[1].id config-duplicate-window"]),
        (vec![("/windows", json!([ { "id": "f", "content": { "_type_": "Split", "id": "g",
            "direction": "vertical", "children": [
                { "_type_": "View", "id": "h", "widget": { "_type_": "Empty" } },
                { "_type_": "View", "id": "form", "widget": { "_type_": "Empty" } } ] } } ]))],
         &["windows[0].content.children[1].id config-duplicate-content-id"]),
        // The window and its menus.
        (vec![("/window/width", json!(1))], &["window.width config-window-size"]),
        (vec![("/window/menu/-", item("quitter"))], &["window.menu[1] config-menu-bar-not-menu"]),
        (vec![("/window/menu/0/entries/-", item("x"))],
         &["window.menu[0].entries[1].action config-menu-bar-unknown-action"]),
        (vec![("/window/menu/0/entries/-", item("quitter"))],
         &["window.menu[0].entries[1].action config-menu-bar-duplicate-action"]),
        (vec![("/window/menu/0/entries/-", item("creer"))],
         &["window.menu[0].entries[1].action config-menu-bar-widget-action"]),
        (vec![("/window/menu/-", json!({ "_type_": "Menu", "label": "titre", "entries": [] }))],
         &["window.menu[1].entries config-menu-bar-empty-menu"]),
        (vec![("/window/content/children", json!([])), ("/actions", json!([])),
              ("/window/menu", Value::Null), ("/channels", json!([]))],
         &["window.content.children config-split-children"]),
        (vec![("/window/content", json!({ "_type_": "TabStack", "id": "pile", "children": [] })),
              ("/actions", json!([])), ("/window/menu", Value::Null), ("/channels", json!([]))],
         &["window.content.children config-tab-stack-children"]),
        (vec![("/window/content/children/1/weight", json!(-1.0))],
         &["window.content.children[1].weight config-weight"]),
        (vec![("/window/content/children/2/id", json!("table"))],
         &["window.content.children[2].id config-duplicate-content-id"]),
        // The numbers.
        (vec![("/presentations/items/-", point(json!([ { "path": "x", "unit": "K" } ])))],
         &["presentations.items[2].table.columns[0].unit config-other-quantity"]),
        (vec![("/presentations/items/-", point(json!([ { "path": "x" }, { "path": "y", "unit": "m" } ])))],
         &["presentations.items[2].table.columns[1].unit config-unit-of-data"]),
        (vec![("/presentations/items/-", point(json!([ { "path": "x", "decimals": 11 } ])))],
         &["presentations.items[2].table.columns[0].decimals config-decimals"]),
        (vec![("/presentations/items/1/table/columns/0/decimals", json!(1))],
         &["presentations.items[1].table.columns[0].decimals config-not-number"]),
        (vec![("/presentations/items/1/form/elements/1/elements/0/widget",
               json!({ "_type_": "NumberField", "decimals": 11 }))],
         &["presentations.items[1].form.elements[1].elements[0].widget.decimals config-decimals"]),
        // The widgets.
        (vec![("/window/content/children/0/widget/data", json!("x"))],
         &["window.content.children[0].widget.data config-invalid-data"]),
        (vec![("/window/content/children/0/widget/data", json!("/x"))],
         &["window.content.children[0].widget.data config-unknown-data-segment"]),
        (vec![("/window/content/children/0/widget/data", json!("/annuaire"))],
         &["window.content.children[0].widget.data config-data-not-list"]),
        (vec![("/window/content/children/0/widget/document", json!("x"))],
         &["window.content.children[0].widget.document config-unknown-document"]),
        (vec![("/window/content/children/0/widget", json!({ "_type_": "Table", "send": "c",
            "document": "ortelia:problems", "data": "/problems", "receive": [ "c" ] }))],
         &["window.content.children[0].widget.receive config-problems-table-key"]),
        (vec![("/window/content/children/0/widget/presentations", json!("x"))],
         &["window.content.children[0].widget.presentations config-unknown-widget-set"]),
        (vec![("/window/content/children/0/widget/send", json!("x"))],
         &["window.content.children[0].widget.send config-unknown-channel"]),
        (vec![("/window/content/children/0/widget/receive/-", json!("c"))],
         &["window.content.children[0].widget.receive config-duplicate-receive"]),
        (vec![("/window/content/children/0/widget/toolbar/-", item("x"))],
         &["window.content.children[0].widget.toolbar[1].action config-unknown-action"]),
        (vec![("/window/content/children/0/widget/toolbar/-", item("creer"))],
         &["window.content.children[0].widget.toolbar[1].action config-duplicate-widget-action"]),
        (vec![("/window/content/children/0/widget/toolbar/-", json!({ "_type_": "Menu",
            "label": "titre", "entries": [] }))],
         &["window.content.children[0].widget.toolbar[1].entries config-empty-menu"]),
        (vec![("/window/content/children/0/widget/toolbar/-", json!({ "_type_": "Languages" }))],
         &["window.content.children[0].widget.toolbar[1] config-entry-outside-menu"]),
        (vec![("/actions/items/-", json!({ "_type_": "Create", "id": "chef", "label": "titre",
                  "owner": "Annuaire", "reference": "chef" })),
              ("/window/content/children/0/widget/toolbar/-", json!({ "_type_": "Menu",
                  "label": "titre", "entries": [ { "_type_": "Item", "action": "chef" } ] }))],
         &["window.content.children[0].widget.toolbar[1].entries[0].action config-table-action-mismatch"]),
        (vec![("/actions/items/-", json!({ "_type_": "Create", "id": "chef", "label": "titre",
                  "owner": "Annuaire", "reference": "chef" })),
              ("/window/content/children/1/widget/contextMenu", json!([ item("chef") ]))],
         &["window.content.children[1].widget.contextMenu[0].action config-tree-action-hidden"]),
        (vec![("/actions/items/-", json!({ "_type_": "ExportJson", "id": "exporter" })),
              ("/window/content/children/1/widget/contextMenu", json!([ item("exporter") ]))],
         &["window.content.children[1].widget.contextMenu[0].action config-tree-export"]),
        (vec![("/window/content/children/1/widget/data", json!("/annuaire/personnes"))],
         &["window.content.children[1].widget.data config-tree-data-list"]),
        (vec![("/window/content/children/1/widget/data", json!("/annuaire/personnes/adresse"))],
         &["window.content.children[1].widget.data config-data-list-traversed"]),
        (vec![("/window/content/children/1/widget/expandLevels", json!(99))],
         &["window.content.children[1].widget.expandLevels config-expand-levels"]),
        (vec![("/window/content/children/1/widget/followSelection", json!(true))],
         &["window.content.children[1].widget.followSelection config-key-without-receive"]),
        (vec![("/window/content/children/2/widget/class", json!("X"))],
         &["window.content.children[2].widget.class config-unknown-widget-class"]),
        // The charts.
        (vec![("/window/content/children/1/widget", chart("series", json!([])))],
         &["window.content.children[1].widget.series config-chart-series-count"]),
        (vec![("/window/content/children/1/widget", chart("series", json!([
            { "class": "Point", "x": "naissance", "y": "age" } ])))],
         &["window.content.children[1].widget.series[0].class config-chart-class"]),
        (vec![("/window/content/children/1/widget", chart("series", json!([
            { "class": "Personne", "x": "age", "y": "actif" } ])))],
         &["window.content.children[1].widget.series[0].x config-chart-time",
           "window.content.children[1].widget.series[0].y config-chart-number"]),
        (vec![("/window/content/children/1/widget", chart("series", json!([
            { "class": "Personne", "x": "naissance", "y": "notes" } ])))],
         &["window.content.children[1].widget.series[0].y config-chart-list"]),
        (vec![("/window/content/children/1/widget", chart("gaps", json!([
            { "class": "Personne", "start": "naissance", "end": "x" } ])))],
         &["window.content.children[1].widget.gaps[0].end config-unknown-chart-attribute"]),
        (vec![("/window/content/children/1/widget", chart("thresholds", json!([
            { "_type_": "AttributeThreshold", "of": "Point", "path": "x" },
            { "_type_": "FixedThreshold", "label": "titre", "value": 1, "unit": "m", "style": "x" },
            { "_type_": "FixedThreshold", "label": "titre", "value": 1, "unit": "x" } ])))],
         &["window.content.children[1].widget.thresholds[0].of config-threshold-class",
           "window.content.children[1].widget.thresholds[1].unit config-other-threshold-unit",
           "window.content.children[1].widget.thresholds[1].style config-unknown-view-style",
           "window.content.children[1].widget.thresholds[2].unit config-unknown-threshold-unit"]),
        (vec![("/window/content/children/1/widget", chart("series", json!([
                  { "class": "Point", "x": "jour", "y": "y", "style": {} } ]))),
              ("/window/content/children/1/widget/data", json!("/forme/points")),
              ("/window/content/children/1/widget/thresholds", json!([
                  { "_type_": "FixedThreshold", "label": "titre", "value": 1 } ]))],
         &["window.content.children[1].widget.series[0].style config-empty-view-style",
           "window.content.children[1].widget.thresholds[0].unit config-threshold-without-unit"]),
        (vec![("/window/content/children/1/widget", chart("series", json!([
                  { "class": "Point", "x": "jour", "y": "y", "style": { "rules": [
                    { "style": "x", "when": condition("z") } ] } } ]))),
              ("/window/content/children/1/widget/data", json!("/forme/points"))],
         &["window.content.children[1].widget.series[0].style.rules[0].style \
            config-unknown-view-style",
           "window.content.children[1].widget.series[0].style.rules[0].when.path \
            config-view-condition"]),
        // The presentations: their class, label and table.
        (vec![("/presentations/items/0/class", json!("X"))],
         &["presentations.items[0].class config-unknown-presentation-class"]),
        (vec![("/presentations/items/-", json!({ "class": "Personne" }))],
         &["presentations.items[2].class config-duplicate-presentation"]),
        (vec![("/presentationSets/0/presentations/0/class", json!("X"))],
         &["presentationSets[0].presentations[0].class config-in-set"]),
        (vec![("/presentations/items/1/label", json!({}))],
         &["presentations.items[1].label config-label-path-or-text"]),
        (vec![("/presentations/items/1/label/path", json!("x"))],
         &["presentations.items[1].label.path config-unknown-label-attribute"]),
        (vec![("/presentations/items/1/label/path", json!("actif"))],
         &["presentations.items[1].label.path config-boolean-label"]),
        (vec![("/presentations/items/1/label", json!({ "text": "g" })), ("/labels/items/-", text("g", "{x}"))],
         &["presentations.items[1].label.text config-unknown-template-attribute"]),
        (vec![("/presentations/items/1/label", json!({ "text": "g" })), ("/labels/items/-", text("g", "{actif}"))],
         &["presentations.items[1].label.text config-boolean-template-attribute"]),
        (vec![("/presentations/items/1/label", json!({ "text": "g" })), ("/labels/items/-", text("g", "{"))],
         &["presentations.items[1].label.text config-invalid-template"]),
        (vec![("/presentations/items/1/table/columns/1/path", json!("x"))],
         &["presentations.items[1].table.columns[1].path config-unknown-column"]),
        (vec![("/presentations/items/1/table/columns/1/path", json!("nom"))],
         &["presentations.items[1].table.columns[1].path config-duplicate-column"]),
        (vec![("/presentations/items/1/table/columns/-", json!({}))],
         &["presentations.items[1].table.columns[2].path config-empty-column"]),
        (vec![("/presentations/items/1/table/columns/-", json!({ "of": "X" }))],
         &["presentations.items[1].table.columns[2].of config-unknown-column-class"]),
        (vec![("/presentations/items/1/table/columns/-", json!({ "of": "Cercle" }))],
         &["presentations.items[1].table.columns[2].of config-column-class-not-container"]),
        (vec![("/presentations/items/1/table/columns/-", json!({ "of": "Annuaire", "path": "x" }))],
         &["presentations.items[1].table.columns[2].path config-unknown-container-column"]),
        (vec![("/presentations/items/1/table/columns/1/width", json!(1))],
         &["presentations.items[1].table.columns[1].width config-column-width"]),
        (vec![("/presentations/items/1/table/columns/1/format", json!("x"))],
         &["presentations.items[1].table.columns[1].format config-format-not-date"]),
        (vec![("/presentations/items/1/table/columns/-", json!({ "path": "naissance", "format": "x" }))],
         &["presentations.items[1].table.columns[2].format config-invalid-pattern"]),
        (vec![("/presentations/items/1/table/sort/0/path", json!("actif"))],
         &["presentations.items[1].table.sort[0].path config-unknown-sort-column"]),
        (vec![("/presentations/items/1/table/sort/-", json!({ "path": "nom" }))],
         &["presentations.items[1].table.sort[1].path config-duplicate-sort"]),
        (vec![("/presentations/items/1/table/columns/1/hideValue", json!(true))],
         &["presentations.items[1].table.columns[1].hideValue config-hidden-column"]),
        (vec![("/presentations/items/1/table/columns/0/hidden", json!(true)),
              ("/presentations/items/1/table/columns/1/hidden", json!(true))],
         &["presentations.items[1].table.columns config-no-shown-column"]),
        (vec![("/presentations/items/1/table/preparedFilters", json!([prepared("")]))],
         &["presentations.items[1].table.preparedFilters[0].name config-unnamed-prepared-filter"]),
        (vec![("/presentations/items/1/table/preparedFilters",
               json!([prepared("a"), prepared("a")]))],
         &["presentations.items[1].table.preparedFilters[1].name config-duplicate-prepared-filter",
           "presentations.items[1].table.preparedFilters[1].active config-second-active-filter"]),
        (vec![("/presentations/items/1/table/preparedFilters",
                  json!([{ "name": "a", "label": "l", "when": condition("x") }]))],
         &["presentations.items[1].table.preparedFilters[0].when.path config-condition"]),
        (vec![("/presentations/items/1/table/columns/1/icon", json!({ "_type_": "ConditionalIcon" }))],
         &["presentations.items[1].table.columns[1].icon config-empty-column-icon"]),
        (vec![("/presentations/items/1/table/columns/1/icon", json!({ "_type_": "ConditionalIcon", "default": "x",
                  "rules": [ { "icon": "i", "when": condition("x") } ] }))],
         &["presentations.items[1].table.columns[1].icon.default config-unknown-icon",
           "presentations.items[1].table.columns[1].icon.rules[0].when.path config-condition"]),
        // The tree of a class.
        (vec![("/presentations/items/0/tree/children/-", json!({ "path": "x" }))],
         &["presentations.items[0].tree.children[1].path config-unknown-tree-child"]),
        (vec![("/presentations/items/0/tree/children/-", json!({ "path": "personnes.adresse" }))],
         &["presentations.items[0].tree.children[1].path config-tree-child-list"]),
        (vec![("/presentations/items/0/tree/children/-", json!({ "path": "personnes" }))],
         &["presentations.items[0].tree.children[1].path config-duplicate-tree-child"]),
        (vec![("/presentations/items/0/tree/children/0/class", json!("Racine"))],
         &["presentations.items[0].tree.children[0].class config-tree-child-class"]),
        (vec![("/presentations/items/0/tree/children/-", json!({ "path": "doyen" }))],
         &["presentations.items[0].tree.children[1].path config-window-tree-child"]),
        (vec![("/presentationSets/0/presentations/-",
                  json!({ "class": "Annuaire", "tree": { "children": [ { "path": "doyen" } ] } })),
              ("/window/content/children/1/widget/presentations", json!("a"))],
         &["presentationSets[0].presentations[1].tree.children[0].path config-in-set"]),
        // The conditions, down to the one at fault.
        (vec![("/presentations/items/0/tree/children/0/when", condition("x"))],
         &["presentations.items[0].tree.children[0].when.path config-condition"]),
        (vec![("/presentations/items/1/form/elements/1/visible", json!({ "_type_": "And", "conditions": [
                  condition("nom"), { "_type_": "Not", "condition": { "_type_": "Compare",
                      "path": "age", "op": "EQ", "value": "x" } } ] }))],
         &["presentations.items[1].form.elements[1].visible.conditions[1].condition.value config-condition"]),
        (vec![("/presentations/items/1/form/elements/1/visible", json!({ "_type_": "Compare",
                  "path": "nom", "op": "LT", "value": "x" }))],
         &["presentations.items[1].form.elements[1].visible.op config-condition"]),
        (vec![("/presentations/items/1/icon/rules", json!([ { "icon": "i", "when": {
                  "_type_": "CompareAttributes", "path": "age", "op": "EQ", "other": "x" } } ]))],
         &["presentations.items[1].icon.rules[0].when.other config-condition"]),
        (vec![("/presentations/items/1/icon/rules", json!([ { "icon": "i", "when": {
                  "_type_": "In", "path": "age", "values": [ { "value": "1" }, { "value": "x" } ] } } ]))],
         &["presentations.items[1].icon.rules[0].when.values[1].value config-condition"]),
        (vec![("/presentations/items/1/icon/rules", json!([ { "icon": "i", "when": {
                  "_type_": "InstanceOf", "path": "parent", "class": "X" } } ]))],
         &["presentations.items[1].icon.rules[0].when.class config-condition"]),
        (vec![("/presentations/items/1/icon/rules", json!([ { "icon": "i", "when": {
                  "_type_": "Or", "conditions": [] } } ]))],
         &["presentations.items[1].icon.rules[0].when.conditions config-condition"]),
        (vec![("/presentations/items/1/icon/rules", json!([ { "icon": "i", "when": { "_type_": "Unique",
                  "path": "nom", "among": [ { "reference": "personnes" }, { "reference": "x" } ] } } ]))],
         &["presentations.items[1].icon.rules[0].when.among[1].reference config-condition"]),
        // The icons.
        (vec![("/icons/items/-", json!({ "id": "i", "file": "j.svg" }))], &["icons.items[1].id config-duplicate-icon"]),
        (vec![("/presentations/items/1/icon/default", json!("x"))],
         &["presentations.items[1].icon.default config-unknown-icon"]),
        (vec![("/presentations/items/1/icon/decorations", json!([ { "icon": "x", "when": condition("nom") } ]))],
         &["presentations.items[1].icon.decorations[0].icon config-unknown-icon"]),
        (vec![("/presentations/items/1/icon/image", json!("age"))],
         &["presentations.items[1].icon.image config-icon-image"]),
        (vec![("/presentations/items/1/icon/image", json!("surnoms"))],
         &["presentations.items[1].icon.image config-several-values"]),
        (vec![("/presentations/items/0/icon", json!({}))], &["presentations.items[0].icon config-empty-icon-section"]),
        // The units.
        (vec![("/units", json!({
            "quantities": [
                { "name": "vitesse", "units": [ { "name": "m" }, { "name": "", "factor": 0 } ] },
                { "name": "vitesse", "units": [] },
                { "name": "coordinate", "units": [] }
            ],
            "shown": [ { "unit": "km" }, { "unit": "m" }, { "unit": "x" } ] }))],
         &["units.quantities[0].units[0].name config-duplicate-unit",
           "units.quantities[0].units[1].name config-empty-unit-name",
           "units.quantities[0].units[1].factor config-unit-factor",
           "units.quantities[1].name config-duplicate-quantity",
           "units.quantities[1].units config-empty-quantity",
           "units.quantities[2].name config-reserved-quantity",
           "units.shown[1].unit config-two-shown-units",
           "units.shown[2].unit config-unknown-unit"]),
        // The styles.
        (vec![("/styles/items", json!([ { "name": "s", "color": "red" }, { "name": "s" }, { "name": "" } ])),
              ("/presentations/items/1/style", json!({ "default": "s" }))],
         &["styles.items[0].color config-invalid-color",
           "styles.items[1].name config-duplicate-style",
           "styles.items[2].name config-empty-style-name"]),
        (vec![("/presentations/items/1/style", json!({ "default": "x",
                  "rules": [ { "style": "x", "when": condition("x") } ] }))],
         &["presentations.items[1].style.default config-unknown-style",
           "presentations.items[1].style.rules[0].style config-unknown-style",
           "presentations.items[1].style.rules[0].when.path config-condition"]),
        (vec![("/presentations/items/1/table/columns/1/style", json!({}))],
         &["presentations.items[1].table.columns[1].style config-empty-style-section"]),
        // The form.
        (vec![("/presentations/items/1/form/elements/1/elements/-", field("x"))],
         &["presentations.items[1].form.elements[1].elements[1].path config-unknown-field"]),
        (vec![("/presentations/items/1/form/elements/-", widget("adresse", json!({ "_type_": "TextField" })))],
         &["presentations.items[1].form.elements[2].widget config-content-widget"]),
        (vec![("/presentations/items/1/form/elements/-", widget("adresse", json!({ "_type_": "ContentTable" })))],
         &["presentations.items[1].form.elements[2].widget config-content-not-a-list"]),
        (vec![("/presentations/items/0/form", json!({ "elements": [
                  widget("personnes", json!({ "_type_": "ContentForm" })) ] }))],
         &["presentations.items[0].form.elements[0].widget config-content-list"]),
        // Tabs, and an error in one of them.
        (vec![("/presentations/items/1/form/elements/-", json!({ "_type_": "Tabs", "tabs": [] }))],
         &["presentations.items[1].form.elements[2].tabs config-no-tab"]),
        (vec![("/presentations/items/1/form/elements/-", json!({ "_type_": "Tabs", "tabs": [
                  { "label": "titre" }, { "label": "titre", "elements": [ field("x") ] } ] }))],
         &["presentations.items[1].form.elements[2].tabs[1].elements[0].path config-unknown-field"]),
        // A content that a table shows under it, but not the dialog of a creator.
        (vec![("/presentations/items/1/form/elements/-", field("adresse")),
              ("/presentations/items/0/form", json!({ "elements": [
                  widget("personnes", json!({ "_type_": "ContentTable" })) ] }))],
         &["creators[0].class config-creator-row-content"]),
        // The section `table` of the class gives the columns, whatever its form shows.
        (vec![("/presentations/items/1/form/elements", json!([ field("adresse") ])),
              ("/presentations/items/0/form", json!({ "elements": [
                  widget("personnes", json!({ "_type_": "ContentTable" })) ] }))],
         &["creators[0].class config-creator-row-content"]),
        // The forms of the rows show this content only; in a group of the form of the table, then in a set.
        (vec![("/presentations/items/1/form/elements", json!([ field("adresse") ])),
              ("/presentations/items/1/table", Value::Null),
              ("/presentations/items/0/form", json!({ "elements": [ { "_type_": "Group", "elements": [
                  widget("personnes", json!({ "_type_": "ContentTable" })) ] } ] }))],
         &["presentations.items[0].form.elements[0].elements[0].widget config-content-no-column",
           "creators[0].class config-creator-row-content"]),
        (vec![("/presentationSets/0/presentations/0", json!({ "class": "Annuaire", "form": { "elements": [
                  widget("personnes", json!({ "_type_": "ContentTable" })) ] } })),
              ("/presentations/items/1/table", Value::Null),
              ("/presentations/items/1/form/elements", json!([ field("adresse") ]))],
         &["presentationSets[0].presentations[0].form.elements[0].widget config-in-set",
           "creators[0].class config-creator-row-content"]),
        (vec![("/presentations/items/0/form", json!({ "elements": [ widget("formes",
                  json!({ "_type_": "ContentColumns", "by": "x", "value": "x" })) ] }))],
         &["presentations.items[0].form.elements[0].widget config-content-not-one-class"]),
        (vec![("/presentations/items/0/form", json!({ "elements": [ widget("personnes",
                  json!({ "_type_": "ContentColumns", "by": "nom", "value": "parent" })) ] }))],
         &["presentations.items[0].form.elements[0].widget.by config-content-columns-by",
           "presentations.items[0].form.elements[0].widget.value config-content-columns-value"]),
        (vec![("/presentations/items/0/form", row_per("personnes", "adresse"))],
         &["presentations.items[0].form.elements[0].widget.rowPer config-content-row-per"]),
        (vec![("/presentations/items/0/form", row_per("personnes", "parent"))],
         &["presentations.items[0].form.elements[0].widget.rowPer config-content-row-per-ordered"]),
        (vec![("/presentations/items/0/form", row_per("figures", "parent"))],
         &["presentations.items[0].form.elements[0].widget.rowPer config-content-row-per-class"]),
        (vec![("/presentations/items/0/form", row_per("temoins", "parent"))],
         &["presentations.items[0].form.elements[0].widget.rowPer config-content-row-per-bounded"]),
        // A list without order, whose rows are per relative.
        (vec![("/presentations/items/0/form", row_per("amis", "parent"))], &[]),
        // The keys of the table and of the tree that have a form beside.
        (vec![("/presentations/items/0/form", json!({ "elements": [ widget("personnes",
                  json!({ "_type_": "ContentWithForm", "viewer": { "_type_": "ContentTable", "rowPer": "adresse" } })) ] }))],
         &["presentations.items[0].form.elements[0].widget.viewer.rowPer config-content-row-per"]),
        (vec![("/presentations/items/0/form", json!({ "elements": [ widget("personnes",
                  json!({ "_type_": "ContentWithForm", "viewer": { "_type_": "ContentTree", "prefill": "x" } })) ] }))],
         &["presentations.items[0].form.elements[0].widget.viewer.prefill config-unknown-prefill"]),
        (vec![("/presentations/items/0/form", json!({ "elements": [ widget("personnes",
                  json!({ "_type_": "ContentWithForm", "viewer": { "_type_": "ContentTable", "toolbar": [ item("x") ] } })) ] }))],
         &["presentations.items[0].form.elements[0].widget.viewer.toolbar[0].action config-content-toolbar-unknown-action"]),
        (vec![("/presentations/items/0/form", prefilled("x"))],
         &["presentations.items[0].form.elements[0].widget.prefill config-unknown-prefill"]),
        (vec![("/presentations/items/0/form", prefilled("ortelia:presentation"))],
         &["presentations.items[0].form.elements[0].widget.prefill config-prefill-target"]),
        (vec![("/presentations/items/0/form", json!({ "elements": [ widget("personnes",
                  json!({ "_type_": "ContentTree", "prefill": "ortelia:menu-bar" })) ] }))],
         &["presentations.items[0].form.elements[0].widget.prefill config-prefill-target-menu-bar"]),
        // A content in a tree: a child that the trees of the window refuse too, then `fill`.
        (vec![("/presentations/items/0/form", json!({ "elements": [
                  widget("personnes", json!({ "_type_": "ContentTree" })) ] })),
              ("/presentations/items/1/tree", json!({ "children": [ { "path": "parent" } ] }))],
         &["presentations.items[1].tree.children[0].path config-window-tree-child",
           "presentations.items[0].form.elements[0].widget config-content-tree-child"]),
        (vec![("/presentations/items/0/form", filled("Personne", "age", "x"))],
         &["presentations.items[0].form.elements[0].widget.fill.attribute config-content-fill-attribute",
           "presentations.items[0].form.elements[0].widget.fill.chooser config-content-fill-unknown-chooser"]),
        (vec![("/presentations/items/0/form", filled("X", "nom", "ch"))],
         &["presentations.items[0].form.elements[0].widget.fill.class config-content-fill-unknown-class",
           "presentations.items[0].form.elements[0].widget.fill.chooser config-content-fill-chooser"]),
        (vec![("/choosers/0/result", json!("Path")),
              ("/presentations/items/0/form", filled_in("etiquettes", "Personne", "nom", "ch"))],
         &["presentations.items[0].form.elements[0].widget.fill.class config-content-fill-class"]),
        // The toolbar of a content in a table.
        (vec![("/presentations/items/0/form", toolbar(json!([ item("x") ])))],
         &["presentations.items[0].form.elements[0].widget.toolbar[0].action config-content-toolbar-unknown-action"]),
        (vec![("/presentations/items/0/form", toolbar(json!([ item("quitter"), item("quitter") ])))],
         &["presentations.items[0].form.elements[0].widget.toolbar[1].action config-content-toolbar-duplicate-action"]),
        (vec![("/presentations/items/0/form", toolbar(json!([ item("creer") ])))],
         &["presentations.items[0].form.elements[0].widget.toolbar[0].action config-content-toolbar-widget-action"]),
        (vec![("/presentations/items/0/form", toolbar(json!([ { "_type_": "Menu", "label": "titre", "entries": [] } ])))],
         &["presentations.items[0].form.elements[0].widget.toolbar[0].entries config-content-toolbar-empty-menu"]),
        (vec![("/presentations/items/0/form", toolbar(json!([ { "_type_": "Languages" } ])))],
         &["presentations.items[0].form.elements[0].widget.toolbar[0] config-content-toolbar-entry"]),
        // No concrete class: no columns.
        (vec![("/presentations/items/0/form", json!({ "elements": [
                  widget("formes", json!({ "_type_": "ContentTable" })) ] }))],
         &["presentations.items[0].form.elements[0].widget config-content-no-class"]),
        (vec![("/presentations/items/1/form/elements/0", widget("nom", json!({ "_type_": "CheckBox" })))],
         &["presentations.items[1].form.elements[0].widget config-widget-mismatch"]),
        (vec![("/presentations/items/1/form/elements/0/cell", json!({ "span": 9 }))],
         &["presentations.items[1].form.elements[0].cell.span config-span-out-of-grid"]),
        (vec![("/presentations/items/1/form/elements/0/labelCell", json!({ "span": 9 }))],
         &["presentations.items[1].form.elements[0].labelCell.span config-span-out-of-grid"]),
        (vec![("/presentations/items/1/form/columns", json!([ {}, { "grow": -1.0 } ]))],
         &["presentations.items[1].form.columns[1].grow config-grow-value"]),
        (vec![("/presentations/items/1/form/elements/0", widget("nom", json!({ "_type_": "TextArea", "rows": 0 })))],
         &["presentations.items[1].form.elements[0].widget.rows config-text-area-rows"]),
        (vec![("/presentations/items/1/form/elements/0",
               widget("naissance", json!({ "_type_": "DateField", "format": "x" })))],
         &["presentations.items[1].form.elements[0].widget.format config-field-pattern"]),
        // The descriptions of the properties.
        (vec![("/presentations/items/1/features/-", json!({ "path": "x" }))],
         &["presentations.items[1].features[1].path config-unknown-feature"]),
        (vec![("/presentations/items/1/features/-", json!({ "path": "age" }))],
         &["presentations.items[1].features[1].path config-duplicate-feature"]),
        (vec![("/presentations/items/1/features/-", json!({ "path": "parent" }))],
         &["presentations.items[1].features[1].path config-feature-reference"]),
        (vec![("/presentations/items/1/features/-", json!({ "path": "nom", "removable": false }))],
         &["presentations.items[1].features[1].removable config-feature-removable"]),
        (vec![("/presentations/items/1/features/-", json!({ "path": "surnoms", "chooser": "x", "editable": false }))],
         &["presentations.items[1].features[1].editable config-feature-list",
           "presentations.items[1].features[1].chooser config-feature-list"]),
        (vec![("/presentations/items/1/features/-", json!({ "path": "nom", "chooser": "x" }))],
         &["presentations.items[1].features[1].chooser config-unknown-feature-chooser"]),
        (vec![("/presentations/items/1/features/-", json!({ "path": "nom", "chooser": "ch" }))],
         &["presentations.items[1].features[1].chooser config-feature-chooser-mismatch"]),
        (vec![("/presentations/items/1/features/0/path", json!("nom"))],
         &["presentations.items[1].features[0].values config-feature-values-type"]),
        (vec![("/presentations/items/1/features/0/values/-", json!({ "value": "x", "label": "titre" }))],
         &["presentations.items[1].features[0].values[1].value config-invalid-feature-value"]),
        (vec![("/presentations/items/1/features/0/values/-", json!({ "value": "-1", "label": "titre" }))],
         &["presentations.items[1].features[0].values[1].value config-duplicate-feature-value"]),
        (vec![("/presentations/items/1/features/0/values/-", json!({ "value": "2", "label": "titre" }))],
         &["presentations.items[1].features[0].values[1].label config-duplicate-value-text",
           "presentations.items[1].features[0].values[1].label config-duplicate-value-text"]),
        // The sets and the choosers.
        (vec![("/presentationSets/-", json!({ "name": "a" }))],
         &["presentationSets[2].name config-duplicate-presentation-set"]),
        (vec![("/presentationSets/1/extends", json!("x"))],
         &["presentationSets[1].extends config-unknown-parent-set"]),
        (vec![("/presentationSets/0/extends", json!("b"))],
         &["presentationSets[0].extends config-presentation-set-cycle"]),
        (vec![("/choosers/-", json!({ "_type_": "TreeChooser", "id": "ch", "source": ".", "result": "Path",
            "selectable": [ { "class": "Personne" } ] }))],
         &["choosers[1].id config-duplicate-chooser"]),
        (vec![("/choosers/0/presentations", json!("x"))],
         &["choosers[0].presentations config-unknown-chooser-set"]),
        (vec![("/choosers/0/source", json!("x"))], &["choosers[0].source config-invalid-chooser-source"]),
        (vec![("/choosers/0/source", Value::Null)], &["choosers[0] config-chooser-start"]),
        (vec![("/choosers/0/source", Value::Null), ("/choosers/0/origins", json!([
                { "class": "X" }, { "class": "Annuaire" }, { "class": "Annuaire" } ]))],
         &["choosers[0].origins[0].class config-unknown-origin-class",
           "choosers[0].origins[2].class config-duplicate-origin"]),
        (vec![("/choosers/0/source", json!("/x"))],
         &["choosers[0].source config-unknown-chooser-source-segment"]),
        (vec![("/choosers/0/source", json!("/annuaire/personnes"))],
         &["choosers[0].source config-chooser-source-list"]),
        (vec![("/choosers/0/selectable", json!([]))],
         &["choosers[0].selectable config-no-selectable-class"]),
        (vec![("/choosers/0/selectable/-", json!({ "class": "X" }))],
         &["choosers[0].selectable[1].class config-unknown-selectable-class"]),
        (vec![("/choosers/0/selectable/0/when", condition("x"))],
         &["choosers[0].selectable[0].when.path config-chooser-condition"]),
        (vec![("/choosers/-", images(json!({ "target": "/annuaire", "folder": "../images" })))],
         &["choosers[1].target config-invalid-list-target", "choosers[1].file config-image-attribute",
           "choosers[1].folder config-image-folder"]),
        (vec![("/choosers/-", images(json!({ "library": "x" })))],
         &["choosers[1].file config-image-attribute", "choosers[1].library config-unknown-image-library"]),
        (vec![("/choosers/-", images(json!({ "class": "X" })))],
         &["choosers[1].class config-unknown-list-class"]),
        (vec![("/choosers/-", json!({ "_type_": "FileChooser", "id": "f", "extension": ".json" }))],
         &["choosers[1].extension config-file-extension"]),
        // The creators, and the descriptions that cite them.
        (vec![("/creators/-", json!({ "id": "cr", "label": "titre", "target": "/annuaire/personnes",
            "class": "Personne" }))],
         &["creators[1].id config-duplicate-creator"]),
        (vec![("/creators/0/presentations", json!("x"))],
         &["creators[0].presentations config-unknown-creator-set"]),
        (vec![("/creators/0/target", json!("/annuaire"))],
         &["creators[0].target config-invalid-list-target"]),
        (vec![("/creators/0/target", json!("/x"))],
         &["creators[0].target config-unknown-list-segment"]),
        (vec![("/creators/0/class", json!("X"))], &["creators[0].class config-unknown-list-class"]),
        (vec![("/creators/0/class", json!("Annuaire"))],
         &["creators[0].class config-class-not-in-list"]),
        (vec![("/creators/0/target", json!("/annuaire/etiquettes")), ("/creators/0/class", json!("Etiquette"))],
         &["creators[0].class config-abstract-list-class"]),
        (vec![("/creators/0/target", json!("/annuaire/etiquettes")), ("/creators/0/class", json!("Note"))],
         &["creators[0].class config-list-class-without-identifier"]),
        (vec![("/presentations/items/1/features/-", json!({ "path": "nom", "creator": "x" }))],
         &["presentations.items[1].features[1].creator config-unknown-feature-creator"]),
        (vec![("/presentations/items/1/features/0/creator", json!("cr"))],
         &["presentations.items[1].features[0].creator config-feature-creator-mismatch"]),
        // The labels.
        (vec![("/labels/items/0/texts/-", json!({ "lang": "de", "text": "T" }))],
         &["labels.items[0].texts[1].lang config-undeclared-label-language"]),
        (vec![("/labels/items/0/texts/-", json!({ "lang": "fr", "text": "T" }))],
         &["labels.items[0].texts[1].lang config-duplicate-label-language"]),
        (vec![("/labels/items/-", text("titre", "T"))], &["labels.items[2].key config-duplicate-text"]),
        (vec![("/labels/items/-", text("a.b", "T"))], &["labels.items[2].key config-text-key"]),
        // The warnings.
        (vec![("/labels/items/-", element("Personne.x"))], &["labels.items[2].element config-unknown-element-label"]),
        (vec![("/labels/items/-", json!({ "_type_": "ElementLabel", "element": "Personne.nom", "class": "X",
            "texts": [] }))],
         &["labels.items[2].class config-unknown-element-label-of-class"]),
        (vec![("/labels/items/-", element("Double"))], &["labels.items[2].element config-ambiguous-element-label"]),
        (vec![("/labels/items/-", element("Personne"))], &["labels.items[2].element config-duplicate-element-label"]),
        (vec![("/labels/items/-", element("Annuaire")), ("/labels/items/-", text("rien", "T"))],
         &["labels.items[3].key config-unused-text"]),
        (vec![("/channels/-", json!({ "id": "d" }))], &["channels[1].id config-unused-channel"]),
        (vec![("/window/content/children/0/widget/send", Value::Null)],
         &["channels[0].id config-channel-without-sender"]),
        (vec![("/icons/items/-", json!({ "id": "j", "file": "j.svg" }))], &["icons.items[1].id config-unused-icon"]),
        (vec![("/styles/items", json!([ { "name": "s" } ]))], &["styles.items[0].name config-unused-style"]),
        // Without root, then without model: the declarations that need one.
        (vec![("/model/root", Value::Null)],
         &["sources[0] config-no-root", "choosers[0] config-no-root", "creators[0] config-no-root",
           "window.content.children[0] config-no-root",
           "window.content.children[1] config-no-root"]),
    ]
}

/// What the check finds in the application changed by `changes`: `place message`.
fn found(changes: &[(&str, Value)]) -> Vec<String> {
    let model = Model::compile(&[ModelFile::parse(MODEL).expect("parse")]).expect("compile");
    let mut json = app();
    for (pointer, value) in changes {
        set(&mut json, pointer, value.clone());
    }
    let file = AppFile::parse(&json.to_string()).unwrap_or_else(|e| panic!("{e}: {changes:?}"));
    let text = |at: &Location, id: &str| format!("{at} {id}");
    match file.check_located(&model) {
        Ok(app) => (app.warnings.iter())
            .map(|w| text(&w.at, w.what.user_message().id))
            .collect(),
        Err(errors) => (errors.iter())
            .map(|e| text(&e.at, e.what.user_message().id))
            .collect(),
    }
}

/// Every case gives its places; and the application they change has nothing to report.
#[test]
fn places_of_the_errors_and_of_the_warnings() {
    assert_eq!(found(&[]), Vec::<String>::new());
    let mut wrong = String::new();
    for (changes, expected) in cases() {
        let found = found(&changes);
        if found != expected {
            wrong += &format!("{changes:?}\n  found    {found:?}\n  expected {expected:?}\n");
        }
    }
    assert!(wrong.is_empty(), "{wrong}");
}

/// Scenario "Identifiant en double": the place of the second declaration, not of a neighbour.
#[test]
fn place_of_the_first_and_third_actions() {
    let first = json!({ "_type_": "Quit", "id": "creer" });
    assert_eq!(
        found(&[("/actions/items/2", first), ("/window/menu", Value::Null)]),
        ["actions.items[2].id config-duplicate-action"]
    );
}

/// Without model, each declaration that needs one.
#[test]
fn places_without_model() {
    let found = found(&[("/model", Value::Null)]);
    for place in [
        "sources[0]",
        "choosers[0]",
        "creators[0]",
        "presentations.items[1]",
        "actions.items[0]",
        "window.content.children[0]",
    ] {
        assert!(
            found.contains(&format!("{place} config-no-model")),
            "{place}: {found:?}"
        );
    }
    let in_set = "presentationSets[0].presentations[0] config-in-set".to_owned();
    assert!(found.contains(&in_set), "{found:?}");
}

/// A new error or warning must have its place tested: each message of the samples appears in the
/// cases, but that of the reading of the file, which comes before the check, and that of the
/// design mode.
#[test]
fn every_message_has_a_tested_place() {
    let mut tested: BTreeSet<&str> = (cases().iter())
        .flat_map(|(_, expected)| *expected)
        .map(|text| text.rsplit_once(' ').expect("place message").1)
        .collect();
    // Tested by `places_without_model`.
    tested.insert("config-no-model");
    let missing: BTreeSet<&str> = (crate::message::samples().iter())
        .map(|message| message.id)
        .filter(|id| id.starts_with("config-") && !tested.contains(id))
        .filter(|id| !["config-version", "config-other-model-file"].contains(id))
        .collect();
    assert_eq!(missing, BTreeSet::new());
}

/// The places as the check builds them.
#[test]
fn places() {
    let mut found = Vec::new();
    let mut report = Report::new(&mut found);
    report.push("languages", 0);
    {
        let mut table = report.at("presentations.items[2].table");
        table.push_here(1);
        table.at("columns[1]").push("path", 2);
        table.at_root("actions.items[0]").push("id", 3);
    }
    report.push_here(4);
    report.wrap(3, |n| n * 10);
    let texts: Vec<_> = found.iter().map(|f| (f.at.to_string(), f.what)).collect();
    assert_eq!(
        texts,
        [
            ("languages".to_owned(), 0),
            ("presentations.items[2].table".to_owned(), 1),
            ("presentations.items[2].table.columns[1].path".to_owned(), 2),
            ("actions.items[0].id".to_owned(), 30),
            (String::new(), 40),
        ]
    );
    assert_eq!(found[2].at.key.as_deref(), Some("path"));
    let step = |key: &str, index| Step {
        key: key.to_owned(),
        index,
    };
    assert_eq!(
        found[2].at.steps,
        [
            step("presentations", None),
            step("items", Some(2)),
            step("table", None),
            step("columns", Some(1))
        ]
    );
}
