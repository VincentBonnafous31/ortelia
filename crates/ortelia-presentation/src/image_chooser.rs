//! The dialog of images (specification `image-chooser`, design D302 to D312): opened by the button
//! `…` of a field whose property cites an image chooser, it shows the images of a folder, one
//! per cell. The object that designates the image, declared if there is none, or the path of the
//! file, is then chosen in the field, as the user would.
//!
//! The state is here: the cells, the filter, the cell selected, the last failure. The images
//! themselves are read by [`ImageFiles`](crate::images::ImageFiles) when a cell is drawn.

use std::collections::HashSet;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use ortelia_config::{CheckedImageChooser, ImageChooserId};
use ortelia_model::draft::Draft;
use ortelia_model::message::ToUserMessage as _;
use ortelia_model::store::{ObjectId, Store};
use ortelia_model::value::Value;
use ortelia_service::app::AppContext;
use ortelia_service::fs::real_path;
use ortelia_service::images::{ImageError, is_svg_name, list_images};

use crate::chooser::{CurrentValue, Opener};
use crate::fold::fold;
use crate::form::next_number;
use crate::images::{FileImage, ImageFiles};
use crate::texts::{Catalog, Message, TextLanguage};
use crate::{Intent, UiTexts, object_at_path};

/// What the user interface asks of the dialog of images open. A cell is given by its place among
/// those shown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImageChooserIntent {
    /// The text of the filter changed.
    Filter(String),
    /// A click on a cell: selects it, alone.
    Click { cell: usize },
    /// A double click on a cell: chooses it, if it can be chosen.
    DoubleClick { cell: usize },
    /// « Importer un fichier… »: asks for a file, copied into the folder.
    Import,
    /// « Modifier… »: opens the file of the cell selected in another program.
    Edit,
    /// « Choisir ».
    Choose,
    /// « Annuler », Escape, or a click outside.
    Cancel,
}

/// A file to open in another program: the interface opens it once per request, without waiting
/// for the end of the program.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenRequest {
    /// Different for each request, and increasing.
    pub id: u64,
    pub path: PathBuf,
}

/// The folder that the paths of the objects of `chooser` start from: that of the file of the
/// source that holds its list. `None` if this list does not exist, or its source has no file.
pub(crate) fn base_folder<'a>(
    context: &'a AppContext,
    chooser: &CheckedImageChooser,
) -> Option<&'a Path> {
    let (holder, list) = chooser.list();
    let holder = object_at_path(context.document().store(), holder)?;
    context.folder_in(ortelia_model::document::Target::Reference {
        parent: holder,
        reference: list,
    })
}

/// An image offered.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Cell {
    /// The object that designates the file; `None` for a file of the folder that none does.
    object: Option<ObjectId>,
    /// The identifier of the object, else the name of the file without extension.
    name: String,
    /// The folded name, for the sort and the filter.
    folded: String,
    /// The path of the file as the document has it, or would: from the folder of its source.
    file: String,
    path: PathBuf,
    /// `path`, links resolved: `icons/../icons/a.svg` is the file `a.svg` of the folder.
    real: PathBuf,
}

impl Cell {
    /// `true` if `other` shows the same image: that of the same object, or of the same file.
    fn is_same(&self, other: &Cell) -> bool {
        match self.object {
            Some(object) => other.object == Some(object),
            None => other.real == self.real,
        }
    }
}

/// The cells of `chooser`: one per object of its list that has an identifier and a file, then one
/// per SVG file of the folder that none of them designates; sorted by name.
fn cells(store: &Store, chooser: &CheckedImageChooser, base: &Path) -> Vec<Cell> {
    let cell = |object, name: String, file: String| {
        let path = base.join(&file);
        Cell {
            object,
            folded: fold(&name),
            real: real_path(&path),
            path,
            name,
            file,
        }
    };
    let (holder, list) = chooser.list();
    let objects: &[ObjectId] = match object_at_path(store, holder) {
        Some(holder) => store.children(holder, list),
        None => &[],
    };
    let model = store.model();
    let mut cells: Vec<Cell> = (objects.iter())
        .filter(|&&obj| model.is_subclass_of(store.class_of(obj), chooser.class))
        .filter_map(|&obj| {
            let name = store.identifier_of(obj).filter(|name| !name.is_empty())?;
            let Value::Str(file) = store.get(obj, chooser.file) else {
                return None;
            };
            (!file.is_empty()).then(|| cell(Some(obj), name.to_owned(), file.to_owned()))
        })
        .collect();
    let designated: HashSet<PathBuf> = cells.iter().map(|cell| cell.real.clone()).collect();
    let files = list_images(&base.join(&chooser.folder)).into_iter();
    let files = files.map(|name| {
        let file = format!("{}/{name}", chooser.folder);
        cell(None, stem(&name).to_owned(), file)
    });
    cells.extend(files.filter(|cell| !designated.contains(&cell.real)));
    // The file decides between two equal names: the order never depends on the system.
    cells.sort_by(|a, b| (&a.folded, &a.name, &a.file).cmp(&(&b.folded, &b.name, &b.file)));
    cells
}

