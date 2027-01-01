use std::path::Path;

use lib1337patch::{ImageLayout, ModuleName, ModulePatches, PatchFile, compare_images};

use super::input::{read_binary, read_metadata};
use super::{CommandError, ExitStatus, output};
use crate::arguments::{CreateArguments, UnmappedChoice};
use crate::destination::OpenedDestination;
use crate::report;

pub(super) fn run(arguments: &CreateArguments) -> Result<ExitStatus, CommandError> {
    // Opened before any source is read, so that no run writes it between the reading and the write.
    let destination = arguments.output.as_deref().map(output::open).transpose()?;
    let original_path = &arguments.original;
    let original = read_binary(original_path)?;
    let modified = read_binary(&arguments.modified)?;
    let comparison =
        compare_images(&original, &modified).map_err(|source| CommandError::Compare {
            original: original_path.clone(),
            modified: arguments.modified.clone(),
            source,
        })?;
    let width = ImageLayout::parse(&original)
        .map_err(|source| CommandError::Image {
            path: original_path.clone(),
            source,
        })?
        .address_width();
    let name = match &arguments.module {
        Some(name) => name.clone(),
        None => module_of(original_path)?,
    };

    let unaddressed = comparison.unaddressed();
    report::unaddressed(unaddressed);
    if !unaddressed.is_empty() && arguments.on_unmapped == UnmappedChoice::Refuse {
        report::nothing_written(
            unaddressed.len(),
            "difference has no address",
            "differences have no address",
        );
        return Ok(ExitStatus::Refused);
    }
    if comparison.patches().is_empty() {
        report::no_patch(original_path, &arguments.modified);
    }

    let mut module = ModulePatches::new(name);
    module.extend(comparison.patches().iter().copied());
    let mut content = Vec::new();
    PatchFile::new(module)
        .write_to(&mut content, width)
        .map_err(CommandError::Write)?;
    // The patch file holds bytes of both binaries, so it takes what both of them grant.
    let described = if destination.as_ref().is_some_and(OpenedDestination::creates) {
        vec![
            read_metadata(original_path)?,
            read_metadata(&arguments.modified)?,
        ]
    } else {
        Vec::new()
    };
    output::deliver(
        &content,
        destination,
        arguments.existing.if_exists,
        &described,
    )?;
    Ok(ExitStatus::Done)
}

/// The module name x64dbg gives the file at `path`.
fn module_of(path: &Path) -> Result<ModuleName, CommandError> {
    let file_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| CommandError::UnnamedModule {
            path: path.to_owned(),
        })?;
    ModuleName::new(file_name).map_err(|source| CommandError::ModuleName {
        path: path.to_owned(),
        source,
    })
}
