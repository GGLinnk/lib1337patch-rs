use crate::pe::FileOffset;

/// A differing byte that no address loads, so no patch can state it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnaddressedDifference {
    pub(super) offset: FileOffset,
    pub(super) original: u8,
    pub(super) modified: u8,
}

impl UnaddressedDifference {
    /// Where the files differ.
    #[must_use]
    pub const fn offset(&self) -> FileOffset {
        self.offset
    }

    /// Byte of the original file.
    #[must_use]
    pub const fn original(&self) -> u8 {
        self.original
    }

    /// Byte of the modified file.
    #[must_use]
    pub const fn modified(&self) -> u8 {
        self.modified
    }
}
