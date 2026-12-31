//! The check of the presentations: labels, tables, children of the trees, and the contents of the
//! forms that need another presentation.

use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::Arc;

use ortelia_model::metamodel::{AttrType, Attribute, ClassId, Model, RefId};

use super::actions::{ActionScope, MenuPlace, check_entries};
use super::checked::{
    CheckedColumn, CheckedLabel, CheckedMenuEntry, CheckedPreparedFilter, CheckedPresentation,
    CheckedTable, CheckedTreeChild, CheckedView, CheckedWindow, TableOptions,
};
use super::paths::{can_contain, find_class};
use super::{nearest_section, tree_children};
use crate::app::{
    ColumnDef, LabelDef, MAX_COLUMN_WIDTH, MIN_COLUMN_WIDTH, PreparedFilterDef, PresentationDef,
    SortOrder, TableDef, TreeChildDef,
};
use crate::chooser::Choosers;
use crate::creator::CheckedCreator;
use crate::declared::Declared;
use crate::error::ConfigError;
use crate::features::check_features;
use crate::form::{
    CheckedGrid, ContentRefusal, FillFault, TableField, check_form, content_in_rows, deduced_form,
    fields, has_column, table_fields,
};
use crate::icon::{CheckedColumnIcon, ColumnIconDef, IconTable, check_condition_at};
use crate::labels::Labels;
use crate::location::Errors;
use crate::number::{NumberLook, check_look};
use crate::pattern::DatePattern;
use crate::sets::{CheckedSet, SetId};
use crate::shown::{ColumnShown, Shown, resolve_shown};
use crate::style::{StyleHolder, StyleTable};
use crate::template::check_template;
use crate::units::UnitCatalog;

/// The place of the presentation `index` of the set `set` (0: the default set).
pub(super) fn presentation_place(set: usize, index: usize) -> String {
    match set {
        0 => format!("presentations.items[{index}]"),
        set => format!("presentationSets[{}].presentations[{index}]", set - 1),
    }
}

/// What the checking of the presentations of every set reads: the model, the languages and the
/// labels of the application, and its choosers and creators, which the descriptions cite.
pub(crate) struct PresentationScope<'a> {
    pub(crate) model: &'a Model,
    pub(crate) languages: &'a [String],
    pub(crate) labels: &'a Labels,
    pub(crate) choosers: &'a Choosers,
    pub(crate) creators: &'a Declared<CheckedCreator>,
    pub(crate) units: &'a UnitCatalog,
}

/// The icons and the styles that the presentations cite: each citation is noted.
pub(super) struct Looks {
    pub(super) icons: IconTable,
    pub(super) styles: StyleTable,
}

/// `error`, found in a presentation of the set `set`, wrapped with the name of the set if it is
/// a named set (`None`: the default set, whose errors stay as they are).
pub(super) fn in_set(set: Option<&str>, error: ConfigError) -> ConfigError {
    match set {
        None => error,
        Some(set) => ConfigError::InSet {
            set: set.to_owned(),
            error: Box::new(error),
        },
    }
}

