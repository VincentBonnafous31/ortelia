//! The check of `app.json` against its model: the languages, the class of the root, the target
//! of each source and the conflicts between sources, the presentations, the splits and views of
//! the windows, and the labels. Every error is reported, not only the first one.

mod actions;
mod chart;
mod checked;
mod paths;
mod presentations;
mod sources;
mod window;

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use ortelia_model::metamodel::{ClassId, Model, RefId};
use ortelia_model::validation::Feature;

use crate::app::{
    ActionDef, AppFile, Content, MenuEntryDef, Need, PresentationDef, SourceDef, ViewDef,
};
use crate::chooser::{CheckedChooser, ChooserId, check_choosers};
use crate::creator::{CheckedCreator, CreatorId, check_creators};
use crate::error::{ConfigError, ConfigWarning, DeclarationKind};
use crate::features::CheckedFeature;
use crate::file_chooser::{CheckedFileChooser, FileChooserId};
use crate::form::{CheckedGrid, form_label_keys, set_table_toolbars};
use crate::icon::{CheckedIconSection, IconDef, IconTable};
use crate::image_chooser::{CheckedImageChooser, ImageChooserId};
use crate::labels::{Labels, check_labels};
use crate::location::{Errors, Located, Warnings};
use crate::sets;
use crate::sets::{CheckedSet, SetId, SetNames};
use crate::style::{CheckedStyleSection, StyleTable};
use crate::units::{UnitCatalog, check_units};
use actions::{ActionScope, check_actions, check_window_shortcuts};
use checked::views_of;
use presentations::{
    FormToolbars, Looks, check_content_toolbars, check_content_trees, check_creator_forms,
    check_presentations, check_table_rows, check_window_trees, in_set, presentation_place,
};
use sources::{channel_warnings, check_channels, check_languages, check_sources};
use window::{WindowScope, check_windows, closed_window_warnings, collect_views, tab_titles};

pub(crate) use actions::repeated_shortcuts;
pub use checked::{
    CheckedAction, CheckedActionKind, CheckedChannel, CheckedChartView, CheckedColumn,
    CheckedContent, CheckedGap, CheckedLabel, CheckedMenuEntry, CheckedModelImports,
    CheckedPreparedFilter, CheckedPresentation, CheckedSecondaryWindow, CheckedSeries,
    CheckedSource, CheckedSplit, CheckedTabStack, CheckedTable, CheckedTableView, CheckedThreshold,
    CheckedTitle, CheckedTreeChild, CheckedTreeView, CheckedView, CheckedWindow, ExportFormat,
    SourceOp, TableDocument, TableOptions, TargetPath, ThresholdLevel,
};
pub(crate) use paths::{
    Crossing, PathError, crosses_list, find_class, follow, follow_segments, path_segments,
    resolve_target,
};
pub(crate) use presentations::PresentationScope;
pub use window::default_weight;
pub(crate) use window::{ShownData, widget_accepts};

/// An application checked against its model, with names resolved to model identifiers.
#[derive(Debug, Clone, PartialEq)]
pub struct CheckedApp {
    pub id: String,
    pub name: String,
    /// The languages, the current one first.
    pub languages: Vec<String>,
    pub labels: Labels,
    /// The icons, in the order of `icons.items`; an [`IconId`](crate::IconId) is an index here.
    pub icons: Vec<IconDef>,
    /// The quantities and their units: those of Ortelia, then those of the application.
    pub units: UnitCatalog,
    /// The class of the root object; `None` without model, or for a model without root: the
    /// application has no data, no source, and no view that shows data.
    pub root: Option<ClassId>,
    /// The sources read from a file, in the order of `app.json`: an action or the session state
    /// designates one by its index here.
    pub sources: Vec<CheckedSource>,
    /// The sources of the imported models, in the order of `app.json`.
    pub model_imports: Vec<CheckedModelImports>,
    /// The sets of presentations, indexed by [`SetId`]: the default set first, then the named
    /// sets in the order of `presentationSets`.
    pub sets: Vec<CheckedSet>,
    /// The choosers that show a tree, in the order of `choosers`; a [`ChooserId`] is an index
    /// here.
    pub choosers: Vec<CheckedChooser>,
    /// The choosers that show images, in the order of `choosers`; an [`ImageChooserId`] is an
    /// index here.
    pub image_choosers: Vec<CheckedImageChooser>,
    /// The choosers of a file, in the order of `choosers`; a [`FileChooserId`] is an index here.
    pub file_choosers: Vec<CheckedFileChooser>,
    /// The creators, in the order of `creators`; a [`CreatorId`] is an index here.
    pub creators: Vec<CheckedCreator>,
    /// The main window.
    pub window: CheckedWindow,
    /// The other windows, in the order of `windows`; an action designates one by its index here.
    pub windows: Vec<CheckedSecondaryWindow>,
    /// The routes of the events: for each channel, the widgets that send on it and those that
    /// receive it. In the order of `channels`.
    pub channels: Vec<CheckedChannel>,
    /// The actions, in the order of `actions`; the views cite them by their index.
    pub actions: Vec<CheckedAction>,
    /// What is odd but does not prevent the opening, in the order found.
    pub warnings: Vec<Located<ConfigWarning>>,
}

