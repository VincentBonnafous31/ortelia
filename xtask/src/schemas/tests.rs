//! Tests of the module `schemas`.

use super::*;
use serde_json::Value;

fn schema(name: &str) -> Value {
    let text = generate()
        .into_iter()
        .find(|(path, _)| path.ends_with(name))
        .expect("schema")
        .1;
    serde_json::from_str(&text).expect("JSON")
}

/// The names of the properties of an object schema.
fn keys(object: &Value) -> Vec<&str> {
    object["properties"]
        .as_object()
        .expect("properties")
        .keys()
        .map(String::as_str)
        .collect()
}

/// Scenario "Génération des deux schémas".
#[test]
fn both_schemas_are_written_and_refuse_unknown_keys() {
    let dir = tempfile::tempdir().expect("temporary folder");
    let written = write(dir.path()).expect("write");
    assert_eq!(
        written,
        ["schemas/app.schema.json", "schemas/model.schema.json"]
    );
    for path in written {
        let text = std::fs::read_to_string(dir.path().join(path)).expect("read");
        let schema: Value = serde_json::from_str(&text).expect("JSON");
        assert_eq!(
            schema["$schema"], "http://json-schema.org/draft-07/schema#",
            "{path}"
        );
        assert_eq!(schema["type"], "object", "{path}");
        assert_eq!(schema["additionalProperties"], false, "{path}");
        // The files do not name their schema: `$schema` is an unknown key like another.
        assert!(!keys(&schema).contains(&"$schema"), "{path}");
    }
}

/// The kinds that the object schemas of `schema` describe, each with its keys: the same widget may
/// be described in two families.
fn described_kinds(schema: &Value, found: &mut Vec<(String, Vec<String>)>) {
    match schema {
        Value::Object(object) => {
            if let Some(kind) = schema["properties"]["_type_"]["const"].as_str() {
                let keys = keys(schema).into_iter().map(str::to_owned).collect();
                found.push((kind.to_owned(), keys));
            }
            (object.values()).for_each(|value| described_kinds(value, found));
        }
        Value::Array(values) => {
            (values.iter()).for_each(|value| described_kinds(value, found));
        }
        _ => {}
    }
}

/// The kinds (values of `_type_`) that the object schemas of `schema` describe, in its order.
fn kinds<'a>(schema: &'a Value, found: &mut Vec<&'a str>) {
    match schema {
        Value::Object(object) => {
            if let Some(kind) = schema["properties"]["_type_"]["const"].as_str() {
                found.push(kind);
            }
            object.values().for_each(|value| kinds(value, found));
        }
        Value::Array(values) => values.iter().for_each(|value| kinds(value, found)),
        _ => {}
    }
}

/// Scenarios "Un nom par genre" and "Entrées de menu": a kind is the name of a class of the
/// model of `app.json`, so that no name may be that of two objects.
#[test]
fn one_name_per_kind() {
    let app = schema("app.schema.json");
    let mut found = Vec::new();
    kinds(&app, &mut found);
    for kind in ["ElementLabel", "Menu", "MenuSeparator", "Separator", "View"] {
        assert!(found.contains(&kind), "{kind}: {found:?}");
    }
    let mut objects = Vec::new();
    described_kinds(&app, &mut objects);
    objects.sort_unstable();
    objects.dedup();
    let twice = objects.windows(2).find(|two| two[0].0 == two[1].0);
    assert_eq!(twice, None, "a name for two objects");

    let mut entries = Vec::new();
    kinds(&app["definitions"]["MenuEntryDef"], &mut entries);
    assert_eq!(
        entries,
        ["Menu", "Item", "MenuSeparator", "Languages", "UnitMenus"]
    );
}

/// Scenario "Langues et libellés".
#[test]
fn languages_and_labels() {
    let app = schema("app.schema.json");
    let definitions = &app["definitions"];
    let language = &definitions["LanguageDef"];
    assert_eq!(keys(language), ["code"]);
    assert_eq!(language["required"], serde_json::json!(["code"]));
    let labels = definitions["LabelItem"]["oneOf"].as_array();
    let [element, text] = &labels.expect("LabelItem")[..] else {
        panic!("two variants of LabelItem")
    };
    assert_eq!(element["properties"]["_type_"]["const"], "ElementLabel");
    assert_eq!(keys(element), ["_type_", "element", "class", "texts"]);
    assert_eq!(text["properties"]["_type_"]["const"], "TextLabel");
    assert_eq!(keys(text), ["_type_", "key", "texts"]);
    let required = |object: &Value| {
        let mut required: Vec<String> =
            serde_json::from_value(object["required"].clone()).expect("required");
        required.sort();
        required
    };
    assert_eq!(required(element), ["_type_", "element"]);
    assert_eq!(required(text), ["_type_", "key"]);
    for label in [element, text] {
        assert_eq!(label["properties"]["texts"]["type"], "array");
    }
    assert_eq!(required(&definitions["LabelText"]), ["lang", "text"]);
}

/// Scenario "Clés du schéma de `app.json`".
#[test]
fn keys_of_the_app_schema() {
    let app = schema("app.schema.json");
    assert_eq!(
        keys(&app),
        [
            "formatVersion",
            "id",
            "name",
            "labels",
            "icons",
            "styles",
            "units",
            "model",
            "sources",
            "channels",
            "actions",
            "presentations",
            "presentationSets",
            "choosers",
            "creators",
            "window",
            "windows"
        ]
    );
    // Draft 7 puts the definitions under `definitions`.
    // A source is polymorphic by `_type_`: `File`, then `ModelImports`.
    let variants = app["definitions"]["SourceDef"]["oneOf"]
        .as_array()
        .expect("SourceDef");
    let [source, imports] = &variants[..] else {
        panic!("two kinds of source")
    };
    assert_eq!(source["properties"]["_type_"]["const"], "File");
    // Scenario "Clé `readOnly`": optional, a boolean.
    assert_eq!(
        keys(source),
        [
            "_type_", "id", "format", "file", "label", "target", "readOnly"
        ]
    );
    assert_eq!(source["properties"]["readOnly"]["type"], "boolean");
    assert_eq!(
        source["required"],
        serde_json::json!(["_type_", "id", "format", "target"])
    );
    assert_eq!(source["additionalProperties"], false);
    // Scenario "Fichier d'une source des modèles importés" (`app-config`): no `file`.
    assert_eq!(imports["properties"]["_type_"]["const"], "ModelImports");
    assert_eq!(keys(imports), ["_type_", "id", "of", "label", "target"]);
    assert_eq!(
        imports["required"],
        serde_json::json!(["_type_", "id", "of", "target"])
    );
    assert_eq!(imports["additionalProperties"], false);
    assert_eq!(
        app["definitions"]["SourceFormat"]["enum"],
        serde_json::json!(["json"])
    );
    let channel = &app["definitions"]["ChannelDef"];
    assert_eq!(keys(channel), ["id"]);
    assert_eq!(channel["required"], serde_json::json!(["id"]));
    assert_eq!(channel["additionalProperties"], false);
    let icon = &app["definitions"]["IconDef"];
    assert_eq!(keys(icon), ["id", "file"]);
    assert_eq!(icon["required"], serde_json::json!(["id", "file"]));
    assert_eq!(icon["additionalProperties"], false);
    for key in ["id", "file"] {
        assert_eq!(icon["properties"][key]["type"], "string", "{key}");
    }
}

