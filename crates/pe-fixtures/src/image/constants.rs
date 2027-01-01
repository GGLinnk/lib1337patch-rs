//! Offsets, sizes and values of the PE format.

/// Offset of the field that locates the NT headers.
pub(crate) const NT_HEADERS_POINTER_OFFSET: usize = 0x3C;
/// Offset of the NT headers in the built files.
pub(crate) const NT_HEADERS_OFFSET: usize = 0x80;
/// Size of the signature that opens the NT headers.
pub(crate) const NT_SIGNATURE_SIZE: usize = 4;
/// Size of the COFF file header.
pub(crate) const FILE_HEADER_SIZE: usize = 20;
/// Offset of the section count in the file header.
pub(crate) const SECTION_COUNT_OFFSET: usize = 2;
/// Offset of the optional header size in the file header.
pub(crate) const OPTIONAL_HEADER_SIZE_OFFSET: usize = 16;

/// Offset of the section alignment in the optional header.
pub(crate) const SECTION_ALIGNMENT_OFFSET: usize = 32;
/// Offset of the file alignment in the optional header.
pub(crate) const FILE_ALIGNMENT_OFFSET: usize = 36;
/// Offset of the image size in the optional header.
pub(crate) const IMAGE_SIZE_OFFSET: usize = 56;
/// Offset of the header size in the optional header.
pub(crate) const HEADERS_SIZE_OFFSET: usize = 60;

/// Number of data directories.
pub(crate) const DIRECTORY_COUNT: u32 = 16;
/// Size of one data directory: an address and a size.
pub(crate) const DIRECTORY_SIZE: usize = 8;
/// Index of the certificate directory.
pub(crate) const CERTIFICATE_DIRECTORY: usize = 4;
/// Index of the base relocation directory.
pub(crate) const RELOCATION_DIRECTORY: usize = 5;

/// Size of one section header.
pub(crate) const SECTION_HEADER_SIZE: usize = 40;
/// Offset of the virtual size in a section header, followed by the three other fields.
pub(crate) const SECTION_VIRTUAL_SIZE_OFFSET: usize = 8;

/// Default alignment of sections in memory.
pub(crate) const DEFAULT_SECTION_ALIGNMENT: u32 = 0x1000;
/// Default alignment of sections in the file.
pub(crate) const DEFAULT_FILE_ALIGNMENT: u32 = 0x200;
/// Default size of the headers.
pub(crate) const DEFAULT_HEADERS_SIZE: u32 = 0x400;

/// Size of the header of a relocation block.
pub(crate) const RELOCATION_BLOCK_HEADER_SIZE: usize = 8;
/// Alignment of a relocation block.
pub(crate) const RELOCATION_BLOCK_ALIGNMENT: usize = 4;
/// Bits of the page offset in a relocation entry.
pub(crate) const RELOCATION_OFFSET_BITS: u16 = 12;

/// Period of the filling pattern, a prime so that it never lines up with an alignment.
pub(crate) const PATTERN_PERIOD: usize = 251;

/// Value of the machine field of an x86 image.
pub(crate) const MACHINE_X86: u16 = 0x014C;
/// Value of the machine field of an x86-64 image.
pub(crate) const MACHINE_X86_64: u16 = 0x8664;
/// Value of the magic field of a 32-bit optional header.
pub(crate) const MAGIC_PE32: u16 = 0x010B;
/// Value of the magic field of a 64-bit optional header.
pub(crate) const MAGIC_PE32_PLUS: u16 = 0x020B;
/// Offset of the directory count in a 32-bit optional header.
pub(crate) const DIRECTORY_COUNT_OFFSET_PE32: usize = 92;
/// Offset of the directory count in a 64-bit optional header.
pub(crate) const DIRECTORY_COUNT_OFFSET_PE32_PLUS: usize = 108;
