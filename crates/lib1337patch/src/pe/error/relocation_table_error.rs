use std::error::Error;

use super::UnmappedAddress;

/// Why the base relocation table of an image could not be read.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum RelocationTableError {
    /// The table starts at an address with no byte in the file.
    #[error("the base relocation table has no place in the file")]
    Unmapped(#[source] UnmappedAddress),
    /// The table extends past the end of the file.
    #[error("the base relocation table is cut short by the end of the file")]
    Truncated,
    /// A block of the table is malformed.
    #[error("a block of the base relocation table is malformed")]
    Malformed(#[source] Box<dyn Error + Send + Sync>),
}
