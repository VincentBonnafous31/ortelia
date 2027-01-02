//! Helpers shared by the unit tests of the crate: the models of `test-data`, and names resolved once.

use std::sync::Arc;

use crate::document::Document;
use crate::elements::{Element, ModelElements};
use crate::metamodel::{AttrId, ClassId, Model, ModelFile, RefId};
use crate::store::{ObjectId, Position, Store};
use crate::validation::Feature;
use crate::value::{OwnedValue, Value};

/// The compiled test model of the weather network.
pub fn network_model() -> Arc<Model> {
    test_data_model("reseau-meteo/reseau.model.json")
}

/// The compiled model of the directory application.
pub fn directory_model() -> Arc<Model> {
    test_data_model("annuaire/annuaire.model.json")
}

/// The compiled metamodel, described with itself: the one built into Ortelia, whose classes
/// [`Model::metamodel_class`] finds.
pub fn metamodel_model() -> Arc<Model> {
    Arc::new(Model::load_texts("ortelia:metamodel", &[]).expect("metamodel"))
}

/// A small model with non-containment references: a `Root` contains `Type`s (abstract, of
/// identifier `name`, with the subclass `DataType` and `BaseType`) and `Item`s; an `Item`
/// designates its `type`, a list of types it `uses`, and the `next` item (identifier `code`); it
/// contains its `children` items.
pub fn links_model() -> Arc<Model> {
    let text = r#"{ "formatVersion": "0.14", "packages": [ { "name": "p",
        "classes": [
            { "name": "Root", "references": [
                { "name": "types", "type": "Type", "upperBound": -1 },
                { "name": "items", "type": "Item", "upperBound": -1 } ] },
            { "name": "Type", "abstract": true, "attributes": [
                { "name": "name", "type": "String", "identifier": true } ] },
            { "name": "DataType", "superClass": "Type" },
            { "name": "BaseType", "superClass": "Type" },
            { "name": "Item", "attributes": [
                { "name": "code", "type": "String", "identifier": true } ],
              "references": [
                { "name": "type", "type": "Type", "containment": false },
                { "name": "uses", "type": "Type", "upperBound": -1, "containment": false },
                { "name": "next", "type": "Item", "containment": false },
                { "name": "children", "type": "Item", "upperBound": -1 } ] } ] } ] }"#;
    Arc::new(Model::compile(&[ModelFile::parse(text).expect("parse")]).expect("compile"))
}

