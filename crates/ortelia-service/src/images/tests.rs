//! Tests of the module `images`.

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
