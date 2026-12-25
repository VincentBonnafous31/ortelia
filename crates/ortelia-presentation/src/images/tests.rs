//! Tests of the files of images (specification `icons`, requirement « Images relues au retour
//! du focus »).

use std::fs;

use super::*;
use crate::test_support::svg;

/// A file is read once, whatever happens to it, until it is looked at again.
#[test]
fn file_read_once() {
    let dir = tempfile::tempdir().expect("a folder");
    let path = dir.path().join("a.svg");
    fs::write(&path, svg("red")).expect("written");
    let files = ImageFiles::default();
    let first = files.get(&path).expect("an image");
    assert_eq!(first.bytes[..], *svg("red").as_bytes());
    fs::write(&path, svg("orange")).expect("written");
    assert_eq!(files.get(&path).as_ref(), Ok(&first));

    // Another version of the same file.
    assert_eq!(files.changes(), 0);
    files.refresh();
    assert_eq!(files.changes(), 1);
    let second = files.get(&path).expect("an image");
    assert_eq!(second.number, first.number);
    assert_ne!(second.version, first.version);
    assert_eq!(second.bytes[..], *svg("orange").as_bytes());
    files.refresh();
    assert_eq!(files.changes(), 1, "nothing changed since");
}

/// Two files have two numbers, even in two applications.
#[test]
fn one_number_per_file() {
    let dir = tempfile::tempdir().expect("a folder");
    let paths = ["a.svg", "b.svg"].map(|name| dir.path().join(name));
    for path in &paths {
        fs::write(path, svg("red")).expect("written");
    }
    let (files, others) = (ImageFiles::default(), ImageFiles::default());
    let mut numbers = vec![
        files.get(&paths[0]).expect("an image").number,
        files.get(&paths[1]).expect("an image").number,
        others.get(&paths[0]).expect("an image").number,
    ];
    numbers.sort_unstable();
    numbers.dedup();
    assert_eq!(numbers.len(), 3);
}

/// Scenario « Image devenue illisible », then a file corrected, and one created.
#[test]
fn failures_kept_then_tried_again() {
    let dir = tempfile::tempdir().expect("a folder");
    let path = dir.path().join("a.svg");
    let files = ImageFiles::default();
    files.get(&path).expect_err("no file");
    fs::write(&path, svg("red")).expect("written");
    files.get(&path).expect_err("not looked for again");
    files.retry_failures();
    assert_eq!(files.changes(), 1);
    files.get(&path).expect("an image");

    fs::write(&path, "pas du svg").expect("written");
    // An image found is not looked at by the retry.
    files.retry_failures();
    files.get(&path).expect("an image");
    files.refresh();
    let error = files.get(&path).expect_err("not an SVG");
    assert!(matches!(error, ImageError::InvalidSvg { .. }), "{error:?}");
    assert!(files.exists(&path));
    fs::remove_file(&path).expect("removed");
    let changes = files.changes();
    files.refresh();
    assert_eq!(files.changes(), changes + 1, "another failure");
    assert!(!files.exists(&path));
    files.refresh();
    assert_eq!(files.changes(), changes + 1);
}

/// The same content under another date is not another image.
#[test]
fn same_content_written_again() {
    let dir = tempfile::tempdir().expect("a folder");
    let path = dir.path().join("a.svg");
    fs::write(&path, svg("red")).expect("written");
    let files = ImageFiles::default();
    let first = files.get(&path);
    fs::remove_file(&path).expect("removed");
    fs::write(&path, svg("red")).expect("written");
    files.refresh();
    files.read_all_again();
    assert_eq!(files.changes(), 0);
    assert_eq!(files.get(&path), first);
}
