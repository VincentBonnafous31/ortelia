//! The package of the classes of a schema: the names, then the definitions.

use std::collections::{BTreeMap, HashMap, HashSet};

use ortelia_model::metamodel::file::{
    AttributeDef, ClassDef, DataTypeDef, EnumDef, LiteralDef, PackageDef, ReferenceDef,
};

use super::super::{
    FileKind, ImportedModel, attribute, base_type_names, containment, free_name, identifier_from,
    is_identifier,
};
use super::classes::{Classes, EnumText, Hint, Origin, Property, Root, Type};

/// The model of the classes `used`, whose first one is the root.
pub(super) fn imported(classes: &Classes<'_>, root: Root, used: &[usize]) -> ImportedModel {
    let mut taken = base_type_names();
    let hint = |class: &usize| &classes.all[*class].hint;
    let of_origin = |origin| move |class: &&usize| hint(class).origin == origin;
    let mut names: HashMap<usize, String> = HashMap::new();
    let mut type_names = Vec::new();
    for class in used.iter().filter(of_origin(Origin::Tag)) {
        // Told apart by these names: each one is there once.
        let name = hint(class).name.clone();
        taken.insert(name.clone());
        type_names.push(name.clone());
        names.insert(*class, name);
    }
    // The name of the root is chosen by the user, unless `_type_` gives it: that of its definition
    // is kept for it.
    let root_class = names.get(&root.class).cloned();
    let mut root_name = None;
    if root_class.is_none() {
        if hint(&root.class).origin == Origin::Definition {
            root_name = Some(free_name(hint(&root.class).name.clone(), &mut taken));
        }
        names.insert(root.class, String::new());
    }
    for origin in [Origin::Definition, Origin::Key] {
        for class in used.iter().filter(of_origin(origin)) {
            if *class != root.class {
                let owner = classes.all[*class].owner;
                let name = name_of(hint(class), owner, &names, &mut taken);
                names.insert(*class, name);
            }
        }
    }
    let types = named_types(classes, used, &names, &mut taken);
    let type_name = |ty: &Type| match ty {
        Type::Base(base) => (*base).to_owned(),
        Type::Class(class) => names[class].clone(),
        Type::Enum { .. } | Type::Data { .. } => {
            let named = types.iter().find(|(known, _)| *known == ty);
            named.expect("a type found").1.clone()
        }
    };

    let mut titles: BTreeMap<String, String> = BTreeMap::new();
    let abstract_classes = classes.abstract_classes(used);
    let mut defs = Vec::new();
    for class in used {
        let read = &classes.all[*class];
        let name = &names[class];
        if let Some(title) = &read.title {
            titles.insert(name.clone(), title.clone());
        }
        let mut def = ClassDef {
            name: name.clone(),
            super_class: read.parent.map(|parent| names[&parent].clone()),
            is_abstract: abstract_classes.contains(class),
            qualified: false,
            attributes: Vec::new(),
            references: Vec::new(),
            constraints: Vec::new(),
        };
        for property in &read.properties {
            if let Some(title) = &property.title {
                titles.insert(format!("{name}.{}", property.key), title.clone());
            }
            let (key, type_name) = (property.key.clone(), type_name(&property.ty));
            match property.ty {
                Type::Class(_) => def.references.push(ReferenceDef {
                    lower_bound: property.lower,
                    ..containment(key, type_name, property.upper)
                }),
                _ => def.attributes.push(AttributeDef {
                    lower_bound: property.lower,
                    unique: property.is_unique,
                    default_value: default_value(property),
                    ..attribute(key, type_name, property.upper)
                }),
            }
        }
        defs.push(def);
    }
    let mut enums = Vec::new();
    let mut data_types = Vec::new();
    for (ty, name) in types {
        match ty {
            Type::Enum {
                literals: texts, ..
            } => {
                let literals = literals_of(texts);
                for (literal, def) in texts.iter().zip(&literals) {
                    // A text that cannot be a name is what the user knows.
                    let title = literal.title.as_ref().or(def.literal.as_ref());
                    if let Some(title) = title.filter(|title| !title.is_empty()) {
                        titles.insert(format!("{name}.{}", def.name), title.clone());
                    }
                }
                enums.push(EnumDef { name, literals });
            }
            Type::Data { base, facets, .. } => data_types.push(DataTypeDef {
                name,
                base_type: (*base).to_owned(),
                unit: None,
                coordinate: None,
                pattern: facets.pattern.as_ref().map(|p| p.as_str().to_owned()),
                min: facets.min,
                max: facets.max,
                min_length: facets.min_length,
                max_length: facets.max_length,
            }),
            Type::Base(_) | Type::Class(_) => {}
        }
    }
    let notes = classes.notes(used);
    ImportedModel {
        package: PackageDef {
            name: String::new(),
            packages: Vec::new(),
            classes: defs,
            enums,
            data_types,
        },
        kind: FileKind::Schema,
        root_class,
        root_name,
        list: root.list,
        type_names,
        titles,
        dropped: notes.dropped,
        rules: notes.rules,
        unsure: notes.unsure,
    }
}

