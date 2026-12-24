//! The icons of an application: their SVG files, read and parsed once, when the application
//! opens. A missing file or an unreadable SVG is an error of the configuration, which prevents
//! the opening; the bytes read are kept for the interface, which never reads a file again.
//!
//! The SVG is parsed by usvg (without fonts: a `<text>` is dropped) only to refuse what cannot
//! be drawn; the interface rasterizes the bytes itself (egui_extras).

use std::fmt;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use ortelia_config::IconDef;
use ortelia_model::message::{ToUserMessage, UserMessage, file_line, io_message};

/// An icon read from its file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadedIcon {
    pub id: String,
    /// The content of the SVG file. An `Arc<[u8]>` rather than a `Vec<u8>`: the interface
    /// shares the bytes with its image loader without copying them, like a `shared_ptr` to a
    /// const buffer.
    pub bytes: Arc<[u8]>,
}

/// An icon that could not be read.
#[derive(Debug)]
pub struct IconError {
    pub id: String,
    /// The file, resolved from the folder of `app.json`.
    pub file: PathBuf,
    pub kind: IconErrorKind,
}

#[derive(Debug)]
pub enum IconErrorKind {
    /// The file could not be read: the kind of the error, and the text of the system.
    Io {
        kind: io::ErrorKind,
        message: String,
    },
    /// The content is not a valid SVG: the English text of usvg, for the log only.
    InvalidSvg { detail: String },
}

impl fmt::Display for IconError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (file, id) = (self.file.display(), &self.id);
        match &self.kind {
            IconErrorKind::Io { message, .. } => write!(f, "{file}: icon `{id}`: {message}"),
            IconErrorKind::InvalidSvg { detail } => {
                write!(f, "{file}: icon `{id}`: not a valid SVG ({detail})")
            }
        }
    }
}

impl ToUserMessage for IconError {
    /// The file, the icon and what went wrong.
    fn user_message(&self) -> UserMessage {
        let detail = match &self.kind {
            IconErrorKind::Io { kind, message } => UserMessage::new("config-icon-unreadable")
                .text("icon", &self.id)
                .message("detail", io_message(*kind, message)),
            IconErrorKind::InvalidSvg { .. } => {
                UserMessage::new("config-icon-invalid").text("icon", &self.id)
            }
        };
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
        match load_icon(folder, icon) {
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

/// Reads and parses the file of `icon`, relative to `folder`.
pub fn load_icon(folder: &Path, icon: &IconDef) -> Result<LoadedIcon, IconError> {
    let file = folder.join(&icon.file);
    let error = |kind| IconError {
        id: icon.id.clone(),
        file: file.clone(),
        kind,
    };
    let bytes = crate::builtin::read(&file).map_err(|e| {
        error(IconErrorKind::Io {
            kind: e.kind(),
            message: e.to_string(),
        })
    })?;
    usvg::Tree::from_data(&bytes, &usvg::Options::default()).map_err(|e| {
        error(IconErrorKind::InvalidSvg {
            detail: e.to_string(),
        })
    })?;
    Ok(LoadedIcon {
        id: icon.id.clone(),
        bytes: bytes.into(),
    })
}