/// Each section of a presentation (the label, the table, the form, the tree, the icon, the style) is
/// inherited on its own: for a class, it is the section declared by the nearest class that
/// declares it, the class itself then its ancestors, nearest first. A presentation that does not
/// declare a section does not hide that of a class higher up. Each lookup is made in a set of
/// presentations: in the set first, then in its parent, up to the default set.
impl CheckedApp {
    /// The views of all the windows, those of the main one first, each depth first.
    pub fn views(&self) -> Vec<&CheckedView> {
        views_of(&self.window, self.windows.iter())
    }

    /// The presentations of the default set, by class.
    pub fn presentations(&self) -> &HashMap<ClassId, CheckedPresentation> {
        &self.sets[SetId::DEFAULT.index()].presentations
    }

    /// The set of presentations named `name`; `None` if no set has that name.
    pub fn set_id(&self, name: &str) -> Option<SetId> {
        self.sets
            .iter()
            .position(|set| set.name.as_deref() == Some(name))
            .map(SetId::of_index)
    }

    /// The sets of presentations, the default set first.
    pub fn set_ids(&self) -> impl Iterator<Item = SetId> + use<> {
        (0..self.sets.len()).map(SetId::of_index)
    }

    /// The set of presentations `set`.
    pub fn set(&self, set: SetId) -> &CheckedSet {
        &self.sets[set.index()]
    }

    /// The creator `creator`.
    pub fn creator(&self, creator: CreatorId) -> &CheckedCreator {
        &self.creators[creator.index()]
    }

    /// The tree chooser `chooser`.
    pub fn chooser(&self, chooser: ChooserId) -> &CheckedChooser {
        &self.choosers[chooser.index()]
    }

    /// The image chooser `chooser`.
    pub fn image_chooser(&self, chooser: ImageChooserId) -> &CheckedImageChooser {
        &self.image_choosers[chooser.index()]
    }

    /// The file chooser `chooser`.
    pub fn file_chooser(&self, chooser: FileChooserId) -> &CheckedFileChooser {
        &self.file_choosers[chooser.index()]
    }

    /// The label of the objects of `class`; `None`: the label of their class.
    pub fn label_of(&self, model: &Model, set: SetId, class: ClassId) -> Option<&CheckedLabel> {
        nearest_section(&self.sets, model, set, class, |p| p.label.as_ref())
    }

    /// The table of `class`. Its columns are deduced from the model without it, or if it declares
    /// none ([`CheckedTable::declared_columns`]).
    pub fn table_of(&self, model: &Model, set: SetId, class: ClassId) -> Option<&CheckedTable> {
        nearest_section(&self.sets, model, set, class, |p| p.table.as_ref())
    }

