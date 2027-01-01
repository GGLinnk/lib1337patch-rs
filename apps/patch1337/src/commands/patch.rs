//! `apply` and `revert`, which differ only by the direction of the patches.

use std::io;

use lib1337patch::{
    ImageLayout, PatchDirection, PatchEffect, PatchOutcome, PatchRefusal, patch_image,
};

use super::input::{read_binary, read_metadata, read_patch_file};
use super::module_selection::select;
use super::{CommandError, ExitStatus, output};
use crate::arguments::{MismatchChoice, PatchArguments, UnmappedChoice};
use crate::destination::Written;
use crate::report;

pub(super) fn run(
    arguments: &PatchArguments,
    direction: PatchDirection,
) -> Result<ExitStatus, CommandError> {
    let binary = &arguments.binary;
    let target = arguments.output.as_deref().unwrap_or(binary);
    // Opened before any source is read, so that no run writes it between the reading and the write.
    let destination = output::open(target)?;
    let file = read_patch_file(&arguments.patch_file)?;
    let original = read_binary(binary)?;
    let unmappable = |source| CommandError::Image {
        path: binary.clone(),
        source,
    };
    let layout = ImageLayout::parse(&original).map_err(unmappable)?;
    let selection = select(&file, arguments.selection.module.as_ref(), binary)?;
    report::selection_warnings(selection.fallback.as_ref(), binary);
    report::layout_warnings(&layout, binary);

    let mut patched = original.clone();
    let outcomes = patch_image(
        &mut patched,
        &selection.patches,
        direction,
        arguments.on_mismatch.policy(),
    )
    .map_err(unmappable)?;

    let skips = |refusal: &PatchRefusal| match refusal {
        PatchRefusal::ByteMismatch { .. } | PatchRefusal::RelocatedByteMismatch { .. } => {
            arguments.on_mismatch == MismatchChoice::Skip
        }
        PatchRefusal::Unmapped(_) => arguments.on_unmapped == UnmappedChoice::Skip,
        // A cause this tool does not know blocks the write.
        _ => false,
    };
    report::patching(&mut io::stdout().lock(), direction, &outcomes, skips)
        .map_err(CommandError::Output)?;

    let blocking = blocking(&outcomes, skips);
    if blocking > 0 {
        report::nothing_written(blocking, "patch refused", "patches refused");
        return Ok(ExitStatus::Refused);
    }

    // Only a new file takes the permissions of the binary.
    let described = destination
        .creates()
        .then(|| read_metadata(binary))
        .transpose()?;
    let written =
        destination.write(&patched, arguments.existing.if_exists, described.as_slice())?;
    let reported = output::report_write(target, &written);
    if layout.is_signed() && patched != original && !matches!(written, Written::Unchanged) {
        report::signature_warning(target, direction);
    }
    reported?;
    Ok(ExitStatus::Done)
}

/// Number of refusals that keep anything from being written.
fn blocking(outcomes: &[PatchOutcome], skips: impl Fn(&PatchRefusal) -> bool) -> usize {
    outcomes
        .iter()
        .filter(|outcome| match outcome.effect() {
            PatchEffect::Refused(refusal) => !skips(&refusal),
            _ => false,
        })
        .count()
}
