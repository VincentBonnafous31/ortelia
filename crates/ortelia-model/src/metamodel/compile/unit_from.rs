//! The attributes whose unit is read in the data (`unitFrom`): the class of the container that
//! gives it, and its attribute.

use std::collections::HashMap;

use super::names::{Declarations, Names};
use super::{CompileError, FeatureList, Own, Site, report};
use crate::metamodel::file::{AttributeDef, ClassDef, UnitFromDef};
use crate::metamodel::{AttrId, AttrType, Class, ModelError, UnitFrom};

/// Gives to the attributes of `classes` the place of their unit, once every class is laid out:
/// it may be on a class declared after them. A faulty one is reported, and the attribute has no
/// unit.
pub(super) fn resolve(
    classes: &mut [Class],
    decls: &Declarations<'_>,
    names: &Names<'_, '_>,
    owns: &[Own],
    errors: &mut Vec<CompileError>,
) {
    let mut found: HashMap<AttrId, UnitFrom> = HashMap::new();
    for (index, def) in decls.classes.iter().enumerate() {
        let path = &decls.class_paths[index];
        for (position, attr) in def.attributes.iter().enumerate() {
            let Some(from) = &attr.unit_from else {
                continue;
            };
            if attr.unit.is_some() {
                let site = Site::Feature {
                    class: path.clone(),
                    list: FeatureList::Attributes,
                    index: position,
                };
                let error = ModelError::TwoUnits {
                    class: def.name.clone(),
                    attribute: attr.name.clone(),
                };
                report(errors, &site, "unit", error);
            }
            match unit_from(classes, names, path.file, (def, attr, from)) {
                Ok(unit_from) => {
                    // `None` for an attribute left out.
                    if let Some(id) = owns[index].attributes[position] {
                        found.insert(id, unit_from);
                    }
                }
                Err((key, error)) => {
                    let site = Site::UnitFrom {
                        class: path.clone(),
                        index: position,
                    };
                    report(errors, &site, key, error);
                }
            }
        }
    }
    if found.is_empty() {
        return;
    }
    // The subclasses have their own copy of an attribute.
    for attribute in classes.iter_mut().flat_map(|class| &mut class.attributes) {
        attribute.unit_from = found.get(&attribute.id).copied();
    }
}

/// What `from`, written in `file` for the attribute `attr` of `def`, designates; or the key of the
/// error, and the error.
fn unit_from(
    classes: &[Class],
    names: &Names<'_, '_>,
    file: usize,
    (def, attr, from): (&ClassDef, &AttributeDef, &UnitFromDef),
) -> Result<UnitFrom, (&'static str, ModelError)> {
    let unknown = || ModelError::UnitFromClass {
        class: def.name.clone(),
        attribute: attr.name.clone(),
        of: from.of.clone(),
    };
    let class = names.resolve_class(file, &from.of, unknown);
    let class = class.map_err(|error| ("of", error))?;
    let mut attributes = classes[class.index()].attributes.iter();
    let Some(giver) = attributes.find(|a| a.name == from.path) else {
        let error = ModelError::UnitFromAttribute {
            class: def.name.clone(),
            attribute: attr.name.clone(),
            of: from.of.as_str().into(),
            path: from.path.as_str().into(),
        };
        return Err(("path", error));
    };
    // The name of one unit: neither a number nor a list.
    if giver.single_type() != Some(AttrType::String) {
        let error = ModelError::UnitFromNotText {
            class: def.name.clone(),
            attribute: attr.name.clone(),
            of: from.of.as_str().into(),
            path: from.path.as_str().into(),
        };
        return Err(("path", error));
    }
    Ok(UnitFrom {
        class,
        attr: giver.id,
    })
}
