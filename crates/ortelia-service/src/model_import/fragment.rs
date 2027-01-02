//! The package deduced as objects of the metamodel, to append to the model edited.

use std::sync::Arc;

use ortelia_model::builder::{Builder, DataPath, LoadFailure};
use ortelia_model::fragment::{Fragment, Shape};
use ortelia_model::metamodel::file::PackageDef;
use ortelia_model::metamodel::{BuiltinModel, Model};
use ortelia_model::naming::join;

use super::is_base_type;

/// The objects of `package`: one object `Package`, built with `model`, which has the classes of
/// the metamodel. Only what an import gives is written: neither nested packages, nor constraints,
/// nor units, nor identifiers.
///
/// # Panics
/// If `model` does not have the metamodel: only the window of design creates packages.
pub fn package_fragment(package: &PackageDef, model: Arc<Model>) -> Result<Fragment, LoadFailure> {
    let head = model
        .builtin_class(BuiltinModel::Metamodel, "Package")
        .expect("the class of the packages");
    let shape = Shape {
        class: head,
        many: false,
    };
    let mut writer = Writer {
        builder: Builder::new(model.clone(), shape, DataPath::default()),
        model,
        package: &package.name,
    };
    writer.builder.begin_head(head);
    writer.text("name", &package.name);
    writer.list("classes", "Class", &package.classes, |writer, class| {
        writer.text("name", &class.name);
        if class.is_abstract {
            writer.flag("abstract");
        }
        if let Some(parent) = &class.super_class {
            writer.link("superClass", parent);
        }
        writer.list("attributes", "Attribute", &class.attributes, |w, def| {
            w.text("name", &def.name);
            w.link("type", &def.type_name);
            w.bound("lowerBound", def.lower_bound, 0);
            w.bound("upperBound", def.upper_bound, 1);
            if def.unique {
                w.flag("unique");
            }
            w.optional_text("defaultValue", def.default_value.as_deref());
        });
        writer.list("references", "Reference", &class.references, |w, def| {
            w.text("name", &def.name);
            w.link("type", &def.type_name);
            w.bound("lowerBound", def.lower_bound, 0);
            w.bound("upperBound", def.upper_bound, 1);
        });
    });
    writer.list("enums", "Enum", &package.enums, |writer, def| {
        writer.text("name", &def.name);
        writer.list("literals", "EnumLiteral", &def.literals, |w, literal| {
            w.text("name", &literal.name);
            w.optional_text("literal", literal.literal.as_deref());
        });
    });
    let data_types = &package.data_types;
    writer.list("dataTypes", "DataType", data_types, |writer, def| {
        writer.text("name", &def.name);
        writer.link("baseType", &def.base_type);
        // Neither unit nor coordinate: a JSON file does not tell them.
        writer.optional_text("pattern", def.pattern.as_deref());
        for (attr, bound) in [("min", def.min), ("max", def.max)] {
            if let Some(bound) = bound {
                writer.builder.set_float(writer.attr(attr), bound);
            }
        }
        for (attr, length) in [("minLength", def.min_length), ("maxLength", def.max_length)] {
            if let Some(length) = length {
                writer.number(attr, length);
            }
        }
    });
    writer.builder.end_object();
    writer.builder.finish().map(|loaded| loaded.fragment)
}

/// Fills the current object of a builder, by the names of the metamodel.
struct Writer<'p> {
    builder: Builder,
    model: Arc<Model>,
    package: &'p str,
}

impl Writer<'_> {
    fn attr(&self, name: &str) -> ortelia_model::metamodel::AttrId {
        let class = self.model.class(self.builder.current_class());
        class.attribute(name).expect("attribute of the metamodel")
    }

    fn reference(&self, name: &str) -> ortelia_model::metamodel::RefId {
        let class = self.model.class(self.builder.current_class());
        class.reference(name).expect("reference of the metamodel")
    }

    fn text(&mut self, attr: &str, text: &str) {
        self.builder.set_text(self.attr(attr), text);
    }

    fn optional_text(&mut self, attr: &str, text: Option<&str>) {
        if let Some(text) = text {
            self.text(attr, text);
        }
    }

    /// A bound of a property, unless it is the one a file leaves out.
    fn bound(&mut self, attr: &str, bound: i32, usual: i32) {
        if bound != usual {
            self.number(attr, i64::from(bound));
        }
    }

    fn flag(&mut self, attr: &str) {
        self.builder.set_bool(self.attr(attr), true);
    }

    fn number(&mut self, attr: &str, value: i64) {
        self.builder.set_int(self.attr(attr), value);
    }

    /// Designates a type by its full name, so that a type of the same name in another package
    /// does not make it ambiguous.
    fn link(&mut self, reference: &str, type_name: &str) {
        let reference = self.reference(reference);
        if is_base_type(type_name) {
            self.builder.add_link(reference, type_name);
        } else {
            let full_name = join(&[self.package, type_name]);
            self.builder.add_link(reference, &full_name);
        }
    }

    /// Adds one object of class `class` per item, which `fill` fills.
    fn list<T>(&mut self, reference: &str, class: &str, items: &[T], fill: impl Fn(&mut Self, &T)) {
        let class = (self.model)
            .builtin_class(BuiltinModel::Metamodel, class)
            .expect("class of the metamodel");
        self.builder.begin_reference(self.reference(reference));
        for item in items {
            self.builder.begin_object(class);
            fill(self, item);
            self.builder.end_object();
        }
        self.builder.end_reference();
    }
}
