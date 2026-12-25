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
mod tests {
    use super::*;
    use crate::test_apps::svg;

    /// A folder with the files `files`, and its sub-folder `icons` with the files `icons`.
    fn folder(files: &[(&str, &str)], icons: &[(&str, &str)]) -> tempfile::TempDir {
        let dir = tempfile::tempdir().expect("a folder");
        if !icons.is_empty() {
            fs::create_dir(dir.path().join("icons")).expect("icons");
        }
        for (name, text) in files {
            fs::write(dir.path().join(name), text).expect("written");
        }
        for (name, text) in icons {
            fs::write(dir.path().join("icons").join(name), text).expect("written");
        }
        dir
    }

    /// The names of all the files of `icons`, sorted: a temporary file would be seen.
    fn names(dir: &tempfile::TempDir) -> Vec<String> {
        let entries = fs::read_dir(dir.path().join("icons")).expect("icons");
        let mut names: Vec<String> = entries
            .map(|e| {
                e.expect("entry")
                    .file_name()
                    .into_string()
                    .expect("Unicode")
            })
            .collect();
        names.sort();
        names
    }

    fn import(dir: &tempfile::TempDir, file: &str) -> Result<String, ImageError> {
        import_image(&dir.path().join(file), &dir.path().join("icons"))
    }

    #[test]
    fn image_read_or_refused() {
        let red = svg("red");
        let dir = folder(&[("red.svg", &red), ("text.svg", "pas du svg")], &[]);
        let bytes = read_image(&dir.path().join("red.svg")).expect("an SVG");
        assert_eq!(bytes[..], *red.as_bytes());
        let error = read_image(&dir.path().join("text.svg")).expect_err("not an SVG");
        assert!(matches!(error, ImageError::InvalidSvg { .. }), "{error:?}");
        let error = read_image(&dir.path().join("absent.svg")).expect_err("no file");
        let kind = io::ErrorKind::NotFound;
        assert!(matches!(error, ImageError::Io { kind: k, .. } if k == kind));
        let builtin = Path::new("ortelia:design/icons/classe.svg");
        read_image(builtin).expect("built into Ortelia");
        assert_eq!(image_stamp(builtin), None);
    }

