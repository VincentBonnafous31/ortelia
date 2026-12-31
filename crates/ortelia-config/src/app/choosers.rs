//! The choosers and the creators of `app.json`, as they are written.

use ortelia_model::condition::ConditionDef;
use serde::Deserialize;

use super::actions::Need;

/// A chooser, chosen by `_type_`: a choice dialog, opened by the button of a field whose property
/// cites it.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(tag = "_type_", deny_unknown_fields)]
pub enum ChooserDef {
    /// Shows a tree of the objects, and gives back a path or an object.
    TreeChooser(TreeChooserDef),
    /// Shows the images of a folder, and gives back the object that designates one, or its file.
    ImageChooser(ImageChooserDef),
    /// Asks the system for a file, and gives back its path.
    FileChooser(FileChooserDef),
}

impl ChooserDef {
    pub fn id(&self) -> &str {
        match self {
            ChooserDef::TreeChooser(chooser) => &chooser.id,
            ChooserDef::ImageChooser(chooser) => &chooser.id,
            ChooserDef::FileChooser(chooser) => &chooser.id,
        }
    }

    /// The root, if the chooser starts from it; the model, if it starts from the object of the
    /// field, by `.`, `..` or its origins.
    pub(crate) fn need(&self) -> Need {
        match self {
            ChooserDef::TreeChooser(tree) => match &tree.source {
                Some(source) if source.starts_with('/') => Need::Root,
                _ => Need::Model,
            },
            ChooserDef::ImageChooser(_) => Need::Root,
            ChooserDef::FileChooser(_) => Need::Nothing,
        }
    }
}

/// A choice dialog that shows a tree of the objects.
// A key `multiple` (false by default) may come later, for a choice of several objects.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct TreeChooserDef {
    /// Its identifier, distinct from those of the other choosers: a description cites it.
    pub id: String,
    /// The name of the set of presentations of its tree (children, labels, icons); without it,
    /// the default set.
    #[serde(default)]
    pub presentations: Option<String>,
    /// The object at the top of its tree: `.` the object shown by the form, `..` its container,
    /// `/` the root, or `/r1/…/rn`, single containment references from the root. A chooser has
    /// either a source or origins.
    #[serde(default)]
    pub source: Option<String>,
    /// Where to look for the object at the top of its tree, from the object of the field: the
    /// nearest container, itself included, of one of these classes and whose path reaches an
    /// object.
    #[serde(default)]
    pub origins: Vec<OriginDef>,
    /// The classes whose objects can be chosen, at least one: an object of one of them, or of a
    /// subclass, that meets its condition.
    pub selectable: Vec<SelectableDef>,
    /// What the dialog gives back: `Path`, the identifiers of the objects from the source to the
    /// object chosen, joined by points (for an attribute of type text); `DataPath`, the same
    /// each after a `/`; `Identifier`, the identifier of the object chosen, alone; `Objects`, the
    /// object chosen (for a single non-containment reference).
    pub result: ChooserResult,
}

/// A choice dialog that shows the images of a folder: a reference gets the object that designates
/// the image chosen, created at the end of a list if there is none; an attribute of type text
/// gets the path of the file. The paths are relative to the folder of the file of the source that
/// holds the list.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ImageChooserDef {
    /// Its identifier, distinct from those of the other choosers: a description cites it.
    pub id: String,
    /// The list of the objects that designate the images: `/r1/…/rn`, single containment
    /// references from the root, then a containment list.
    pub target: String,
    /// The name of the class of these objects: that of the objects of the list or a subclass,
    /// concrete, with an identifier.
    pub class: String,
    /// The attribute of this class that holds the path of the file: of type text, and not the
    /// identifier.
    pub file: String,
    /// The folder of the images, `icons` or `images/icons`: its SVG files are shown, and the
    /// files imported are copied there.
    pub folder: String,
    /// The library of images that the dialog also offers: `ortelia:icons`, the icons built into
    /// Ortelia. The one chosen is written in the folder. Without it, the folder alone.
    #[serde(default)]
    pub library: Option<String>,
}

/// A choice of a file by the dialog of the system: an attribute of type text gets its path,
/// relative to the folder of the file of the source that holds the object if the file is in this
/// folder, else absolute.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct FileChooserDef {
    /// Its identifier, distinct from those of the other choosers: a description cites it.
    pub id: String,
    /// The extension of the files shown, `json`: letters and digits, without the dot. Without
    /// it, all the files.
    #[serde(default)]
    pub extension: Option<String>,
}

/// A creator: a dialog that creates an object at the end of a list, opened by the button `+` of a
/// field whose property cites it. The field then designates the object created.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct CreatorDef {
    /// Its identifier, distinct from those of the other creators: a description cites it.
    pub id: String,
    /// The key of its text in `labels`: the title of the dialog, and the name of the button.
    pub label: String,
    /// The name of the set of presentations of the form of the dialog; without it, the default
    /// set.
    #[serde(default)]
    pub presentations: Option<String>,
    /// The list that receives the object: `/r1/…/rn`, single containment references from the
    /// root, then a containment list.
    pub target: String,
    /// The name of the class of the object: that of the objects of the list or a subclass,
    /// concrete, with an identifier.
    pub class: String,
}

/// A class of containers from which a chooser finds the object at the top of its tree.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct OriginDef {
    /// The name of a class of the model, abstract or not, named once.
    pub class: String,
    /// The object reached from the container: single references, contained or not, joined by
    /// points; without it, the container itself.
    #[serde(default)]
    pub path: Option<String>,
}

/// A class whose objects can be chosen in a choice dialog.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct SelectableDef {
    /// The name of a class of the model, abstract or not.
    pub class: String,
    /// The condition an object of the class must meet to be chosen, checked against the class.
    #[serde(default)]
    pub when: Option<ConditionDef>,
}

/// What a choice dialog gives back.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
pub enum ChooserResult {
    /// The identifiers of the objects from the source to the object chosen, joined by points.
    Path,
    /// The same identifiers, each after a `/`: a path of data, `/annuaire/personnes`; `/` for
    /// the source itself.
    DataPath,
    /// The identifier of the object chosen, alone: for names that are unique in the whole tree.
    Identifier,
    /// The object chosen.
    Objects,
}
