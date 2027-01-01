use std::io::{self, Write};

use lib1337patch::{PatchEffect, PatchOutcome};

use super::causes::causes;
use super::patch_line::patch_line;

/// Says of each patch whether it is applicable, present or refused, then counts them.
pub fn check(output: &mut impl Write, outcomes: &[PatchOutcome]) -> io::Result<()> {
    let (mut applicable, mut present, mut refused) = (0_usize, 0_usize, 0_usize);
    for outcome in outcomes {
        let verdict = match outcome.effect() {
            PatchEffect::Written | PatchEffect::Overwritten { .. } => {
                applicable += 1;
                "applicable".to_owned()
            }
            PatchEffect::AlreadyPresent => {
                present += 1;
                "present".to_owned()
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
        "{applicable} applicable, {present} present, {refused} refused"
    )?;
    output.flush()
}
