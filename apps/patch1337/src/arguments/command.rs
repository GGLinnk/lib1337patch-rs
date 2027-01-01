use clap::Subcommand;

use super::{CheckArguments, CreateArguments, FormatArguments, PatchArguments, ShowArguments};

/// What the tool is asked to do.
#[derive(Debug, Subcommand)]
pub enum Command {
    /// List what a patch file changes, by module.
    Show(ShowArguments),
    /// Tell whether each patch applies to a binary, without writing.
    Check(CheckArguments),
    /// Patch a binary.
    Apply(PatchArguments),
    /// Restore the original bytes of a patched binary.
    Revert(PatchArguments),
    /// Make a patch file from an original and a modified binary.
    Create(CreateArguments),
    /// Rewrite a patch file in the form x64dbg exports, in either width.
    Format(FormatArguments),
}