/// Checks the forms of the rows of each table of a content: they give a column, or the section
/// `table` of one of the classes does, at least if one of them shows a content, which has none. A form is the same in the set that declares it and
/// in those that take it from this one, but the forms of its rows may change: it is checked in
/// each of them, and reported once.
pub(super) fn check_table_rows(
    set_defs: &[&[PresentationDef]],
    sets: &[CheckedSet],
    model: &Model,
    errors: &mut Errors<'_>,
) {
    for (index, defs) in set_defs.iter().enumerate() {
        let start = errors.len();
        for (i, def) in defs.iter().enumerate() {
            let (Some(form), Some(class)) = (&def.form, model.class_id(&def.class)) else {
                continue;
            };
            let users = form_users(sets, model, index, class);
            for table in table_fields(form) {
                let TableField {
                    location,
                    table_place,
                    path,
                    per_object,
                    ..
                } = table;
                let Some(reference) = model.class(class).reference(path) else {
                    continue;
                };
                let target = model.reference(reference).target();
                let refused = users.iter().find_map(|&set| {
                    let rows: Vec<_> = (model.concrete_classes_of(target))
                        .map(|row| (row, row_form(sets, model, set, row.id())))
                        .collect();
                    let has_section = |row| {
                        nearest_section(sets, model, set, row, |p| p.table.as_ref())
                            .is_some_and(|table| table.columns_in_form().is_some())
                    };
                    if (rows.iter()).any(|(row, form)| {
                        has_column(form) || (!per_object && has_section(row.id()))
                    }) {
                        return None;
                    }
                    (rows.iter()).find_map(|(row, form)| Some((*row, content_in_rows(form)?)))
                });
                if let Some((row, content)) = refused {
                    let content = format!("{}.{}", row.name(), model.reference(content).name());
                    let (at, key) = table_place.rsplit_once('.').unwrap_or_default();
                    let at = format!("{}.{at}", presentation_place(index, i));
                    errors.at(&at).push(
                        key,
                        ConfigError::ContentTarget {
                            class: model.class(class).name().to_owned(),
                            location: location.clone(),
                            path: path.to_owned(),
                            widget: "ContentTable",
                            reason: ContentRefusal::NoColumn { content },
                        },
                    );
                }
            }
        }
        errors.wrap(start, |error| in_set(sets[index].name.as_deref(), error));
    }
}

/// The sets where the form of `class` is the one that the set of index `declaring` declares.
fn form_users(sets: &[CheckedSet], model: &Model, declaring: usize, class: ClassId) -> Vec<SetId> {
    let declared = (sets[declaring].presentations.get(&class)).and_then(|p| p.form.as_ref());
    let form_in = |set: SetId| nearest_section(sets, model, set, class, |p| p.form.as_ref());
    (0..sets.len())
        .map(SetId::of_index)
        // The same object, compared by address, as `==` in Java.
        .filter(|&set| match (form_in(set), declared) {
            (Some(found), Some(declared)) => std::ptr::eq(found, declared),
            _ => false,
        })
        .collect()
}

/// Checks the trees of a content in the sets of presentations that the form views
/// of the window read: under each object that such a tree can show, only single containment
/// references, as in a tree of the window; and the class of the objects that it can lack is one
/// that it can show. Each error is reported once per field.
pub(super) fn check_content_trees(
    window: &CheckedWindow,
    set_defs: &[&[PresentationDef]],
    sets: &[CheckedSet],
    model: &Model,
    errors: &mut Errors<'_>,
) {
    let mut read: Vec<SetId> = (window.views().into_iter())
        .filter_map(|view| match view {
            CheckedView::Form { set, .. } => Some(*set),
            _ => None,
        })
        .collect();
    read.sort_by_key(|set| set.index());
    read.dedup();
    for (index, defs) in set_defs.iter().enumerate() {
        let start = errors.len();
        for (i, def) in defs.iter().enumerate() {
            let (Some(form), Some(class)) = (&def.form, model.class_id(&def.class)) else {
                continue;
            };
            let mut users = form_users(sets, model, index, class);
            users.retain(|set| read.contains(set));
            for (location, field) in fields(form) {
                let Some(widget) = &field.widget else {
                    continue;
                };
                let Some(tree) = widget.tree() else {
                    continue;
                };
                let Some(reference) = model.class(class).reference(&field.path) else {
                    continue;
                };
                let target = model.reference(reference).target();
                let place = format!(
                    "{}.{}",
                    presentation_place(index, i),
                    widget.viewer_place(&location)
                );
                let class_name = || model.class(class).name().to_owned();
                let trees = users
                    .iter()
                    .map(|&set| tree_classes(sets, model, set, target));
                let trees: Result<Vec<_>, _> = trees.collect();
                let trees = match trees {
                    Ok(trees) => trees,
                    Err((child_class, child)) => {
                        let error = ConfigError::ContentTreeChild {
                            class: class_name(),
                            location: location.clone(),
                            path: field.path.to_owned(),
                            child: format!("{}.{child}", model.class(child_class).name()),
                        };
                        errors.at(&place).push_here(error);
                        continue;
                    }
                };
                let Some(fill) = &tree.fill else {
                    continue;
                };
                // An unknown name was reported with the form.
                let Ok(added) = model.find_class(&fill.class) else {
                    continue;
                };
                if model.class(added).is_abstract() || trees.iter().any(|t| !t.contains(&added)) {
                    let error = ConfigError::ContentFill {
                        class: class_name(),
                        location: location.clone(),
                        path: field.path.to_owned(),
                        fault: FillFault::ClassNotShown {
                            class: fill.class.clone(),
                        },
                    };
                    errors.at(&format!("{place}.fill")).push("class", error);
                }
            }
        }
        errors.wrap(start, |error| in_set(sets[index].name.as_deref(), error));
    }
}

