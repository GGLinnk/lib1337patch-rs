use std::fmt;
use std::num::ParseIntError;

use super::ModuleNameError;

/// What is wrong with a line.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum ParseErrorKind {
    /// A patch has no module to apply to.
    #[error("a patch stands before any module line")]
    PatchBeforeModule,
    /// A module line names no usable module.
    #[error("the module name is invalid")]
    InvalidModuleName(#[source] ModuleNameError),
    /// A patch line has no `:`.
    #[error("no ':' follows the address")]
    MissingColon,
    /// A patch line has no `->`.
    #[error("no '->' separates the two bytes")]
    MissingArrow,
    /// The address is not a hexadecimal number.
    #[error("the address is not a hexadecimal number")]
    InvalidAddress,
    /// The address does not fit 64 bits.
    #[error("the address does not fit 64 bits")]
    AddressOverflow(#[source] ParseIntError),
    /// A byte is not a hexadecimal number.
    #[error("the {field} byte is not a hexadecimal number")]
    InvalidByte {
        /// Which of the two bytes.
        field: ByteField,
    },
    /// A byte is above `FF`.
    #[error("the {field} byte is above FF")]
    ByteOverflow {
        /// Which of the two bytes.
        field: ByteField,
        /// Failure of the number conversion.
        #[source]
        source: ParseIntError,
    },
    /// A line of a source is longer than the reader was told to accept.
    #[error("the line holds more than {limit} bytes")]
    LineTooLong {
        /// Longest line accepted, line end excluded.
        limit: usize,
    },
    /// Something follows the replacement byte.
    #[error("text follows the replacement byte")]
    TrailingText,
}

/// One of the two bytes of a patch line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ByteField {
    /// The byte expected before the patch.
    Original,
    /// The byte written by the patch.
    Replacement,
}

impl fmt::Display for ByteField {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Original => "original",
            Self::Replacement => "replacement",
        })
    }
}
