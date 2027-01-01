use std::io::{self, Write};
use std::path::Path;

use crate::destination::Written;

/// Says what writing the destination at `path` did.
pub fn written(output: &mut impl Write, path: &Path, written: &Written) -> io::Result<()> {
    let path = path.display();
    match written {
        Written::Unchanged => writeln!(output, "{path} already holds this content, left as it is"),
        Written::Created { .. } => writeln!(output, "wrote {path}"),
        Written::Rewritten { backup: None } => writeln!(output, "rewrote {path}"),
        Written::Rewritten {
            backup: Some(backup),
        } => writeln!(
            output,
            "rewrote {path}, its previous content is in {}",
            backup.display()
        ),
    }?;
    output.flush()
}