/// The model of one package `p` whose declarations are `content` (`"classes": [ … ]`).
pub fn compiled(content: &str) -> Arc<Model> {
    let text =
        format!(r#"{{ "formatVersion": "0.14", "packages": [ {{ "name": "p", {content} }} ] }}"#);
    Arc::new(Model::compile(&[ModelFile::parse(&text).expect("parse")]).expect("compile"))
}

/// A small model whose `Root` contains `Station`s, which have a list of values of each type, and
/// attributes with a single value: `nom`, `altitude`.
pub fn lists_model() -> Arc<Model> {
    compiled(
        r#""dataTypes": [ { "name": "Note", "baseType": "Int", "min": 0, "max": 20 } ],
           "enums": [ { "name": "Niveau", "literals": [
                { "name": "JAUNE" }, { "name": "ORANGE" }, { "name": "ROUGE" } ] } ],
           "classes": [
            { "name": "Root", "references": [
                { "name": "stations", "type": "Station", "upperBound": -1 } ] },
            { "name": "Station", "attributes": [
                { "name": "nom", "type": "String" },
                { "name": "altitude", "type": "Float" },
                { "name": "tags", "type": "String", "upperBound": -1 },
                { "name": "codes", "type": "Int", "upperBound": -1 },
                { "name": "seuils", "type": "Float", "upperBound": -1 },
                { "name": "options", "type": "Boolean", "upperBound": -1 },
                { "name": "revisions", "type": "Date", "upperBound": -1 },
                { "name": "pannes", "type": "DateTime", "upperBound": -1 },
                { "name": "niveaux", "type": "Niveau", "upperBound": -1 },
                { "name": "notes", "type": "Note", "upperBound": -1 },
                { "name": "mots", "type": "String", "upperBound": 2, "unique": true } ] },
            { "name": "Zone", "superClass": "Station", "attributes": [
                { "name": "sommets", "type": "Float", "lowerBound": 3, "upperBound": -1 } ] } ]"#,
    )
}

/// A document of [`lists_model`] with one object of class `class`, `Station` or `Zone`.
pub fn station_document(class: &str) -> (Document, Names, ObjectId) {
    let model = lists_model();
    let n = Names::new(&model);
    let mut document = Document::new(model, n.class("Root")).expect("document");
    let (root, stations) = (document.root(), n.reference("Root", "stations"));
    let station = (document.edit())
        .create_child(root, stations, Position::End, n.class(class))
        .expect("station");
    (document, n, station)
}

/// The texts `texts`, as the values of a list: `Value::List(Values::owned(&list))`.
pub fn texts(texts: &[&str]) -> Vec<OwnedValue> {
    (texts.iter())
        .map(|&text| OwnedValue::Str(text.to_owned()))
        .collect()
}

/// The elements of `model` declared by objects: each one is given by its name (`Classe`,
/// `Classe.propriete`, `Enum`, `Enum.LITTERAL`) and the number of its object, the same number
/// for the same object of the editor.
pub fn declared(model: &Arc<Model>, elements: &[(&str, usize)]) -> ModelElements {
    let mut store = Store::new(model.clone());
    let objects: Vec<ObjectId> = (0..50).map(|_| store.dead_id()).collect();
    let mut declared = ModelElements::default();
    for &(name, object) in elements {
        let object = objects[object];
        let (owner, member) = match name.split_once('.') {
            Some((owner, member)) => (owner, Some(member)),
            None => (name, None),
        };
        let element = if let Some(id) = model.enum_id(owner) {
            match member {
                None => Element::Enum(id),
                Some(member) => {
                    let literal = model.enum_type(id).literal(member).expect("literal");
                    Element::Literal(id, literal)
                }
            }
        } else {
            let class = model.class_id(owner).expect("class");
            match member.map(|member| model.class(class).feature(member).expect("feature")) {
                None => Element::Class(class),
                Some(Feature::Attribute(id)) => Element::Attribute(id),
                Some(Feature::Reference(id)) => Element::Reference(id),
            }
        };
        declared.insert(element, object);
    }
    declared
}

fn test_data_model(path: &str) -> Arc<Model> {
    let path = format!("{}/../../test-data/{path}", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    Arc::new(Model::compile(&[ModelFile::parse(&text).expect("parse")]).expect("compile"))
}

/// Names resolved once, as the code that uses a store does.
#[derive(Clone)]
pub struct Names {
    pub model: Arc<Model>,
}

impl Names {
    pub fn new(model: &Arc<Model>) -> Names {
        Names {
            model: model.clone(),
        }
    }

    pub fn class(&self, name: &str) -> ClassId {
        self.model
            .class_id(name)
            .unwrap_or_else(|| panic!("class {name}"))
    }

    pub fn attr(&self, class: &str, name: &str) -> AttrId {
        self.model
            .class(self.class(class))
            .attribute(name)
            .unwrap_or_else(|| panic!("{class}.{name}"))
    }

    pub fn reference(&self, class: &str, name: &str) -> RefId {
        self.model
            .class(self.class(class))
            .reference(name)
            .unwrap_or_else(|| panic!("{class}.{name}"))
    }
}

/// A document of the metamodel: a `Model` that contains one package, where the tests create
/// classes, enums, data types, attributes and literals.
pub struct Meta {
    pub document: Document,
    pub n: Names,
    pub package: ObjectId,
}

impl Meta {
    pub fn new() -> Meta {
        let model = metamodel_model();
        let n = Names::new(&model);
        let mut document = Document::new(model.clone(), n.class("Model")).expect("document");
        let root = document.root();
        let mut edit = document.edit();
        let package = edit
            .create_child(
                root,
                n.reference("Model", "packages"),
                Position::End,
                n.class("Package"),
            )
            .expect("package");
        edit.set(package, n.attr("Package", "name"), Value::Str("p"))
            .expect("name");
        drop(edit);
        Meta {
            document,
            n,
            package,
        }
    }

    pub fn store(&self) -> &Store {
        self.document.store()
    }

    /// A child of class `class` of the package, in its reference `reference`, named `name`.
    pub fn in_package(&mut self, reference: &str, class: &str, name: &str) -> ObjectId {
        let (package, reference) = (self.package, self.n.reference("Package", reference));
        let (class, attr) = (self.n.class(class), self.n.attr(class, "name"));
        let mut edit = self.document.edit();
        let obj = edit
            .create_child(package, reference, Position::End, class)
            .expect("create");
        edit.set(obj, attr, Value::Str(name)).expect("name");
        obj
    }

    pub fn class(&mut self, name: &str) -> ObjectId {
        self.in_package("classes", "Class", name)
    }

    pub fn abstract_class(&mut self, name: &str) -> ObjectId {
        let class = self.class(name);
        let attr = self.n.attr("Class", "abstract");
        self.document
            .edit()
            .set(class, attr, Value::Bool(true))
            .expect("abstract");
        class
    }

    pub fn set_super(&mut self, class: ObjectId, super_class: Option<ObjectId>) {
        let reference = self.n.reference("Class", "superClass");
        self.document
            .edit()
            .set_link(class, reference, super_class)
            .expect("super class");
    }

    /// An attribute of `class`, of bounds `lower` and `upper` (`None`: no value), of type `type`.
    pub fn attribute(
        &mut self,
        class: ObjectId,
        lower: Option<i64>,
        upper: Option<i64>,
        r#type: Option<ObjectId>,
    ) -> ObjectId {
        self.feature_child(class, ("attributes", "Attribute"), lower, upper, r#type)
    }

    /// A reference of `class`, of bounds `lower` and `upper` (absent for `None`), of type
    /// `r#type` if there is one.
    pub fn reference(
        &mut self,
        class: ObjectId,
        lower: Option<i64>,
        upper: Option<i64>,
        r#type: Option<ObjectId>,
    ) -> ObjectId {
        self.feature_child(class, ("references", "Reference"), lower, upper, r#type)
    }

    /// A child of `class` in the containment reference `kind.0`, of class `kind.1` (an attribute
    /// or a reference), with its bounds and its type.
    fn feature_child(
        &mut self,
        class: ObjectId,
        kind: (&str, &str),
        lower: Option<i64>,
        upper: Option<i64>,
        r#type: Option<ObjectId>,
    ) -> ObjectId {
        let n = &self.n;
        let (holder, child_class) = (n.reference("Class", kind.0), n.class(kind.1));
        let (lower_attr, upper_attr) = (
            n.attr("Feature", "lowerBound"),
            n.attr("Feature", "upperBound"),
        );
        let type_ref = n.reference(kind.1, "type");
        let mut edit = self.document.edit();
        let obj = edit
            .create_child(class, holder, Position::End, child_class)
            .expect("feature");
        let bound = |bound: Option<i64>| bound.map_or(Value::Unset, Value::Int);
        edit.set(obj, lower_attr, bound(lower)).expect("lower");
        edit.set(obj, upper_attr, bound(upper)).expect("upper");
        if r#type.is_some() {
            edit.set_link(obj, type_ref, r#type).expect("type");
        }
        obj
    }

    /// A literal of `enum_obj`, named `name` if there is one.
    pub fn literal(&mut self, enum_obj: ObjectId, name: Option<&str>) -> ObjectId {
        let (literals, class) = (
            self.n.reference("Enum", "literals"),
            self.n.class("EnumLiteral"),
        );
        let attr = self.n.attr("EnumLiteral", "name");
        let mut edit = self.document.edit();
        let obj = edit
            .create_child(enum_obj, literals, Position::End, class)
            .expect("literal");
        if let Some(name) = name {
            edit.set(obj, attr, Value::Str(name)).expect("name");
        }
        obj
    }

    pub fn delete(&mut self, obj: ObjectId) {
        self.document.edit().delete(obj).expect("delete");
    }
}
