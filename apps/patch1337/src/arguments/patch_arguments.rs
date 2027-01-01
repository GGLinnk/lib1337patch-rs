use std::path::PathBuf;

use clap::Args;

use super::{IfExistsArgument, MismatchChoice, ModuleArgument, UnmappedChoice};

#[derive(Debug, Args)]
pub struct PatchArguments {
    /// The .1337 file that states the patches.
    #[arg(env = "PATCH1337_PATCH_FILE")]
    pub patch_file: PathBuf,
    /// The PE file to patch.
    #[arg(env = "PATCH1337_BINARY")]
    pub binary: PathBuf,
    #[command(flatten)]
    pub selection: ModuleArgument,
    /// File to write [default: the binary itself].
    #[arg(long, env = "PATCH1337_OUTPUT")]
    pub output: Option<PathBuf>,
    #[command(flatten)]
    pub existing: IfExistsArgument,
    /// What to do with a byte that is not the one expected.
    #[arg(
        long,
        env = "PATCH1337_ON_MISMATCH",
        value_enum,
        default_value_t = MismatchChoice::Refuse
    )]
    pub on_mismatch: MismatchChoice,
    /// What to do with an address that has no byte in the file.
    #[arg(
        long,
        env = "PATCH1337_ON_UNMAPPED",
        value_enum,
        default_value_t = UnmappedChoice::Refuse
    )]
    pub on_unmapped: UnmappedChoice,
}
