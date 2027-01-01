use super::UnmappedAddress;

/// Why a patch wrote nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum PatchRefusal {
    /// The byte is neither the expected one nor the result of the patch.
    #[error("found {found:02X}, expected {expected:02X}")]
    ByteMismatch {
        /// Byte the patch expects.
        expected: u8,
        /// Byte of the file.
        found: u8,
    },
    /// The mismatch is on a byte the loader rewrites, so the patch was read from a moved module.
    #[error("found {found:02X}, expected {expected:02X}, on a byte the loader relocates")]
    RelocatedByteMismatch {
        /// Byte the patch expects.
        expected: u8,
        /// Byte of the file.
        found: u8,
    },
    /// The file holds no byte for the address.
    #[error("no byte of the file to patch")]
    Unmapped(#[source] UnmappedAddress),
}
