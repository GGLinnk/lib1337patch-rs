use std::io;

use lib1337patch::{ImageLayout, MismatchPolicy, PatchDirection, PatchEffect, patch_image};

use super::input::{read_binary, read_patch_file};
use super::module_selection::select;
use super::{CommandError, ExitStatus};
use crate::arguments::CheckArguments;
use crate::report;

pub(super) fn run(arguments: &CheckArguments) -> Result<ExitStatus, CommandError> {
    let file = read_patch_file(&arguments.patch_file)?;
    let binary = &arguments.binary;
    let mut image = read_binary(binary)?;
    let unmappable = |source| CommandError::Image {
        path: binary.clone(),
        source,
    };
    let layout = ImageLayout::parse(&image).map_err(unmappable)?;
    let selection = select(&file, arguments.selection.module.as_ref(), binary)?;
    report::selection_warnings(selection.fallback.as_ref(), binary);
    report::layout_warnings(&layout, binary);

    // The buffer is evaluated as an apply would be, and never written back.
    let outcomes = patch_image(
        &mut image,
        &selection.patches,
        PatchDirection::Apply,
        MismatchPolicy::Refuse,
    )
    .map_err(unmappable)?;
    report::check(&mut io::stdout().lock(), &outcomes).map_err(CommandError::Output)?;

    let refused = outcomes
        .iter()
        .any(|outcome| matches!(outcome.effect(), PatchEffect::Refused(_)));
    Ok(if refused {
        ExitStatus::Refused
    } else {
        ExitStatus::Done
    })
}
