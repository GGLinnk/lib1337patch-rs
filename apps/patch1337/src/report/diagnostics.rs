//! What is said on standard error.

use std::fmt;
use std::io::{self, Write};
use std::path::Path;

use lib1337patch::{ImageLayout, ModuleName, PatchDirection, UnaddressedDifference};

use super::causes::causes;
use crate::arguments::Invocation;

/// Writes one line on standard error.
///
/// A diagnostic that cannot be written changes nothing of what the run does, so it is dropped.
fn say(line: fmt::Arguments<'_>) {
    let _ = writeln!(io::stderr().lock(), "{line}");
}

/// States the version, the command and where its arguments came from.
pub fn startup(invocation: &Invocation) {
    let variables = if invocation.variables.is_empty() {
        String::new()
    } else {
        format!(" and {}", invocation.variables.join(", "))
    };
    say(format_args!(
        "patch1337 {} {}: arguments from the command line{variables}",
        env!("CARGO_PKG_VERSION"),
        invocation.name,
    ));
}

/// Says that a run goes on without the lock that keeps the other runs off `path`.
pub fn unlocked(path: &Path, refusal: &io::Error) {
    say(format_args!(
        "warning: {} cannot be locked, another run could write it at the same time: {refusal}",
        path.display()
    ));
}

/// An error that stopped the command, with its chain of causes.
pub fn failure(error: &anyhow::Error) {
    say(format_args!("error: {error:#}"));
}

pub fn selection_warnings(fallback: Option<&ModuleName>, binary: &Path) {
    if let Some(module) = fallback {
        say(format_args!(
            "warning: {} is not named after the module {module}, the only one of the patch file",
            binary.display()
        ));
    }
}

pub fn layout_warnings(layout: &ImageLayout, binary: &Path) {
    if let Some(fault) = layout.relocation_fault() {
        say(format_args!(
            "warning: a mismatch may not be attributed to relocation in {}: {}",
            binary.display(),
            causes(fault)
        ));
    }
}

/// Says what a write did to the signature of a signed file.
pub fn signature_warning(target: &Path, direction: PatchDirection) {
    let consequence = match direction {
        PatchDirection::Apply => "is no longer valid",
        PatchDirection::Revert => "is valid only if the restored bytes were its only change",
    };
    say(format_args!(
        "warning: {} is signed, and its signature {consequence}",
        target.display()
    ));
}

/// Says why a command that found refusals wrote nothing.
pub fn nothing_written(refused: usize, one: &str, several: &str) {
    let noun = if refused == 1 { one } else { several };
    say(format_args!("error: {refused} {noun}, nothing was written"));
}

/// Lists the differences no patch can state.
pub fn unaddressed(differences: &[UnaddressedDifference]) {
    for difference in differences {
        say(format_args!(
            "warning: no address loads the byte at offset {}, {:02X} -> {:02X}",
            difference.offset(),
            difference.original(),
            difference.modified()
        ));
    }
}

pub fn no_patch(original: &Path, modified: &Path) {
    say(format_args!(
        "warning: {} and {} differ at no address, so there is no patch to list",
        original.display(),
        modified.display()
    ));
}
