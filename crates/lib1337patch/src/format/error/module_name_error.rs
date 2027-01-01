use crate::format::constants::MAX_MODULE_NAME_BYTES;

/// Why a text is not a module name.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum ModuleNameError {
    /// The name holds nothing.
    #[error("the module name is empty")]
    Empty,
    /// The name does not fit the x64dbg buffer.
    #[error("the module name holds {length} bytes, over the limit of {MAX_MODULE_NAME_BYTES}")]
    TooLong {
        /// Length of the name in bytes.
        length: usize,
    },
    /// The name holds a control character.
    #[error("the module name holds the control character {character:?}")]
    ControlCharacter {
        /// First control character of the name.
        character: char,
    },
    /// The name ends with a space, which Windows drops from a file name.
    #[error("the module name ends with a space")]
    TrailingBlank,
}
