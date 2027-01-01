//! The commands of the tool.

mod check;
mod constants;
mod create;
mod error;
mod exit_status;
mod format;
mod input;
mod module_selection;
mod output;
mod patch;
mod show;

pub use error::{CommandError, SelectionError};
pub use exit_status::ExitStatus;

use lib1337patch::PatchDirection;

use crate::arguments::Command;

/// Runs one command.
pub fn run(command: Command) -> Result<ExitStatus, CommandError> {
    match command {
        Command::Show(arguments) => show::run(&arguments),
        Command::Check(arguments) => check::run(&arguments),
        Command::Apply(arguments) => patch::run(&arguments, PatchDirection::Apply),
        Command::Revert(arguments) => patch::run(&arguments, PatchDirection::Revert),
        Command::Create(arguments) => create::run(&arguments),
        Command::Format(arguments) => format::run(&arguments),
    }
}
