//! The dialog of images (specification `image-chooser`, design D302 to D312): opened by the button
//! `…` of a field whose property cites an image chooser, it shows the images of a folder, one
//! per cell. The object that designates the image, declared if there is none, or the path of the
//! file, is then chosen in the field, as the user would.
//!
//! A chooser that declares a library has a second tab, that of the module [`library`]: the icon
//! chosen there is written in the folder, then chosen as any file of the folder.
//!
//! The state is here: the cells, the filter, the cell selected, the last failure. The images
//! themselves are read by [`ImageFiles`](crate::images::ImageFiles) when a cell is drawn.

mod library;

use std::collections::HashSet;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use ortelia_config::{CheckedImageChooser, ImageChooserId, ImageLibrary};
use ortelia_model::draft::Draft;
use ortelia_model::message::ToUserMessage as _;
use ortelia_model::metamodel::AttrId;
use ortelia_model::store::{ObjectId, Store};
use ortelia_model::value::Value;
use ortelia_service::app::AppContext;
use ortelia_service::fs::real_path;
use ortelia_service::images::{ImageError, add_image, is_svg_name, list_images};

use crate::chooser::{CurrentValue, Opener};
use crate::fold::fold;
use crate::form::{FormRef, next_number};
use crate::images::{FileImage, ImageFiles};
use crate::texts::{Catalog, Message, TextLanguage};
use crate::{Intent, UiTexts, object_at_path};

pub(crate) use library::LibrarySettings;
use library::LibraryTab;
pub use library::{ImageColor, ImageLibraryRef, LibraryIntent};

/// The tabs of the dialog, for a chooser that declares a library.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageTab {
    /// « Mes images »: the images of the objects and of the folder.
    Folder,
    /// « Bibliothèque ».
    Library,
}

/// What the user interface asks of the dialog of images open. A cell is given by its place among
/// those shown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImageChooserIntent {
    /// The text of the filter changed.
    Filter(String),
    /// A click on a tab.
    ShowTab(ImageTab),
    /// A setting of the library.
    Library(LibraryIntent),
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

/// The images of a tab that are shown, by their index among all those of the tab.
#[derive(Debug, Default)]
struct Grid {
    shown: Vec<usize>,
    /// The image selected: always one of those shown.
    selected: Option<usize>,
    /// Changes each time the interface must show the image selected, or the first ones.
    reveal: u64,
}

impl Grid {
    /// Shows the images `shown`. One that is not shown is no longer selected.
    fn show(&mut self, shown: Vec<usize>) {
        self.shown = shown;
        self.selected = self.selected.filter(|index| self.shown.contains(index));
    }

    /// Selects the image shown at the place `cell`.
    fn select(&mut self, cell: usize) {
        if let Some(&index) = self.shown.get(cell) {
            self.selected = Some(index);
        }
    }
}

/// What failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Failed {
    Import,
    /// No program opened the file.
    Open,
    /// An icon of the library was not written.
    Write,
}

/// The last thing that failed, shown until the next action.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Failure {
    what: Failed,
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
    grid: Grid,
    failure: Option<Failure>,
    request: Option<OpenRequest>,
    /// The number of this opening, never given before.
    opening: u64,
    /// The tab shown.
    tab: ImageTab,
    /// The tab of the library, since it was first shown.
    library: Option<LibraryTab>,
}

