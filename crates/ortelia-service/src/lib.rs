//! Layer 2: data sources (JSON files...), background tasks, validation and the plugin host.
//!
//! Depends on the model, configuration and expression layers.

pub mod app;
pub mod fs;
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
