//! The layout of a class: its attributes and references, inherited ones first, with their types
//! resolved and their bounds checked.

use std::sync::Arc;

use super::names::{Declarations, Lookup, Names, TypeEntry};
use super::{CompileError, FeatureList, Site, class_id, report};
use crate::metamodel::file::ClassDef;
use crate::metamodel::{
    AttrId, AttrType, Attribute, BASE_TYPES, ClassId, Coordinate, Facets, ModelError, RefId,
    Reference,
};

/// The name of a base type.
pub(super) fn base_type_name(base: AttrType) -> &'static str {
    BASE_TYPES
        .iter()
        .find(|(_, t)| *t == base)
        .map_or("?", |(name, _)| *name)
}

/// The features of a class, inherited ones first.
#[derive(Clone, Default)]
pub(super) struct Layout {
    pub(super) attributes: Vec<Attribute>,
    pub(super) references: Vec<Reference>,
}

/// What became of the features a class declares, indexed like its lists in the file: the
/// identifier of each one compiled, `None` for one left out.
#[derive(Default)]
pub(super) struct Own {
    pub(super) attributes: Vec<Option<AttrId>>,
    pub(super) references: Vec<Option<RefId>>,
}

/// A type name resolved: how its values are stored, and what its data type gives, if it is one.
#[derive(Clone)]
pub(super) struct ResolvedType {
    pub(super) attr_type: AttrType,
    /// `None` if the data type declares no facet.
    pub(super) facets: Option<Arc<Facets>>,
    pub(super) unit: Option<String>,
    pub(super) coordinate: Option<Coordinate>,
}

impl ResolvedType {
    /// A base type or an enum.
    fn plain(attr_type: AttrType) -> ResolvedType {
        ResolvedType {
            attr_type,
            facets: None,
            unit: None,
            coordinate: None,
        }
    }
}

/// `true` for the units that a coordinate can have.
pub(super) fn is_angle(unit: &str) -> bool {
    matches!(unit, "deg" | "rad")
}

/// A type name looked up.
enum Resolution {
    Type(ResolvedType),
    /// A data type whose base type is not one: its error is reported once, on the data type.
    Faulty,
    Unknown,
    /// The full names of the types that the name fits, sorted.
    Ambiguous(Vec<String>),
    /// Declared by a file that the file of the name does not import: that file.
    NotImported(String),
}

/// What pass 3 needs to lay out a class.
pub(super) struct Context<'d, 'f> {
    pub(super) decls: &'d Declarations<'f>,
    pub(super) names: &'d Names<'d, 'f>,
    /// Indexed like the data types: the base type of each one, its facets and its unit, resolved
    /// in pass 1, for the attributes of that type; `None` for a faulty one.
    pub(super) data_types: &'d [Option<ResolvedType>],
}

