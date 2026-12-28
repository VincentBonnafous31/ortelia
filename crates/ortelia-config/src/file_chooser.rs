//! The file choosers of `app.json`: the button of the field asks the system for a file, and the
//! field gets its path. The file is neither read nor copied.

use crate::app::FileChooserDef;
use crate::error::ConfigError;
use crate::location::Errors;

/// A file chooser: an index in
/// [`CheckedApp::file_choosers`](crate::CheckedApp::file_choosers), wrapped like a
/// [`SetId`](crate::SetId).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FileChooserId(pub(crate) usize);

impl FileChooserId {
    pub fn index(self) -> usize {
        self.0
    }
}

/// A file chooser, checked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckedFileChooser {
    pub id: String,
    /// The extension of the files shown, without the dot; `None` for all the files.
    pub extension: Option<String>,
}

/// Checks the chooser `def`: `None` after an error, reported.
pub(crate) fn check_file_chooser(
    def: &FileChooserDef,
    errors: &mut Errors<'_>,
) -> Option<CheckedFileChooser> {
    if let Some(extension) = &def.extension
        && !is_extension(extension)
    {
        errors.push(
            "extension",
            ConfigError::FileExtension {
                chooser: def.id.clone(),
                extension: extension.to_owned(),
            },
        );
        return None;
    }
    Some(CheckedFileChooser {
        id: def.id.clone(),
        extension: def.extension.clone(),
    })
}

/// `true` for letters and digits: neither the dot nor the `*` that the filters of the systems
/// add themselves.
fn is_extension(extension: &str) -> bool {
    !extension.is_empty() && extension.chars().all(char::is_alphanumeric)
}
