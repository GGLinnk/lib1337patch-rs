use std::path::PathBuf;

use clap::Args;
use lib1337patch::ModuleName;

use super::{IfExistsArgument, UnmappedChoice};

#[derive(Debug, Args)]
pub struct CreateArguments {
    /// The PE file before modification.
    #[arg(env = "PATCH1337_ORIGINAL")]
    pub original: PathBuf,
    /// The same file, modified.
    #[arg(env = "PATCH1337_MODIFIED")]
    pub modified: PathBuf,
    /// Module name to write [default: the file name of the original].
    #[arg(long, env = "PATCH1337_MODULE")]
    pub module: Option<ModuleName>,
    /// File to write [default: standard output].
    #[arg(long, env = "PATCH1337_OUTPUT")]
    pub output: Option<PathBuf>,
    #[command(flatten)]
    pub existing: IfExistsArgument,
    /// What to do with a difference that has no address in the image.
    #[arg(
        long,
        env = "PATCH1337_ON_UNMAPPED",
        value_enum,
        default_value_t = UnmappedChoice::Refuse
    )]
    pub on_unmapped: UnmappedChoice,
}
