use clap::ValueEnum;

/// What to do with a destination that exists with another content.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum ExistingDestination {
    /// Copy its content under a new name, then write over it.
    Backup,
    /// Write over it, keeping no copy.
    Overwrite,
    /// Leave it, and fail.
    Refuse,
}
