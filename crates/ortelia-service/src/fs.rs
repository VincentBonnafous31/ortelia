//! Writing a file without ever leaving it truncated: the data and session files.

use std::fs::{self, File};
use std::io::{self, BufWriter};
use std::path::{Path, PathBuf};

// The write buffer: the same size as the read buffer of the sources.
use crate::json::BUFFER_SIZE;

/// The file `path`, links resolved, so that two paths to a file are equal; as written if it does
/// not exist.
pub fn real_path(path: &Path) -> PathBuf {
    fs::canonicalize(path).unwrap_or_else(|_| path.to_owned())
}

/// `true` if two paths name the same file: as written, else once resolved. For a file that does
/// not exist yet, its folder is resolved.
pub fn same_file(a: &Path, b: &Path) -> bool {
    let resolved = |path: &Path| {
        // With its folder, for a name alone.
        let path = std::path::absolute(path)?;
        fs::canonicalize(&path).or_else(|error| match (path.parent(), path.file_name()) {
            (Some(folder), Some(name)) => Ok(fs::canonicalize(folder)?.join(name)),
            _ => Err(error),
        })
    };
    a == b || matches!((resolved(a), resolved(b)), (Ok(a), Ok(b)) if a == b)
}

/// Writes the file `path` by `write`, through a temporary file of the same folder renamed
/// afterwards: an existing file is replaced whole, or not at all. On failure, the temporary file
/// is removed and the error returned; `path` was never opened for writing.
///
/// `rename` replaces the target at once: `rename(2)` on Linux, `MoveFileExW` with
/// `MOVEFILE_REPLACE_EXISTING` on Windows. Within one folder it never crosses two disks. The
/// temporary file is named after the process: two instances writing together do not share it.
///
/// A symbolic link is followed: its target is replaced, and the link stays. The file replaced
/// keeps its permissions; a read-only file is refused ([`io::ErrorKind::PermissionDenied`]) on
/// every system, as Windows does, although `rename` would replace it under Linux.
pub fn write_atomically(
    path: &Path,
    write: impl FnOnce(&mut BufWriter<File>) -> io::Result<()>,
) -> io::Result<()> {
    // A file built into Ortelia (`ortelia:design/…`) is never written.
    if crate::builtin::is_builtin(path) {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "a file built into Ortelia is never written",
        ));
    }
    // The real file, links resolved; the path as given if it does not exist yet.
    let path = &real_path(path);
    let permissions = match fs::metadata(path) {
        Ok(metadata) if metadata.permissions().readonly() => {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "the file is read-only",
            ));
        }
        Ok(metadata) => Some(metadata.permissions()),
        Err(_) => None,
    };
    let temporary = temporary_path(path);
    // A closure called at once: `?` returns from it, not from the function, so that every
    // failure goes through the removal of the temporary file below (a `try` block in Java).
    let result = (|| {
        let mut writer = BufWriter::with_capacity(BUFFER_SIZE, File::create(&temporary)?);
        write(&mut writer)?;
        // The buffer emptied, then the content on the disk before the rename: after a power
        // cut, the previous file or the new one, never an empty one.
        let file = writer
            .into_inner()
            .map_err(io::IntoInnerError::into_error)?;
        file.sync_all()?;
        drop(file);
        if let Some(permissions) = permissions {
            fs::set_permissions(&temporary, permissions)?;
        }
        fs::rename(&temporary, path)?;
        sync_folder(path)
    })();
    if result.is_err() {
        // The temporary file may not exist: nothing to report then.
        let _ = fs::remove_file(&temporary);
    }
    result
}

/// Creates the file `path`, which must not exist, by `write`, which writes it whole (by
/// [`write_atomically`]): a file that exists is an error ([`io::ErrorKind::AlreadyExists`]) and
/// stays as it is. On failure, no file is left.
///
/// The name is taken first, by an empty file: `create_new` checks and creates at once (`O_EXCL`
/// in C), where a test of existence would leave time for another program.
pub fn create_with<T>(path: &Path, write: impl FnOnce() -> io::Result<T>) -> io::Result<T> {
    drop(File::create_new(path)?);
    let result = write();
    if result.is_err() {
        let _ = fs::remove_file(path);
    }
    result
}

/// Under Linux, the folder of `path` on the disk after the rename: otherwise a power cut may
/// bring the previous file back. Windows has no such call for a folder.
#[cfg(unix)]
fn sync_folder(path: &Path) -> io::Result<()> {
    match path.parent() {
        Some(folder) if !folder.as_os_str().is_empty() => File::open(folder)?.sync_all(),
        _ => Ok(()),
    }
}

#[cfg(not(unix))]
fn sync_folder(_path: &Path) -> io::Result<()> {
    Ok(())
}

/// The temporary file of `path`: `<path>.<process id>.tmp`.
fn temporary_path(path: &Path) -> PathBuf {
    with_suffix(path, &format!(".{}.tmp", std::process::id()))
}

/// `path` with `suffix` added to its file name: `data.json` and `.tmp` give `data.json.tmp`.
pub fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(suffix);
    PathBuf::from(name)
}

#[cfg(test)]
mod tests;