/// Scenario "Actions polymorphes": each kind of action is an object whose `_type_` is a
/// constant, with the common keys and its own.
#[test]
fn polymorphic_actions() {
    let app = schema("app.schema.json");
    let definitions = &app["definitions"];
    let holder = &definitions["ActionsDef"];
    assert_eq!(keys(holder), ["items"]);
    assert_eq!(holder["type"], "object");
    assert!(holder.get("required").is_none(), "{holder}");
    assert_eq!(
        holder["properties"]["items"]["items"]["$ref"],
        "#/definitions/ActionDef"
    );
    let variants = definitions["ActionDef"]["oneOf"]
        .as_array()
        .expect("ActionDef");
    let [
        create,
        delete,
        sources @ ..,
        save_all,
        quit,
        toggle_design,
        sync_labels,
        sync_presentations,
        import_model,
        export_csv,
        export_json,
        export_xml,
        open_window,
    ] = &variants[..]
    else {
        panic!("the variants of ActionDef")
    };
    // The actions on a source: `id` only is required, `source` is optional.
    let kinds: Vec<&Value> = sources
        .iter()
        .map(|a| &a["properties"]["_type_"]["const"])
        .collect();
    assert_eq!(
        kinds,
        [
            "NewSource",
            "OpenSource",
            "ReloadSource",
            "SaveSource",
            "SaveSourceAs"
        ]
    );
    for action in sources {
        assert_eq!(
            keys(action),
            ["_type_", "id", "label", "shortcut", "source"]
        );
        assert_eq!(action["required"], serde_json::json!(["_type_", "id"]));
        assert_eq!(action["additionalProperties"], false);
    }
    assert_eq!(create["properties"]["_type_"]["const"], "Create");
    assert_eq!(delete["properties"]["_type_"]["const"], "Delete");
    assert_eq!(
        keys(create),
        [
            "_type_",
            "id",
            "label",
            "shortcut",
            "owner",
            "reference",
            "class"
        ]
    );
    assert_eq!(
        create["required"],
        serde_json::json!(["_type_", "id", "label", "owner", "reference"])
    );
    assert_eq!(keys(delete), ["_type_", "id", "label", "shortcut", "class"]);
    assert_eq!(
        delete["required"],
        serde_json::json!(["_type_", "id", "label"])
    );
    for action in [create, delete] {
        assert_eq!(action["additionalProperties"], false);
        let properties = &action["properties"];
        for key in ["id", "label"] {
            assert_eq!(properties[key]["type"], "string", "{key}");
        }
        assert!(
            properties["shortcut"]["type"]
                .as_array()
                .is_some_and(|types| types.contains(&Value::from("string"))),
            "{}",
            properties["shortcut"]
        );
    }
    // The actions of the window: `id` only is required.
    for (action, name) in [
        (save_all, "SaveAll"),
        (quit, "Quit"),
        (toggle_design, "ToggleDesign"),
        (sync_labels, "SyncLabels"),
        (sync_presentations, "SyncPresentations"),
        (import_model, "ImportModel"),
        (export_json, "ExportJson"),
        (export_xml, "ExportXml"),
    ] {
        assert_eq!(action["properties"]["_type_"]["const"], name);
        assert_eq!(keys(action), ["_type_", "id", "label", "shortcut"]);
        assert_eq!(action["required"], serde_json::json!(["_type_", "id"]));
        assert_eq!(action["additionalProperties"], false);
    }
    assert_eq!(export_csv["properties"]["_type_"]["const"], "ExportCsv");
    assert_eq!(
        keys(export_csv),
        [
            "_type_",
            "id",
            "label",
            "shortcut",
            "separator",
            "decimalSeparator"
        ]
    );
    assert_eq!(export_csv["required"], serde_json::json!(["_type_", "id"]));
    assert_eq!(open_window["properties"]["_type_"]["const"], "OpenWindow");
    assert_eq!(
        keys(open_window),
        ["_type_", "id", "label", "shortcut", "window"]
    );
    assert_eq!(
        open_window["required"],
        serde_json::json!(["_type_", "id", "window"])
    );
}

/// Specification `config-schemas`, scenario "Barre de menus d'une fenêtre secondaire": the keys of
/// a secondary window, and no other.
#[test]
fn keys_of_a_secondary_window() {
    let app = schema("app.schema.json");
    assert_eq!(
        app["properties"]["windows"]["items"]["$ref"],
        "#/definitions/SecondaryWindowDef"
    );
    let window = &app["definitions"]["SecondaryWindowDef"];
    assert_eq!(
        keys(window),
        ["id", "title", "width", "height", "openAtStart", "content"]
    );
    assert_eq!(window["required"], serde_json::json!(["id"]));
    assert_eq!(window["additionalProperties"], false);
}

