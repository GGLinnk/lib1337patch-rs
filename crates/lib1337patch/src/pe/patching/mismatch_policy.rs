/// What to do with a byte that is neither the expected one nor already patched.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MismatchPolicy {
    /// Leaves the byte and reports the refusal.
    Refuse,
    /// Writes over the byte and reports the one found, which a revert cannot restore.
    Overwrite,
}
