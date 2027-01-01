use super::ImageError;

/// Why two files could not be compared.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum CompareError {
    /// The files differ in length, which no patch can express.
    #[error("the original holds {original} bytes and the modified file {modified}")]
    DifferentLengths {
        /// Length of the original file.
        original: u64,
        /// Length of the modified file.
        modified: u64,
    },
    /// The original file cannot be mapped.
    #[error("the original file cannot be mapped")]
    Original(#[source] ImageError),
}
