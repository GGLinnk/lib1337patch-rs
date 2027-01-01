//! The command line and its environment variables, the only inputs of the tool.

mod address_width_choice;
mod check_arguments;
mod command;
mod command_line;
mod constants;
mod create_arguments;
mod format_arguments;
mod if_exists_argument;
mod invocation;
mod mismatch_choice;
mod module_argument;
mod patch_arguments;
mod show_arguments;
mod unmapped_choice;

pub use address_width_choice::AddressWidthChoice;
pub use check_arguments::CheckArguments;
pub use command::Command;
pub use create_arguments::CreateArguments;
pub use format_arguments::FormatArguments;
pub use if_exists_argument::IfExistsArgument;
pub use invocation::{Invocation, parse};
pub use mismatch_choice::MismatchChoice;
pub use module_argument::ModuleArgument;
pub use patch_arguments::PatchArguments;
pub use show_arguments::ShowArguments;
pub use unmapped_choice::UnmappedChoice;
