use std::io::{self, Write};

use lib1337patch::{PatchDirection, PatchEffect, PatchOutcome, PatchRefusal};

use super::causes::causes;
use super::patch_line::patch_line;

/// Says of each patch what the run makes of it, then counts them.
///
/// Nothing is written yet, so no verdict says that anything was.
/// `skips` tells a refusal the user chose to pass over from one that blocks the write.
pub fn patching(
    output: &mut impl Write,
    direction: PatchDirection,
    outcomes: &[PatchOutcome],
    skips: impl Fn(&PatchRefusal) -> bool,
) -> io::Result<()> {
    let (done, present) = match direction {
        PatchDirection::Apply => ("applicable", "already present"),
        PatchDirection::Revert => ("restorable", "already original"),
    };
    let (mut changed, mut unchanged, mut skipped, mut refused) =
        (0_usize, 0_usize, 0_usize, 0_usize);
    for outcome in outcomes {
        let verdict = match outcome.effect() {
            PatchEffect::Written => {
                changed += 1;
                done.to_owned()
            }
            PatchEffect::Overwritten { found } => {
                changed += 1;
                format!("{done}, over {found:02X}")
            }
            PatchEffect::AlreadyPresent => {
                unchanged += 1;
                present.to_owned()
            }
            PatchEffect::Refused(refusal) if skips(&refusal) => {
                skipped += 1;
                format!("skipped: {}", causes(&refusal))
            }
            PatchEffect::Refused(refusal) => {
                refused += 1;
                format!("refused: {}", causes(&refusal))
            }
        };
        patch_line(output, outcome.patch(), &verdict)?;
    }
    writeln!(
        output,
        "{changed} {done}, {unchanged} {present}, {skipped} skipped, {refused} refused"
    )?;
    output.flush()
}
