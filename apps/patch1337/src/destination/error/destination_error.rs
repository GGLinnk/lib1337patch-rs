use std::io;
use std::path::{Path, PathBuf};

/// Why a destination was not written.
#[derive(Debug, thiserror::Error)]
pub enum DestinationError {
    #[error("cannot inspect {}", path.display())]
    Inspect {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("{} exists and is left as it is", path.display())]
    Exists { path: PathBuf },
    #[error("{} is a folder", path.display())]
    Folder { path: PathBuf },
    #[error("{} is not a regular file", path.display())]
    NotRegular { path: PathBuf },
    #[error("{} is in use: another process holds a lock on it", path.display())]
    Busy { path: PathBuf },
    #[error("cannot read {} to write it", path.display())]
    ReadOriginal {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("cannot open {} for writing", path.display())]
    OpenForWriting {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("cannot write the backup {}", path.display())]
    WriteBackup {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("cannot create {}", path.display())]
    Create {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("cannot write {}", path.display())]
    Write {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error(
        "cannot write {}, its previous content is put back; {}",
        path.display(),
        kept_in(backup.as_deref())
    )]
    PutBack {
        path: PathBuf,
        backup: Option<PathBuf>,
        #[source]
        source: io::Error,
    },
    #[error(
        "{} is incomplete, as it can neither be written nor given its content back \
         ({put_back}); {}",
        path.display(),
        kept_in(backup.as_deref())
    )]
    Incomplete {
        path: PathBuf,
        backup: Option<PathBuf>,
        put_back: io::Error,
        #[source]
        source: io::Error,
    },
    #[error("the file {} is incomplete and could not be removed ({removal})", path.display())]
    Leftover {
        path: PathBuf,
        removal: io::Error,
        #[source]
        source: Box<DestinationError>,
    },
}

/// Says where the previous content of a file is.
fn kept_in(backup: Option<&Path>) -> String {
    backup.map_or_else(
        || "there is no backup of it".to_owned(),
        |backup| format!("its previous content is in {}", backup.display()),
    )
}
