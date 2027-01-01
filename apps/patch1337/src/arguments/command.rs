use clap::Subcommand;

use super::{CheckArguments, ShowArguments};

/// What the tool is asked to do.
#[derive(Debug, Subcommand)]
pub enum Command {
    /// List what a patch file changes, by module.
    Show(ShowArguments),
    /// Tell whether each patch applies to a binary, without writing.
    Check(CheckArguments),
}