/// The enums, then the data types of the properties, each one once with its name: first those of
/// the definitions, whose names are known.
fn named_types<'c>(
    classes: &'c Classes<'_>,
    used: &[usize],
    names: &HashMap<usize, String>,
    taken: &mut HashSet<String>,
) -> Vec<(&'c Type, String)> {
    // With the class of the first attribute that has each one.
    let mut found: Vec<(&Type, &Hint, usize)> = Vec::new();
    for &owner in used {
        for property in &classes.all[owner].properties {
            let ty = &property.ty;
            if let Type::Enum { hint, .. } | Type::Data { hint, .. } = ty
                && !found.iter().any(|(known, ..)| *known == ty)
            {
                found.push((ty, hint, owner));
            }
        }
    }
    found.sort_by_key(|(ty, hint, _)| {
        let is_data = matches!(ty, Type::Data { .. });
        (is_data, hint.origin != Origin::Definition)
    });
    let named = found
        .into_iter()
        .map(|(ty, hint, owner)| (ty, name_of(hint, Some(owner), names, taken)));
    named.collect()
}

/// The name suggested, followed by that of the class that holds it if it is taken, then by a
/// number.
fn name_of(
    hint: &Hint,
    owner: Option<usize>,
    names: &HashMap<usize, String>,
    taken: &mut HashSet<String>,
) -> String {
    let mut name = hint.name.clone();
    if hint.origin == Origin::Key
        && taken.contains(&name)
        && let Some(owner) = owner.and_then(|owner| names.get(&owner))
    {
        name.push_str(owner);
    }
    free_name(name, taken)
}

/// The literals of an enum: a text that is a name is its own, another one is written beside a
/// name made from it.
fn literals_of(texts: &[EnumText]) -> Vec<LiteralDef> {
    let names = texts.iter().map(|literal| &literal.text);
    let mut taken: HashSet<String> = names.filter(|text| is_identifier(text)).cloned().collect();
    let literals = texts.iter().map(|EnumText { text, .. }| {
        if is_identifier(text) {
            return LiteralDef {
                name: text.clone(),
                literal: None,
            };
        }
        LiteralDef {
            name: free_name(identifier_from(text), &mut taken),
            literal: Some(text.clone()),
        }
    });
    literals.collect()
}

/// The default value as a model writes it: a literal by its name.
fn default_value(property: &Property) -> Option<String> {
    let default = property.default.clone()?;
    let Type::Enum { literals, .. } = &property.ty else {
        return Some(default);
    };
    let place = literals
        .iter()
        .position(|literal| literal.text == default)?;
    Some(literals_of(literals).swap_remove(place).name)
}