/// The name of the file `file`, without its folder nor its extension.
fn stem(file: &str) -> &str {
    let stem = Path::new(file).file_stem();
    stem.and_then(OsStr::to_str).unwrap_or(file)
}

/// The last thing that failed, shown until the next action.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Failure {
    /// `true` for an import, `false` for a file that no program opened.
    import: bool,
    /// The name of the file.
    file: String,
    error: ImageError,
}

/// What an intent of the dialog leads to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Outcome {
    /// The dialog stays open.
    Open,
    /// Closed, nothing given.
    Cancelled,
    /// A file to import is asked.
    Import,
    /// Closed: the image to choose in the field.
    Chosen(Chosen),
}

/// The image chosen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Chosen {
    /// The object that designates it; `None` if there is none yet.
    pub(crate) object: Option<ObjectId>,
    /// The path of its file, as the document has it.
    pub(crate) file: String,
}

/// The dialog of images open.
#[derive(Debug)]
pub(crate) struct ImageChooserState {
    pub(crate) opener: Opener,
    pub(crate) chooser: ImageChooserId,
    /// The folder that the paths start from.
    pub(crate) base: PathBuf,
    /// The folder of the images.
    pub(crate) folder: PathBuf,
    cells: Vec<Cell>,
    filter: String,
    /// The cells that the filter keeps, by their index in `cells`.
    shown: Vec<usize>,
    /// The index in `cells` of the cell selected: always one of those shown.
    selected: Option<usize>,
    failure: Option<Failure>,
    request: Option<OpenRequest>,
    /// The number of this opening, never given before.
    opening: u64,
    /// Changes each time the interface must show the cell selected.
    reveal: u64,
}

impl ImageChooserState {
    /// The dialog of `chooser` for the field `opener`, of value `current`; `None` if its list or
    /// its folder is unknown.
    pub(crate) fn open(
        context: &AppContext,
        chooser: ImageChooserId,
        opener: Opener,
        current: &CurrentValue,
    ) -> Option<ImageChooserState> {
        let checked = context.app().image_chooser(chooser);
        let base = base_folder(context, checked)?.to_owned();
        let number = next_number();
        let mut state = ImageChooserState {
            opener,
            chooser,
            folder: base.join(&checked.folder),
            base,
            cells: Vec::new(),
            filter: String::new(),
            shown: Vec::new(),
            selected: None,
            failure: None,
            request: None,
            opening: number,
            reveal: number,
        };
        state.list(context);
        state.selected = match current {
            CurrentValue::Target(target) => {
                (state.cells.iter()).position(|cell| target.is_some() && cell.object == *target)
            }
            CurrentValue::Text(file) if file.is_empty() => None,
            CurrentValue::Text(file) => state.cell_of(&state.base.join(file)),
        };
        Some(state)
    }

    /// The first cell of the file `path`.
    fn cell_of(&self, path: &Path) -> Option<usize> {
        let path = real_path(path);
        self.cells.iter().position(|cell| cell.real == path)
    }

    /// Reads the objects and the folder: the cells, and those shown.
    fn list(&mut self, context: &AppContext) {
        let chooser = context.app().image_chooser(self.chooser);
        self.cells = cells(context.document().store(), chooser, &self.base);
        self.filter_cells();
    }

    /// The cells that the filter keeps. A cell that it hides is no longer selected.
    fn filter_cells(&mut self) {
        let wanted = fold(self.filter.trim());
        self.shown = (self.cells.iter().enumerate())
            .filter(|(_, cell)| cell.folded.contains(&wanted))
            .map(|(index, _)| index)
            .collect();
        self.selected = self.selected.filter(|index| self.shown.contains(index));
    }