impl Context<'_, '_> {
    /// Lays out class `index`: the inherited features, then its own, with their types resolved.
    /// A faulty feature is reported and left out, or kept with default bounds.
    pub(super) fn lay_out(
        &self,
        index: usize,
        inherited: Layout,
        errors: &mut Vec<CompileError>,
    ) -> (Layout, Own) {
        let Layout {
            mut attributes,
            mut references,
        } = inherited;
        let mut own = Own::default();
        let decls = self.decls;
        let def = decls.classes[index];
        let path = &decls.class_paths[index];
        let id = class_id(index);
        let declared_in = |name: &str, attributes: &[Attribute], references: &[Reference]| {
            let owner = attributes
                .iter()
                .find(|a| a.name == name)
                .map(|a| a.id.owner)
                .or_else(|| {
                    references
                        .iter()
                        .find(|r| r.name == name)
                        .map(|r| r.id.owner)
                })?;
            Some(decls.classes[owner.index()].name.clone())
        };
        let site = |list, index| Site::Feature {
            class: path.clone(),
            list,
            index,
        };

        for (position, attr) in def.attributes.iter().enumerate() {
            own.attributes.push(None);
            let site = site(FeatureList::Attributes, position);
            if let Some(declared_in) = declared_in(&attr.name, &attributes, &references) {
                report(
                    errors,
                    &site,
                    "name",
                    duplicate(&attr.name, def, declared_in),
                );
                continue;
            }
            let bounds = (attr.lower_bound, attr.upper_bound);
            // With a single value, the lower bound is in cause when it is more than 1.
            let max_lower = if bounds.1 == 1 { 1 } else { i32::MAX };
            let (lower_bound, upper_bound) =
                checked_bounds(def, &attr.name, bounds, max_lower, &site, errors);
            let resolved = match self.resolve_type(path.file, &attr.type_name) {
                Resolution::Type(resolved) => Some(resolved),
                Resolution::Faulty => None,
                Resolution::Ambiguous(candidates) => {
                    let error = ModelError::AmbiguousName {
                        name: attr.type_name.clone(),
                        candidates,
                    };
                    report(errors, &site, "type", error);
                    None
                }
                Resolution::NotImported(file) => {
                    let error = ModelError::NotImported {
                        name: attr.type_name.clone(),
                        file,
                    };
                    report(errors, &site, "type", error);
                    None
                }
                Resolution::Unknown => {
                    let error = ModelError::UnknownType {
                        type_name: attr.type_name.clone(),
                        class: def.name.clone(),
                        feature: attr.name.clone(),
                    };
                    report(errors, &site, "type", error);
                    None
                }
            };
            let Some(resolved) = resolved else {
                continue;
            };
            let Ok(position_in_layout) = u16::try_from(attributes.len()) else {
                let error = ModelError::TooLarge { what: "attributes" };
                report(errors, &site, "name", error);
                continue;
            };
            // At most one identifier attribute, declared or inherited: a second one loses its
            // role, so that the subclasses do not report it again.
            let mut identifier = attr.identifier;
            if identifier && let Some(first) = attributes.iter().find(|a| a.identifier) {
                let error = ModelError::DuplicateIdentifier {
                    class: def.name.clone(),
                    first: first.name.clone(),
                    second: attr.name.clone(),
                };
                report(errors, &site, "identifier", error);
                identifier = false;
            }
            if identifier && upper_bound != Some(1) {
                let error = ModelError::IdentifierList {
                    class: def.name.clone(),
                    attribute: attr.name.clone(),
                };
                report(errors, &site, "identifier", error);
                identifier = false;
            }
            let attr_id = AttrId {
                owner: id,
                index: position_in_layout,
            };
            let unit = match attr.unit_from {
                None => attr.unit.clone().or(resolved.unit),
                Some(_) => None,
            };
            let mut coordinate = resolved.coordinate;
            if coordinate.is_some() && !unit.as_deref().is_some_and(is_angle) {
                let name = format!("{}.{}", def.name, attr.name);
                report(errors, &site, "unit", ModelError::CoordinateUnit { name });
                coordinate = None;
            }
            attributes.push(Attribute {
                name: attr.name.clone(),
                id: attr_id,
                attr_type: resolved.attr_type,
                lower_bound,
                upper_bound,
                unique: attr.unique,
                unit,
                // Resolved once every class is laid out.
                unit_from: None,
                coordinate,
                identifier,
                facets: resolved.facets,
            });
            own.attributes[position] = Some(attr_id);
        }

        for (position, reference) in def.references.iter().enumerate() {
            own.references.push(None);
            let site = site(FeatureList::References, position);
            if let Some(declared_in) = declared_in(&reference.name, &attributes, &references) {
                report(
                    errors,
                    &site,
                    "name",
                    duplicate(&reference.name, def, declared_in),
                );
                continue;
            }
            let bounds = (reference.lower_bound, reference.upper_bound);
            let (lower_bound, upper_bound) =
                checked_bounds(def, &reference.name, bounds, i32::MAX, &site, errors);
            let unknown = || ModelError::UnknownType {
                type_name: reference.type_name.clone(),
                class: def.name.clone(),
                feature: reference.name.clone(),
            };
            let target = (self.names).resolve_class(path.file, &reference.type_name, unknown);
            let target = match target {
                Ok(target) => target,
                Err(error) => {
                    report(errors, &site, "type", error);
                    continue;
                }
            };
            let Ok(position_in_layout) = u16::try_from(references.len()) else {
                let error = ModelError::TooLarge { what: "references" };
                report(errors, &site, "name", error);
                continue;
            };
            let ref_id = RefId {
                owner: id,
                index: position_in_layout,
            };
            references.push(Reference {
                name: reference.name.clone(),
                id: ref_id,
                target,
                many: upper_bound != Some(1),
                upper_bound,
                lower_bound,
                containment: reference.containment,
                ordered: reference.ordered,
            });
            own.references[position] = Some(ref_id);
        }
        (
            Layout {
                attributes,
                references,
            },
            own,
        )
    }

