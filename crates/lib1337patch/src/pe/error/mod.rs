//! Errors of the PE module.

mod compare_error;
mod image_error;
mod patch_refusal;
mod relocation_table_error;
mod unmapped_address;

pub use compare_error::CompareError;
pub use image_error::ImageError;
pub use patch_refusal::PatchRefusal;
pub use relocation_table_error::RelocationTableError;
pub use unmapped_address::UnmappedAddress;