/// Scenario "Contenu polymorphe de la fenêtre": each variant is an object whose `_type_` is
/// a constant, without other keys than its own.
#[test]
fn polymorphic_content_of_the_window() {
    let app = schema("app.schema.json");
    let definitions = &app["definitions"];
    // Scenario "Modèle et fenêtre facultatifs": an optional object is a choice between its
    // schema and `null`.
    let window = &definitions["WindowDef"];
    assert_eq!(
        window["properties"]["content"]["anyOf"][0]["$ref"],
        "#/definitions/Content"
    );
    assert!(window["required"].is_null(), "{window}");
    let model = &definitions["ModelSection"];
    assert_eq!(keys(model), ["file", "root"]);
    assert_eq!(model["required"], serde_json::json!(["file"]));
    assert_eq!(
        app["required"],
        serde_json::json!([
            "formatVersion",
            "id",
            "name",
            "labels",
            "icons",
            "styles",
            "actions",
            "presentations",
            "window"
        ])
    );
    let variants = |name: &str| definitions[name]["oneOf"].as_array().expect(name).clone();
    let [view, split, stack] = &variants("Content")[..] else {
        panic!("three variants of Content")
    };
    assert_eq!(view["properties"]["_type_"]["const"], "View");
    assert_eq!(keys(view), ["_type_", "id", "weight", "title", "widget"]);
    assert_eq!(view["additionalProperties"], false);
    assert_eq!(
        view["required"],
        serde_json::json!(["_type_", "id", "widget"])
    );
    assert_eq!(view["properties"]["widget"]["$ref"], "#/definitions/Widget");
    // The children of a split are contents of the same type: the schema is recursive.
    assert_eq!(split["properties"]["_type_"]["const"], "Split");
    assert_eq!(
        keys(split),
        ["_type_", "id", "weight", "title", "direction", "children"]
    );
    assert_eq!(split["additionalProperties"], false);
    assert_eq!(
        split["required"],
        serde_json::json!(["_type_", "id", "direction", "children"])
    );
    assert_eq!(
        split["properties"]["children"]["items"]["$ref"],
        "#/definitions/Content"
    );
    assert_eq!(stack["properties"]["_type_"]["const"], "TabStack");
    assert_eq!(
        keys(stack),
        [
            "_type_",
            "id",
            "weight",
            "title",
            "followSelection",
            "children"
        ]
    );
    for content in [view, split, stack] {
        let weight = &content["properties"]["weight"]["type"];
        assert_eq!(*weight, serde_json::json!(["number", "null"]));
    }
    let consts: Vec<Value> = variants("Widget")
        .iter()
        .map(|w| w["properties"]["_type_"]["const"].clone())
        .collect();
    assert_eq!(
        consts,
        serde_json::json!(["Table", "Empty", "Form", "Tree", "Chart"])
            .as_array()
            .expect("array")[..]
    );
}

/// Scenario "Clés d'une vue et de ses widgets": the view has only its identifier and its
/// widget, which carries its data and its channels.
#[test]
fn keys_of_a_view_and_its_widgets() {
    let app = schema("app.schema.json");
    let definitions = &app["definitions"];
    let view = &definitions["Content"]["oneOf"][0];
    assert_eq!(keys(view), ["_type_", "id", "weight", "title", "widget"]);
    let widgets = definitions["Widget"]["oneOf"].as_array().expect("Widget");
    let [table, empty, form, tree, chart] = &widgets[..] else {
        panic!("five variants of Widget")
    };
    for (widget, name) in [
        (table, "Table"),
        (empty, "Empty"),
        (form, "Form"),
        (tree, "Tree"),
        (chart, "Chart"),
    ] {
        assert_eq!(widget["properties"]["_type_"]["const"], name);
        assert_eq!(widget["additionalProperties"], false, "{name}");
    }
    // An optional key accepts `null` beside its type.
    let optional_of = |value: &Value, type_name: &str| {
        assert!(
            value["type"]
                .as_array()
                .is_some_and(|types| types.contains(&Value::from(type_name))),
            "{value}"
        );
    };
    assert_eq!(
        keys(table),
        [
            "_type_",
            "document",
            "from",
            "data",
            "send",
            "receive",
            "followSelection",
            "toolbar",
            "contextMenu",
            "presentations"
        ]
    );
    assert_eq!(
        keys(tree),
        [
            "_type_",
            "data",
            "expandLevels",
            "send",
            "receive",
            "followSelection",
            "expandAll",
            "collapseAll",
            "filter",
            "contextMenu",
            "presentations"
        ]
    );
    for widget in [table, tree] {
        assert_eq!(widget["required"], serde_json::json!(["_type_", "data"]));
        let properties = &widget["properties"];
        assert_eq!(properties["data"]["type"], "string");
        optional_of(&properties["send"], "string");
        assert_eq!(properties["receive"]["type"], "array");
        assert_eq!(properties["receive"]["items"]["type"], "string");
        assert_eq!(properties["contextMenu"]["type"], "array");
        assert_eq!(
            properties["contextMenu"]["items"]["$ref"],
            "#/definitions/MenuEntryDef"
        );
    }
    optional_of(&tree["properties"]["expandLevels"], "integer");
    // Scenario "Clés dans le schéma": the document of a table, the following of the selection
    // by a tree, and neither in a form.
    optional_of(&table["properties"]["document"], "string");
    optional_of(&tree["properties"]["followSelection"], "boolean");
    for button in ["expandAll", "collapseAll", "filter"] {
        assert_eq!(tree["properties"][button]["type"], "boolean");
    }
    assert_eq!(
        table["properties"]["toolbar"]["items"]["$ref"],
        "#/definitions/MenuEntryDef"
    );
    assert_eq!(
        keys(form),
        [
            "_type_",
            "class",
            "send",
            "receive",
            "banner",
            "presentations"
        ]
    );
    optional_of(&form["properties"]["banner"], "boolean");
    // The set of presentations of a widget, by its name.
    for widget in [table, form, tree] {
        optional_of(&widget["properties"]["presentations"], "string");
    }
    assert_eq!(form["required"], serde_json::json!(["_type_"]));
    assert_eq!(keys(empty), ["_type_"]);
    assert_eq!(empty["required"], serde_json::json!(["_type_"]));

    // Scenario "Clés d'une courbe": its series, whose style is optional, its gaps, whose end is, and
    // the two kinds of thresholds.
    assert_eq!(
        keys(chart),
        [
            "_type_",
            "from",
            "data",
            "series",
            "gaps",
            "thresholds",
            "send",
            "receive",
            "followSelection"
        ]
    );
    assert_eq!(
        chart["required"],
        serde_json::json!(["_type_", "data", "series"])
    );
    for (key, definition, names, required) in [
        (
            "series",
            "SeriesDef",
            &["class", "x", "y", "style"][..],
            &["class", "x", "y"][..],
        ),
        (
            "gaps",
            "GapDef",
            &["class", "start", "end"],
            &["class", "start"],
        ),
    ] {
        let items = &chart["properties"][key]["items"]["$ref"];
        assert_eq!(*items, format!("#/definitions/{definition}"));
        let definition = &definitions[definition];
        assert_eq!(keys(definition), names);
        assert_eq!(definition["required"], serde_json::json!(required));
        assert_eq!(definition["additionalProperties"], false);
    }
    let kinds = definitions["ThresholdDef"]["oneOf"].as_array();
    let kinds = kinds.expect("the kinds of thresholds").iter();
    let kinds: Vec<_> = (kinds)
        .map(|kind| (keys(kind), kind["required"].clone()))
        .collect();
    assert_eq!(
        kinds,
        [
            (
                vec!["_type_", "label", "value", "unit", "style"],
                serde_json::json!(["_type_", "label", "value"])
            ),
            (
                vec!["_type_", "of", "path", "style"],
                serde_json::json!(["_type_", "of", "path"])
            ),
        ]
    );
}

