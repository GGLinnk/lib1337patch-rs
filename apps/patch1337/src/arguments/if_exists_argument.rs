use clap::Args;

use crate::destination::ExistingDestination;

/// What happens to a destination that already exists.
#[derive(Debug, Args)]
pub struct IfExistsArgument {
    /// What to do with a destination that exists with another content.
    #[arg(
        long,
        env = "PATCH1337_IF_EXISTS",
        value_enum,
        default_value_t = ExistingDestination::Backup
    )]
    pub if_exists: ExistingDestination,
}