/// The concrete classes of the objects that a tree of a content can show, for a list of objects
/// of `target` and the set `set`. `Err`: a class reached and the path of one of its children
/// that is not a single containment reference without option.
fn tree_classes(
    sets: &[CheckedSet],
    model: &Model,
    set: SetId,
    target: ClassId,
) -> Result<Vec<ClassId>, (ClassId, String)> {
    let concrete = |class| model.concrete_classes_of(class).map(|c| c.id());
    let mut found: Vec<ClassId> = concrete(target).collect();
    let mut next = 0;
    // A class that contains itself is met again, and not added twice: the walk ends.
    while let Some(&class) = found.get(next) {
        next += 1;
        let declared = nearest_section(sets, model, set, class, |p| p.tree.as_ref());
        for child in declared.into_iter().flatten() {
            if child.inline || !child.is_contained(model) {
                let names = child.links.iter().map(|&l| model.reference(l).name());
                return Err((class, names.collect::<Vec<_>>().join(".")));
            }
        }
        for reference in tree_children(sets, model, set, class) {
            for class in concrete(model.reference(reference).target()) {
                if !found.contains(&class) {
                    found.push(class);
                }
            }
        }
    }
    Ok(found)
}

/// The toolbars of the tables of the contents that a form shows, in the order of the form.
pub(super) struct FormToolbars {
    /// The index of the set that declares the form.
    pub(super) set: usize,
    pub(super) class: ClassId,
    pub(super) tables: Vec<Vec<CheckedMenuEntry>>,
}

/// Checks the toolbars of the contents in a table of every form: only actions of the window.
/// After the presentations, which are checked before the actions.
pub(super) fn check_content_toolbars(
    set_defs: &[&[PresentationDef]],
    model: &Model,
    scope: &ActionScope<'_>,
    errors: &mut Errors<'_>,
) -> Vec<FormToolbars> {
    let mut found = Vec::new();
    for (set, defs) in set_defs.iter().enumerate() {
        let start = errors.len();
        for (i, def) in defs.iter().enumerate() {
            let (Some(form), Some(class)) = (&def.form, model.class_id(&def.class)) else {
                continue;
            };
            let tables = (table_fields(form).into_iter())
                .map(|field| {
                    let place = MenuPlace::Content {
                        class: model.class(class).name(),
                        location: &field.location,
                    };
                    let at = format!("{}.{}", presentation_place(set, i), field.table_place);
                    let errors = &mut errors.at(&at);
                    check_entries(place, "toolbar", field.toolbar, true, scope, errors)
                })
                .collect();
            found.push(FormToolbars { set, class, tables });
        }
        errors.wrap(start, |error| {
            in_set(scope.sets[set].name.as_deref(), error)
        });
    }
    found
}

/// The form of a row of the class `class`: declared for the set `set`, or else deduced.
fn row_form<'a>(
    sets: &'a [CheckedSet],
    model: &Model,
    set: SetId,
    class: ClassId,
) -> Cow<'a, CheckedGrid> {
    match nearest_section(sets, model, set, class, |p| p.form.as_ref()) {
        Some(grid) => Cow::Borrowed(grid),
        None => Cow::Owned(deduced_form(model, class, true)),
    }
}

