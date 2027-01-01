//! The commands of the tool.

mod check;
mod constants;
mod error;
mod exit_status;
mod input;
mod module_selection;
mod show;

pub use error::{CommandError, SelectionError};
pub use exit_status::ExitStatus;

use crate::arguments::Command;

/// Runs one command.
pub fn run(command: Command) -> Result<ExitStatus, CommandError> {
    match command {
        Command::Show(arguments) => show::run(&arguments),
        Command::Check(arguments) => check::run(&arguments),
    }
}