/// Scenario "Éléments polymorphes d'un formulaire": the elements of a form and of a group
/// are the same polymorphic type, and so is the widget of a field.
#[test]
fn polymorphic_elements_of_a_form() {
    let app = schema("app.schema.json");
    let definitions = &app["definitions"];
    let consts = |name: &str| -> Vec<String> {
        definitions[name]["oneOf"]
            .as_array()
            .expect(name)
            .iter()
            .map(|variant| {
                assert_eq!(variant["additionalProperties"], false, "{name}");
                variant["properties"]["_type_"]["const"]
                    .as_str()
                    .expect("const")
                    .to_owned()
            })
            .collect()
    };
    // An optional key is `anyOf` a definition and `null`.
    let optional_ref = |value: &Value| value["anyOf"][0]["$ref"].clone();
    let presentation = &definitions["PresentationDef"];
    assert_eq!(
        optional_ref(&presentation["properties"]["form"]),
        "#/definitions/FormDef"
    );
    assert_eq!(
        definitions["FormDef"]["properties"]["elements"]["items"]["$ref"],
        "#/definitions/Element"
    );
    assert_eq!(
        consts("Element"),
        ["Field", "Group", "Separator", "Text", "Tabs"]
    );
    let variants = definitions["Element"]["oneOf"].as_array().expect("oneOf");
    let (field, group) = (&variants[0], &variants[1]);
    assert_eq!(
        keys(field),
        [
            "_type_",
            "path",
            "widget",
            "label",
            "labelCell",
            "cell",
            "visible"
        ]
    );
    assert_eq!(field["required"], serde_json::json!(["_type_", "path"]));
    assert_eq!(
        optional_ref(&field["properties"]["widget"]),
        "#/definitions/FieldWidget"
    );
    // The elements of a group are elements again: the schema is recursive.
    assert_eq!(
        group["properties"]["elements"]["items"]["$ref"],
        "#/definitions/Element"
    );
    // Scenario "Élément `Tabs`": its tabs, a title each, and elements as in a group.
    let tabs = &variants[4];
    assert_eq!(keys(tabs), ["_type_", "tabs", "cell", "visible"]);
    assert_eq!(tabs["required"], serde_json::json!(["_type_", "tabs"]));
    let tab = &definitions["TabDef"];
    assert_eq!(
        tabs["properties"]["tabs"]["items"]["$ref"],
        "#/definitions/TabDef"
    );
    assert_eq!(keys(tab), ["label", "columns", "elements"]);
    assert_eq!(tab["required"], serde_json::json!(["label"]));
    assert_eq!(tab["additionalProperties"], false);
    assert_eq!(
        tab["properties"]["elements"]["items"]["$ref"],
        "#/definitions/Element"
    );
    assert_eq!(
        consts("FieldWidget"),
        [
            "TextField",
            "TextArea",
            "NumberField",
            "CheckBox",
            "ComboBox",
            "RadioGroup",
            "DateField",
            "DateTimeField",
            "ColorField",
            "UnitField",
            "ContentTable",
            "ContentColumns",
            "ContentForm",
            "ContentTree",
            "ContentWithForm"
        ]
    );
    // Scenario "Place inconnue" of the units: no other value than these three.
    let number = &definitions["FieldWidget"]["oneOf"][2];
    assert_eq!(keys(number), ["_type_", "unit", "decimals", "unitPlace"]);
    assert_eq!(number["required"], serde_json::json!(["_type_"]));
    assert_eq!(number["additionalProperties"], false);
    let places: Vec<&serde_json::Value> = (definitions["UnitPlace"]["oneOf"].as_array())
        .expect("three places")
        .iter()
        .map(|place| &place["const"])
        .collect();
    assert_eq!(places, ["label", "after", "list"]);
    // Scenario "Widget décrit": `ColorField` has no option.
    let color = &definitions["FieldWidget"]["oneOf"][8];
    assert_eq!(keys(color), ["_type_"]);
    assert_eq!(color["additionalProperties"], false);
    // Scenarios "Widget `ContentTable`", "Widget `ContentColumns`" and "Widget
    // `ContentForm`": the keys of each, and no other.
    let widgets = definitions["FieldWidget"]["oneOf"].as_array();
    let [.., table, columns, form, tree, both] = &widgets.expect("oneOf")[..] else {
        panic!("five widgets of a content")
    };
    // Scenario "Widget `ContentWithForm`": a table or a tree, and a place.
    assert_eq!(keys(both), ["_type_", "viewer", "side", "editInTable"]);
    assert_eq!(both["required"], serde_json::json!(["_type_", "viewer"]));
    assert_eq!(both["additionalProperties"], false);
    assert_eq!(consts("ContentViewer"), ["ContentTable", "ContentTree"]);
    assert_eq!(keys(form), ["_type_", "prefill"]);
    // Scenario "Widget `ContentTree`": its keys are optional, the four ones of `fill` are not.
    assert_eq!(keys(tree), ["_type_", "buttons", "fill", "prefill"]);
    assert_eq!(tree["required"], serde_json::json!(["_type_"]));
    assert_eq!(tree["additionalProperties"], false);
    let fill = &definitions["FillDef"];
    assert_eq!(
        fill["required"],
        serde_json::json!(["label", "class", "attribute", "chooser"])
    );
    assert_eq!(fill["additionalProperties"], false);
    assert_eq!(form["additionalProperties"], false);
    // And scenario "Clé `openRows`", which the widget `ContentTree` above has not.
    assert_eq!(
        keys(table),
        ["_type_", "buttons", "toolbar", "rowPer", "openRows"]
    );
    // Scenario "Clé `buttons`": it is optional, with its two places.
    let places: Vec<&serde_json::Value> = (definitions["ButtonsPlace"]["oneOf"].as_array())
        .expect("two places")
        .iter()
        .map(|place| &place["const"])
        .collect();
    assert_eq!(places, ["above", "left"]);
    assert_eq!(table["required"], serde_json::json!(["_type_"]));
    assert_eq!(keys(columns), ["_type_", "by", "value"]);
    assert_eq!(
        columns["required"],
        serde_json::json!(["_type_", "by", "value"])
    );
    assert_eq!(table["additionalProperties"], false);
    assert_eq!(columns["additionalProperties"], false);
    assert_eq!(keys(&definitions["CellDef"]), ["span", "newRow"]);
}

