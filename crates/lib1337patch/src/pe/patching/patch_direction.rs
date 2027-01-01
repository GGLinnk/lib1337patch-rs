use crate::BytePatch;

/// Which way patches go.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PatchDirection {
    /// Turns original bytes into replacement bytes, in the order of the patches.
    Apply,
    /// Turns replacement bytes back into original bytes, in the reverse order.
    Revert,
}

impl PatchDirection {
    /// The byte `patch` expects to find, then the byte it writes.
    pub(crate) const fn bytes(self, patch: &BytePatch) -> (u8, u8) {
        match self {
            Self::Apply => (patch.original(), patch.replacement()),
            Self::Revert => (patch.replacement(), patch.original()),
        }
    }
}
