use std::io;
use std::path::PathBuf;

use lib1337patch::{CompareError, ImageError, ModuleNameError, ReadError, WriteError};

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
    #[error("cannot compare {} with {}", original.display(), modified.display())]
    Compare {
        original: PathBuf,
        modified: PathBuf,
        #[source]
        source: CompareError,
    },
    #[error("{} has no file name in UTF-8 to use as a module name; pass --module", path.display())]
    UnnamedModule { path: PathBuf },
    #[error("the file name of {} is not a module name; pass --module", path.display())]
    ModuleName {
        path: PathBuf,
        #[source]
        source: ModuleNameError,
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
    #[error("cannot write the patch file")]
    Write(#[source] WriteError),
    #[error(transparent)]
    Destination(#[from] DestinationError),
}
