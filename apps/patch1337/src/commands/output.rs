//! Opening and writing of the destination of a command.

use std::fs::Metadata;
use std::io::{self, Write};
use std::path::Path;

use super::CommandError;
use crate::destination::{ExistingDestination, OpenedDestination, Written};
use crate::report;

/// Opens the destination at `path`, which a command does before it reads any source.
pub(super) fn open(path: &Path) -> Result<OpenedDestination, CommandError> {
    let destination = OpenedDestination::open(path)?;
    if let Some(refusal) = destination.unlocked() {
        report::unlocked(path, refusal);
    }
    Ok(destination)
}

/// Says on standard output what the write of `path` did.
pub(super) fn report_write(path: &Path, written: &Written) -> Result<(), CommandError> {
    if let Written::Created {
        unlocked: Some(refusal),
    } = written
    {
        report::unlocked(path, refusal);
    }
    report::written(&mut io::stdout().lock(), path, written).map_err(|source| match written {
        Written::Unchanged => CommandError::Output(source),
        Written::Created { .. } | Written::Rewritten { .. } => CommandError::ReportAfterWrite {
            path: path.to_owned(),
            source,
        },
    })
}

/// Writes `content` to the destination, or to standard output without one.
pub(super) fn deliver(
    content: &[u8],
    destination: Option<OpenedDestination>,
    existing: ExistingDestination,
    sources: &[Metadata],
) -> Result<(), CommandError> {
    let Some(destination) = destination else {
        let mut output = io::stdout().lock();
        return output
            .write_all(content)
            .and_then(|()| output.flush())
            .map_err(CommandError::Output);
    };
    let path = destination.path().to_owned();
    let written = destination.write(content, existing, sources)?;
    report_write(&path, &written)
}
