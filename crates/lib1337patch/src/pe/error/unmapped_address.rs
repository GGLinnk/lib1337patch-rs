use crate::Rva;
use crate::pe::FileOffset;

/// Why an address has no byte in the file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum UnmappedAddress {
    /// Neither the headers nor a section hold the address.
    #[error("the address {address} is outside the image")]
    OutsideImage {
        /// The address looked up.
        address: Rva,
    },
    /// The loader fills the byte with zero, and the file holds nothing for it.
    #[error("the address {address} is zero-filled in memory and has no byte in the file")]
    ZeroFilled {
        /// The address looked up.
        address: Rva,
    },
    /// The file is shorter than its headers promise.
    #[error("the address {address} maps to offset {offset}, past a file of {length} bytes")]
    PastEndOfFile {
        /// The address looked up.
        address: Rva,
        /// Where its byte should be.
        offset: FileOffset,
        /// Length of the file.
        length: u64,
    },
}
