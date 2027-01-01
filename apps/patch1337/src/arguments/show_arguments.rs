use std::path::PathBuf;

use clap::Args;

#[derive(Debug, Args)]
pub struct ShowArguments {
    /// The .1337 file to list.
    #[arg(env = "PATCH1337_PATCH_FILE")]
    pub patch_file: PathBuf,
}