/// Checks the forms of the dialogs of the creators, which are those of a row of a table: a
/// content shown in rows would have no field there.
pub(super) fn check_creator_forms(
    defs: &[crate::CreatorDef],
    creators: &[CheckedCreator],
    sets: &[CheckedSet],
    model: &Model,
    errors: &mut Errors<'_>,
) {
    for (index, def) in defs.iter().enumerate() {
        let Some(creator) = creators.iter().find(|creator| creator.id == def.id) else {
            continue;
        };
        let form = row_form(sets, model, creator.set, creator.class);
        if let Some(content) = content_in_rows(&form) {
            let (class, reference) = (model.class(creator.class), model.reference(content));
            errors.at(&format!("creators[{index}]")).push(
                "class",
                ConfigError::CreatorRowContent {
                    creator: def.id.clone(),
                    content: format!("{}.{}", class.name(), reference.name()),
                },
            );
        }
    }
}

/// Checks the presentations of the set of index `set`: one per class at most.
pub(super) fn check_presentations(
    set: usize,
    defs: &[PresentationDef],
    scope: &PresentationScope<'_>,
    looks: &mut Looks,
    errors: &mut Errors<'_>,
) -> HashMap<ClassId, CheckedPresentation> {
    // References copied out of the scope: shorter names below.
    let &PresentationScope {
        model,
        languages,
        labels,
        choosers,
        units,
        ..
    } = scope;
    let mut presentations = HashMap::new();
    for (index, def) in defs.iter().enumerate() {
        let errors = &mut errors.at(&presentation_place(set, index));
        let unknown = || ConfigError::UnknownPresentationClass {
            class: def.class.clone(),
        };
        let Some(class) = find_class(model, &def.class, "class", errors, unknown) else {
            continue;
        };
        let table = def
            .table
            .as_ref()
            .and_then(|table| check_table((model, units), class, table, looks, errors));
        let form = def
            .form
            .as_ref()
            .and_then(|form| check_form(model, class, form, (choosers, units), errors));
        let label = def.label.as_ref().and_then(|label| {
            let errors = &mut errors.at("label");
            check_label(model, class, label, languages, labels, errors)
        });
        let tree = def.tree.as_ref().and_then(|tree| {
            check_tree_children(model, class, &tree.children, &mut looks.icons, errors)
        });
        let features = check_features(scope, class, &def.features, errors);
        let icon = def.icon.as_ref().and_then(|icon| {
            let empty = ConfigError::EmptyIconSection {
                class: model.class(class).name().to_owned(),
            };
            (looks.icons).check_section(model, class, icon, "icon", empty, errors)
        });
        let style = (def.style.as_ref())
            .and_then(|style| {
                let holder = StyleHolder::Class(model.class(class).name());
                (looks.styles).check_section(holder, model, class, style, "style", errors)
            })
            .map(Arc::new);
        let presentation = CheckedPresentation {
            label,
            tree,
            table,
            form,
            features,
            icon,
            style,
        };
        if presentations.insert(class, presentation).is_some() {
            errors.push(
                "class",
                ConfigError::DuplicatePresentation {
                    class: def.class.clone(),
                },
            );
        }
    }
    presentations
}

/// Checks the label of `class`: an attribute of the class, not a boolean, or a non-containment
/// reference, or a template checked in each language. `None` if it is not.
fn check_label(
    model: &Model,
    class: ClassId,
    label: &LabelDef,
    languages: &[String],
    labels: &Labels,
    errors: &mut Errors<'_>,
) -> Option<CheckedLabel> {
    let class_name = || model.class(class).name().to_owned();
    let path = match (&label.path, &label.text) {
        (Some(path), None) => path,
        (None, Some(key)) => {
            return check_template(model, class, key, languages, labels, errors)
                .map(CheckedLabel::Template);
        }
        _ => {
            errors.push_here(ConfigError::LabelPathOrText {
                class: class_name(),
            });
            return None;
        }
    };
    let Some(shown) = resolve_shown(model, class, path) else {
        errors.push(
            "path",
            ConfigError::UnknownLabelAttribute {
                class: class_name(),
                path: path.clone(),
            },
        );
        return None;
    };
    if let Shown::Attribute(attr) = shown
        && model.attribute(attr).attr_type() == AttrType::Boolean
    {
        errors.push(
            "path",
            ConfigError::BooleanLabel {
                class: class_name(),
                path: path.clone(),
            },
        );
        return None;
    }
    Some(CheckedLabel::Value(shown))
}