/// Scenario "Clé `visible` des quatre éléments", and that of the tabs: an optional condition, the polymorphic
/// definition of the conditions of the icon rules.
#[test]
fn visible_key_of_the_elements_of_a_form() {
    let app = schema("app.schema.json");
    let definitions = &app["definitions"];
    let variants = definitions["Element"]["oneOf"].as_array().expect("oneOf");
    assert_eq!(variants.len(), 5);
    for variant in variants {
        let visible = &variant["properties"]["visible"];
        assert_eq!(
            visible["anyOf"][0]["$ref"], "#/definitions/ConditionDef",
            "{variant}"
        );
        let required = variant["required"].as_array().expect("required");
        assert!(!required.iter().any(|key| key == "visible"), "{variant}");
    }
    let kinds: Vec<&str> = definitions["ConditionDef"]["oneOf"]
        .as_array()
        .expect("oneOf")
        .iter()
        .map(|variant| {
            variant["properties"]["_type_"]["const"]
                .as_str()
                .expect("const")
        })
        .collect();
    assert_eq!(
        kinds,
        [
            "Compare",
            "In",
            "IsSet",
            "CompareAttributes",
            "InstanceOf",
            "Unique",
            "Cycle",
            "And",
            "Or",
            "Not"
        ]
    );
}

/// Scenarios "Libellé et arbre d'une présentation" and "Enfant d'arbre dans le schéma".
#[test]
fn label_and_tree_of_a_presentation() {
    let app = schema("app.schema.json");
    let definitions = &app["definitions"];
    let presentation = &definitions["PresentationDef"];
    assert_eq!(
        keys(presentation),
        [
            "class", "label", "table", "form", "tree", "icon", "style", "features"
        ]
    );
    let optional_ref = |value: &Value| value["anyOf"][0]["$ref"].clone();
    let properties = &presentation["properties"];
    assert_eq!(optional_ref(&properties["label"]), "#/definitions/LabelDef");
    assert_eq!(optional_ref(&properties["tree"]), "#/definitions/TreeDef");
    // Two optional texts: the check, not the schema, wants exactly one of them.
    let label = &definitions["LabelDef"];
    assert_eq!(keys(label), ["path", "text"]);
    assert_eq!(label.get("required"), None);
    for key in ["path", "text"] {
        assert_eq!(
            label["properties"][key]["type"],
            serde_json::json!(["string", "null"]),
            "{key}"
        );
    }
    let tree = &definitions["TreeDef"];
    assert_eq!(keys(tree), ["children"]);
    assert_eq!(tree.get("required"), None);
    assert_eq!(
        tree["properties"]["children"]["items"]["$ref"],
        "#/definitions/TreeChildDef"
    );
    let child = &definitions["TreeChildDef"];
    assert_eq!(
        keys(child),
        ["path", "group", "icon", "inline", "class", "when"]
    );
    assert_eq!(child["required"], serde_json::json!(["path"]));
    assert_eq!(child["properties"]["inline"]["type"], "boolean");
    assert_eq!(
        optional_ref(&child["properties"]["when"]),
        "#/definitions/ConditionDef"
    );
    for name in ["LabelDef", "TreeDef", "TreeChildDef"] {
        assert_eq!(definitions[name]["additionalProperties"], false, "{name}");
    }
}

/// The sets of presentations: a name, an optional parent, and presentations described as
/// those of the default set.
#[test]
fn sets_of_presentations() {
    let app = schema("app.schema.json");
    let definitions = &app["definitions"];
    let sets = &app["properties"]["presentationSets"];
    assert_eq!(sets["type"], "array");
    assert_eq!(sets["items"]["$ref"], "#/definitions/PresentationSetDef");
    let set = &definitions["PresentationSetDef"];
    assert_eq!(keys(set), ["name", "extends", "presentations"]);
    assert_eq!(set["required"], serde_json::json!(["name"]));
    assert_eq!(set["additionalProperties"], false);
    assert_eq!(
        set["properties"]["extends"]["type"],
        serde_json::json!(["string", "null"])
    );
    assert_eq!(
        set["properties"]["presentations"]["items"]["$ref"],
        "#/definitions/PresentationDef"
    );
}

/// Scenario "Sélecteur dans le schéma": the keys of a chooser, its answer limited to `Path`,
/// `DataPath` and `Objects`, and its selectable classes.
#[test]
fn choosers_in_the_schema() {
    let app = schema("app.schema.json");
    let definitions = &app["definitions"];
    let choosers = &app["properties"]["choosers"];
    assert_eq!(choosers["type"], "array");
    assert_eq!(choosers["items"]["$ref"], "#/definitions/ChooserDef");
    let kinds = definitions["ChooserDef"]["oneOf"].as_array();
    let [chooser, image, file] = &kinds.expect("oneOf")[..] else {
        panic!("three kinds")
    };
    assert_eq!(
        chooser["properties"]["_type_"]["const"], "TreeChooser",
        "{chooser}"
    );
    assert_eq!(
        keys(chooser),
        [
            "_type_",
            "id",
            "presentations",
            "source",
            "origins",
            "selectable",
            "result"
        ]
    );
    assert_eq!(
        chooser["required"],
        serde_json::json!(["_type_", "id", "selectable", "result"])
    );
    assert_eq!(chooser["additionalProperties"], false);
    assert_eq!(image["properties"]["_type_"]["const"], "ImageChooser");
    let required = ["_type_", "id", "target", "class", "file", "folder"];
    assert_eq!(keys(image), [&required[..], &["library"]].concat());
    assert_eq!(image["required"], serde_json::json!(required));
    assert_eq!(image["additionalProperties"], false);
    assert_eq!(file["properties"]["_type_"]["const"], "FileChooser");
    assert_eq!(keys(file), ["_type_", "id", "extension"]);
    assert_eq!(file["required"], serde_json::json!(["_type_", "id"]));
    assert_eq!(file["additionalProperties"], false);
    let properties = &chooser["properties"];
    assert_eq!(
        properties["presentations"]["type"],
        serde_json::json!(["string", "null"])
    );
    assert_eq!(
        properties["selectable"]["items"]["$ref"],
        "#/definitions/SelectableDef"
    );
    assert_eq!(
        properties["result"]["allOf"][0]["$ref"],
        "#/definitions/ChooserResult"
    );
    let results: Vec<&Value> = definitions["ChooserResult"]["oneOf"]
        .as_array()
        .expect("oneOf")
        .iter()
        .map(|variant| &variant["const"])
        .collect();
    assert_eq!(results, ["Path", "DataPath", "Identifier", "Objects"]);
    let selectable = &definitions["SelectableDef"];
    assert_eq!(keys(selectable), ["class", "when"]);
    assert_eq!(selectable["required"], serde_json::json!(["class"]));
    assert_eq!(
        selectable["properties"]["when"]["anyOf"][0]["$ref"],
        "#/definitions/ConditionDef"
    );
}

