use super::PatchEffect;
use crate::BytePatch;

/// A patch and what it did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PatchOutcome {
    pub(super) patch: BytePatch,
    pub(super) effect: PatchEffect,
}

impl PatchOutcome {
    /// The patch.
    #[must_use]
    pub const fn patch(&self) -> BytePatch {
        self.patch
    }

    /// Its effect on the bytes.
    #[must_use]
    pub const fn effect(&self) -> PatchEffect {
        self.effect
    }
}
