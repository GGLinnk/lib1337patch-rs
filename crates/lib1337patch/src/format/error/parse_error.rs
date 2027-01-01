use super::ParseErrorKind;

/// Why a text is not a `.1337` file.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum ParseError {
    /// A line is malformed.
    #[error("line {line}")]
    Line {
        /// Number of the line, counted from 1.
        line: usize,
        /// What is wrong with it.
        #[source]
        kind: ParseErrorKind,
    },
    /// The text holds no module line, so it has no line to blame.
    #[error("the file holds no module line")]
    NoModule,
}