    /// Looks up a type name: the way its values are stored, with what its data type gives.
    /// `name` is written in `file`, whose scope it is looked up in.
    fn resolve_type(&self, file: usize, name: &str) -> Resolution {
        match self.names.type_entry(file, name) {
            Lookup::Unknown => Resolution::Unknown,
            Lookup::NotImported(entry) => Resolution::NotImported(self.names.type_file(entry)),
            Lookup::Ambiguous(candidates) => {
                Resolution::Ambiguous(self.decls.type_names(&candidates))
            }
            Lookup::One(TypeEntry::Base(base)) => Resolution::Type(ResolvedType::plain(base)),
            Lookup::One(TypeEntry::Enum(id)) => {
                Resolution::Type(ResolvedType::plain(AttrType::Enum(id)))
            }
            Lookup::One(TypeEntry::Data(index)) => match &self.data_types[index] {
                Some(resolved) => Resolution::Type(resolved.clone()),
                None => Resolution::Faulty,
            },
        }
    }
}

/// Chain of ancestors of a class, from the root class down to the class itself; or, if walking
/// up meets a cycle, the classes of the cycle, from the first one met.
pub(super) fn display_of(
    index: usize,
    super_of: &[Option<ClassId>],
) -> Result<Vec<ClassId>, Vec<ClassId>> {
    let mut chain = vec![class_id(index)];
    let mut current = super_of[index];
    while let Some(parent) = current {
        if let Some(start) = chain.iter().position(|&c| c == parent) {
            return Err(chain.split_off(start));
        }
        chain.push(parent);
        current = super_of[parent.index()];
    }
    chain.reverse();
    Ok(chain)
}

pub(super) fn duplicate(name: &str, class: &ClassDef, declared_in: String) -> ModelError {
    ModelError::DuplicateFeature {
        name: name.to_owned(),
        class: class.name.clone(),
        declared_in,
    }
}

/// The bounds `(lower, upper)` that the property `name` of `class` declares, `None` being an
/// unbounded one. Inconsistent, they are reported, and give way to the default ones. `max_lower`:
/// see [`bound_key`].
fn checked_bounds(
    class: &ClassDef,
    name: &str,
    (lower, upper): (i32, i32),
    max_lower: i32,
    site: &Site,
    errors: &mut Vec<CompileError>,
) -> (usize, Option<usize>) {
    if !valid_bounds(lower, upper) {
        let error = invalid_bounds(class, name, lower, upper);
        report(errors, site, bound_key(lower, max_lower), error);
        return (0, Some(1));
    }
    // The lower bound is not negative; -1 (unbounded) does not convert.
    (
        usize::try_from(lower).unwrap_or(0),
        usize::try_from(upper).ok(),
    )
}

/// `true` if a lower and an upper bound are consistent: the lower bound is positive or zero, the
/// upper bound is -1 (unbounded) or at least 1, and a limited upper bound is not below the lower
/// bound.
fn valid_bounds(lower: i32, upper: i32) -> bool {
    lower >= 0 && (upper == -1 || (upper >= 1 && lower <= upper))
}

/// The key in cause of inconsistent bounds: the lower bound if it is negative or above
/// `max_lower` (1 for an attribute with a single value), else the upper bound.
fn bound_key(lower: i32, max_lower: i32) -> &'static str {
    if lower < 0 || lower > max_lower {
        "lowerBound"
    } else {
        "upperBound"
    }
}

fn invalid_bounds(class: &ClassDef, feature: &str, lower: i32, upper: i32) -> ModelError {
    ModelError::InvalidBounds {
        class: class.name.clone(),
        feature: feature.to_owned(),
        lower,
        upper,
    }
}