    /// Reads the folder again, and keeps the filter, and the cell selected if its object or its
    /// file is still there.
    pub(crate) fn refresh(&mut self, context: &AppContext) {
        let former = self.selected.take().map(|index| self.cells[index].clone());
        self.list(context);
        if let Some(former) = former {
            let same = |index: &usize| former.is_same(&self.cells[*index]);
            self.selected = self.shown.iter().copied().find(same);
        }
    }

    /// Applies an intent of the dialog; `files`: the images already read.
    pub(crate) fn apply(&mut self, intent: ImageChooserIntent, files: &ImageFiles) -> Outcome {
        self.failure = None;
        match intent {
            ImageChooserIntent::Filter(filter) => {
                self.filter = filter;
                self.filter_cells();
            }
            ImageChooserIntent::Click { cell } => self.select(cell),
            ImageChooserIntent::DoubleClick { cell } => {
                self.select(cell);
                return self.choose(files);
            }
            ImageChooserIntent::Import => return Outcome::Import,
            ImageChooserIntent::Edit => {
                // The file may have been removed since it was read.
                let cell = self.editable_cell(files).filter(|cell| cell.path.is_file());
                if let Some(cell) = cell {
                    self.request = Some(OpenRequest {
                        id: next_number(),
                        path: cell.path.clone(),
                    });
                }
            }
            ImageChooserIntent::Choose => return self.choose(files),
            ImageChooserIntent::Cancel => return Outcome::Cancelled,
        }
        Outcome::Open
    }

    fn select(&mut self, cell: usize) {
        if let Some(&index) = self.shown.get(cell) {
            self.selected = Some(index);
        }
    }

    fn choose(&self, files: &ImageFiles) -> Outcome {
        match self.selected.filter(|_| self.can_choose(files)) {
            Some(index) => Outcome::Chosen(Chosen {
                object: self.cells[index].object,
                file: self.cells[index].file.clone(),
            }),
            None => Outcome::Open,
        }
    }

    /// `true` if the image selected can be drawn.
    fn can_choose(&self, files: &ImageFiles) -> bool {
        self.selected
            .is_some_and(|index| files.get(&self.cells[index].path).is_ok())
    }

    /// The cell selected, if its file exists and is an SVG by its name. The document may designate
    /// any file: one that the system would run, a script for example, is never opened.
    fn editable_cell(&self, files: &ImageFiles) -> Option<&Cell> {
        let cell = &self.cells[self.selected?];
        (is_svg_name(&cell.file) && files.exists(&cell.path)).then_some(cell)
    }

    /// The file of the request `id` could not be opened. `false` if this request is not the last
    /// one of this dialog.
    pub(crate) fn open_failed(&mut self, id: u64, error: &ImageError) -> bool {
        let Some(request) = self.request.take_if(|request| request.id == id) else {
            return false;
        };
        self.fail(false, &request.path, error.clone());
        true
    }

    /// The answer of the import of the file `path`: the name of the image in the folder. Its
    /// cell is selected and shown, the filter emptied.
    pub(crate) fn imported(
        &mut self,
        context: &AppContext,
        path: &Path,
        result: Result<String, ImageError>,
    ) {
        match result {
            Ok(name) => {
                self.filter.clear();
                self.list(context);
                self.selected = self.cell_of(&self.folder.join(name));
                self.reveal = next_number();
            }
            Err(error) => self.fail(true, path, error),
        }
    }

    fn fail(&mut self, import: bool, path: &Path, error: ImageError) {
        // The path of a file, never its content.
        tracing::warn!(file = ?path, %error, import, "an image was not imported, or not opened");
        let name = path.file_name().unwrap_or_default();
        self.failure = Some(Failure {
            import,
            file: name.to_string_lossy().into_owned(),
            error,
        });
    }

    pub(crate) fn open_request(&self) -> Option<&OpenRequest> {
        self.request.as_ref()
    }
}

/// A draft of the object that declares the image `file` of `chooser`: at the end of its list, of
/// identifier the name of the file. `None` if the list is full, or does not exist.
pub(crate) fn declaration(
    store: &Store,
    chooser: &CheckedImageChooser,
    file: &str,
) -> Option<(ObjectId, Draft)> {
    let (holder, list) = chooser.list();
    let parent = object_at_path(store, holder).filter(|&obj| !store.is_full(obj, list))?;
    let identifier = store.model().class(chooser.class).identifier()?;
    // The point separates the names of a qualified name: refused in an identifier.
    let name = stem(file).replace('.', "-");
    let name = (1..)
        .map(|number| match number {
            1 => name.clone(),
            number => format!("{name}-{number}"),
        })
        .find(|name| !store.is_name_taken(parent, chooser.class, name))?;
    let mut draft = Draft::empty(store, parent, list);
    let object = draft.create(draft.holder(), list, chooser.class)?;
    draft.set(object, identifier, Value::Str(&name)).ok()?;
    draft.set(object, chooser.file, Value::Str(file)).ok()?;
    Some((parent, draft))
}