/// Scenario "Créateur dans le schéma".
#[test]
fn creators_in_the_schema() {
    let app = schema("app.schema.json");
    let creators = &app["properties"]["creators"];
    assert_eq!(creators["type"], "array");
    assert_eq!(creators["items"]["$ref"], "#/definitions/CreatorDef");
    let creator = &app["definitions"]["CreatorDef"];
    assert_eq!(
        keys(creator),
        ["id", "label", "presentations", "target", "class"]
    );
    assert_eq!(
        creator["required"],
        serde_json::json!(["id", "label", "target", "class"])
    );
    assert_eq!(creator["additionalProperties"], false);
    let cited = &app["definitions"]["FeatureDef"]["properties"]["creator"];
    assert_eq!(cited["type"], serde_json::json!(["string", "null"]));
}

/// Scenario "Descripteurs d'une présentation".
#[test]
fn features_of_a_presentation() {
    let app = schema("app.schema.json");
    let definitions = &app["definitions"];
    let features = &definitions["PresentationDef"]["properties"]["features"];
    assert_eq!(features["type"], "array");
    assert_eq!(features["items"]["$ref"], "#/definitions/FeatureDef");
    let feature = &definitions["FeatureDef"];
    assert_eq!(
        keys(feature),
        [
            "path",
            "editable",
            "removable",
            "values",
            "chooser",
            "creator"
        ]
    );
    assert_eq!(feature["required"], serde_json::json!(["path"]));
    let properties = &feature["properties"];
    assert_eq!(properties["path"]["type"], "string");
    assert_eq!(
        properties["editable"]["type"],
        serde_json::json!(["boolean", "null"])
    );
    assert_eq!(
        properties["chooser"]["type"],
        serde_json::json!(["string", "null"])
    );
    assert_eq!(properties["values"]["type"], "array");
    assert_eq!(
        properties["values"]["items"]["$ref"],
        "#/definitions/ValueTextDef"
    );
    let value = &definitions["ValueTextDef"];
    assert_eq!(keys(value), ["value", "label"]);
    assert_eq!(value["required"], serde_json::json!(["value", "label"]));
    for key in ["value", "label"] {
        assert_eq!(value["properties"][key]["type"], "string", "{key}");
    }
    for name in ["FeatureDef", "ValueTextDef"] {
        assert_eq!(definitions[name]["additionalProperties"], false, "{name}");
    }
}

/// Scenario "Section table": every key is optional, and no other is accepted.
#[test]
fn table_of_a_presentation() {
    let schema = schema("app.schema.json");
    let table = &schema["definitions"]["TableDef"];
    assert_eq!(
        keys(table),
        [
            "filter",
            "columnFilter",
            "counter",
            "objectIcon",
            "header",
            "sortable",
            "resizable",
            "movable",
            "columnChoice",
            "keepSettings",
            "striped",
            "rowHeight",
            "preparedFilters",
            "columns",
            "sort"
        ]
    );
    assert!(table.get("required").is_none(), "{table}");
    assert_eq!(table["additionalProperties"], false);
    let boolean = |key: &str| {
        let kind = &table["properties"][key]["type"];
        kind == "boolean" || kind[0] == "boolean"
    };
    let options = keys(table).into_iter();
    let others = ["rowHeight", "preparedFilters", "columns", "sort"];
    let mut options = options.filter(|key| !others.contains(key));
    assert!(options.all(boolean));
    // Scenario "Aspect des lignes".
    let heights: Vec<&serde_json::Value> = (schema["definitions"]["RowHeight"]["oneOf"].as_array())
        .expect("the heights")
        .iter()
        .map(|height| &height["const"])
        .collect();
    assert_eq!(heights, ["compact", "normal", "medium", "large"]);
    // Scenario "Filtre préparé".
    let filter = &schema["definitions"]["PreparedFilterDef"];
    assert_eq!(keys(filter), ["name", "label", "active", "when"]);
    assert_eq!(
        filter["required"],
        serde_json::json!(["name", "label", "when"])
    );
    assert_eq!(filter["additionalProperties"], false);
    let column = keys(&schema["definitions"]["ColumnDef"]);
    assert!(column.contains(&"unit") && column.contains(&"decimals"));
    let hidden = &schema["definitions"]["ColumnDef"]["properties"]["hidden"];
    assert_eq!(hidden["type"], "boolean");
    // Scenario "Colonne et tri".
    for name in ["ColumnDef", "SortDef"] {
        let definition = &schema["definitions"][name];
        assert!(definition["required"].is_null(), "{name}");
        let of = &definition["properties"]["of"];
        assert_eq!(of["type"], serde_json::json!(["string", "null"]), "{name}");
    }
}

/// Scenario "Style dans le schéma".
#[test]
fn styles_in_the_schema() {
    let app = schema("app.schema.json");
    let definitions = &app["definitions"];
    let style = &definitions["StyleDef"];
    let look = ["bold", "italic", "underline", "strikethrough", "monospace"];
    assert_eq!(
        keys(style),
        [&["name", "color", "backgroundColor"][..], &look].concat()
    );
    assert_eq!(style["required"], serde_json::json!(["name"]));
    for key in ["color", "backgroundColor"] {
        let color = &style["properties"][key];
        assert_eq!(color["pattern"], "^#[0-9a-fA-F]{6}$", "{key}: {color}");
    }
    for key in look {
        assert_eq!(style["properties"][key]["type"], "boolean", "{key}");
    }
    for owner in ["PresentationDef", "ColumnDef"] {
        let section = &definitions[owner]["properties"]["style"];
        assert_eq!(section["anyOf"][0]["$ref"], "#/definitions/StyleSectionDef");
    }
    let section = &definitions["StyleSectionDef"];
    assert_eq!(keys(section), ["default", "rules"]);
    assert_eq!(section.get("required"), None);
    let rule = &definitions["StyleRuleDef"];
    assert_eq!(rule["required"], serde_json::json!(["when", "style"]));
}

