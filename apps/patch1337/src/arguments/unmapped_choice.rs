use clap::ValueEnum;

/// What to do with a change that has no byte in the file, or no address in the image.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum UnmappedChoice {
    /// Write nothing at all.
    Refuse,
    /// Leave it out and write the others.
    Skip,
}
