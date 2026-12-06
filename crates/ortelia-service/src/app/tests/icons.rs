//! Tests of the reading of the icons when an application opens (specification `icons`,
//! requirement « Fichiers d'icônes lus à l'ouverture »), on copies of the directory.

use crate::icons::IconErrorKind;

use super::*;

/// Scenario "Icônes de l'annuaire lues": the bytes of each icon, in the order of `icons`.
#[test]
fn icons_of_the_directory_read() {
    let _lock = lock();
    let dir = directory_app(Some(&example("annuaire/personnes.json")));
    let context = open(&dir);
    let icons: Vec<(&str, &[u8])> = context
        .icons()
        .iter()
        .map(|icon| (icon.id.as_str(), &icon.bytes[..]))
        .collect();
    let annuaire = std::fs::read(dir.path().join("icons/annuaire.svg")).expect("annuaire");
    let personne = std::fs::read(dir.path().join("icons/personne.svg")).expect("personne");
    assert_eq!(
        icons,
        [("annuaire", &annuaire[..]), ("personne", &personne[..])]
    );
}

/// Scenario "Fichier absent".
#[test]
fn missing_file() {
    let _lock = lock();
    let dir = directory_app(Some(&example("annuaire/personnes.json")));
    std::fs::remove_file(dir.path().join("icons/personne.svg")).expect("remove");
    let OpenError::Icons(errors) = open_error(&dir) else {
        panic!("not an error of the icons")
    };
    let [error] = errors.as_slice() else {
        panic!("{errors:?}")
    };
    assert_eq!(error.id, "personne");
    assert!(matches!(
        error.kind,
        IconErrorKind::Io {
            kind: ErrorKind::NotFound,
            ..
        }
    ));
    let line = error.to_string();
    assert!(line.contains("`personne`"), "{line}");
    assert!(line.contains("icons/personne.svg"), "{line}");
}

/// Scenario "SVG illisible": the errors of both icons are gathered, in the order of `icons`.
#[test]
fn unreadable_svg() {
    let _lock = lock();
    let dir = directory_app(Some(&example("annuaire/personnes.json")));
    std::fs::write(dir.path().join("icons/personne.svg"), "pas du svg").expect("write");
    std::fs::remove_file(dir.path().join("icons/annuaire.svg")).expect("remove");
    let error = open_error(&dir);
    let OpenError::Icons(errors) = &error else {
        panic!("not an error of the icons")
    };
    let ids: Vec<&str> = errors.iter().map(|e| e.id.as_str()).collect();
    assert_eq!(ids, ["annuaire", "personne"]);
    assert!(matches!(errors[1].kind, IconErrorKind::InvalidSvg { .. }));
    // One line per icon, for the dialog and for the log.
    assert_eq!(error.user_messages().len(), 2);
    let lines = error.lines();
    assert_eq!(lines.len(), 2);
    assert!(lines[1].contains("not a valid SVG"), "{}", lines[1]);
}
