//! The `.1337` format: its model, its reading and its writing.

mod address_width;
mod byte_patch;
pub(crate) mod constants;
mod error;
mod module_name;
mod module_name_match;
mod module_patches;
mod patch_file;
mod reader;
mod rva;
mod writer;

pub use address_width::AddressWidth;
pub use byte_patch::{BytePatch, BytePatchAtAddress, BytePatchWithOriginal};
pub use constants::DEFAULT_LINE_LIMIT;
pub use error::{ByteField, ModuleNameError, ParseError, ParseErrorKind, ReadError, WriteError};
pub use module_name::ModuleName;
pub use module_name_match::ModuleNameMatch;
pub use module_patches::ModulePatches;
pub use patch_file::PatchFile;
pub use rva::Rva;
