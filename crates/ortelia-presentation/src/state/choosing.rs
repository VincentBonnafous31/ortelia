//! The dialogs that a field opens, a chooser, a creator or an image chooser, and their answer.

use ortelia_model::draft::Draft;
use ortelia_model::store::ObjectId;
use ortelia_model::validation::Feature;
use ortelia_service::images::ImageError;

use super::{AppState, OpenedApp, shows_read_only};
use crate::chooser::{ChooserIntent, ChooserRef};
use crate::creator::{CreatorIntent, CreatorRef};
use crate::form::{FormIntent, FormRef, Owner};
use crate::image_chooser::{ImageChooserIntent, ImageChooserRef, OpenRequest};
use crate::labels::LabelLookup;
use crate::layout::ViewContent;
use crate::sync::Followed;
use crate::units::UnitsInForce;
use crate::{chooser, creator, form, image_chooser};

impl AppState {
    /// Opens the choice dialog of the field of `feature` of `owner` in the form of `view`, if
    /// its button is active and no dialog is shown: the source unfolded, the current value of
    /// the field unfolded and selected; or the dialog of images, that of its value selected; or
    /// asks the interface for a file.
    pub(super) fn open_chooser(&mut self, view: String, owner: Owner, feature: Feature) {
        if self.dialog_shown() {
            return;
        }
        let Some(opened) = &mut self.app else {
            return;
        };
        let found = owned_form(opened, &view, owner)
            .and_then(|form| Some((form.chooser_field(feature)?, form.object()?)));
        let Some((field, shown)) = found else {
            return;
        };
        let opener = chooser::Opener {
            view,
            owner,
            feature,
            shown,
        };
        let field = match field {
            chooser::OpenField::Tree(field) => field,
            chooser::OpenField::Image { chooser, current } => {
                opened.image_chooser = image_chooser::ImageChooserState::open(
                    &opened.context,
                    chooser,
                    opener,
                    &current,
                    self.library,
                    self.text_language,
                );
                return;
            }
            chooser::OpenField::File(field) => {
                self.request_field_file(opener, field);
                return;
            }
        };
        let walker = chooser::Walker::new(
            opened.context.app(),
            opened.context.document().store(),
            &opened.chooser_trees,
            field.chooser,
            &opened.validation,
        );
        let state = chooser::ChooserState::open(&walker, opener, field);
        opened.chooser = Some(state);
    }

    /// Applies an intent of the choice dialog open: « Choisir » closes it, then writes its
    /// answer in its field by the intents of that field, as if they came from the interface.
    pub(super) fn apply_chooser(&mut self, intent: ChooserIntent) {
        let Some(opened) = &mut self.app else {
            return;
        };
        let Some(state) = &mut opened.chooser else {
            return;
        };
        let walker = chooser::Walker::new(
            opened.context.app(),
            opened.context.document().store(),
            &opened.chooser_trees,
            state.chooser,
            &opened.validation,
        );
        let answer = match state.apply(intent, &walker) {
            chooser::Outcome::Open => return,
            chooser::Outcome::Cancelled => {
                opened.chooser = None;
                return;
            }
            chooser::Outcome::Chosen(answer) => answer,
        };
        let opener = opened.chooser.take().expect("a dialog open").opener;
        self.answer_field(&opener, answer);
    }

    /// Writes the answer of a dialog in the field that opened it, by the intents of that field,
    /// as if they came from the interface; nothing if its form shows another object.
    pub(crate) fn answer_field(&mut self, opener: &chooser::Opener, answer: chooser::Answer) {
        let intents = (self.app.as_ref())
            .and_then(|opened| owned_form(opened, &opener.view, opener.owner))
            .filter(|form| form.object() == Some(opener.shown))
            .map(|form| form.answer_intents(opener.feature, answer))
            .unwrap_or_default();
        for intent in intents {
            self.dispatch_one(intent);
        }
    }