/// Scenario "Icône d'une présentation".
#[test]
fn icon_of_a_presentation() {
    let app = schema("app.schema.json");
    let definitions = &app["definitions"];
    let icon = &definitions["PresentationDef"]["properties"]["icon"];
    assert_eq!(icon["anyOf"][0]["$ref"], "#/definitions/IconSectionDef");
    let section = &definitions["IconSectionDef"];
    assert_eq!(keys(section), ["image", "default", "rules", "decorations"]);
    assert_eq!(section.get("required"), None);
    let properties = &section["properties"];
    assert_eq!(
        properties["image"]["type"],
        serde_json::json!(["string", "null"])
    );
    assert_eq!(
        properties["default"]["type"],
        serde_json::json!(["string", "null"])
    );
    assert_eq!(
        properties["rules"]["items"]["$ref"],
        "#/definitions/IconRuleDef"
    );
    assert_eq!(
        properties["decorations"]["items"]["$ref"],
        "#/definitions/DecorationDef"
    );
    let rule = &definitions["IconRuleDef"];
    assert_eq!(keys(rule), ["when", "icon"]);
    assert_eq!(rule["required"], serde_json::json!(["when", "icon"]));
    assert_eq!(
        rule["properties"]["when"]["allOf"][0]["$ref"],
        "#/definitions/ConditionDef"
    );
    assert_eq!(rule["properties"]["icon"]["type"], "string");
    let decoration = &definitions["DecorationDef"];
    assert_eq!(keys(decoration), ["when", "icon", "corner"]);
    assert_eq!(decoration["required"], serde_json::json!(["when", "icon"]));
    assert_eq!(
        decoration["properties"]["corner"]["anyOf"][0]["$ref"],
        "#/definitions/Corner"
    );
    assert_eq!(
        definitions["Corner"]["enum"],
        serde_json::json!(["topLeft", "topRight", "bottomLeft", "bottomRight"])
    );
    for name in ["IconSectionDef", "IconRuleDef", "DecorationDef"] {
        assert_eq!(definitions[name]["additionalProperties"], false, "{name}");
    }
}

/// Scenario "Conditions polymorphes": each kind is an object whose `_type_` is a constant.
#[test]
fn polymorphic_conditions() {
    let app = schema("app.schema.json");
    let definitions = &app["definitions"];
    let kinds = definitions["ConditionDef"]["oneOf"]
        .as_array()
        .expect("oneOf");
    let kind = |name: &str| {
        kinds
            .iter()
            .find(|k| k["properties"]["_type_"]["const"] == name)
            .unwrap_or_else(|| panic!("no condition {name}"))
    };
    let names: Vec<&Value> = kinds
        .iter()
        .map(|k| &k["properties"]["_type_"]["const"])
        .collect();
    assert_eq!(
        names,
        [
            &serde_json::json!("Compare"),
            &serde_json::json!("In"),
            &serde_json::json!("IsSet"),
            &serde_json::json!("CompareAttributes"),
            &serde_json::json!("InstanceOf"),
            &serde_json::json!("Unique"),
            &serde_json::json!("Cycle"),
            &serde_json::json!("And"),
            &serde_json::json!("Or"),
            &serde_json::json!("Not")
        ]
    );
    let compare = kind("Compare");
    assert_eq!(keys(compare), ["_type_", "path", "op", "value"]);
    assert_eq!(
        compare["required"],
        serde_json::json!(["_type_", "path", "op", "value"])
    );
    assert_eq!(compare["properties"]["value"]["type"], "string");
    let ops: Vec<&Value> = definitions["CompareOp"]["oneOf"]
        .as_array()
        .expect("oneOf")
        .iter()
        .map(|op| &op["const"])
        .collect();
    assert_eq!(
        ops,
        [
            "EQ",
            "NE",
            "LT",
            "LE",
            "GT",
            "GE",
            "CONTAINS",
            "STARTS_WITH"
        ]
        .map(serde_json::Value::from)
        .iter()
        .collect::<Vec<_>>()
    );
    assert_eq!(keys(kind("IsSet")), ["_type_", "path"]);
    let compare_attributes = kind("CompareAttributes");
    assert_eq!(keys(compare_attributes), ["_type_", "path", "op", "other"]);
    assert_eq!(
        compare_attributes["required"],
        serde_json::json!(["_type_", "path", "op", "other"])
    );
    let instance_of = kind("InstanceOf");
    assert_eq!(keys(instance_of), ["_type_", "path", "class"]);
    assert_eq!(
        instance_of["required"],
        serde_json::json!(["_type_", "class"])
    );
    let unique = kind("Unique");
    assert_eq!(keys(unique), ["_type_", "path", "among"]);
    assert_eq!(unique["required"], serde_json::json!(["_type_", "path"]));
    assert_eq!(unique["properties"]["among"]["type"], "array");
    assert_eq!(
        unique["properties"]["among"]["items"]["$ref"],
        "#/definitions/AmongDef"
    );
    let among = &definitions["AmongDef"];
    assert_eq!(keys(among), ["reference"]);
    assert_eq!(among["required"], serde_json::json!(["reference"]));
    assert_eq!(among["properties"]["reference"]["type"], "string");
    let cycle = kind("Cycle");
    assert_eq!(keys(cycle), ["_type_", "path"]);
    assert_eq!(cycle["required"], serde_json::json!(["_type_", "path"]));
    for name in ["And", "Or"] {
        let list = kind(name);
        assert_eq!(keys(list), ["_type_", "conditions"], "{name}");
        assert_eq!(
            list["properties"]["conditions"]["items"]["$ref"],
            "#/definitions/ConditionDef"
        );
    }
    let not = kind("Not");
    assert_eq!(keys(not), ["_type_", "condition"]);
    assert_eq!(
        not["properties"]["condition"]["$ref"],
        "#/definitions/ConditionDef"
    );
    for kind in kinds {
        assert_eq!(kind["additionalProperties"], false);
    }
}

/// Scenario "Direction d'un split": only `horizontal` and `vertical`.
#[test]
fn direction_of_a_split() {
    let app = schema("app.schema.json");
    let values: Vec<&str> = app["definitions"]["Direction"]["oneOf"]
        .as_array()
        .expect("oneOf")
        .iter()
        .map(|value| value["const"].as_str().expect("const"))
        .collect();
    assert_eq!(values, ["horizontal", "vertical"]);
}

/// The model schema follows the keys of the model file.
#[test]
fn keys_of_the_model_schema() {
    let model = schema("model.schema.json");
    assert_eq!(keys(&model), ["formatVersion", "imports", "packages"]);
    assert_eq!(model["required"], serde_json::json!(["formatVersion"]));
    let import = &model["definitions"]["ImportDef"];
    assert_eq!(keys(import), ["model"]);
    assert_eq!(import["required"], serde_json::json!(["model"]));
    assert_eq!(import["additionalProperties"], false);
}

