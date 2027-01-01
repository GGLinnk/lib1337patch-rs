//! Fixed tokens and limits of the `.1337` format.

/// Longest module name in bytes: x64dbg holds it in a 256-byte buffer with its terminator.
pub(crate) const MAX_MODULE_NAME_BYTES: usize = 255;

/// Longest line [`crate::PatchFile::from_reader`] accepts, in bytes, line end excluded.
///
/// No meaningful line comes near it: a module name holds 255 bytes at most.
pub const DEFAULT_LINE_LIMIT: usize = 4096;

/// Bytes a line may hold past its limit: a byte order mark and a CRLF end.
pub(crate) const LINE_FRAMING_BYTES: usize = 5;

/// First character of a module line.
pub(crate) const MODULE_MARKER: char = '>';

/// Separator between the address and the bytes of a patch line.
pub(crate) const ADDRESS_SEPARATOR: char = ':';

/// Separator between the original byte and the replacement byte.
pub(crate) const BYTE_ARROW: &str = "->";

/// Characters that may pad a line.
pub(crate) const BLANKS: [char; 2] = [' ', '\t'];

/// Optional prefixes of a hexadecimal number.
pub(crate) const HEX_PREFIXES: [&str; 2] = ["0x", "0X"];

/// Radix of every number of the format.
pub(crate) const HEX_RADIX: u32 = 16;

/// Mark that may precede the text of a UTF-8 file.
pub(crate) const BYTE_ORDER_MARK: char = '\u{FEFF}';

/// Address digits written by a 32-bit x64dbg.
pub(crate) const ADDRESS_DIGITS_32: usize = 8;

/// Address digits written by a 64-bit x64dbg.
pub(crate) const ADDRESS_DIGITS_64: usize = 16;

/// Digits of a written byte.
pub(crate) const BYTE_DIGITS: usize = 2;
