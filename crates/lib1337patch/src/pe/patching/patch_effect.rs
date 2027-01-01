use crate::pe::PatchRefusal;

/// What one patch did to the bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PatchEffect {
    /// The expected byte was there, and the new one is written.
    Written,
    /// The byte already holds the result of this patch, or of a later one of the same byte.
    AlreadyPresent,
    /// An unexpected byte was written over, under [`super::MismatchPolicy::Overwrite`].
    Overwritten {
        /// Byte found before writing.
        found: u8,
    },
    /// Nothing is written.
    Refused(PatchRefusal),
}
