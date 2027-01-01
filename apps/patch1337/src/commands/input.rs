//! Reading of the files a command is given.

use std::fs::{self, File, Metadata};
use std::path::Path;

use lib1337patch::PatchFile;

use super::CommandError;

pub(super) fn read_patch_file(path: &Path) -> Result<PatchFile, CommandError> {
    let file = File::open(path).map_err(|source| CommandError::OpenPatchFile {
        path: path.to_owned(),
        source,
    })?;
    // The user names the file, so no bound on its lines protects anything here.
    PatchFile::from_reader_with_line_limit(file, usize::MAX).map_err(|source| {
        CommandError::ReadPatchFile {
            path: path.to_owned(),
            source,
        }
    })
}

pub(super) fn read_binary(path: &Path) -> Result<Vec<u8>, CommandError> {
    fs::read(path).map_err(|source| CommandError::ReadBinary {
        path: path.to_owned(),
        source,
    })
}

/// What describes a file a new destination is made from, whose permissions it takes.
pub(super) fn read_metadata(path: &Path) -> Result<Metadata, CommandError> {
    fs::metadata(path).map_err(|source| CommandError::ReadPermissions {
        path: path.to_owned(),
        source,
    })
}
