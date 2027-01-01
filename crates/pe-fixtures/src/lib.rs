//! Small PE files built byte by byte, for tests.
//!
//! The files are valid enough for a PE parser, and may be malformed on purpose.
//! Every byte past the headers is [`pattern`] of its offset, so a test can tell offsets apart.

#![forbid(unsafe_code)]

mod image;

pub use image::{ImageKind, PeImage, Section, pattern, relocation_block};