    /// Opens the creation dialog of the field of `feature` of `owner` in the form of `view`, if
    /// its button is active and no dialog is shown.
    pub(super) fn open_creator(&mut self, view: String, owner: Owner, feature: Feature) {
        if self.dialog_shown() {
            return;
        }
        let Some(opened) = &mut self.app else {
            return;
        };
        let found = owned_form(opened, &view, owner)
            .and_then(|form| Some((form.creator_field(feature)?, form.object()?)));
        let Some(((creator, parent), shown)) = found else {
            return;
        };
        let app = opened.context.app();
        let document = opened.context.document();
        let model = document.model();
        // Quiet: the missing labels were reported at the opening.
        let mut lookup = LabelLookup::quiet(&app.labels, model, &opened.language)
            .with_units(UnitsInForce::new(app, &opened.units))
            .with_texts((&self.catalog, self.text_language));
        let mut form = form::FormView::of_creator(app, app.creator(creator), model, &mut lookup);
        if !form.begin(document.store(), parent, document.revision()) {
            return;
        }
        let opener = chooser::Opener {
            view,
            owner,
            feature,
            shown,
        };
        opened.creator = Some(creator::CreatorState::new(creator, opener, form));
    }

    /// Applies `intent` to the fields of the creation dialog, if it is open: they are the only
    /// ones that can be typed in.
    pub(super) fn type_in_creator(&mut self, intent: &FormIntent) -> bool {
        let Some(opened) = &mut self.app else {
            return false;
        };
        let Some(state) = &mut opened.creator else {
            return false;
        };
        if intent.is_of_creation() {
            state.touch(intent);
            let document = opened.context.document_mut();
            (state.form).apply(intent.clone(), false, document, &Followed::default());
        }
        true
    }

    /// Applies an intent of the creation dialog open: « Créer » adds the object to the document
    /// and closes the dialog, then chooses the object in the field by the intents of that field,
    /// as if they came from the interface.
    pub(super) fn apply_creator(&mut self, intent: CreatorIntent) {
        let Some(opened) = &mut self.app else {
            return;
        };
        let Some(state) = &mut opened.creator else {
            return;
        };
        if intent == CreatorIntent::Cancel {
            opened.creator = None;
            return;
        }
        let store = opened.context.document().store();
        // A text still being typed counts: Enter in its field, then the button.
        state.form.finish(store);
        state.form.validate_created(store);
        if !state.form.can_create() {
            return;
        }
        let state = opened.creator.take().expect("a dialog open");
        if let Some((parent, draft)) = state.form.into_created() {
            self.add_and_choose(&state.opener, parent, draft);
        }
    }

    /// Adds the object of `draft` at the end of its list of `parent`, in a transaction of its
    /// own, then chooses it in the field that opened a dialog.
    fn add_and_choose(&mut self, opener: &chooser::Opener, parent: ObjectId, draft: Draft) {
        let Some(opened) = &mut self.app else {
            return;
        };
        let mut edit = opened.context.document_mut().edit();
        let created = edit.append_draft(parent, draft);
        // The end of the transaction, which links the references of the object.
        drop(edit);
        let object = match created.as_deref() {
            Ok([object, ..]) => *object,
            Ok([]) => return,
            Err(error) => {
                tracing::warn!(%error, "an object was not created");
                return;
            }
        };
        let store = opened.context.document().store();
        let answer = match opener.feature {
            Feature::Reference(_) => chooser::Answer::Object(object),
            Feature::Attribute(_) => match store.identifier_of(object) {
                Some(name) => chooser::Answer::Path(name.to_owned()),
                None => return,
            },
        };
        self.answer_field(opener, answer);
    }

    /// Applies an intent of the dialog of images open, but while a file is asked: « Choisir »
    /// closes it, then chooses the image in its field; an image that no object designates is
    /// declared first, for a field that shows a reference.
    pub(super) fn apply_image_chooser(&mut self, intent: ImageChooserIntent) {
        if self.waiting.is_some() {
            return;
        }
        let Some(opened) = &mut self.app else {
            return;
        };
        let Some(state) = &mut opened.image_chooser else {
            return;
        };
        let outcome = state.apply(
            intent,
            &opened.context,
            &opened.images,
            &mut self.library,
            self.text_language,
        );
        let chosen = match outcome {
            image_chooser::Outcome::Open => return,
            image_chooser::Outcome::Cancelled => {
                opened.image_chooser = None;
                return;
            }
            image_chooser::Outcome::Import => {
                self.request_image();
                return;
            }
            image_chooser::Outcome::Chosen(chosen) => chosen,
        };
        let state = opened.image_chooser.take().expect("a dialog open");
        let opener = state.opener;
        let answer = match (opener.feature, chosen.object) {
            (Feature::Attribute(_), _) => chooser::Answer::Path(chosen.file),
            (Feature::Reference(_), Some(object)) => chooser::Answer::Object(object),
            (Feature::Reference(_), None) => {
                let store = opened.context.document().store();
                let checked = opened.context.app().image_chooser(state.chooser);
                let declared = image_chooser::declaration(store, checked, &chosen.file);
                if let Some((parent, draft)) = declared {
                    self.add_and_choose(&opener, parent, draft);
                }
                return;
            }
        };
        self.answer_field(&opener, answer);
    }

