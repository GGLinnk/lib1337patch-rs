use std::error::Error;

/// Why bytes are not a PE file this library can map.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum ImageError {
    /// The bytes are not a PE file.
    #[error("not a PE file")]
    NotPe(#[source] Box<dyn Error + Send + Sync>),
    /// The file is a PE file of another kind than 32-bit or 64-bit.
    #[error("the PE image kind {magic:#06X} is not supported")]
    UnsupportedKind {
        /// Magic number of the optional header.
        magic: u16,
    },
    /// The headers contradict themselves or the file.
    #[error("the PE headers are malformed")]
    MalformedHeaders(#[source] Box<dyn Error + Send + Sync>),
}
