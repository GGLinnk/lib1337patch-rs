use std::path::PathBuf;

use clap::Args;

use super::{AddressWidthChoice, IfExistsArgument};

#[derive(Debug, Args)]
pub struct FormatArguments {
    /// The .1337 file to rewrite.
    #[arg(env = "PATCH1337_PATCH_FILE")]
    pub patch_file: PathBuf,
    /// Bits of an address, for the x64dbg that will import the file.
    #[arg(
        long,
        env = "PATCH1337_ADDRESS_WIDTH",
        value_enum,
        default_value_t = AddressWidthChoice::Bits64
    )]
    pub address_width: AddressWidthChoice,
    /// File to write [default: standard output].
    #[arg(long, env = "PATCH1337_OUTPUT")]
    pub output: Option<PathBuf>,
    #[command(flatten)]
    pub existing: IfExistsArgument,
}
