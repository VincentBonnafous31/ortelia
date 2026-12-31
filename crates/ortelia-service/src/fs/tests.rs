//! Tests of the module `fs`.

use std::io::Write;

use super::*;

fn file_names(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .expect("the folder")
        .map(|entry| {
            entry
                .expect("an entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    names.sort();
    names
}

#[test]
fn file_created_once() {
    let dir = tempfile::tempdir().expect("a folder");
    let path = dir.path().join("data.json");
    let write =
        |text: &'static [u8]| create_with(&path, || write_atomically(&path, |w| w.write_all(text)));
    write(b"first").expect("created");
    let error = write(b"second").expect_err("it exists");
    assert_eq!(error.kind(), io::ErrorKind::AlreadyExists);
    assert_eq!(fs::read_to_string(&path).expect("read"), "first");

    let other = dir.path().join("other.json");
    create_with(&other, || Err::<(), _>(io::Error::other("full"))).expect_err("failed");
    assert_eq!(file_names(dir.path()), ["data.json"]);
}

#[test]
fn file_written_then_replaced() {
    let dir = tempfile::tempdir().expect("a folder");
    let path = dir.path().join("data.json");
    write_atomically(&path, |w| w.write_all(b"first")).expect("written");
    write_atomically(&path, |w| w.write_all(b"second")).expect("replaced");
    assert_eq!(fs::read_to_string(&path).expect("read"), "second");
    assert_eq!(file_names(dir.path()), ["data.json"]);
}

/// A failure while writing leaves the previous file as it was, and no temporary file.
#[test]
fn failure_leaves_the_file() {
    let dir = tempfile::tempdir().expect("a folder");
    let path = dir.path().join("data.json");
    fs::write(&path, "previous").expect("written");
    let result = write_atomically(&path, |w| {
        w.write_all(b"partial")?;
        Err(io::Error::other("refused"))
    });
    assert!(result.is_err());
    assert_eq!(fs::read_to_string(&path).expect("read"), "previous");
    assert_eq!(file_names(dir.path()), ["data.json"]);
}

/// A folder that does not exist: the error of the system, nothing created.
/// Two paths to a file, written or not yet.
#[test]
fn same_file_by_two_paths() {
    let dir = tempfile::tempdir().expect("temp dir");
    fs::create_dir(dir.path().join("sub")).expect("a folder");
    let direct = dir.path().join("a.json");
    let around = dir.path().join("sub").join("..").join("a.json");
    assert!(same_file(&direct, &around));
    assert!(!same_file(&direct, &around.with_file_name("b.json")));
    fs::write(&direct, "").expect("written");
    assert!(same_file(&direct, &around));
}

#[test]
fn folder_missing() {
    let dir = tempfile::tempdir().expect("a folder");
    let path = dir.path().join("missing").join("data.json");
    let error = write_atomically(&path, |w| w.write_all(b"x")).expect_err("refused");
    assert_eq!(error.kind(), io::ErrorKind::NotFound);
    assert!(file_names(dir.path()).is_empty());
}

/// A read-only file is refused, on every system, and stays as it was.
#[test]
fn read_only_file_refused() {
    let dir = tempfile::tempdir().expect("a folder");
    let path = dir.path().join("data.json");
    fs::write(&path, "previous").expect("written");
    let mut permissions = fs::metadata(&path).expect("metadata").permissions();
    permissions.set_readonly(true);
    fs::set_permissions(&path, permissions.clone()).expect("read only");
    let error = write_atomically(&path, |w| w.write_all(b"new")).expect_err("refused");
    assert_eq!(error.kind(), io::ErrorKind::PermissionDenied);
    assert_eq!(fs::read_to_string(&path).expect("read"), "previous");
    assert_eq!(file_names(dir.path()), ["data.json"]);
    // Writable again, so that the folder can be removed under Windows.
    #[allow(clippy::permissions_set_readonly_false)]
    permissions.set_readonly(false);
    fs::set_permissions(&path, permissions).expect("writable");
}

/// Under Linux, a symbolic link stays a link, its target is written, and the permissions of
/// the target are kept.
#[cfg(unix)]
#[test]
fn link_followed_and_permissions_kept() {
    use std::os::unix::fs::PermissionsExt;

    let dir = tempfile::tempdir().expect("a folder");
    let target = dir.path().join("target.json");
    let link = dir.path().join("link.json");
    fs::write(&target, "previous").expect("written");
    fs::set_permissions(&target, fs::Permissions::from_mode(0o600)).expect("mode");
    std::os::unix::fs::symlink(&target, &link).expect("link");
    write_atomically(&link, |w| w.write_all(b"new")).expect("written");
    assert!(fs::symlink_metadata(&link).expect("link").is_symlink());
    assert_eq!(fs::read_to_string(&target).expect("read"), "new");
    let mode = fs::metadata(&target).expect("target").permissions().mode();
    assert_eq!(mode & 0o777, 0o600);
    assert_eq!(file_names(dir.path()), ["link.json", "target.json"]);
}
