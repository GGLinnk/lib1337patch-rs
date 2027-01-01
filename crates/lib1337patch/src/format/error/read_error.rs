use std::io;
use std::str::Utf8Error;

use super::ParseError;

/// Why a source of bytes did not give a `.1337` file.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum ReadError {
    /// The source failed.
    #[error("cannot read the patch data")]
    Input(#[from] io::Error),
    /// A line is not UTF-8 text.
    #[error("line {line} is not valid UTF-8")]
    InvalidUtf8 {
        /// Number of the line, counted from 1.
        line: usize,
        /// Where the decoding stopped.
        #[source]
        source: Utf8Error,
    },
    /// The text is not a `.1337` file.
    #[error(transparent)]
    Parse(#[from] ParseError),
}
