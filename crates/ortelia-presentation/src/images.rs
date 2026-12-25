//! The images that the objects of the document designate by their files: the icon of a section
//! `icon` with `image`, the cells of the dialog of images, and the icons of the configuration
//! edited in design mode (specification `icons`, design D308 to D310).
//!
//! [`ImageFiles`] reads each file once, the first time it is needed: a tree of 100,000 objects
//! only reads the images of the rows drawn. An icon is computed while the window is drawn, from
//! the state read only: the files are behind a `RefCell`, the equivalent of a `mutable` member in
//! C++, borrowed for the time of a search or a reading.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use ortelia_model::store::ObjectId;
use ortelia_service::app::AppContext;
use ortelia_service::images::{ImageError, ImageStamp, image_stamp, read_image};

use crate::form::next_number;

/// The image of a file, for the interface.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileImage {
    /// The number of the file, different for each file of the two applications.
    pub number: u64,
    /// Grows each time the file has another content: the interface then forgets the former one.
    pub version: u64,
    /// The content of the SVG file, shared with the interface.
    pub bytes: Arc<[u8]>,
}

/// A file already read.
#[derive(Debug)]
struct ImageFile {
    number: u64,
    version: u64,
    /// Its state just before its reading: a file written meanwhile is read again.
    stamp: Option<ImageStamp>,
    content: Result<Arc<[u8]>, ImageError>,
}

impl ImageFile {
    fn read(path: &Path) -> ImageFile {
        ImageFile {
            number: next_number(),
            version: 0,
            stamp: image_stamp(path),
            content: read_image(path),
        }
    }

    /// Reads the file again. `true` if its image, or the reason why it has none, is another.
    fn read_again(&mut self, path: &Path) -> bool {
        self.stamp = image_stamp(path);
        let content = read_image(path);
        let changed = content != self.content;
        if changed {
            self.content = content;
            self.version += 1;
        }
        changed
    }
}

/// The files of images already read, by path. A failure is kept too: the file is looked for
/// again by [`ImageFiles::refresh`], or [`ImageFiles::retry_failures`].
#[derive(Debug, Default)]
pub(crate) struct ImageFiles {
    files: RefCell<HashMap<PathBuf, ImageFile>>,
    changes: Cell<u64>,
}

impl ImageFiles {
    /// Grows each time a file already read has another image, or another reason to have none:
    /// what was computed from the images is computed again when this number changes.
    pub(crate) fn changes(&self) -> u64 {
        self.changes.get()
    }

    /// The image of the file `path`, read now if it never was.
    pub(crate) fn get(&self, path: &Path) -> Result<FileImage, ImageError> {
        self.with_file(path, |file| {
            let bytes = file.content.clone()?;
            Ok(FileImage {
                number: file.number,
                version: file.version,
                bytes,
            })
        })
    }

    /// `true` if there was a file `path` when it was read, even one without image.
    pub(crate) fn exists(&self, path: &Path) -> bool {
        self.with_file(path, |file| file.stamp.is_some())
    }

    /// What `read` takes from the file `path`, read now if it never was.
    fn with_file<T>(&self, path: &Path, read: impl FnOnce(&ImageFile) -> T) -> T {
        let mut files = self.files.borrow_mut();
        // Two searches the first time only: `entry` would copy the path at each call.
        if !files.contains_key(path) {
            files.insert(path.to_owned(), ImageFile::read(path));
        }
        read(&files[path])
    }

    /// Reads again the files that changed on the disk since they were read, by their date and
    /// size.
    pub(crate) fn refresh(&self) {
        self.read_again(|path, file| image_stamp(path) != file.stamp);
    }

    /// Reads again the files that had no image: they may have been corrected or created.
    pub(crate) fn retry_failures(&self) {
        self.read_again(|_, file| file.content.is_err());
    }

    /// Reads every file again.
    pub(crate) fn read_all_again(&self) {
        self.read_again(|_, _| true);
    }

    fn read_again(&self, stale: impl Fn(&Path, &ImageFile) -> bool) {
        for (path, file) in self.files.borrow_mut().iter_mut() {
            if stale(path, file) && file.read_again(path) {
                self.changes.set(self.changes.get() + 1);
            }
        }
    }
}

/// The images of the objects of an application: the files read, and where the paths start.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Images<'a> {
    pub files: &'a ImageFiles,
    pub context: &'a AppContext,
}

impl Images<'_> {
    /// The image of the file `file`, as `obj` designates it: from the folder of the file of its
    /// source. `None` without such a folder, or if the file has no image.
    pub(crate) fn of(self, obj: ObjectId, file: &str) -> Option<FileImage> {
        if file.is_empty() {
            return None;
        }
        let folder = self.context.folder_of(obj)?;
        self.files.get(&folder.join(file)).ok()
    }
}

#[cfg(test)]
mod tests;
