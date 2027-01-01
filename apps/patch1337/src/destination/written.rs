use std::io;
use std::path::PathBuf;

/// What writing a destination did.
#[derive(Debug)]
pub enum Written {
    /// The destination already held the content.
    Unchanged,
    /// A new file, with why the system refused to lock it, when it did.
    Created { unlocked: Option<io::Error> },
    /// Another content in the same file, the previous one saved in the backup when there is one.
    Rewritten { backup: Option<PathBuf> },
}
