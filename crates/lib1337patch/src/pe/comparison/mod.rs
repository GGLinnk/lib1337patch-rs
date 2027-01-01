//! The patches that turn one image into another.

mod compare;
mod image_comparison;
mod unaddressed_difference;

pub use compare::compare_images;
pub use image_comparison::ImageComparison;
pub use unaddressed_difference::UnaddressedDifference;
