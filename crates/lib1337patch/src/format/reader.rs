//! Reading of the `.1337` text.
//!
//! Anything with a certain meaning is accepted, anything that would be guessed is refused.
//! The first malformed line refuses the whole file, because a partial patch set is not safe.

use std::io::{BufRead, BufReader, Read};
use std::str::{self, FromStr};

use super::constants::{
    ADDRESS_SEPARATOR, BLANKS, BYTE_ARROW, BYTE_ORDER_MARK, DEFAULT_LINE_LIMIT, HEX_PREFIXES,
    HEX_RADIX, LINE_FRAMING_BYTES, MODULE_MARKER,
};
use super::error::{ByteField, ParseError, ParseErrorKind, ReadError};
use super::{BytePatch, ModuleName, ModulePatches, PatchFile, Rva};

impl FromStr for PatchFile {
    type Err = ParseError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let text = text.strip_prefix(BYTE_ORDER_MARK).unwrap_or(text);
        let mut reading = Reading::default();
        for (number, line) in (1..).zip(text.split('\n')) {
            reading.line(number, line)?;
        }
        reading.finish()
    }
}

impl PatchFile {
    /// Reads a file from any source of bytes, to its end.
    ///
    /// A line over [`DEFAULT_LINE_LIMIT`] bytes is refused, to bound the memory a source claims.
    ///
    /// # Errors
    ///
    /// Returns [`ReadError::Input`] when the source fails.
    /// Returns [`ReadError::InvalidUtf8`] on a line that is not UTF-8 text.
    /// Returns [`ReadError::Parse`] on the first malformed line, or when there is no module line.
    pub fn from_reader(source: impl Read) -> Result<Self, ReadError> {
        Self::from_reader_with_line_limit(source, DEFAULT_LINE_LIMIT)
    }

    /// Reads a file whose lines hold at most `limit` bytes, their line ends excluded.
    ///
    /// A longer line is refused without being read whole, and `usize::MAX` lifts the bound.
    ///
    /// # Errors
    ///
    /// Returns the errors of [`PatchFile::from_reader`].
    pub fn from_reader_with_line_limit(source: impl Read, limit: usize) -> Result<Self, ReadError> {
        let mut source = BufReader::new(source);
        let longest_read =
            u64::try_from(limit.saturating_add(LINE_FRAMING_BYTES)).unwrap_or(u64::MAX);
        let mut reading = Reading::default();
        let mut bytes = Vec::new();
        for number in 1.. {
            bytes.clear();
            if (&mut source)
                .take(longest_read)
                .read_until(b'\n', &mut bytes)?
                == 0
            {
                break;
            }
            if content_length(number, &bytes) > limit {
                let kind = ParseErrorKind::LineTooLong { limit };
                return Err(ParseError::Line { line: number, kind }.into());
            }
            let line = str::from_utf8(&bytes).map_err(|source| ReadError::InvalidUtf8 {
                line: number,
                source,
            })?;
            let line = line.strip_suffix('\n').unwrap_or(line);
            let line = if number == 1 {
                line.strip_prefix(BYTE_ORDER_MARK).unwrap_or(line)
            } else {
                line
            };
            reading.line(number, line)?;
        }
        Ok(reading.finish()?)
    }
}

/// Bytes of the line `number`, without the byte order mark and the line end.
fn content_length(number: usize, line: &[u8]) -> usize {
    let mut mark = [0; BYTE_ORDER_MARK.len_utf8()];
    let line = match number {
        1 => line
            .strip_prefix(BYTE_ORDER_MARK.encode_utf8(&mut mark).as_bytes())
            .unwrap_or(line),
        _ => line,
    };
    let line = line.strip_suffix(b"\n").unwrap_or(line);
    line.strip_suffix(b"\r").unwrap_or(line).len()
}

/// Sections collected from the lines read so far.
#[derive(Default)]
struct Reading {
    modules: Vec<ModulePatches>,
}

impl Reading {
    /// Adds what the line `number`, stripped of its line feed, states.
    fn line(&mut self, number: usize, line: &str) -> Result<(), ParseError> {
        let at_line = |kind| ParseError::Line { line: number, kind };
        match Line::parse(line).map_err(at_line)? {
            Line::Blank => {}
            Line::Module(name) => self.modules.push(ModulePatches::new(name)),
            Line::Patch(patch) => self
                .modules
                .last_mut()
                .ok_or_else(|| at_line(ParseErrorKind::PatchBeforeModule))?
                .push(patch),
        }
        Ok(())
    }