    /// The tables that can speak for a whole list of objects of `class`, the first one that knows
    /// winning: that of `class`, then those of its concrete classes, in the order of the model.
    pub fn list_tables<'a>(
        &'a self,
        model: &'a Model,
        set: SetId,
        class: ClassId,
    ) -> impl Iterator<Item = &'a CheckedTable> {
        let concrete = model.concrete_classes_of(class).map(|class| class.id());
        (std::iter::once(class).chain(concrete))
            .filter_map(move |class| self.table_of(model, set, class))
    }

    /// The only one of [`CheckedApp::list_tables`] that gives its options and its prepared filters
    /// to a table that shows a list of objects of `class`: the first one.
    pub fn list_table<'a>(
        &'a self,
        model: &'a Model,
        set: SetId,
        class: ClassId,
    ) -> Option<&'a CheckedTable> {
        self.list_tables(model, set, class).next()
    }

    /// The form of `class`; `None`: it is deduced from the model.
    pub fn form_of(&self, model: &Model, set: SetId, class: ClassId) -> Option<&CheckedGrid> {
        nearest_section(&self.sets, model, set, class, |p| p.form.as_ref())
    }

    /// The child references of an object of `class` in a tree of the window, in their order:
    /// those of the nearest class that declares its tree, else all the containment references
    /// of `class`. The check of the trees of the window gives each child a single link.
    pub fn tree_children(&self, model: &Model, set: SetId, class: ClassId) -> Vec<RefId> {
        tree_children(&self.sets, model, set, class)
    }

    /// The references of [`CheckedApp::tree_children`], each with the options of its child; `None` for
    /// one deduced from the model.
    pub fn tree_links(
        &self,
        model: &Model,
        set: SetId,
        class: ClassId,
    ) -> Vec<(RefId, Option<&CheckedTreeChild>)> {
        tree_links(&self.sets, model, set, class)
    }

    /// The children of an object of `class` in a tree, as declared by the nearest class that
    /// declares its tree, with their paths and their options; `None`: no class declares it, the
    /// children are all the containment references of `class`.
    pub fn tree_section(
        &self,
        model: &Model,
        set: SetId,
        class: ClassId,
    ) -> Option<&Vec<CheckedTreeChild>> {
        nearest_section(&self.sets, model, set, class, |p| p.tree.as_ref())
    }

    /// The icon of the objects of `class`; `None`: they have no icon.
    pub fn icon_of(
        &self,
        model: &Model,
        set: SetId,
        class: ClassId,
    ) -> Option<&CheckedIconSection> {
        nearest_section(&self.sets, model, set, class, |p| p.icon.as_ref())
    }

    /// The style of the rows of the objects of `class`; `None`: they have no style.
    pub fn style_of(
        &self,
        model: &Model,
        set: SetId,
        class: ClassId,
    ) -> Option<&Arc<CheckedStyleSection>> {
        nearest_section(&self.sets, model, set, class, |p| p.style.as_ref())
    }

    /// The description of the property `feature` for the objects of `class`: the entry of the
    /// nearest class that describes it, `class` itself then its ancestors, taken as a whole.
    /// `None`: an attribute can be edited, all its values are formatted, and no field has a
    /// chooser.
    pub fn feature_of(
        &self,
        model: &Model,
        set: SetId,
        class: ClassId,
        feature: Feature,
    ) -> Option<&CheckedFeature> {
        nearest_section(&self.sets, model, set, class, |p| {
            p.features.iter().find(|f| f.feature == feature)
        })
    }

    /// `false` if the objects that `reference` of an object of `class` contains are not deleted one
    /// by one: its description says so.
    pub fn is_removable(
        &self,
        model: &Model,
        set: SetId,
        class: ClassId,
        reference: RefId,
    ) -> bool {
        self.feature_of(model, set, class, Feature::Reference(reference))
            .is_none_or(|feature| feature.removable)
    }
}

/// The section of the nearest class that declares it, `class` itself then its ancestors,
/// nearest first, in the set `set`, then in its parent, up to the default set: the set comes
/// before the class. `section` picks the section in a presentation: a closure, the equivalent
/// of a `Function<CheckedPresentation, Optional<T>>` in Java. The lifetime `'a` says that the
/// section returned is borrowed from `sets`, like a C++ reference that must not outlive its
/// object.
fn nearest_section<'a, T>(
    sets: &'a [CheckedSet],
    model: &Model,
    set: SetId,
    class: ClassId,
    section: impl Fn(&'a CheckedPresentation) -> Option<&'a T>,
) -> Option<&'a T> {
    sets::chain(sets, set).find_map(|set| {
        std::iter::once(class)
            .chain(model.class(class).ancestors())
            .find_map(|c| set.presentations.get(&c).and_then(&section))
    })
}

