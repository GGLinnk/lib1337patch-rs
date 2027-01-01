use std::io;

use crate::format::{AddressWidth, Rva};

/// Why a patch file could not be written.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum WriteError {
    /// The output failed.
    #[error("cannot write the patch data")]
    Output(#[from] io::Error),
    /// An address does not fit the requested width, and x64dbg would wrap it.
    #[error("the address {address} does not fit {} bits", width.bits())]
    AddressTooWide {
        /// First address that does not fit.
        address: Rva,
        /// Width requested for the file.
        width: AddressWidth,
    },
}