impl ImageChooserState {
    /// The dialog of `chooser` for the field `opener`, of value `current`; `None` if its list or
    /// its folder is unknown. The tab of the library is shown if there is no other image.
    pub(crate) fn open(
        context: &AppContext,
        chooser: ImageChooserId,
        opener: Opener,
        current: &CurrentValue,
        settings: LibrarySettings,
        language: TextLanguage,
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
            grid: Grid {
                reveal: number,
                ..Grid::default()
            },
            failure: None,
            request: None,
            opening: number,
            tab: ImageTab::Folder,
            library: None,
        };
        state.list(context);
        state.grid.selected = match current {
            CurrentValue::Target(target) => {
                (state.cells.iter()).position(|cell| target.is_some() && cell.object == *target)
            }
            CurrentValue::Text(file) if file.is_empty() => None,
            CurrentValue::Text(file) => state.cell_of(&state.base.join(file)),
        };
        if state.cells.is_empty() && checked.library.is_some() {
            state.show_library(settings, language);
        }
        Some(state)
    }

    /// Shows the tab of the library, made with `settings` the first time; the filter then
    /// applies to it: see [`ImageChooserState::set_filter`].
    fn show_library(&mut self, settings: LibrarySettings, language: TextLanguage) {
        self.tab = ImageTab::Library;
        if self.library.is_none() {
            let mut library = LibraryTab::new(settings, language);
            library.filter(&self.filter);
            self.library = Some(library);
        }
    }

    /// The tab of the library, if it is the one shown.
    fn library(&self) -> Option<&LibraryTab> {
        self.library
            .as_ref()
            .filter(|_| self.tab == ImageTab::Library)
    }

    /// The images of the tab shown.
    fn grid(&self) -> &Grid {
        self.library().map_or(&self.grid, |library| &library.grid)
    }

    fn grid_mut(&mut self) -> &mut Grid {
        match &mut self.library {
            Some(library) if self.tab == ImageTab::Library => &mut library.grid,
            _ => &mut self.grid,
        }
    }

    /// The texts of the application are in another language.
    pub(crate) fn relabel(&mut self, language: TextLanguage) {
        if let Some(library) = &mut self.library {
            library.rename(language, &self.filter);
        }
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

    /// The cells that the filter keeps.
    fn filter_cells(&mut self) {
        let wanted = fold(self.filter.trim());
        let cells = self.cells.iter().enumerate();
        let kept = cells.filter(|(_, cell)| cell.folded.contains(&wanted));
        self.grid.show(kept.map(|(index, _)| index).collect());
    }

    /// The text of the filter, the same for both tabs, which then show their first images.
    fn set_filter(&mut self, filter: String) {
        self.filter = filter;
        self.filter_cells();
        self.grid.reveal = next_number();
        if let Some(library) = &mut self.library {
            library.filter(&self.filter);
        }
    }

    /// Reads the folder again, and keeps the filter, and the cell selected if its object or its
    /// file is still there.
    pub(crate) fn refresh(&mut self, context: &AppContext) {
        let former = (self.grid.selected.take()).map(|index| self.cells[index].clone());
        self.list(context);
        if let Some(former) = former {
            let same = |index: &usize| former.is_same(&self.cells[*index]);
            self.grid.selected = self.grid.shown.iter().copied().find(same);
        }
    }

    /// Applies an intent of the dialog; `files`: the images already read, `settings`: those of
    /// the library, kept by the application, `language`: that of its names.
    pub(crate) fn apply(
        &mut self,
        intent: ImageChooserIntent,
        context: &AppContext,
        files: &ImageFiles,
        settings: &mut LibrarySettings,
        language: TextLanguage,
    ) -> Outcome {
        self.failure = None;
        match intent {
            ImageChooserIntent::Filter(filter) => self.set_filter(filter),
            ImageChooserIntent::ShowTab(ImageTab::Folder) => self.tab = ImageTab::Folder,
            ImageChooserIntent::ShowTab(ImageTab::Library) => {
                let chooser = context.app().image_chooser(self.chooser);
                if chooser.library.is_some() {
                    self.show_library(*settings, language);
                }
            }
            ImageChooserIntent::Library(intent) => {
                if let Some(library) = &mut self.library {
                    *settings = library.apply(intent, &self.filter);
                }
            }
            ImageChooserIntent::Click { cell } => self.grid_mut().select(cell),
            ImageChooserIntent::DoubleClick { cell } => {
                self.grid_mut().select(cell);
                return self.choose(context, files);
            }
            // The buttons of the folder are not in the tab of the library.
            ImageChooserIntent::Import if self.tab == ImageTab::Folder => return Outcome::Import,
            ImageChooserIntent::Import => {}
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
            ImageChooserIntent::Choose => return self.choose(context, files),
            ImageChooserIntent::Cancel => return Outcome::Cancelled,
        }
        Outcome::Open
    }

    /// The image selected, if it can be chosen; one of the library is written first in the folder.
    fn choose(&mut self, context: &AppContext, files: &ImageFiles) -> Outcome {
        let selected = match self.library() {
            Some(library) => (library.chosen_file())
                .and_then(|(name, svg)| self.written(&name, &svg, context, files)),
            None => (self.grid.selected).filter(|_| self.can_choose(files)),
        };
        match selected {
            Some(index) => Outcome::Chosen(Chosen {
                object: self.cells[index].object,
                file: self.cells[index].file.clone(),
            }),
            None => Outcome::Open,
        }
    }

    /// Writes the image `svg` in the folder under the name `name`, and returns its cell: that of
    /// the same image if it is already there (design D320).
    fn written(
        &mut self,
        name: &str,
        svg: &str,
        context: &AppContext,
        files: &ImageFiles,
    ) -> Option<usize> {
        match add_image(name, svg.as_bytes(), &self.folder) {
            Ok(name) => {
                // The new file may be one that an object designated already.
                files.retry_failures();
                self.list(context);
                self.cell_of(&self.folder.join(name))
            }
            Err(error) => {
                self.fail(Failed::Write, Path::new(name), error);
                None
            }
        }
    }

    /// `true` if the image selected can be drawn, or written.
    fn can_choose(&self, files: &ImageFiles) -> bool {
        if let Some(library) = self.library() {
            return library.can_choose();
        }
        (self.grid.selected).is_some_and(|index| files.get(&self.cells[index].path).is_ok())
    }

    /// The cell selected of the folder, if its file exists and is an SVG by its name. The
    /// document may designate any file: one that the system would run, a script for example, is
    /// never opened.
    fn editable_cell(&self, files: &ImageFiles) -> Option<&Cell> {
        let selected = self.grid.selected;
        let cell = &self.cells[selected.filter(|_| self.tab == ImageTab::Folder)?];
        (is_svg_name(&cell.file) && files.exists(&cell.path)).then_some(cell)
    }

    /// The file of the request `id` could not be opened. `false` if this request is not the last
    /// one of this dialog.
    pub(crate) fn open_failed(&mut self, id: u64, error: &ImageError) -> bool {
        let Some(request) = self.request.take_if(|request| request.id == id) else {
            return false;
        };
        self.fail(Failed::Open, &request.path, error.clone());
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
                self.set_filter(String::new());
                self.list(context);
                self.grid.selected = self.cell_of(&self.folder.join(name));
            }
            Err(error) => self.fail(Failed::Import, path, error),
        }
    }

    fn fail(&mut self, what: Failed, path: &Path, error: ImageError) {
        // The path of a file, never its content.
        tracing::warn!(file = ?path, %error, ?what, "an image could not be used");
        let name = path.file_name().unwrap_or_default();
        self.failure = Some(Failure {
            what,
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
    let name = free_name(file, |name| {
        store.is_name_taken(parent, chooser.class, name)
    });
    let mut draft = Draft::empty(store, parent, list);
    let object = draft.create(draft.holder(), list, chooser.class)?;
    draft.set(object, identifier, Value::Str(&name)).ok()?;
    draft.set(object, chooser.file, Value::Str(file)).ok()?;
    Some((parent, draft))
}

/// The identifier that the file `file` gives to the object that designates it: its name, then
/// followed by a number as long as it is taken.
fn free_name(file: &str, is_taken: impl Fn(&str) -> bool) -> String {
    // The point separates the names of a qualified name: refused in an identifier.
    let stem = stem(file).replace('.', "-");
    let mut name = stem.clone();
    let mut number = 2;
    while is_taken(&name) {
        name = format!("{stem}-{number}");
        number += 1;
    }
    name
}

/// The identifier that `file` gives to the object of `form`, with its attribute, when `attr`,
/// which the dialog of `chooser` fills, is the attribute of the files and the object has no
/// identifier yet: an icon added to its table is then declared by the choice of its image, as
/// one chosen for a class is (design D339).
pub(crate) fn identifier_given(
    form: FormRef<'_>,
    chooser: &CheckedImageChooser,
    attr: AttrId,
    file: &str,
) -> Option<(AttrId, String)> {
    if attr != chooser.file {
        return None;
    }
    let identifier = form.missing_identifier(chooser.class)?;
    Some((identifier, free_name(file, |name| form.is_name_taken(name))))
}

/// The dialog of images, as the interface reads it.
#[derive(Clone, Copy)]
pub struct ImageChooserRef<'a> {
    pub(crate) state: &'a ImageChooserState,
    pub(crate) files: &'a ImageFiles,
    /// The library that the chooser declares.
    pub(crate) library: Option<ImageLibrary>,
    pub(crate) title: &'a str,
    pub(crate) texts: &'a UiTexts,
    pub(crate) catalog: &'a Catalog,
    pub(crate) language: TextLanguage,
}

/// A cell of the dialog of images.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageCell<'a> {
    pub name: &'a str,
    /// The path of the file, then, without image, the reason why; the name and the theme of an
    /// icon of the library.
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

    /// The tabs and their texts, for a chooser that declares a library.
    pub fn tabs(&self) -> Option<[(ImageTab, &'a str); 2]> {
        let ImageLibrary::Icons = self.library?;
        Some([
            (ImageTab::Folder, &self.texts.image_tab_folder),
            (ImageTab::Library, &self.texts.image_tab_library),
        ])
    }

    /// The tab shown: that of the folder without library.
    pub fn tab(&self) -> ImageTab {
        self.state.tab
    }

    /// The settings of the library, while its tab is shown; « Importer un fichier… » and
    /// « Modifier… » are then not offered.
    pub fn settings(&self) -> Option<ImageLibraryRef<'a>> {
        let tab = self.state.library()?;
        let texts = self.texts;
        Some(ImageLibraryRef { tab, texts })
    }

    /// The number of cells shown.
    pub fn len(&self) -> usize {
        self.state.grid().shown.len()
    }

    /// `true` if no cell is shown: there is none, or the filter hides them.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The text to show instead of the cells: when the folder has none even without filter, or
    /// when no icon of the library is found.
    pub fn empty_text(&self) -> Option<&'a str> {
        if self.state.library().is_some() {
            return self.is_empty().then_some(&self.texts.image_no_icon);
        }
        (self.state.cells.is_empty()).then_some(self.texts.image_none.as_str())
    }

    /// The cell shown at the place `index`; its file is read now if it never was.
    ///
    /// # Panics
    /// If `index` is not below [`ImageChooserRef::len`].
    pub fn cell(&self, index: usize) -> ImageCell<'a> {
        if let Some(library) = self.state.library() {
            let (name, theme, image, selected) = library.cell(index);
            return ImageCell {
                name,
                tooltip: format!("{name}\n{theme}"),
                image: Some(image),
                selected,
            };
        }
        let grid = &self.state.grid;
        let index = grid.shown[index];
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
            selected: grid.selected == Some(index),
        }
    }

    /// The place of the cell selected among those shown, and a number, of the tab shown, that
    /// changes each time this cell must be brought into view, or the first ones without it.
    pub fn revealed(&self) -> (Option<usize>, u64) {
        let grid = self.state.grid();
        let place = (grid.selected)
            .and_then(|selected| grid.shown.iter().position(|&index| index == selected));
        (place, grid.reveal)
    }

    /// `true` if « Choisir » is active: the cell selected has an image, in a colour that can be
    /// read for one of the library.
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
        let message = match failure.what {
            Failed::Import => Message::ImageImportFailed { file, error },
            Failed::Open => Message::ImageOpenFailed { file, error },
            Failed::Write => Message::ImageWriteFailed { file, error },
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
