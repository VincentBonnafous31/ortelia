//! Layer 2: data sources (JSON files...), background tasks, validation and the plugin host.
//!
//! Depends on the model, configuration and expression layers.

pub mod app;
pub mod fs;
pub mod icons;
pub mod json;

/// One example of each error, warning and diagnostic of this crate that can be shown, for the
/// tests of the catalogs in ortelia-presentation (feature `test-support`).
#[cfg(feature = "test-support")]
pub fn message_samples() -> Vec<ortelia_model::message::UserMessage> {
    use std::io::ErrorKind;
    use std::path::PathBuf;

    use app::{OpenError, SaveError, SourceError};
    use ortelia_model::message::ToUserMessage;

    let file = PathBuf::from("annuaire/personnes.json");
    let source_file = file.clone();
    let message = "os error".to_owned();
    let mut samples = OpenError::Io {
        file: file.clone(),
        kind: ErrorKind::NotFound,
        message: message.clone(),
    }
    .user_messages();
    samples.extend(
        SourceError::Io {
            file,
            kind: ErrorKind::PermissionDenied,
            message,
        }
        .user_messages(&source_file),
    );
    for kind in [
        icons::IconErrorKind::Io {
            kind: ErrorKind::NotFound,
            message: "os error".to_owned(),
        },
        icons::IconErrorKind::InvalidSvg {
            detail: "unknown token at 1:1".to_owned(),
        },
    ] {
        samples.push(
            icons::IconError {
                id: "personne".to_owned(),
                file: PathBuf::from("annuaire/icons/personne.svg"),
                kind,
            }
            .user_message(),
        );
    }
    samples.push(
        SaveError {
            file: source_file.clone(),
            kind: ErrorKind::ReadOnlyFilesystem,
            message: "os error".to_owned(),
        }
        .user_message(),
    );
    samples
}

/// Copies the files of the folder `source` into the folder `target`, created if needed: for the
/// tests that open a copy of an example, whose `app.json` cites the files of its `icons/`
/// folder. Not recursive. Panics on an error, as a test does.
#[cfg(any(test, feature = "test-support"))]
pub fn copy_files(source: &std::path::Path, target: &std::path::Path) {
    std::fs::create_dir_all(target).expect("create the folder");
    let entries = std::fs::read_dir(source).unwrap_or_else(|e| panic!("{}: {e}", source.display()));
    for entry in entries {
        let path = entry.expect("entry").path();
        let name = path.file_name().expect("file name");
        std::fs::copy(&path, target.join(name)).expect("copy");
    }
}

/// Copies the model editor of `examples` (the folder `examples/` of the repository) into
/// `target`, keeping the places of `model-editor/` and of `annuaire/annuaire.model.json`, the
/// model it edits, for the tests that open or save a copy of the editor.
#[cfg(any(test, feature = "test-support"))]
pub fn copy_model_editor(examples: &std::path::Path, target: &std::path::Path) {
    for (folder, file) in [
        ("model-editor", "app.json"),
        ("model-editor", "metamodel.model.json"),
        ("model-editor", "editor.model.json"),
        ("model-editor", "base-types.json"),
        ("annuaire", "annuaire.model.json"),
    ] {
        std::fs::create_dir_all(target.join(folder)).expect("create the folder");
        std::fs::copy(
            examples.join(folder).join(file),
            target.join(folder).join(file),
        )
        .expect("copy");
    }
    // The icons of the editor, which its `app.json` cites.
    copy_files(
        &examples.join("model-editor/icons"),
        &target.join("model-editor/icons"),
    );
}
