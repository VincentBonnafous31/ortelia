//! Tests of the module `builtin`.

use super::*;

#[test]
fn design_files_found() {
    assert!(read(&design_app()).is_ok());
    let joined = Path::new("ortelia:design/app.json")
        .parent()
        .expect("folder")
        .join("icons/classe.svg");
    assert!(read(&joined).is_ok(), "{}", joined.display());
}

#[test]
fn unknown_built_in_file() {
    let error = read(Path::new("ortelia:design/inconnu.json")).expect_err("not found");
    assert_eq!(error.kind(), io::ErrorKind::NotFound);
    assert!(is_builtin(Path::new("ortelia:design/inconnu.json")));
    assert!(!is_builtin(Path::new("examples/annuaire/app.json")));
}

/// Every file of `builtin/design/` is in the table: a file added there is not forgotten. The units
/// come from the crate that reads them for the conversions.
#[test]
fn every_design_file_listed() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("builtin/design");
    let mut on_disk = Vec::new();
    for entry in std::fs::read_dir(&folder).expect("folder") {
        let path = entry.expect("entry").path();
        if path.is_dir() {
            for icon in std::fs::read_dir(&path).expect("icons") {
                let name = icon.expect("icon").file_name();
                on_disk.push(format!("icons/{}", name.to_string_lossy()));
            }
        } else {
            on_disk.push(
                path.file_name()
                    .expect("name")
                    .to_string_lossy()
                    .into_owned(),
            );
        }
    }
    on_disk.push("units.json".to_owned());
    on_disk.sort();
    let mut listed: Vec<String> = DESIGN_FILES.iter().map(|(n, _)| (*n).to_owned()).collect();
    listed.sort();
    assert_eq!(listed, on_disk);
}
