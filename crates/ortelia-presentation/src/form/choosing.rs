//! The dialogs that a field opens: which one, from which object of the document or of the working
//! copy it starts, and the intents of its answer.

use std::path::Path;

use ortelia_config::{ChooserSource, CitedChooser, ImageChooserId};
use ortelia_model::condition::resolve_attribute;
use ortelia_model::document::{OwnedValue, Target};
use ortelia_model::metamodel::{AttrId, ClassId, RefId};
use ortelia_model::store::{LinkRef, ObjectId, Store};
use ortelia_model::validation::Feature;
use ortelia_model::value::Value;

use super::cells::{FieldCell, FieldValue, FormCell, LinkCell, find_labelled, shows};
use super::content::{ContentId, Owner};
use super::links::LinkTarget;
use super::typing::TypingContext;
use super::{FormIntent, FormRef, table, typing};
use crate::chooser::{
    Answer, ChooserButton, CurrentValue, FieldChooser, FileField, OpenField, TreeField,
};
use crate::creator::list_holders;
use crate::{Intent, chooser, image_chooser};

/// Where an object of a form is, in its working copy: in the document, or in the draft of a
/// content field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Place {
    Document(ObjectId),
    Draft(RefId, ObjectId),
}

impl Place {
    /// The name of the object, in the content that holds it.
    pub(super) fn content_id(self) -> ContentId {
        match self {
            Place::Document(obj) => ContentId::Document(obj),
            Place::Draft(_, obj) => ContentId::Draft(obj),
        }
    }
}

impl<'a> FormRef<'a> {
    /// The button of the chooser of `field`, if the description of its attribute cites one:
    /// active if an object is shown, not in a source in read-only mode, and the chooser has an
    /// object at the top of its tree, or a folder of images or of files. A field that cannot be
    /// typed in (`editable: false`) keeps it: its value is then only chosen.
    pub fn chooser(&self, field: &FieldCell) -> Option<ChooserButton> {
        let ready = match field.chooser.as_ref()? {
            FieldChooser::Tree { source, .. } => self.chooser_source(source).is_some(),
            FieldChooser::Image(id) => self.images_located(*id),
            FieldChooser::File(_) => self.file_folder().is_some(),
        };
        Some(ChooserButton {
            enabled: self.content_editable() && ready,
            feature: Feature::Attribute(field.attr),
        })
    }

    /// The button of the chooser of the list of `cell`, as [`FormRef::chooser`]. An image that
    /// no object designates is declared by its choice: the list that receives this object must
    /// accept it too.
    pub fn link_chooser(&self, cell: &LinkCell) -> Option<ChooserButton> {
        let ready = match cell.chooser.as_ref()? {
            FieldChooser::Tree { source, .. } => self.chooser_source(source).is_some(),
            FieldChooser::Image(id) => self.images_located(*id) && self.can_declare_image(*id),
            // Refused for a reference by the check of the configuration.
            FieldChooser::File(_) => false,
        };
        Some(ChooserButton {
            enabled: self.link_editable(cell) && ready,
            feature: Feature::Reference(cell.reference),
        })
    }

    /// `true` if the folder of the images of `chooser` is known.
    fn images_located(&self, chooser: ImageChooserId) -> bool {
        self.images.is_some_and(|images| {
            let chooser = images.context.app().image_chooser(chooser);
            image_chooser::base_folder(images.context, chooser).is_some()
        })
    }