/// The child references of an object of `class` in a tree: the last link of each child that
/// the nearest `tree` declares (see [`nearest_section`]), or else all its containment
/// references, inherited ones first. Shared by the check of the actions of a tree and by the
/// tree of the presentation layer.
fn tree_children(sets: &[CheckedSet], model: &Model, set: SetId, class: ClassId) -> Vec<RefId> {
    let links = tree_links(sets, model, set, class).into_iter();
    links.map(|(reference, _)| reference).collect()
}

/// The same references, each with the options of its child; `None` for one deduced from the model.
fn tree_links<'a>(
    sets: &'a [CheckedSet],
    model: &Model,
    set: SetId,
    class: ClassId,
) -> Vec<(RefId, Option<&'a CheckedTreeChild>)> {
    match nearest_section(sets, model, set, class, |p| p.tree.as_ref()) {
        Some(children) => (children.iter())
            .filter_map(|child| Some((*child.links.last()?, Some(child))))
            .collect(),
        None => (model.class(class).references().iter())
            .filter(|r| r.is_containment())
            .map(|r| (r.id(), None))
            .collect(),
    }
}

/// `true` if a tree gives a row to the objects of the list `reference` of an object of `class`:
/// one of its children, not replaced by their own.
pub(crate) fn tree_shows(
    sets: &[CheckedSet],
    model: &Model,
    set: SetId,
    class: ClassId,
    reference: RefId,
) -> bool {
    let links = tree_links(sets, model, set, class);
    (links.iter()).any(|&(r, child)| r == reference && child.is_none_or(|c| !c.inline))
}

impl AppFile {
    /// The presentations of each set, the default set first, then the named sets in the order
    /// of `presentationSets`: indexed like the [`SetId`]s.
    fn set_presentations(&self) -> Vec<&[PresentationDef]> {
        std::iter::once(&self.presentations.items[..])
            .chain(self.presentation_sets.iter().map(|s| &s.presentations[..]))
            .collect()
    }

    /// An error for each declaration that needs `absent`, the model or the root, which
    /// `app.json` does not declare.
    fn needing(&self, absent: Need, errors: &mut Errors<'_>) {
        // `at`: the place of the declaration; `set`: the named set of a presentation.
        let mut add = |at: &str, need: Need, set: Option<&str>, kind, name: &str| {
            if need < absent {
                return;
            }
            let name = name.to_owned();
            let error = match absent {
                Need::Root => ConfigError::NoRoot { kind, name },
                Need::Model | Need::Nothing => ConfigError::NoModel { kind, name },
            };
            errors.at(at).push_here(in_set(set, error));
        };
        for (i, source) in self.sources.iter().enumerate() {
            let at = format!("sources[{i}]");
            add(&at, Need::Root, None, DeclarationKind::Source, source.id());
        }
        for (i, chooser) in self.choosers.iter().enumerate() {
            let (at, need) = (format!("choosers[{i}]"), chooser.need());
            add(&at, need, None, DeclarationKind::Chooser, chooser.id());
        }
        for (i, creator) in self.creators.iter().enumerate() {
            let at = format!("creators[{i}]");
            add(&at, Need::Root, None, DeclarationKind::Creator, &creator.id);
        }
        let names = self.presentation_sets.iter().map(|s| Some(s.name.as_str()));
        let names = std::iter::once(None).chain(names);
        for (index, (set, defs)) in names.zip(self.set_presentations()).enumerate() {
            for (i, def) in defs.iter().enumerate() {
                let at = presentation_place(index, i);
                add(
                    &at,
                    Need::Model,
                    set,
                    DeclarationKind::Presentation,
                    &def.class,
                );
            }
        }
        for (i, action) in self.actions.items.iter().enumerate() {
            let at = format!("actions.items[{i}]");
            add(
                &at,
                action.need(),
                None,
                DeclarationKind::Action,
                action.id(),
            );
        }
        for (at, view) in self.views() {
            let need = view.widget.need();
            add(&at, need, None, DeclarationKind::View, &view.id);
        }
    }

