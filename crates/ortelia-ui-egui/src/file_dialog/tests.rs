//! Tests of the module `file_dialog`.

use super::*;

/// A folder of several levels, written with `/` in a configuration, then one above.
#[test]
fn folder_of_the_dialog() {
    let here = std::env::current_dir().expect("a folder");
    let written = start_folder(&here.join("donnees/2026"));
    // Compared as texts: two paths are equal whatever their separators.
    let expected = here.join("donnees").join("2026");
    assert_eq!(written.as_os_str(), expected.as_os_str());
    #[cfg(windows)]
    assert_eq!(
        start_folder(&here.join("a/../b")).as_os_str(),
        here.join("b").as_os_str()
    );
}

#[test]
fn extension_in_every_case() {
    let expected: &[&str] = if cfg!(target_os = "linux") {
        &["pdf", "PDF"]
    } else {
        &["pdf"]
    };
    assert_eq!(spellings("pdf"), expected);
    assert_eq!(spellings("7"), ["7"]);
}
