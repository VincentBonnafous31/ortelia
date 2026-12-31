//! Layer 2: data sources (JSON files...), background tasks, validation and the plugin host.
//!
//! Depends on the model and configuration layers.

pub mod app;
pub mod builtin;
pub mod export;
pub mod fs;
pub mod icons;
pub mod images;
pub mod json;
pub mod library;
pub mod model_import;
#[cfg(any(test, feature = "test-support"))]
pub mod test_apps;

/// One example of each error, warning and diagnostic of this crate that can be shown, for the
/// tests of the catalogs in ortelia-presentation (feature `test-support`).
#[cfg(feature = "test-support")]
pub fn message_samples() -> Vec<ortelia_model::message::UserMessage> {
    use std::io::ErrorKind;
    use std::path::PathBuf;

    use app::{OpenError, SaveCause, SaveError, SourceError};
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
        images::ImageError::Io {
            kind: ErrorKind::NotFound,
            message: "os error".to_owned(),
        },
        images::ImageError::InvalidSvg {
            detail: "unknown token at 1:1".to_owned(),
        },
        images::ImageError::LinkedFile,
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
    for cause in [
        SaveCause::System {
            kind: ErrorKind::ReadOnlyFilesystem,
            message: "os error".to_owned(),
        },
        SaveCause::OwnFile,
    ] {
        let file = source_file.clone();
        samples.push(SaveError { file, cause }.user_message());
    }
    for error in [
        model_import::ImportError::NoObject(model_import::FileKind::Data),
        model_import::ImportError::NoObject(model_import::FileKind::Schema),
        model_import::ImportError::TooManyKeys(model_import::FileKind::Data),
        model_import::ImportError::TooManyKeys(model_import::FileKind::Schema),
    ] {
        samples.extend(error.user_messages(&source_file));
    }
    samples
}

/// Copies the files of the folder `source` into the folder `target`, created if needed: for the
/// tests that open a copy of an application of `test-data`, whose `app.json` cites the files of its `icons/`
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