    /// The contents of the windows with their places, that of the main window first.
    pub fn contents(&self) -> impl Iterator<Item = (String, &Content)> {
        let others = (self.windows.iter().enumerate())
            .map(|(i, window)| (format!("windows[{i}].content"), &window.content));
        std::iter::once(("window.content".to_owned(), &self.window.content))
            .chain(others)
            .filter_map(|(at, content)| Some((at, content.as_ref()?)))
    }

    /// The views of all the windows with their places, depth first, in the order of `app.json`.
    fn views(&self) -> Vec<(String, &ViewDef)> {
        let mut views = Vec::new();
        for (at, content) in self.contents() {
            collect_views(at, content, &mut views);
        }
        views
    }

    /// Checks the application against its model, an empty one if it declares none: the root must
    /// be a concrete class, each target a branch of the model, and each source must fill its own
    /// branch; the view, the presentations and the labels must name what the model has. Gives
    /// all the errors found, in the order of the file.
    pub fn check(&self, model: &Model) -> Result<CheckedApp, Vec<ConfigError>> {
        self.check_located(model)
            .map_err(|errors| errors.into_iter().map(|error| error.what).collect())
    }

    /// [`AppFile::check`], with the place of each error in the file.
    pub fn check_located(&self, model: &Model) -> Result<CheckedApp, Vec<Located<ConfigError>>> {
        let mut found = Vec::new();
        let mut warned = Vec::new();
        let errors = &mut Errors::new(&mut found);
        let warnings = &mut Warnings::new(&mut warned);
        match &self.model {
            None => self.needing(Need::Model, errors),
            Some(section) if section.root.is_none() => self.needing(Need::Root, errors),
            Some(_) => {}
        }
        // Without model, these errors alone: every class they name would give another one, which
        // would not tell the cause.
        if self.model.is_none() && errors.len() > 0 {
            return Err(found);
        }
        let languages: Vec<String> = (self.labels.languages.iter())
            .map(|l| l.code.clone())
            .collect();
        check_languages(&languages, errors);
        let set_defs = self.set_presentations();
        // The keys of the texts cited: by the forms of every set, by the titles of the windows and
        // of their tabs, by the actions, the sources, the creators and the menus, by the templates,
        // by the values described, by the prepared filters, by the thresholds of the charts, and
        // by the messages of the constraints of the model.
        let mut cited: HashSet<&str> = set_defs
            .iter()
            .flat_map(|defs| form_label_keys(defs))
            .collect();
        cited.extend(self.window.title.as_deref());
        cited.extend(self.windows.iter().filter_map(|w| w.title.as_deref()));
        for (_, content) in self.contents() {
            tab_titles(content, &mut cited);
        }
        cited.extend(self.actions.items.iter().filter_map(ActionDef::label));
        cited.extend(self.sources.iter().filter_map(SourceDef::label));
        cited.extend(self.creators.iter().map(|c| c.label.as_str()));
        let quantities = self.units.iter().flat_map(|units| &units.quantities);
        cited.extend(quantities.filter_map(|quantity| quantity.label.as_deref()));
        // The labels of the menus: of the menu bar, and of the toolbars and context menus.
        cited.extend(MenuEntryDef::label_keys(&self.window.menu));
        for (_, view) in self.views() {
            cited.extend(MenuEntryDef::label_keys(view.widget.toolbar()));
            cited.extend(MenuEntryDef::label_keys(view.widget.context_menu()));
            cited.extend(view.widget.texts());
        }
        let all_presentations = || set_defs.iter().flat_map(|defs| defs.iter());
        cited.extend(all_presentations().filter_map(|p| p.label.as_ref()?.text.as_deref()));
        cited.extend(
            all_presentations()
                .flat_map(|p| &p.features)
                .flat_map(|f| &f.values)
                .map(|v| v.label.as_str()),
        );
        cited.extend(
            all_presentations()
                .filter_map(|p| p.table.as_ref())
                .flat_map(|table| &table.prepared_filters)
                .map(|filter| filter.label.as_str()),
        );
        cited.extend(model.constraints().iter().filter_map(|c| c.message()));
        let labels = check_labels(
            &self.labels.items,
            &languages,
            model,
            &cited,
            errors,
            warnings,
        );

        let root_name = (self.model.as_ref()).and_then(|section| section.root.as_deref());
        let root = root_name.and_then(|name| {
            let class = || name.to_owned();
            let unknown = || ConfigError::UnknownRoot { class: class() };
            let errors = &mut errors.at("model");
            let root = find_class(model, name, "root", errors, unknown)?;
            if model.class(root).is_abstract() {
                errors.push("root", ConfigError::AbstractRoot { class: class() });
                return None;
            }
            Some(root)
        });

        let (sources, model_imports) = check_sources(&self.sources, model, root, errors);
        let units = check_units(self.units.as_ref(), errors);
        let mut looks = Looks {
            icons: IconTable::new(&self.icons.items, errors),
            styles: StyleTable::new(&self.styles.items, errors),
        };
        // The names and the parents first, then the presentations of each set.
        let set_names = SetNames::check(&self.presentation_sets, errors);
        // Before the presentations, whose descriptions cite them.
        let choosers = check_choosers(&self.choosers, model, root, &set_names, errors);
        let creators = check_creators(&self.creators, model, root, &set_names, errors);
        let scope = PresentationScope {
            model,
            languages: &languages,
            labels: &labels,
            choosers: &choosers,
            creators: &creators,
            units: &units,
        };
        let before_sets = errors.len();
        let sets: Vec<CheckedSet> = set_names
            .parts()
            .zip(&set_defs)
            .enumerate()
            .map(|(set, ((name, parent), defs))| {
                let start = errors.len();
                let presentations = check_presentations(set, defs, &scope, &mut looks, errors);
                errors.wrap(start, |error| in_set(name.as_deref(), error));
                CheckedSet {
                    presentations,
                    name,
                    parent,
                }
            })
            .collect();
        // Once every form is known: a form may be declared after the table that shows its rows.
        // Not after an error: a form in error has no value, and another would be taken for it.
        if errors.len() == before_sets {
            check_table_rows(&set_defs, &sets, model, errors);
            check_creator_forms(&self.creators, &creators.checked, &sets, model, errors);
        }
        let mut channels = check_channels(&self.channels, errors);
        let (actions, by_id) = check_actions(self, model, errors);
        let actions_scope = ActionScope {
            defs: &self.actions.items,
            actions: &actions,
            by_id,
            sets: &sets,
            set_names: &set_names,
            root,
        };
        let toolbars = check_content_toolbars(&set_defs, model, &actions_scope, errors);
        let scope = WindowScope {
            channels: &mut channels,
            actions: &actions_scope,
            styles: &mut looks.styles,
            units: &units,
        };
        let windows = check_windows(self, model, root, scope, errors);
        if let Some((window, others)) = &windows {
            let views = views_of(window, others.iter());
            check_window_trees(&views, &set_defs, &sets, model, errors);
            check_content_trees(&views, &set_defs, &sets, model, errors);
            closed_window_warnings(window, others, &toolbars, &actions, warnings);
        }
        let default_bar = self.window.menu.is_empty();
        check_window_shortcuts(&self.actions.items, &actions, default_bar, errors);
        looks.icons.warnings(warnings);
        looks.styles.warnings(warnings);
        channel_warnings(&channels, warnings);

        // What has no value because of an error was reported: the errors are not empty then.
        let Some((window, windows)) = windows.filter(|_| found.is_empty()) else {
            return Err(found);
        };
        let mut sets = sets;
        for FormToolbars { set, class, tables } in toolbars {
            let presentation = sets[set].presentations.get_mut(&class);
            if let Some(form) = presentation.and_then(|p| p.form.as_mut()) {
                set_table_toolbars(form, &mut tables.into_iter());
            }
        }
        Ok(CheckedApp {
            id: self.id.clone(),
            name: self.name.clone(),
            languages,
            labels,
            icons: looks.icons.into_icons(),
            units,
            root,
            sources,
            model_imports,
            sets,
            choosers: choosers.trees,
            image_choosers: choosers.images,
            file_choosers: choosers.files,
            creators: creators.checked,
            window,
            windows,
            channels,
            actions,
            warnings: warned,
        })
    }
}
