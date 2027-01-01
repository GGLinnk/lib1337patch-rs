use std::collections::{BTreeMap, BTreeSet};

use super::{MismatchPolicy, PatchDirection, PatchEffect, PatchOutcome};
use crate::BytePatch;
use crate::pe::{ImageError, ImageLayout, PatchRefusal, UnmappedAddress};

/// Applies or reverts `patches` on the bytes of a PE file, held in `image`.
///
/// Returns one outcome per patch, in the order of `patches`, and never stops at a refusal.
/// Patches run in order and a revert runs backwards, so repeated addresses undo correctly.
/// Running the same patches again changes no byte when the first run refused none of them.
/// Nothing is written outside `image`: the caller drops it to give up the operation.
///
/// # Errors
///
/// Returns [`ImageError`] when `image` is not a PE file this library can map.
pub fn patch_image(
    image: &mut [u8],
    patches: &[BytePatch],
    direction: PatchDirection,
    on_mismatch: MismatchPolicy,
) -> Result<Vec<PatchOutcome>, ImageError> {
    let layout = ImageLayout::parse(image)?;
    let mut steps: Vec<Step> = patches
        .iter()
        .map(|&patch| Step::new(&layout, patch, direction))
        .collect();
    if direction == PatchDirection::Revert {
        steps.reverse();
    }
    record_later_results(&mut steps);
    let mut outcomes: Vec<PatchOutcome> = steps
        .iter()
        .map(|step| PatchOutcome {
            patch: step.patch,
            effect: step.run(&layout, image, on_mismatch),
        })
        .collect();
    if direction == PatchDirection::Revert {
        outcomes.reverse();
    }
    Ok(outcomes)
}

/// One patch resolved for the direction it runs in.
struct Step {
    patch: BytePatch,
    target: Result<usize, UnmappedAddress>,
    expected: u8,
    written: u8,
    /// Every byte this step and the following ones of the same position leave behind.
    results: BTreeSet<u8>,
}

impl Step {
    fn new(layout: &ImageLayout, patch: BytePatch, direction: PatchDirection) -> Self {
        let address = patch.address();
        let target = layout.offset_of(address).and_then(|offset| {
            usize::try_from(offset.get()).map_err(|_| UnmappedAddress::OutsideImage { address })
        });
        let (expected, written) = direction.bytes(&patch);
        Self {
            patch,
            target,
            expected,
            written,
            results: BTreeSet::new(),
        }
    }

    fn run(
        &self,
        layout: &ImageLayout,
        image: &mut [u8],
        on_mismatch: MismatchPolicy,
    ) -> PatchEffect {
        let address = self.patch.address();
        let target = match self.target {
            Ok(target) => target,
            Err(cause) => return PatchEffect::Refused(PatchRefusal::Unmapped(cause)),
        };
        let Some(byte) = image.get_mut(target) else {
            let cause = UnmappedAddress::OutsideImage { address };
            return PatchEffect::Refused(PatchRefusal::Unmapped(cause));
        };
        let found = *byte;
        if found == self.written {
            PatchEffect::AlreadyPresent
        } else if found == self.expected {
            *byte = self.written;
            PatchEffect::Written
        } else if self.results.contains(&found) {
            PatchEffect::AlreadyPresent
        } else {
            let expected = self.expected;
            match on_mismatch {
                MismatchPolicy::Overwrite => {
                    *byte = self.written;
                    PatchEffect::Overwritten { found }
                }
                MismatchPolicy::Refuse if layout.is_relocated(address) => {
                    PatchEffect::Refused(PatchRefusal::RelocatedByteMismatch { expected, found })
                }
                MismatchPolicy::Refuse => {
                    PatchEffect::Refused(PatchRefusal::ByteMismatch { expected, found })
                }
            }
        }
    }
}

/// Fills the results of each step from the steps that follow it on the same position.
///
/// A following step counts only when it expects what the one before it writes.
fn record_later_results(steps: &mut [Step]) {
    let mut following: BTreeMap<usize, (u8, BTreeSet<u8>)> = BTreeMap::new();
    for step in steps.iter_mut().rev() {
        let Ok(target) = step.target else {
            continue;
        };
        let mut results = match following.remove(&target) {
            Some((expected, results)) if expected == step.written => results,
            _ => BTreeSet::new(),
        };
        results.insert(step.written);
        step.results.clone_from(&results);
        following.insert(target, (step.expected, results));
    }
}