    /// Scenario « Image d'un autre fichier »: neither read nor drawn, whatever the link; an image
    /// embedded is accepted.
    #[test]
    fn image_of_another_file_refused() {
        let linked = |element: &str| {
            format!(
                r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" viewBox="0 0 16 16">{element}</svg>"#
            )
        };
        let image = |link: &str| linked(&format!(r#"<image width="16" height="16" {link}/>"#));
        let filter = r##"<filter id="f"><feImage href="red.svg"/></filter><path filter="url(#f)" d="M0 0h16v16H0z"/>"##;
        let refused = [
            image(r#"href="red.svg""#),
            image(r#"xlink:href="/dev/zero""#),
            image(r#"href="\\server\share\a.png""#),
            image(r#"href="https://example.org/a.png""#),
            linked(filter),
        ];
        let dir = folder(&[("red.svg", &svg("red"))], &[]);
        let path = dir.path().join("linked.svg");
        for text in refused {
            fs::write(&path, &text).expect("written");
            assert_eq!(read_image(&path), Err(ImageError::LinkedFile), "{text}");
        }
        import(&dir, "linked.svg").expect_err("refused");
        assert!(!dir.path().join("icons").exists());
        let embedded =
            "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 1 1'/%3E";
        fs::write(&path, image(&format!(r#"href="{embedded}""#))).expect("written");
        read_image(&path).expect("an embedded image");
    }

    /// Another content of another size, and a file removed, change the stamp.
    #[test]
    fn stamp_of_a_file() {
        let dir = folder(&[("a.svg", &svg("red"))], &[]);
        let path = dir.path().join("a.svg");
        let first = image_stamp(&path);
        assert!(first.is_some());
        assert_eq!(image_stamp(&path), first);
        fs::write(&path, svg("orange")).expect("written");
        assert_ne!(image_stamp(&path), first);
        fs::remove_file(&path).expect("removed");
        assert_eq!(image_stamp(&path), None);
    }

    /// Scenario « Autre fichier du dossier », and the extension in any case.
    #[test]
    fn images_of_a_folder() {
        let red = svg("red");
        let files = [
            ("a.svg", &red[..]),
            ("B.SVG", &red),
            ("faux.svg", "pas du svg"),
            ("notes.txt", "x"),
            ("svg", "x"),
        ];
        let dir = folder(&[], &files);
        let icons = dir.path().join("icons");
        fs::create_dir(icons.join("vieux.svg")).expect("a folder");
        fs::write(icons.join("vieux.svg/ancien.svg"), &red).expect("written");
        let mut found = list_images(&icons);
        found.sort();
        assert_eq!(found, ["B.SVG", "a.svg", "faux.svg"]);
        assert!(list_images(&dir.path().join("absent")).is_empty());
    }

    /// Scenarios « Image importée » and « Dossier créé ».
    #[test]
    fn file_copied_into_a_new_folder() {
        let red = svg("red");
        let dir = folder(&[("station.svg", &red)], &[]);
        assert_eq!(import(&dir, "station.svg").as_deref(), Ok("station.svg"));
        assert_eq!(names(&dir), ["station.svg"]);
        let copy = fs::read_to_string(dir.path().join("icons/station.svg"));
        assert_eq!(copy.expect("copied"), red);
    }

    /// Scenarios « Nom pris par une autre image » and « Image déjà là »: the first free name, or
    /// the file that already has the content.
    #[test]
    fn name_already_taken() {
        let (red, blue, green) = (svg("red"), svg("blue"), svg("green"));
        let dir = folder(&[("personne.svg", &blue)], &[("personne.svg", &red)]);
        let import = || import(&dir, "personne.svg");
        assert_eq!(import().as_deref(), Ok("personne-2.svg"));
        // The same file again: its copy is found under its second name.
        assert_eq!(import().as_deref(), Ok("personne-2.svg"));
        assert_eq!(names(&dir), ["personne-2.svg", "personne.svg"]);
        let original = fs::read_to_string(dir.path().join("icons/personne.svg"));
        assert_eq!(original.expect("read"), red);
        fs::write(dir.path().join("personne.svg"), &red).expect("written");
        assert_eq!(import().as_deref(), Ok("personne.svg"));
        fs::write(dir.path().join("personne.svg"), &green).expect("written");
        assert_eq!(import().as_deref(), Ok("personne-3.svg"));
    }

    /// An image that Ortelia built, by the rules of an import: a new file, the same one again,
    /// and a name taken by another content.
    #[test]
    fn image_added() {
        let (red, blue) = (svg("red"), svg("blue"));
        let dir = folder(&[], &[]);
        let add = |text: &str| add_image("usine.svg", text.as_bytes(), &dir.path().join("icons"));
        assert_eq!(add(&red).as_deref(), Ok("usine.svg"));
        assert_eq!(add(&blue).as_deref(), Ok("usine-2.svg"));
        assert_eq!(add(&red).as_deref(), Ok("usine.svg"));
        assert_eq!(names(&dir), ["usine-2.svg", "usine.svg"]);
    }

    /// A file already in the folder, by whatever path, and one whose extension hides that it is
    /// an SVG.
    #[test]
    fn file_already_in_the_folder() {
        let dir = folder(&[], &[("a.svg", &svg("red")), ("b.xml", &svg("blue"))]);
        assert_eq!(import(&dir, "icons/a.svg").as_deref(), Ok("a.svg"));
        assert_eq!(import(&dir, "icons/../icons/a.svg").as_deref(), Ok("a.svg"));
        assert_eq!(names(&dir), ["a.svg", "b.xml"]);
        assert_eq!(import(&dir, "icons/b.xml").as_deref(), Ok("b.xml.svg"));
    }

    /// The name of the existing file, not that of the file imported: they differ by the case on
    /// a system that ignores it.
    #[test]
    fn name_as_it_is_in_the_folder() {
        let red = svg("red");
        let dir = folder(&[("Personne.SVG", &red)], &[("personne.svg", &red)]);
        let name = import(&dir, "Personne.SVG").expect("imported");
        assert!(names(&dir).contains(&name), "{name}");
    }

    /// Scenario « Fichier qui n'est pas un SVG », a missing file, and a folder that cannot be
    /// created: nothing is left.
    #[test]
    fn import_refused() {
        let dir = folder(&[("photo.svg", "pas du svg"), ("a.svg", &svg("red"))], &[]);
        let error = import(&dir, "photo.svg").expect_err("not an SVG");
        assert!(matches!(error, ImageError::InvalidSvg { .. }), "{error:?}");
        import(&dir, "absent.svg").expect_err("no file");
        assert!(!dir.path().join("icons").exists());
        // A file where the folder should be.
        fs::write(dir.path().join("icons"), "x").expect("written");
        let error = import(&dir, "a.svg").expect_err("no folder");
        assert!(matches!(error, ImageError::Io { .. }), "{error:?}");
        assert_eq!(
            fs::read_to_string(dir.path().join("icons")).expect("x"),
            "x"
        );
    }
}