/// Checks the children of the tree of `class`: each one a path of references, each path once,
/// its class below the target of this path, its icon declared, and the condition `when` against
/// `class`. `None` if an error was found.
fn check_tree_children(
    model: &Model,
    class: ClassId,
    children: &[TreeChildDef],
    icons: &mut IconTable,
    errors: &mut Errors<'_>,
) -> Option<Vec<CheckedTreeChild>> {
    let error_count = errors.len();
    let mut checked: Vec<CheckedTreeChild> = Vec::new();
    for (index, child) in children.iter().enumerate() {
        let place = format!("tree.children[{index}]");
        let links = tree_child_links(model, class, &child.path, &mut errors.at(&place));
        let when = child.when.as_ref().and_then(|def| {
            check_condition_at(model, class, def, &format!("{place}.when"), errors)
        });
        let icon = child
            .icon
            .as_ref()
            .and_then(|id| icons.cite(model, class, &place, "icon", id, &mut errors.at(&place)));
        let Some(links) = links else {
            continue;
        };
        if checked.iter().any(|c| c.links == links) {
            let errors = &mut errors.at(&place);
            errors.push(
                "path",
                ConfigError::DuplicateTreeChild {
                    class: model.class(class).name().to_owned(),
                    path: child.path.clone(),
                },
            );
            continue;
        }
        let only = child.class.as_ref().and_then(|name| {
            let target = model.reference(*links.last()?).target();
            let only = model
                .class_id(name)
                .filter(|&c| model.is_subclass_of(c, target));
            if only.is_none() {
                let error = ConfigError::TreeChildClass {
                    class: model.class(class).name().to_owned(),
                    path: child.path.clone(),
                    only: name.clone(),
                    target: model.class(target).name().to_owned(),
                };
                errors.at(&place).push("class", error);
            }
            only
        });
        checked.push(CheckedTreeChild {
            links,
            group: child.group,
            icon,
            inline: child.inline,
            class: only,
            when,
        });
    }
    (errors.len() == error_count).then_some(checked)
}

/// Checks the children of the trees of the window: in the presentations a tree view of the window
/// reads, each child is a single containment reference, without `class` nor `when`. The other
/// children are for the tree of a choice dialog, whose objects are not those of the window: a
/// tree of the window shares its selection, creates and deletes.
pub(super) fn check_window_trees(
    window: &CheckedWindow,
    set_defs: &[&[PresentationDef]],
    sets: &[CheckedSet],
    model: &Model,
    errors: &mut Errors<'_>,
) {
    for view in window.views() {
        let CheckedView::Tree(tree) = view else {
            continue;
        };
        // The set of the view and its parents, each presentation in the order of `app.json`:
        // the errors come in a stable order. A child shadowed by a nearer set is checked too.
        let chain = std::iter::successors(Some(tree.set), |set| sets[set.index()].parent);
        let defs = chain.flat_map(|set| {
            let defs = set_defs[set.index()].iter().enumerate();
            defs.map(move |(index, def)| (set, index, def))
        });
        for (set, index, def) in defs {
            let (Some(tree_def), Some(class)) = (&def.tree, model.class_id(&def.class)) else {
                continue;
            };
            // A tree with errors was not kept; once kept, its children follow those of the file.
            let presentation = sets[set.index()].presentations.get(&class);
            let Some(children) = presentation.and_then(|p| p.tree.as_ref()) else {
                continue;
            };
            for (i, (child, child_def)) in children.iter().zip(&tree_def.children).enumerate() {
                if !child.is_contained(model) {
                    let error = ConfigError::WindowTreeChild {
                        view: tree.id.clone(),
                        class: def.class.clone(),
                        path: child_def.path.clone(),
                    };
                    let place = presentation_place(set.index(), index);
                    let errors = &mut errors.at_root(&format!("{place}.tree.children[{i}]"));
                    errors.push("path", in_set(sets[set.index()].name.as_deref(), error));
                }
            }
        }
    }
}

