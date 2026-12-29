//! The images of an application: SVG files, read and parsed before they are drawn, listed in a
//! folder, or copied into it.
//!
//! The SVG is parsed by usvg (without fonts: a `<text>` is dropped) only to refuse what cannot
//! be drawn; the interface rasterizes the bytes itself (egui_extras).

use std::fmt;
use std::fs;
use std::io::{self, Write};
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::SystemTime;

use ortelia_model::message::{ToUserMessage, UserMessage, io_message};

use crate::fs::{create_with, same_file, write_atomically};

/// Why an image cannot be drawn, or copied.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImageError {
    /// The file could not be read, or written: the kind of the error, and the text of the system.
    Io {
        kind: io::ErrorKind,
        message: String,
    },
    /// The content is not a valid SVG: the English text of usvg, for the log only.
    InvalidSvg { detail: String },
    /// The SVG has an image that is another file, or a page of the web.
    LinkedFile,
}

impl From<io::Error> for ImageError {
    fn from(error: io::Error) -> ImageError {
        ImageError::Io {
            kind: error.kind(),
            message: error.to_string(),
        }
    }
}

impl fmt::Display for ImageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ImageError::Io { message, .. } => f.write_str(message),
            ImageError::InvalidSvg { detail } => write!(f, "not a valid SVG ({detail})"),
            ImageError::LinkedFile => f.write_str("the SVG refers to another file"),
        }
    }
}

impl ToUserMessage for ImageError {
    /// What went wrong; the file is given by the message around it.
    fn user_message(&self) -> UserMessage {
        match self {
            ImageError::Io { kind, message } => io_message(*kind, message),
            ImageError::InvalidSvg { .. } => UserMessage::new("image-invalid"),
            ImageError::LinkedFile => UserMessage::new("image-linked-file"),
        }
    }
}

/// The state of a file on the disk: two equal stamps mean that it need not be read again.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImageStamp {
    /// `None` on a system that does not give it.
    modified: Option<SystemTime>,
    size: u64,
}

/// The state of the file `path`; `None` without file on the disk: a missing file, a folder, or a
/// file built into Ortelia, which never changes.
pub fn image_stamp(path: &Path) -> Option<ImageStamp> {
    let metadata = fs::metadata(path).ok().filter(fs::Metadata::is_file)?;
    Some(ImageStamp {
        modified: metadata.modified().ok(),
        size: metadata.len(),
    })
}

/// Reads and parses the SVG file `path`. The bytes are in an `Arc<[u8]>` rather than a `Vec<u8>`:
/// the interface shares them with its image loader without copying them, like a `shared_ptr` to a
/// const buffer.
pub fn read_image(path: &Path) -> Result<Arc<[u8]>, ImageError> {
    let bytes = crate::builtin::read(path)?;
    check_svg(&bytes)?;
    Ok(bytes.into())
}

/// Parses the SVG `bytes`, and refuses one with an image that is another file. By default, usvg
/// reads the file that an `<image>` designates, whatever it is, and so does the interface, which
/// draws the same bytes: showing a downloaded SVG would read any file of the computer, or reach
/// another computer by a network path. An image embedded in the SVG (`data:`) is accepted.
fn check_svg(bytes: &[u8]) -> Result<(), ImageError> {
    // Atomic only because usvg asks for a closure that several threads could share.
    let linked = AtomicBool::new(false);
    let options = usvg::Options {
        image_href_resolver: usvg::ImageHrefResolver {
            resolve_string: Box::new(|_, _| {
                linked.store(true, Ordering::Relaxed);
                None
            }),
            ..usvg::ImageHrefResolver::default()
        },
        ..usvg::Options::default()
    };
    usvg::Tree::from_data(bytes, &options).map_err(|e| ImageError::InvalidSvg {
        detail: e.to_string(),
    })?;
    match linked.load(Ordering::Relaxed) {
        true => Err(ImageError::LinkedFile),
        false => Ok(()),
    }
}

/// `true` for the name, or the path, of an SVG file: its extension is `svg`, in any case.
pub fn is_svg_name(name: &str) -> bool {
    let extension = Path::new(name).extension();
    extension.is_some_and(|extension| extension.eq_ignore_ascii_case("svg"))
}

/// The names of the SVG files of `folder`, without its sub-folders, in no particular order. A
/// folder that is missing or cannot be read has none: it is created by the first import, which
/// tells what is wrong with it.
pub fn list_images(folder: &Path) -> Vec<String> {
    let Ok(entries) = fs::read_dir(folder) else {
        return Vec::new();
    };
    (entries.filter_map(Result::ok))
        .filter_map(|entry| {
            // A name that is not Unicode could not be written in the document.
            let name = entry.file_name().into_string().ok()?;
            // The kind is known without reading the disk again, but for a link.
            let is_file = || match entry.file_type() {
                Ok(kind) if kind.is_symlink() => entry.path().is_file(),
                Ok(kind) => kind.is_file(),
                Err(_) => false,
            };
            (is_svg_name(&name) && is_file()).then_some(name)
        })
        .collect()
}

/// Copies the SVG file `file` into `folder`, as [`add_image`], and returns the name of the copy.
/// A file already in the folder is not copied: its name is returned.
pub fn import_image(file: &Path, folder: &Path) -> Result<String, ImageError> {
    let bytes = read_image(file)?;
    let name = file.file_name().unwrap_or_default().to_string_lossy();
    let here =
        is_svg_name(&name) && (file.parent()).is_some_and(|parent| same_file(parent, folder));
    if here {
        return Ok(listed_name(folder, &name));
    }
    add_image(&name, &bytes, folder)
}

/// Writes the SVG `bytes` in `folder`, created if needed, under the name `name`, and returns the
/// name of the file. A file is never replaced: a name taken by another content gets `-2`, `-3`…
/// A content already there under the name it would take is not written again: the name of the
/// existing file is returned.
pub fn add_image(name: &str, bytes: &[u8], folder: &Path) -> Result<String, ImageError> {
    fs::create_dir_all(folder)?;
    // A file chosen in spite of its extension would not be seen in the folder.
    let stem = match is_svg_name(name) {
        true => &name[..name.len() - ".svg".len()],
        false => name,
    };
    let mut number = 1;
    loop {
        let name = match number {
            1 => format!("{stem}.svg"),
            number => format!("{stem}-{number}.svg"),
        };
        let path = folder.join(&name);
        let write = || write_atomically(&path, |writer| writer.write_all(bytes));
        match create_with(&path, write) {
            Ok(()) => return Ok(name),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
                if fs::read(&path).is_ok_and(|existing| existing[..] == bytes[..]) {
                    return Ok(listed_name(folder, &name));
                }
                number += 1;
            }
            Err(e) => return Err(e.into()),
        }
    }
}

/// The name of the existing file `name` as [`list_images`] gives it: Windows finds
/// `personne.svg` by the name `Personne.svg`.
fn listed_name(folder: &Path, name: &str) -> String {
    let path = folder.join(name);
    let names = list_images(folder);
    let same = |other: &&String| same_file(&folder.join(other), &path);
    // The name itself first: another name may be a link to the same file.
    let exact = names.iter().find(|other| *other == name);
    (exact.or_else(|| names.iter().find(same))).map_or_else(|| name.to_owned(), String::clone)
}

#[cfg(test)]
mod tests;