/// Scenario "Clé `qualified`": an optional boolean of a class, `false` by default.
#[test]
fn qualified_of_a_class() {
    let model = schema("model.schema.json");
    let class = &model["definitions"]["ClassDef"];
    assert_eq!(class["properties"]["qualified"]["type"], "boolean");
    assert_eq!(class["properties"]["qualified"]["default"], false);
    assert_eq!(class["required"], serde_json::json!(["name"]));
}

/// Scenario "Clé `containment`": an optional boolean of a reference; no `refersTo` key for
/// an attribute.
#[test]
fn containment_of_a_reference() {
    let model = schema("model.schema.json");
    let reference = &model["definitions"]["ReferenceDef"];
    assert!(keys(reference).contains(&"containment"));
    assert_eq!(reference["properties"]["containment"]["type"], "boolean");
    assert_eq!(reference["required"], serde_json::json!(["name", "type"]));
    let attribute = &model["definitions"]["AttributeDef"];
    assert!(!keys(attribute).contains(&"refersTo"));
}

/// Scenario "Clé `ordered`": an optional boolean of a reference, `true` by default.
#[test]
fn ordered_of_a_reference() {
    let model = schema("model.schema.json");
    let reference = &model["definitions"]["ReferenceDef"];
    assert!(keys(reference).contains(&"containment"));
    assert_eq!(reference["properties"]["ordered"]["type"], "boolean");
    assert_eq!(reference["properties"]["ordered"]["default"], true);
}

/// Scenario "Contraintes d'une classe": a name and a condition, as in `app.json`; an
/// optional severity and message; neither `expression` nor `feature`.
#[test]
fn constraints_of_a_class() {
    let model = schema("model.schema.json");
    let definitions = &model["definitions"];
    let constraint = &definitions["ConstraintDef"];
    assert_eq!(
        keys(constraint),
        ["name", "condition", "severity", "message"]
    );
    assert_eq!(
        constraint["required"],
        serde_json::json!(["name", "condition"])
    );
    assert_eq!(
        constraint["properties"]["condition"]["allOf"][0]["$ref"],
        "#/definitions/ConditionDef"
    );
    assert_eq!(constraint["properties"]["name"]["type"], "string");
    assert_eq!(
        constraint["properties"]["message"]["type"],
        serde_json::json!(["string", "null"])
    );
    let severities: Vec<&Value> = definitions["Severity"]["enum"]
        .as_array()
        .expect("enum")
        .iter()
        .collect();
    assert_eq!(severities, ["ERROR", "WARNING", "INFO"]);
    // The conditions are those of `app.json`.
    let app = schema("app.schema.json");
    assert_eq!(
        definitions["ConditionDef"],
        app["definitions"]["ConditionDef"]
    );
}

/// Scenario "Génération reproductible".
#[test]
fn generation_is_reproducible() {
    let first = tempfile::tempdir().expect("temporary folder");
    let second = tempfile::tempdir().expect("temporary folder");
    write(first.path()).expect("write");
    write(second.path()).expect("write");
    for (path, _) in generate() {
        let a = std::fs::read(first.path().join(path)).expect("read");
        let b = std::fs::read(second.path().join(path)).expect("read");
        assert_eq!(a, b, "{path}");
        assert!(a.ends_with(b"}\n"), "{path}");
    }
}

/// Scenarios "Schéma périmé" and "Schémas à jour": missing, then up to date, then changed.
#[test]
fn check_of_the_schemas() {
    let dir = tempfile::tempdir().expect("temporary folder");
    assert_eq!(
        stale(dir.path()),
        ["schemas/app.schema.json", "schemas/model.schema.json"]
    );
    write(dir.path()).expect("write");
    assert!(stale(dir.path()).is_empty());
    let app = dir.path().join("schemas/app.schema.json");
    let text = std::fs::read_to_string(&app).expect("read");
    std::fs::write(&app, text.replace("\"formatVersion\"", "\"version\"")).expect("write");
    assert_eq!(stale(dir.path()), ["schemas/app.schema.json"]);
}

/// The schemas of the repository are those the code generates.
#[test]
fn repository_schemas_are_up_to_date() {
    assert!(
        stale(&repository_root()).is_empty(),
        "run `cargo xtask gen-schemas`"
    );
}

/// The `app.json` and `*.model.json` files under `folder`, at any depth.
fn configuration_files(folder: &Path, found: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(folder).expect("read folder") {
        let path = entry.expect("entry").path();
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default();
        if path.is_dir() {
            configuration_files(&path, found);
        } else if name == "app.json" || name.ends_with(".model.json") {
            found.push(path);
        }
    }
}

/// Scenario "Exemples sans `$schema`".
#[test]
fn examples_do_not_name_their_schema() {
    let root = repository_root();
    let mut files = Vec::new();
    configuration_files(&root.join("examples"), &mut files);
    configuration_files(&root.join("test-data"), &mut files);
    // The files built into Ortelia: the metamodel and the application of design.
    configuration_files(&root.join("crates/ortelia-model/builtin"), &mut files);
    configuration_files(&root.join("crates/ortelia-service/builtin"), &mut files);
    for example in [
        "test-data/annuaire/app.json",
        "test-data/annuaire/annuaire.model.json",
        "test-data/reseau-meteo/reseau.model.json",
        "crates/ortelia-model/builtin/metamodel.model.json",
        "crates/ortelia-service/builtin/design/app.json",
        "crates/ortelia-service/builtin/design/editor.model.json",
    ] {
        assert!(files.contains(&root.join(example)), "{example}");
    }
    for path in files {
        let text = std::fs::read_to_string(&path).expect("example");
        let json: Value = serde_json::from_str(&text).expect("JSON");
        let object = json.as_object().expect("object");
        assert!(!object.contains_key("$schema"), "{}", path.display());
    }
}

/// Scenario "Association dans le réglage de l'éditeur".
#[test]
fn editor_settings_associate_the_schemas() {
    let root = repository_root();
    let text = std::fs::read_to_string(root.join(".vscode/settings.json")).expect("settings");
    let settings: Value = serde_json::from_str(&text).expect("JSON");
    let associations: Vec<(&str, &str)> = settings["json.schemas"]
        .as_array()
        .expect("json.schemas")
        .iter()
        .flat_map(|entry| {
            let url = entry["url"].as_str().expect("url");
            let patterns = entry["fileMatch"].as_array().expect("fileMatch");
            patterns
                .iter()
                .map(move |pattern| (pattern.as_str().expect("pattern"), url))
        })
        .collect();
    assert_eq!(
        associations,
        [
            ("app.json", "./schemas/app.schema.json"),
            ("*.model.json", "./schemas/model.schema.json")
        ]
    );
    for (_, url) in associations {
        assert!(root.join(url).is_file(), "{url}");
    }
}
