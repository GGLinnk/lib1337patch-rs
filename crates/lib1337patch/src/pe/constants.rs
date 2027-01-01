//! Values of the Windows loader that the address mapping depends on.

/// Largest alignment of an image mapped flat, when its two alignments are equal.
pub(crate) const FLAT_ALIGNMENT_LIMIT: u32 = 0x800;

/// Unit a misaligned raw data pointer is rounded down to.
pub(crate) const RAW_POINTER_GRANULARITY: u64 = 0x200;

/// Bytes changed by a relocation of one half of an address.
pub(crate) const HALF_RELOCATION_BYTES: u64 = 2;

/// Bytes changed by a relocation of a 32-bit address.
pub(crate) const WORD_RELOCATION_BYTES: u64 = 4;

/// Bytes changed by a relocation of a 64-bit address, or of a pair of ARM instructions.
pub(crate) const DOUBLE_WORD_RELOCATION_BYTES: u64 = 8;
