use std::fs::{self, File, Metadata};
use std::io::{self, Write};
use std::path::Path;

use super::DestinationError;
use super::lock::lock;

/// A file made where none stood, held while it is filled, which stays only if it is whole.
pub(super) struct CreatedFile<'path> {
    path: &'path Path,
    file: File,
    /// Why the system refuses to lock the file.
    unlocked: Option<io::Error>,
}

impl<'path> CreatedFile<'path> {
    /// Creates the file, only where the name is free, and keeps the other runs off it.
    ///
    /// On Unix no user may read it who could not read every one of its `sources`.
    /// Fails with `WouldBlock` when another process holds the file before this one,
    /// and with `AlreadyExists` when another wrote it before this one could hold it.
    pub(super) fn at(path: &'path Path, sources: &[Metadata]) -> io::Result<Self> {
        let mut options = File::options();
        options.write(true).create_new(true);
        // No other program may write, rename or delete the file while it is open so.
        #[cfg(windows)]
        std::os::windows::fs::OpenOptionsExt::share_mode(
            &mut options,
            super::constants::SHARE_READING,
        );
        #[cfg(unix)]
        {
            use std::os::unix::fs::{MetadataExt, OpenOptionsExt};

            if let Some(mode) = super::grant::granted_mode(sources.iter().map(MetadataExt::mode)) {
                options.mode(mode);
            }
        }
        #[cfg(not(unix))]
        let _ = sources;
        let file = options.open(path).map_err(|refused| {
            // A folder, or anything else at the name, takes it as a file does.
            if fs::symlink_metadata(path).is_ok() {
                io::ErrorKind::AlreadyExists.into()
            } else {
                refused
            }
        })?;
        let unlocked = claim(&file)?;
        Ok(Self {
            path,
            file,
            unlocked,
        })
    }

    pub(super) fn refused_lock(&mut self) -> Option<io::Error> {
        self.unlocked.take()
    }

    /// Writes `content` and synchronizes it, or removes the file.
    ///
    /// Returns the file, still held, and `unwritten` says what could not be written.
    pub(super) fn fill(
        mut self,
        content: &[u8],
        unwritten: impl FnOnce(io::Error) -> DestinationError,
    ) -> Result<File, DestinationError> {
        let filled = self
            .file
            .write_all(content)
            .and_then(|()| self.file.sync_all());
        let Err(source) = filled else {
            return Ok(self.file);
        };
        // On Unix the name goes while the lock still holds; Windows removes no file open so.
        #[cfg(windows)]
        drop(self.file);
        let removed = fs::remove_file(self.path);
        let error = unwritten(source);
        Err(match removed {
            Ok(()) => error,
            Err(removal) => DestinationError::Leftover {
                path: self.path.to_owned(),
                removal,
                source: Box::new(error),
            },
        })
    }
}

/// Locks a file just created, and returns why the system refuses the lock, when it does.
///
/// A file that holds anything by then is left to the run that wrote it.
fn claim(file: &File) -> io::Result<Option<io::Error>> {
    let unlocked = lock(file)?;
    if file.metadata()?.len() == 0 {
        Ok(unlocked)
    } else {
        Err(io::ErrorKind::AlreadyExists.into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::destination::{ExistingDestination, OpenedDestination};

    #[test]
    fn a_new_file_another_run_wrote_before_its_lock_is_left_to_that_run() {
        let folder = tempfile::tempdir().expect("a folder");
        let path = folder.path().join("app.exe");
        let created = File::options()
            .write(true)
            .create_new(true)
            .open(&path)
            .expect("a new file");
        // Between the creation and the lock, another run ran to its end.
        fs::write(&path, "theirs").expect("their content");

        let refused = claim(&created);

        assert!(
            refused.is_err_and(|error| error.kind() == io::ErrorKind::AlreadyExists),
            "the file was taken over"
        );
        assert_eq!(fs::read(&path).expect("kept"), b"theirs");
    }

    #[test]
    fn no_other_run_writes_a_new_file_before_it_is_filled() {
        let folder = tempfile::tempdir().expect("a folder");
        let path = folder.path().join("app.exe");

        let filling = CreatedFile::at(&path, &[]).expect("a new file");
        let overlapping = OpenedDestination::open(&path)
            .and_then(|other| other.write(b"theirs", ExistingDestination::Overwrite, &[]));

        assert!(overlapping.is_err(), "{overlapping:?}");
        // On Windows the file is kept from every other program, not from the other runs alone.
        assert_eq!(fs::remove_file(&path).is_err(), cfg!(windows));
        drop(filling);
    }
}
