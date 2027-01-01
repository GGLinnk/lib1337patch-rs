use std::ffi::OsString;
use std::fs::{File, Metadata};
use std::io;
use std::path::{Path, PathBuf};

use super::DestinationError;
use super::constants::BACKUP_SUFFIX;
use super::created_file::CreatedFile;

/// Copies `content` under the first free backup name of `original`.
///
/// Returns that name and the copy, which stays held until it is dropped.
/// An incomplete copy is removed, and a whole one is never removed.
pub(super) fn back_up(
    original: &Path,
    content: &[u8],
    described: &Metadata,
) -> Result<(PathBuf, File), DestinationError> {
    let mut attempt = 0;
    loop {
        let path = backup_path(original, attempt);
        let unwritten = |source| DestinationError::WriteBackup {
            path: path.clone(),
            source,
        };
        match CreatedFile::at(&path, std::slice::from_ref(described)) {
            // A refused lock is already said of the destination, which stands in the same folder.
            Ok(backup) => {
                let copy = backup.fill(content, unwritten)?;
                return Ok((path, copy));
            }
            Err(source) if source.kind() != io::ErrorKind::AlreadyExists => {
                return Err(unwritten(source));
            }
            Err(taken) => attempt = attempt.checked_add(1).ok_or_else(|| unwritten(taken))?,
        }
    }
}

/// The name of the backup of `original` at the given attempt: `.bak`, then `.bak.1` and onward.
fn backup_path(original: &Path, attempt: u32) -> PathBuf {
    let mut name = original.file_name().map_or_default(OsString::from);
    name.push(BACKUP_SUFFIX);
    if attempt > 0 {
        name.push(format!(".{attempt}"));
    }
    original.with_file_name(name)
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    #[test]
    fn appends_to_the_full_file_name_and_numbers_the_next_ones() {
        let original = Path::new("folder/app.exe");

        assert_eq!(backup_path(original, 0), Path::new("folder/app.exe.bak"));
        assert_eq!(backup_path(original, 2), Path::new("folder/app.exe.bak.2"));
    }

    #[test]
    fn passes_over_a_name_taken_by_a_folder() {
        let folder = tempfile::tempdir().expect("a folder");
        let original = folder.path().join("app.exe");
        fs::create_dir(folder.path().join("app.exe.bak")).expect("a folder");
        let described = fs::metadata(folder.path()).expect("metadata");

        let (copy, _held) = back_up(&original, b"content", &described).expect("a copy");

        assert_eq!(copy, folder.path().join("app.exe.bak.1"));
    }

    #[test]
    fn takes_the_first_free_name() {
        let folder = tempfile::tempdir().expect("a folder");
        let original = folder.path().join("app.exe");
        fs::write(folder.path().join("app.exe.bak"), "kept").expect("a file");
        fs::write(&original, "original").expect("a file");
        let described = fs::metadata(&original).expect("metadata");

        let (copy, held) = back_up(&original, b"content", &described).expect("a copy");

        assert_eq!(copy, folder.path().join("app.exe.bak.1"));
        assert_eq!(fs::read(&copy).expect("the copy"), b"content");
        // On Windows no other program deletes the copy while the run still holds it.
        assert_eq!(fs::remove_file(&copy).is_err(), cfg!(windows));
        drop(held);
    }
}
