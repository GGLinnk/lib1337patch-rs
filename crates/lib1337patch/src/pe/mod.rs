//! PE images: their layout, their patching and their comparison.

mod comparison;
mod constants;
mod error;
mod file_offset;
mod headers;
mod image_layout;
mod patching;
mod relocations;
mod section_span;

pub use comparison::{ImageComparison, UnaddressedDifference, compare_images};
pub use error::{CompareError, ImageError, PatchRefusal, RelocationTableError, UnmappedAddress};
pub use file_offset::FileOffset;
pub use image_layout::ImageLayout;
pub use patching::{MismatchPolicy, PatchDirection, PatchEffect, PatchOutcome, patch_image};