/// The references of the path `path` of a child of the tree of `class`: each one a reference
/// of the class reached by the previous ones, inherited ones included, all single but the last.
/// `None` after an error.
fn tree_child_links(
    model: &Model,
    class: ClassId,
    path: &str,
    errors: &mut Errors<'_>,
) -> Option<Vec<RefId>> {
    let segments: Vec<&str> = path.split('.').collect();
    let mut owner = class;
    let mut links = Vec::with_capacity(segments.len());
    for (index, &segment) in segments.iter().enumerate() {
        let Some(reference) = model.class(owner).reference(segment) else {
            errors.push(
                "path",
                ConfigError::UnknownTreeChild {
                    class: model.class(class).name().to_owned(),
                    path: path.to_owned(),
                    segment: segment.to_owned(),
                    owner: model.class(owner).name().to_owned(),
                },
            );
            return None;
        };
        let reference = model.reference(reference);
        if index + 1 < segments.len() && reference.is_many() {
            errors.push(
                "path",
                ConfigError::TreeChildList {
                    class: model.class(class).name().to_owned(),
                    path: path.to_owned(),
                    segment: segment.to_owned(),
                },
            );
            return None;
        }
        links.push(reference.id());
        owner = reference.target();
    }
    Some(links)
}

/// Checks the columns, the sort and the prepared filters of the table of `class`. `None` if an
/// error was found.
fn check_table(
    (model, units): (&Model, &UnitCatalog),
    class: ClassId,
    def: &TableDef,
    looks: &mut Looks,
    errors: &mut Errors<'_>,
) -> Option<CheckedTable> {
    let class_name = model.class(class).name();
    let error_count = errors.len();
    let mut checked: Vec<CheckedColumn> = Vec::new();
    for (index, column) in def.columns.iter().enumerate() {
        let place = format!("table.columns[{index}]");
        // As the errors name it.
        let name = column_name(column.of.as_deref(), column.path.as_deref());
        let icon = (column.icon.as_ref()).and_then(|icon| {
            check_column_icon(model, class, &name, icon, &place, &mut looks.icons, errors)
        });
        let style = column.style.as_ref().and_then(|style| {
            let place = format!("{place}.style");
            let holder = StyleHolder::Class(model.class(class).name());
            (looks.styles).check_section(holder, model, class, style, &place, errors)
        });
        let style = style.map(Arc::new);
        let errors = &mut errors.at(&place);
        let named = || (class_name.to_owned(), name.clone());
        let Some(shown) = check_column_shown(model, class, column, errors) else {
            continue;
        };
        if checked.iter().any(|c| c.shown == shown) {
            let (class, path) = named();
            errors.push("path", ConfigError::DuplicateColumn { class, path });
            continue;
        }
        if let Some(width) = column.width
            && !(MIN_COLUMN_WIDTH..=MAX_COLUMN_WIDTH).contains(&width)
        {
            let (class, path) = named();
            errors.push("width", ConfigError::ColumnWidth { class, path, width });
        }
        let attribute = (shown.property().and_then(Shown::attribute)).map(|a| model.attribute(a));
        let attr_type = attribute.map(Attribute::attr_type);
        let format = column.format.as_ref().and_then(|pattern| {
            let with_time = match attr_type {
                Some(AttrType::Date) => false,
                Some(AttrType::DateTime) => true,
                _ => {
                    let (class, path) = named();
                    errors.push("format", ConfigError::FormatNotDate { class, path });
                    return None;
                }
            };
            DatePattern::parse(pattern, with_time)
                .map_err(|error| {
                    let (class, path) = named();
                    errors.push(
                        "format",
                        ConfigError::InvalidPattern {
                            class,
                            path,
                            pattern: pattern.clone(),
                            error,
                        },
                    );
                })
                .ok()
        });
        let look = match attribute {
            Some(attribute) if attribute.attr_type().is_number() => {
                let look = (column.unit.as_deref(), column.decimals);
                check_look(attribute, look, units, named, errors)
            }
            _ => {
                let options = [
                    ("unit", column.unit.is_some()),
                    ("decimals", column.decimals.is_some()),
                ];
                for (option, _) in options.into_iter().filter(|(_, is_declared)| *is_declared) {
                    let (class, path) = named();
                    let error = ConfigError::NotNumber {
                        class,
                        path,
                        option: option.to_owned(),
                    };
                    errors.push(option, error);
                }
                NumberLook::default()
            }
        };
        if column.hide_value && column.icon.is_none() {
            let (class, path) = named();
            errors.push("hideValue", ConfigError::HiddenColumn { class, path });
        }
        checked.push(CheckedColumn {
            shown,
            width: column.width,
            align: column.align,
            format,
            look,
            icon,
            style,
            hide_value: column.hide_value,
            hidden: column.hidden,
        });
    }
    if !def.columns.is_empty() && def.columns.iter().all(|column| column.hidden) {
        let class = class_name.to_owned();
        errors.push("table.columns", ConfigError::NoShownColumn { class });
    }

    let mut criteria: Vec<(ColumnShown, SortOrder)> = Vec::new();
    for (index, criterion) in def.sort.iter().enumerate() {
        let errors = &mut errors.at(&format!("table.sort[{index}]"));
        let (of, path) = (criterion.of.as_deref(), criterion.path.as_deref());
        if of.is_none() && path.is_none() {
            let class = class_name.to_owned();
            errors.push("path", ConfigError::EmptyColumn { class });
            continue;
        }
        // Without columns, the table has those of the attributes of the class.
        let is_column = |shown: &ColumnShown| match def.columns.is_empty() {
            true => shown.own().is_some(),
            false => checked.iter().any(|c| c.shown == *shown),
        };
        let column = resolve_column(model, class, of, path).filter(is_column);
        let Some(shown) = column else {
            errors.push(
                "path",
                ConfigError::UnknownSortColumn {
                    class: class_name.to_owned(),
                    path: column_name(of, path),
                },
            );
            continue;
        };
        if criteria.iter().any(|&(s, _)| s == shown) {
            errors.push(
                "path",
                ConfigError::DuplicateSort {
                    class: class_name.to_owned(),
                    path: column_name(of, path),
                },
            );
            continue;
        }
        criteria.push((shown, criterion.order));
    }
    let prepared_filters = check_prepared_filters(model, class, &def.prepared_filters, errors);
    let header = def.header.unwrap_or(true);
    (errors.len() == error_count).then_some(CheckedTable {
        options: TableOptions {
            filter: def.filter,
            column_filter: header && def.column_filter,
            counter: def.counter,
            object_icon: def.object_icon,
            header,
            sortable: header && def.sortable.unwrap_or(true),
            resizable: def.resizable.unwrap_or(true),
            movable: header && def.movable.unwrap_or(true),
            column_choice: header && def.column_choice,
            keep_settings: def.keep_settings.unwrap_or(true),
            striped: def.striped.unwrap_or(true),
            row_height: def.row_height,
        },
        prepared_filters,
        columns: checked,
        sort: criteria,
    })
}

