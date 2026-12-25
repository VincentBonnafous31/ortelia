//! The icons of an application: their SVG files, read and parsed once, when the application
//! opens. A missing file or an unreadable SVG is an error of the configuration, which prevents
//! the opening; the bytes read are kept for the interface, which never reads a file again.

use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use ortelia_config::IconDef;
use ortelia_model::message::{ToUserMessage, UserMessage, file_line};

use crate::images::{ImageError, read_image};

/// An icon read from its file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadedIcon {
    pub id: String,
    /// The content of the SVG file, shared with the interface.
    pub bytes: Arc<[u8]>,
}

/// An icon that could not be read.
#[derive(Debug)]
pub struct IconError {
    pub id: String,
    /// The file, resolved from the folder of `app.json`.
    pub file: PathBuf,
    pub kind: ImageError,
}

impl fmt::Display for IconError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (file, id) = (self.file.display(), &self.id);
        write!(f, "{file}: icon `{id}`: {}", self.kind)
    }
}

impl ToUserMessage for IconError {
    /// The file, the icon and what went wrong.
    fn user_message(&self) -> UserMessage {
        let detail = UserMessage::new("config-icon-unreadable")
            .text("icon", &self.id)
            .message("detail", self.kind.user_message());
        file_line(&self.file, detail)
    }
}

/// Reads and parses the file of each icon, relative to `folder`, in the order of `icons`. Every
/// icon is read before concluding: the errors of all of them are gathered.
pub(crate) fn load_icons(
    folder: &Path,
    icons: &[IconDef],
) -> Result<Vec<LoadedIcon>, Vec<IconError>> {
    let mut loaded = Vec::new();
    let mut errors = Vec::new();
    for icon in icons {
        match load_icon(folder, icon, read_image) {
            Ok(icon) => loaded.push(icon),
            Err(error) => errors.push(error),
        }
    }
    if errors.is_empty() {
        Ok(loaded)
    } else {
        Err(errors)
    }
}

/// The icon `icon`, whose file, relative to `folder`, is read by `read`: [`read_image`], or a
/// reader that keeps what it read.
pub fn load_icon(
    folder: &Path,
    icon: &IconDef,
    read: impl FnOnce(&Path) -> Result<Arc<[u8]>, ImageError>,
) -> Result<LoadedIcon, IconError> {
    let file = folder.join(&icon.file);
    match read(&file) {
        Ok(bytes) => Ok(LoadedIcon {
            id: icon.id.clone(),
            bytes,
        }),
        Err(kind) => Err(IconError {
            id: icon.id.clone(),
            file,
            kind,
        }),
    }
}