    /// The answer of the interface to the request `id` of [`AppState::open_request`], of this
    /// application or of that of design; ignored once the dialog is closed.
    pub(super) fn open_failed(&mut self, id: u64, error: ImageError) {
        let dialog = (self.app.as_mut()).and_then(|app| app.image_chooser.as_mut());
        if dialog.is_some_and(|dialog| dialog.open_failed(id, &error)) {
            return;
        }
        if let Some(session) = &mut self.design {
            session.state.open_failed(id, error);
        }
    }

    /// The dialog of images open, as the interface reads it; `None` without one, or under a
    /// dialog of the application (see [`AppState::chooser`]).
    pub fn image_chooser(&self) -> Option<ImageChooserRef<'_>> {
        if self.dialog.is_some() {
            return None;
        }
        let app = self.app.as_ref()?;
        let state = app.image_chooser.as_ref()?;
        let title = owned_form(app, &state.opener.view, state.opener.owner)?
            .field_label(state.opener.feature)?;
        Some(ImageChooserRef {
            state,
            files: &app.images,
            library: app.context.app().image_chooser(state.chooser).library,
            title,
            texts: &self.texts,
            catalog: &self.catalog,
            language: self.text_language,
        })
    }

    /// The file to open in another program, asked by the dialog of images open: the interface
    /// opens it once per request, and tells only a failure
    /// ([`Intent::OpenFailed`](crate::Intent::OpenFailed)).
    pub fn open_request(&self) -> Option<&OpenRequest> {
        (self.app.as_ref()?.image_chooser.as_ref()?).open_request()
    }

    /// The creation dialog open, as the interface reads it; `None` without one, or under a
    /// dialog of the application (see [`AppState::chooser`]).
    pub fn creator(&self) -> Option<CreatorRef<'_>> {
        if self.dialog.is_some() {
            return None;
        }
        let app = self.app.as_ref()?;
        let state = app.creator.as_ref()?;
        let form = (state.form.read(app.context.document().store()))
            .texts(&self.catalog, self.text_language)
            .images(app.images());
        let form = app.validated(form);
        Some(CreatorRef {
            state,
            form,
            title: &app.creators[state.creator.index()].title,
            texts: &self.texts,
        })
    }

    /// The choice dialog open, as the interface reads it, its title the label of its field in
    /// the current language; `None` without one. A dialog of the application (that of the
    /// unsaved changes, at a close) is drawn instead: the choice dialog comes back after it.
    pub fn chooser(&self) -> Option<ChooserRef<'_>> {
        if self.dialog.is_some() {
            return None;
        }
        let app = self.app.as_ref()?;
        let state = app.chooser.as_ref()?;
        let title = owned_form(app, &state.opener.view, state.opener.owner)?
            .field_label(state.opener.feature)?;
        Some(state.read(
            title,
            &app.chooser_trees[state.chooser.index()],
            app.images(),
            &self.texts,
        ))
    }
}

/// The form of the view `view`, which reads the fields of `owner`: those of the object shown,
/// or of a row of a content; `None` if the view is not a form.
fn owned_form<'a>(opened: &'a OpenedApp, view: &str, owner: Owner) -> Option<FormRef<'a>> {
    let ViewContent::Form(form) = &opened.layout.view(view)?.content else {
        return None;
    };
    let read_only = shows_read_only(&opened.context, form);
    Some(
        form.read(opened.context.document().store())
            .read_only(read_only)
            .creators(&opened.creators)
            .images(opened.images())
            .owned(owner),
    )
}