/// The name of a column in the errors: `nom`, `Station.nom` for a property of a container, or
/// `Station` for its label.
fn column_name(of: Option<&str>, path: Option<&str>) -> String {
    match (of, path) {
        (Some(of), Some(path)) => format!("{of}.{path}"),
        (of, path) => of.or(path).unwrap_or_default().to_owned(),
    }
}

/// What a column of the table of `class` shows; `None` for a name unknown, or without any.
fn resolve_column(
    model: &Model,
    class: ClassId,
    of: Option<&str>,
    path: Option<&str>,
) -> Option<ColumnShown> {
    let Some(of) = of else {
        return resolve_shown(model, class, path?).map(ColumnShown::Own);
    };
    let class = model.class_id(of)?;
    let shown = match path {
        Some(path) => Some(resolve_shown(model, class, path)?),
        None => None,
    };
    Some(ColumnShown::Container { class, shown })
}

/// What `column`, of the table of `class`, shows. `None` if an error was found.
fn check_column_shown(
    model: &Model,
    class: ClassId,
    column: &ColumnDef,
    errors: &mut Errors<'_>,
) -> Option<ColumnShown> {
    let class_name = || model.class(class).name().to_owned();
    if let Some(of) = &column.of {
        let unknown = || ConfigError::UnknownColumnClass {
            class: class_name(),
            of: of.clone(),
        };
        let container = find_class(model, of, "of", errors, unknown)?;
        if !can_contain(model, container, class) {
            let (class, of) = (class_name(), of.clone());
            errors.push("of", ConfigError::ColumnClassNotContainer { class, of });
            return None;
        }
    }
    let shown = resolve_column(model, class, column.of.as_deref(), column.path.as_deref());
    if shown.is_none() {
        let class = class_name();
        let error = match (column.of.clone(), column.path.clone()) {
            (Some(of), Some(path)) => ConfigError::UnknownContainerColumn { class, of, path },
            (None, Some(path)) => ConfigError::UnknownColumn { class, path },
            (_, None) => ConfigError::EmptyColumn { class },
        };
        errors.push("path", error);
    }
    shown
}

