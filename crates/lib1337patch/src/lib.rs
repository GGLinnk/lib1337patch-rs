//! Reads and writes the `.1337` patch files of x64dbg.
//!
//! A [`PatchFile`] lists, module by module, the bytes to replace.
//! Each address is an [`Rva`]: relative to the base of its module.
//!
//! ```
//! use lib1337patch::{AddressWidth, PatchFile};
//!
//! let file: PatchFile = ">app.exe\n00001000:74->EB\n".parse()?;
//! for module in file.modules() {
//!     for patch in module.patches() {
//!         println!("{} {} at {}", module.name(), patch.replacement(), patch.address());
//!     }
//! }
//!
//! let mut exported = Vec::new();
//! file.write_to(&mut exported, AddressWidth::Bits32)?;
//! assert_eq!(exported, b">app.exe\n00001000:74->EB\n");
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! The `pe` feature maps those addresses into a PE file, patches its bytes and compares two files.

#![forbid(unsafe_code)]

mod format;
#[cfg(feature = "pe")]
mod pe;

pub use format::{
    AddressWidth, ByteField, BytePatch, BytePatchAtAddress, BytePatchWithOriginal,
    DEFAULT_LINE_LIMIT, ModuleName, ModuleNameError, ModuleNameMatch, ModulePatches, ParseError,
    ParseErrorKind, PatchFile, ReadError, Rva, WriteError,
};
#[cfg(feature = "pe")]
pub use pe::{
    CompareError, FileOffset, ImageComparison, ImageError, ImageLayout, MismatchPolicy,
    PatchDirection, PatchEffect, PatchOutcome, PatchRefusal, RelocationTableError,
    UnaddressedDifference, UnmappedAddress, compare_images, patch_image,
};

/// Compiles the example of the README.
#[cfg(all(doctest, feature = "pe"))]
#[doc = include_str!("../../../README.md")]
struct ReadmeExample;
