use std::path::PathBuf;

use clap::Args;

use super::ModuleArgument;

#[derive(Debug, Args)]
pub struct CheckArguments {
    /// The .1337 file to check.
    #[arg(env = "PATCH1337_PATCH_FILE")]
    pub patch_file: PathBuf,
    /// The PE file the patches are meant for.
    #[arg(env = "PATCH1337_BINARY")]
    pub binary: PathBuf,
    #[command(flatten)]
    pub selection: ModuleArgument,
}
