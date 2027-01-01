use std::io;
use std::path::PathBuf;

use lib1337patch::{ImageError, ReadError};

use super::SelectionError;
use crate::destination::DestinationError;

/// Why a command could not run to its end.
#[derive(Debug, thiserror::Error)]
pub enum CommandError {
    #[error("cannot open the patch file {}", path.display())]
    OpenPatchFile {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("cannot read the patch file {}", path.display())]
    ReadPatchFile {
        path: PathBuf,
        #[source]
        source: ReadError,
    },
    #[error("cannot read {}", path.display())]
    ReadBinary {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("cannot read the permissions of {}", path.display())]
    ReadPermissions {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("cannot map the addresses of {}", path.display())]
    Image {
        path: PathBuf,
        #[source]
        source: ImageError,
    },
    #[error(transparent)]
    Selection(#[from] SelectionError),
    #[error("cannot write to standard output")]
    Output(#[source] io::Error),
    #[error("{} is written, but the report of it cannot be", path.display())]
    ReportAfterWrite {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error(transparent)]
    Destination(#[from] DestinationError),
}
