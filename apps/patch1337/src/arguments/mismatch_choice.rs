use clap::ValueEnum;
use lib1337patch::MismatchPolicy;

/// What to do with a byte that is neither the expected one nor already patched.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum MismatchChoice {
    /// Write nothing at all.
    Refuse,
    /// Leave this byte and write the others.
    Skip,
    /// Write over it: only a backup can give it back.
    Overwrite,
}

impl MismatchChoice {
    /// The policy of the library: it refuses a byte the tool may then skip.
    pub const fn policy(self) -> MismatchPolicy {
        match self {
            Self::Refuse | Self::Skip => MismatchPolicy::Refuse,
            Self::Overwrite => MismatchPolicy::Overwrite,
        }
    }
}
