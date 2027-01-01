use clap::Args;
use lib1337patch::ModuleName;

/// Choice of the sections of a patch file that concern a binary.
#[derive(Debug, Args)]
pub struct ModuleArgument {
    /// Module of the patch file to use [default: the one named after the binary].
    #[arg(long, env = "PATCH1337_MODULE")]
    pub module: Option<ModuleName>,
}