    fn finish(self) -> Result<PatchFile, ParseError> {
        PatchFile::from_modules(self.modules).ok_or(ParseError::NoModule)
    }
}

/// What one line of a file states.
enum Line {
    Blank,
    Module(ModuleName),
    Patch(BytePatch),
}

impl Line {
    fn parse(line: &str) -> Result<Self, ParseErrorKind> {
        let line = line.strip_suffix('\r').unwrap_or(line);
        let line = line.trim_start_matches(BLANKS);
        if line.is_empty() {
            return Ok(Self::Blank);
        }
        match line.strip_prefix(MODULE_MARKER) {
            Some(name) => ModuleName::new(name.trim_end_matches(BLANKS))
                .map(Self::Module)
                .map_err(ParseErrorKind::InvalidModuleName),
            None => parse_patch(line).map(Self::Patch),
        }
    }
}

/// Parses `address:original->replacement`, with blanks anywhere.
fn parse_patch(line: &str) -> Result<BytePatch, ParseErrorKind> {
    let compact: String = line
        .chars()
        .filter(|character| !BLANKS.contains(character))
        .collect();
    let (address, bytes) = compact
        .split_once(ADDRESS_SEPARATOR)
        .ok_or(ParseErrorKind::MissingColon)?;
    let (original, replacement) = bytes
        .split_once(BYTE_ARROW)
        .ok_or(ParseErrorKind::MissingArrow)?;
    Ok(BytePatch::at(parse_address(address)?)
        .original(parse_byte(
            without_hex_prefix(original),
            ByteField::Original,
        )?)
        .replacement(parse_last_byte(without_hex_prefix(replacement))?))
}

fn without_hex_prefix(number: &str) -> &str {
    HEX_PREFIXES
        .iter()
        .find_map(|prefix| number.strip_prefix(prefix))
        .unwrap_or(number)
}

/// Whether `digits` is a hexadecimal number: the standard parsers also take a sign.
fn is_hexadecimal(digits: &str) -> bool {
    !digits.is_empty() && digits.bytes().all(|digit| digit.is_ascii_hexdigit())
}

fn parse_address(address: &str) -> Result<Rva, ParseErrorKind> {
    let digits = without_hex_prefix(address);
    if !is_hexadecimal(digits) {
        return Err(ParseErrorKind::InvalidAddress);
    }
    u64::from_str_radix(digits, HEX_RADIX)
        .map(Rva::new)
        .map_err(ParseErrorKind::AddressOverflow)
}

fn parse_byte(digits: &str, field: ByteField) -> Result<u8, ParseErrorKind> {
    if !is_hexadecimal(digits) {
        return Err(ParseErrorKind::InvalidByte { field });
    }
    u8::from_str_radix(digits, HEX_RADIX)
        .map_err(|source| ParseErrorKind::ByteOverflow { field, source })
}

/// Parses the replacement byte, which ends the line.
fn parse_last_byte(text: &str) -> Result<u8, ParseErrorKind> {
    let end = text
        .find(|character: char| !character.is_ascii_hexdigit())
        .unwrap_or(text.len());
    let (digits, rest) = text.split_at(end);
    let byte = parse_byte(digits, ByteField::Replacement)?;
    if rest.is_empty() {
        Ok(byte)
    } else {
        Err(ParseErrorKind::TrailingText)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_patch_line_with_every_freedom_has_one_meaning() {
        let patch = parse_patch("0x0a F0 : 0x1 3 -> 0X00037").expect("valid line");

        assert_eq!(
            patch,
            BytePatch::at(Rva::new(0xAF0))
                .original(0x13)
                .replacement(0x37)
        );
    }

    #[test]
    fn a_sign_is_not_part_of_a_number() {
        assert_eq!(
            parse_patch("+1000:13->37"),
            Err(ParseErrorKind::InvalidAddress)
        );
        assert_eq!(
            parse_patch("1000:+13->37"),
            Err(ParseErrorKind::InvalidByte {
                field: ByteField::Original
            })
        );
        assert_eq!(
            parse_patch("1000:13->-37"),
            Err(ParseErrorKind::InvalidByte {
                field: ByteField::Replacement
            })
        );
    }
}
