use super::input::{read_metadata, read_patch_file};
use super::{CommandError, ExitStatus, output};
use crate::arguments::FormatArguments;

pub(super) fn run(arguments: &FormatArguments) -> Result<ExitStatus, CommandError> {
    // Opened before any source is read, so that no run writes it between the reading and the write.
    let destination = arguments.output.as_deref().map(output::open).transpose()?;
    let path = &arguments.patch_file;
    let file = read_patch_file(path)?;
    let mut content = Vec::new();
    file.write_to(&mut content, arguments.address_width.into())
        .map_err(CommandError::Write)?;
    // Only a new file takes the permissions of the patch file.
    let described = destination
        .as_ref()
        .filter(|destination| destination.creates())
        .map(|_| read_metadata(path))
        .transpose()?;
    output::deliver(
        &content,
        destination,
        arguments.existing.if_exists,
        described.as_slice(),
    )?;
    Ok(ExitStatus::Done)
}