/// The dialog of images, as the interface reads it.
#[derive(Clone, Copy)]
pub struct ImageChooserRef<'a> {
    pub(crate) state: &'a ImageChooserState,
    pub(crate) files: &'a ImageFiles,
    pub(crate) title: &'a str,
    pub(crate) texts: &'a UiTexts,
    pub(crate) catalog: &'a Catalog,
    pub(crate) language: TextLanguage,
}

/// A cell of the dialog of images.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageCell<'a> {
    pub name: &'a str,
    /// The path of the file, then, without image, the reason why.
    pub tooltip: String,
    /// `None` if the file has no image: the cell cannot be chosen.
    pub image: Option<FileImage>,
    pub selected: bool,
}

impl<'a> ImageChooserRef<'a> {
    /// The label of the field that opened the dialog.
    pub fn title(&self) -> &'a str {
        self.title
    }

    /// The number of this opening: the filter takes the focus when it changes.
    pub fn opening(&self) -> u64 {
        self.state.opening
    }

    /// The text of the filter.
    pub fn filter(&self) -> &'a str {
        &self.state.filter
    }

    /// The number of cells shown.
    pub fn len(&self) -> usize {
        self.state.shown.len()
    }

    /// `true` if no cell is shown: the folder has none, or the filter hides them.
    pub fn is_empty(&self) -> bool {
        self.state.shown.is_empty()
    }

    /// The text to show instead of the cells, when there is none even without filter.
    pub fn empty_text(&self) -> Option<&'a str> {
        (self.state.cells.is_empty()).then_some(self.texts.image_none.as_str())
    }

    /// The cell shown at the place `index`; its file is read now if it never was.
    ///
    /// # Panics
    /// If `index` is not below [`ImageChooserRef::len`].
    pub fn cell(&self, index: usize) -> ImageCell<'a> {
        let index = self.state.shown[index];
        let cell = &self.state.cells[index];
        let (image, tooltip) = match self.files.get(&cell.path) {
            Ok(image) => (Some(image), cell.file.clone()),
            Err(error) => {
                let reason = (self.catalog).user_text(self.language, &error.user_message());
                (None, format!("{}\n{reason}", cell.file))
            }
        };
        ImageCell {
            name: &cell.name,
            tooltip,
            image,
            selected: self.state.selected == Some(index),
        }
    }

    /// The place of the cell selected among those shown, and a number that changes each time it
    /// must be brought into view.
    pub fn revealed(&self) -> (Option<usize>, u64) {
        let place = (self.state.selected)
            .and_then(|selected| self.state.shown.iter().position(|&index| index == selected));
        (place, self.state.reveal)
    }

    /// `true` if « Choisir » is active: the cell selected has an image.
    pub fn can_choose(&self) -> bool {
        self.state.can_choose(self.files)
    }

    /// `true` if « Modifier… » is active: the cell selected has an SVG file.
    pub fn can_edit(&self) -> bool {
        self.state.editable_cell(self.files).is_some()
    }

    /// What failed at the last action, if anything did.
    pub fn failure(&self) -> Option<String> {
        let failure = self.state.failure.as_ref()?;
        let error = (self.catalog).user_text(self.language, &failure.error.user_message());
        let file = failure.file.as_str();
        let error = error.as_str();
        let message = if failure.import {
            Message::ImageImportFailed { file, error }
        } else {
            Message::ImageOpenFailed { file, error }
        };
        Some(self.catalog.text(self.language, &message))
    }

    /// The texts of the buttons « Importer un fichier… », « Modifier… », « Choisir » and
    /// « Annuler ».
    pub fn import_text(&self) -> &'a str {
        &self.texts.image_import
    }

    pub fn edit_text(&self) -> &'a str {
        &self.texts.image_edit
    }

    pub fn choose_text(&self) -> &'a str {
        &self.texts.chooser_choose
    }

    pub fn cancel_text(&self) -> &'a str {
        &self.texts.chooser_cancel
    }

    /// The intent of `intent` of the dialog.
    pub fn intent(&self, intent: ImageChooserIntent) -> Intent {
        Intent::ImageChooser(intent)
    }
}