/// Checks the prepared filters of the table of `class`: a name of its own for each one, one active
/// at most, and their conditions. Gives those without error.
fn check_prepared_filters(
    model: &Model,
    class: ClassId,
    defs: &[PreparedFilterDef],
    errors: &mut Errors<'_>,
) -> Vec<CheckedPreparedFilter> {
    let class_name = model.class(class).name();
    let mut checked = Vec::new();
    for (index, def) in defs.iter().enumerate() {
        let place = format!("table.preparedFilters[{index}]");
        let condition =
            check_condition_at(model, class, &def.when, &format!("{place}.when"), errors);
        let errors = &mut errors.at(&place);
        let before = &defs[..index];
        let named = || (class_name.to_owned(), def.name.clone());
        if def.name.is_empty() {
            let class = class_name.to_owned();
            errors.push("name", ConfigError::UnnamedPreparedFilter { class });
        } else if before.iter().any(|other| other.name == def.name) {
            let (class, name) = named();
            errors.push("name", ConfigError::DuplicatePreparedFilter { class, name });
        }
        if def.active && before.iter().any(|other| other.active) {
            let (class, name) = named();
            errors.push("active", ConfigError::SecondActiveFilter { class, name });
        }
        checked.extend(condition.map(|condition| CheckedPreparedFilter {
            name: def.name.clone(),
            label: def.label.clone(),
            active: def.active,
            class,
            condition,
        }));
    }
    checked
}

/// Checks the icon `icon` of `column`, a column of a table of `class` at `place` in its
/// presentation, where `errors` is. `None` after an error.
fn check_column_icon(
    model: &Model,
    class: ClassId,
    column: &str,
    icon: &ColumnIconDef,
    place: &str,
    icons: &mut IconTable,
    errors: &mut Errors<'_>,
) -> Option<CheckedColumnIcon> {
    let section = match icon {
        ColumnIconDef::ObjectIcon(_) => return Some(CheckedColumnIcon::Object),
        ColumnIconDef::ConditionalIcon(section) => section,
    };
    let location = format!("{place}.icon");
    let empty = ConfigError::EmptyColumnIcon {
        class: model.class(class).name().to_owned(),
        path: column.to_owned(),
    };
    (icons.check_section(model, class, section, &location, empty, errors))
        .map(CheckedColumnIcon::Conditional)
}
