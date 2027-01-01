//! Applying and reverting patches on the bytes of a PE file.

mod engine;
mod mismatch_policy;
mod patch_direction;
mod patch_effect;
mod patch_outcome;

pub use engine::patch_image;
pub use mismatch_policy::MismatchPolicy;
pub use patch_direction::PatchDirection;
pub use patch_effect::PatchEffect;
pub use patch_outcome::PatchOutcome;
