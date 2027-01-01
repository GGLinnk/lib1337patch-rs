use std::io;

use super::input::read_patch_file;
use super::{CommandError, ExitStatus};
use crate::arguments::ShowArguments;
use crate::report;

pub(super) fn run(arguments: &ShowArguments) -> Result<ExitStatus, CommandError> {
    let file = read_patch_file(&arguments.patch_file)?;
    report::listing(&mut io::stdout().lock(), &file).map_err(CommandError::Output)?;
    Ok(ExitStatus::Done)
}