    /// The folder from which the path of a file starts in the object of this form: that of the
    /// file of its source, or of the source that will receive an object of the working copy.
    fn file_folder(&self) -> Option<&'a Path> {
        let context = self.images?.context;
        match self.field_place()? {
            Place::Document(obj) => context.folder_of(obj),
            Place::Draft(reference, _) => context.folder_in(Target::Reference {
                parent: self.object?,
                reference,
            }),
        }
    }

    /// `true` if an object can be added to the list of `chooser`.
    fn can_declare_image(&self, chooser: ImageChooserId) -> bool {
        self.images.is_some_and(|images| {
            let chooser = images.context.app().image_chooser(chooser);
            let holders = list_holders(images.context, chooser.list());
            !holders.is_empty() && !self.edits_list(&holders)
        })
    }

    /// The intent of a click on `button`: opens the choice dialog of its field.
    pub fn chooser_intent(&self, button: &ChooserButton) -> Intent {
        Intent::OpenChooser {
            view: self.view.id.clone(),
            owner: self.owner,
            feature: button.feature,
        }
    }

    /// The object at the top of the tree of a chooser of source `source`: from the object shown,
    /// even for a field of a row, but for its origins, looked for from the object of the field.
    fn chooser_source(&self, source: &ChooserSource) -> Option<ObjectId> {
        self.source_from(self.field_place()?, source)
    }

    /// The place of the object of a field, or, for the object of a cell, which does not exist
    /// before its first value, that of the row that would hold it.
    pub(super) fn field_place(&self) -> Option<Place> {
        self.place().or_else(|| match self.owner {
            Owner::Cell { field, row, .. } => {
                let object = row;
                self.owned(Owner::Row { field, object }).place()
            }
            _ => None,
        })
    }

    /// The object of the document at the top of the tree of a chooser of source `source`, for a
    /// field of the object at `place`, in the working copy.
    pub(super) fn source_from(&self, place: Place, source: &ChooserSource) -> Option<ObjectId> {
        let ChooserSource::Origins(origins) = source else {
            return chooser::source_object(self.store, self.object?, source);
        };
        // As [`chooser::source_object`], in the working copy.
        let holders = std::iter::successors(Some(place), |&at| self.container(at));
        let reached = holders.into_iter().find_map(|holder| {
            let (store, obj) = self.at(holder);
            let origin = chooser::matching_origin(store.model(), origins, store.class_of(obj))?;
            (origin.path.iter()).try_fold(holder, |at, &reference| self.step(at, reference))
        });
        match reached? {
            Place::Document(obj) => Some(obj),
            // An object of a draft is not in the document that the dialog shows.
            Place::Draft(..) => None,
        }
    }

    /// The place of the object whose fields this form reads.
    pub(super) fn place(&self) -> Option<Place> {
        let (_, obj) = self.target()?;
        // A content copied has its objects in its draft only.
        let field = (self.owner.content_field()).filter(|&field| self.view.draft(field).is_some());
        Some(match field {
            Some(field) => Place::Draft(field, obj),
            None => Place::Document(obj),
        })
    }

    /// The store and the object of `place`.
    pub(super) fn at(&self, place: Place) -> (&'a Store, ObjectId) {
        match place {
            Place::Document(obj) => (self.store, obj),
            Place::Draft(field, obj) => {
                let draft = self.view.draft(field).expect("the draft of the place");
                (draft.store(), obj)
            }
        }
    }

    /// The container of `place`: above a draft, the object shown.
    pub(super) fn container(&self, place: Place) -> Option<Place> {
        let (store, obj) = self.at(place);
        let (parent, _) = store.container(obj)?;
        match place {
            Place::Document(_) => Some(Place::Document(parent)),
            Place::Draft(field, _) => self.in_draft(field, parent),
        }
    }

    /// The place of `obj`, an object of the draft of `field`: the object shown for its stand-in.
    pub(super) fn in_draft(&self, field: RefId, obj: ObjectId) -> Option<Place> {
        Some(match self.view.draft(field)?.holder() == obj {
            true => Place::Document(self.object?),
            false => Place::Draft(field, obj),
        })
    }

    /// The object that the single reference `reference` of `place` reaches in the working copy.
    pub(super) fn step(&self, place: Place, reference: RefId) -> Option<Place> {
        let (store, obj) = self.at(place);
        let shown = self.is_shown(place);
        if store.model().reference(reference).is_containment() {
            if shown && let Some(draft) = self.view.draft(reference) {
                let head = draft.heads().first()?;
                return Some(Place::Draft(reference, *head));
            }
            let child = *store.children(obj, reference).first()?;
            return Some(match place {
                Place::Document(_) => Place::Document(child),
                Place::Draft(field, _) => Place::Draft(field, child),
            });
        }
        let target = if shown {
            match self.owned(Owner::Shown).copy_link(reference)? {
                LinkRef::Object(target) => Some(target),
                LinkRef::Unresolved(_) => None,
            }
        } else {
            table::designated(self.store, store, obj, reference)
        };
        target.map(Place::Document)
    }

    /// The class of context of the condition of this form, in the model of the analysis: that
    /// compiled from the source of the chooser of its path (that of its `In` for a value among).
    /// `None` for another object.
    pub(super) fn condition_class(
        &self,
        conditions: &typing::Conditions,
        context: &TypingContext<'_>,
    ) -> Option<ClassId> {
        let place = self.place()?;
        let (store, obj) = self.at(place);
        let (attr, of_container) = conditions.typing_path(store, obj)?;
        let place = if of_container {
            self.container(place)?
        } else {
            place
        };
        let (store, obj) = self.at(place);
        let model = store.model();
        let feature = Feature::Attribute(attr);
        let described =
            (context.app).feature_of(model, self.view.set, store.class_of(obj), feature);
        match described.and_then(|f| f.chooser) {
            Some(CitedChooser::Tree(id)) => {
                let source = self.source_from(place, &context.app.chooser(id).source)?;
                context.validation.class_of_object(source)
            }
            _ => typing::context_class(context, self.store, self.object?),
        }
    }

    /// The field of `feature` whose choice dialog opens, if its button is active: its chooser,
    /// and its value in the copy, as the field shows it.
    pub(crate) fn chooser_field(&self, feature: Feature) -> Option<OpenField> {
        let (chooser, button, current) = match self.labelled(feature)?.1 {
            FormCell::Widget(field) => {
                let text = match self.value(field) {
                    FieldValue::Text(text) => text,
                    _ => String::new(),
                };
                let button = self.chooser(field)?;
                (field.chooser.as_ref()?, button, CurrentValue::Text(text))
            }
            FormCell::Link(link) => {
                let target = match self.copy_link(link.reference) {
                    Some(LinkRef::Object(obj)) => Some(obj),
                    _ => None,
                };
                let button = self.link_chooser(link)?;
                (link.chooser.as_ref()?, button, CurrentValue::Target(target))
            }
            _ => return None,
        };
        if !button.enabled {
            return None;
        }
        Some(match chooser {
            FieldChooser::Tree { id, source } => OpenField::Tree(TreeField {
                chooser: *id,
                source: self.chooser_source(source)?,
                current,
                filter: self.path_filter(feature),
                from: self.object?,
            }),
            FieldChooser::Image(id) => OpenField::Image {
                chooser: *id,
                current,
            },
            FieldChooser::File(id) => OpenField::File(FileField {
                chooser: *id,
                folder: self.file_folder()?.to_owned(),
                current: match current {
                    CurrentValue::Text(text) => text,
                    CurrentValue::Target(_) => return None,
                },
            }),
        })
    }

    /// The filter of the dialog of the field of `feature`: for the second path of a comparison of
    /// attributes, the attributes of the type of the first; `None` for another field, or if the
    /// first path designates no attribute.
    fn path_filter(&self, feature: Feature) -> Option<chooser::PathFilter> {
        let Feature::Attribute(attr) = feature else {
            return None;
        };
        let conditions = self.view.conditions.as_ref()?;
        let (analysis, class) = self.view.typing_class(self.owner)?;
        let (store, obj) = self.target()?;
        let path_attr = conditions.path_of_other(store, obj, attr)?;
        let Value::Str(path) = self.copy_value(path_attr) else {
            return None;
        };
        let attr_type = resolve_attribute(analysis, class, path).ok()?.attr_type;
        Some(chooser::PathFilter {
            analysis: analysis.clone(),
            class,
            attr_type,
        })
    }

    /// The label of the field of `feature`: the title of its choice dialog.
    pub(crate) fn field_label(&self, feature: Feature) -> Option<&'a str> {
        self.labelled(feature).map(|(label, _)| label)
    }

    /// The intents that write `answer` in the field of `feature`: the text of a path, even in a
    /// field that cannot be typed in, or the target chosen in the list, as the user would.
    pub(crate) fn answer_intents(&self, feature: Feature, answer: Answer) -> Vec<Intent> {
        match (self.labelled(feature).map(|(_, cell)| cell), answer) {
            (Some(FormCell::Widget(field)), Answer::Path(text)) => {
                vec![self.chosen_intent(field, text)]
            }
            (Some(FormCell::Link(link)), Answer::Object(obj)) => self
                .link_intent(link, LinkTarget::Object(obj))
                .into_iter()
                .collect(),
            _ => Vec::new(),
        }
    }

    /// The attribute that identifies the object of this form, if the object is of the class
    /// `class` and has no identifier yet in the copy.
    pub(crate) fn missing_identifier(&self, class: ClassId) -> Option<AttrId> {
        let (store, obj) = self.target()?;
        let model = store.model();
        let own = store.class_of(obj);
        let identifier = model.class(own).identifier()?;
        let empty = matches!(self.copy_value(identifier), Value::Unset | Value::Str(""));
        (empty && model.is_subclass_of(own, class)).then_some(identifier)
    }

    /// `true` if `name`, given as identifier to the object of this form, which has none in the
    /// copy, would be taken: see [`Store::is_name_taken`] and [`Draft::is_name_taken`]. The name
    /// that it has itself in the document is free.
    pub(crate) fn is_name_taken(&self, name: &str) -> bool {
        match (self.place(), self.object) {
            (Some(Place::Document(obj)), _) => {
                let Some((parent, _)) = self.store.container(obj) else {
                    return false;
                };
                self.store.identifier_of(obj) != Some(name)
                    && (self.store).is_name_taken(parent, self.store.class_of(obj), name)
            }
            (Some(Place::Draft(field, obj)), Some(parent)) => (self.view.draft(field))
                .is_some_and(|draft| draft.is_name_taken(self.store, parent, obj, name)),
            _ => false,
        }
    }

    /// The intent that writes the text `text`, answer of a choice dialog, in `field`. The file of
    /// an image also gives its identifier to an object without any.
    pub fn chosen_intent(&self, field: &FieldCell, text: String) -> Intent {
        let identifier = match (&field.chooser, self.images) {
            (Some(FieldChooser::Image(id)), Some(images)) => {
                let chooser = images.context.app().image_chooser(*id);
                image_chooser::identifier_given(*self, chooser, field.attr, &text)
            }
            _ => None,
        };
        self.intent(FormIntent::Chosen {
            attr: field.attr,
            value: OwnedValue::Str(text),
            identifier,
        })
    }

    /// The first field of `feature` of this form, groups included, with its label.
    pub(super) fn labelled(&self, feature: Feature) -> Option<(&'a str, &'a FormCell)> {
        match self.owner {
            Owner::Shown => find_labelled(self.form?, feature),
            Owner::Row { .. } | Owner::Cell { .. } => self
                .row?
                .fields
                .iter()
                .find(|f| shows(&f.cell, feature))
                .map(|f| (f.label.as_str(), &f.cell)),
        }
    }
}
