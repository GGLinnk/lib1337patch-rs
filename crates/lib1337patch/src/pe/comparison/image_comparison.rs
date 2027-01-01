use super::UnaddressedDifference;
use crate::BytePatch;

/// How a modified image differs from its original.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageComparison {
    pub(super) patches: Vec<BytePatch>,
    pub(super) unaddressed: Vec<UnaddressedDifference>,
}

impl ImageComparison {
    /// Patches of the differences that have an address, by increasing address.
    #[must_use]
    pub fn patches(&self) -> &[BytePatch] {
        &self.patches
    }

    /// Differences that have no address, by increasing offset.
    #[must_use]
    pub fn unaddressed(&self) -> &[UnaddressedDifference] {
        &self.unaddressed
    }
}
