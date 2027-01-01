use std::fs::Metadata;
use std::io;
use std::path::{Path, PathBuf};

use super::backup::back_up;
use super::created_file::CreatedFile;
use super::destination_kind::DestinationKind;
use super::held_file::HeldFile;
use super::{DestinationError, ExistingDestination, Written};

/// The destination of a run, opened before any source is read and held until it is written.
pub struct OpenedDestination {
    path: PathBuf,
    /// The file standing there; without one, the write creates it.
    held: Option<HeldFile>,
}

impl OpenedDestination {
    /// Opens the file at `path`, after refusing what is no file without opening it.
    pub fn open(path: &Path) -> Result<Self, DestinationError> {
        let held = match DestinationKind::of(path)? {
            DestinationKind::Absent => None,
            DestinationKind::Regular => Some(HeldFile::open(path)?),
            DestinationKind::Folder => {
                return Err(DestinationError::Folder {
                    path: path.to_owned(),
                });
            }
            DestinationKind::Special => {
                return Err(DestinationError::NotRegular {
                    path: path.to_owned(),
                });
            }
        };
        Ok(Self {
            path: path.to_owned(),
            held,
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Whether no file stands at the destination.
    pub fn creates(&self) -> bool {
        self.held.is_none()
    }

    /// Why the system refuses to lock the file, which the run then goes on without.
    pub fn unlocked(&self) -> Option<&io::Error> {
        self.held.as_ref().and_then(HeldFile::unlocked)
    }

    /// Writes `content` in the file standing there, or in a new one.
    ///
    /// A file that stands keeps what it is, and a new one takes its permissions from `sources`.
    pub fn write(
        self,
        content: &[u8],
        existing: ExistingDestination,
        sources: &[Metadata],
    ) -> Result<Written, DestinationError> {
        let path = self.path;
        let Some(mut held) = self.held else {
            let mut file =
                CreatedFile::at(&path, sources).map_err(|source| match source.kind() {
                    io::ErrorKind::WouldBlock => DestinationError::Busy { path: path.clone() },
                    _ => DestinationError::Create {
                        path: path.clone(),
                        source,
                    },
                })?;
            let unlocked = file.refused_lock();
            file.fill(content, |source| DestinationError::Write {
                path: path.clone(),
                source,
            })?;
            return Ok(Written::Created { unlocked });
        };
        if held.content() == content {
            return Ok(Written::Unchanged);
        }
        let backup = match existing {
            ExistingDestination::Refuse => return Err(DestinationError::Exists { path }),
            ExistingDestination::Backup => {
                held.writable(&path)?;
                Some(back_up(&path, held.content(), held.metadata())?)
            }
            ExistingDestination::Overwrite => {
                held.writable(&path)?;
                None
            }
        };
        // The copy stays held until the file it keeps the content of is written.
        let (backup, _held_copy) = backup.unzip();
        held.rewrite(&path, content, backup.as_deref())?;
        Ok(Written::Rewritten { backup })
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    #[test]
    fn never_writes_a_new_file_over_one_that_appeared_meanwhile() {
        let folder = tempfile::tempdir().expect("a folder");
        let path = folder.path().join("app.exe");

        let destination = OpenedDestination::open(&path).expect("nothing there");
        fs::write(&path, "written by another").expect("a file");
        let refused = destination.write(b"patched", ExistingDestination::Overwrite, &[]);

        assert!(matches!(refused, Err(DestinationError::Create { .. })));
        assert_eq!(fs::read(&path).expect("kept"), b"written by another");
    }
}
