//! A model of the patch import of x64dbg, which accepts everything the writer produces.
//!
//! It follows `PatchDialog::on_btnImport_clicked` of x64dbg.
//! Source revision: `e77968e1d34efdda59ca50260a4d1dcfdfbca5fa`.
//! Every named module counts as loaded, and every address as readable.

#![cfg(test)]

mod common;

use lib1337patch::{AddressWidth, PatchFile};
use proptest::prelude::*;

/// Size of the x64dbg buffer of a module name, terminator included.
const MODULE_BUFFER_BYTES: usize = 256;

/// Module name and `(address, original, replacement)` of each patch.
type Imported = Vec<(String, Vec<(u64, u8, u8)>)>;

#[derive(Debug, PartialEq)]
enum ImportError {
    Empty,
    NameOverflow,
    Format,
    /// A patch line no loaded module claims, which x64dbg drops without a word.
    Skipped,
}

/// Reads one number as `%X` of `sscanf` does: blanks, sign and prefix are allowed.
fn scan_hexadecimal(text: &mut &str) -> Option<u64> {
    let mut rest = text.trim_start();
    let negative = rest.starts_with('-');
    rest = rest.strip_prefix(['+', '-']).unwrap_or(rest);
    rest = rest
        .strip_prefix("0x")
        .or_else(|| rest.strip_prefix("0X"))
        .unwrap_or(rest);
    let end = rest
        .find(|character: char| !character.is_ascii_hexdigit())
        .unwrap_or(rest.len());
    let (digits, after) = rest.split_at(end);
    if digits.is_empty() {
        return None;
    }
    let value = u64::from_str_radix(digits, 16).unwrap_or(u64::MAX);
    *text = after;
    Some(if negative {
        value.wrapping_neg()
    } else {
        value
    })
}

/// Reads `%llX:%X->%X`, ignoring what follows the third number.
fn scan_patch(line: &str) -> Option<(u64, u64, u64)> {
    let mut rest = line;
    let address = scan_hexadecimal(&mut rest)?;
    rest = rest.strip_prefix(':')?;
    let original = scan_hexadecimal(&mut rest)?;
    rest = rest.strip_prefix("->")?;
    let replacement = scan_hexadecimal(&mut rest)?;
    Some((address, original, replacement))
}

/// Imports the bytes of a file into an x64dbg whose addresses have the given width.
fn import(bytes: &[u8], width: AddressWidth) -> Result<Imported, ImportError> {
    let text = std::str::from_utf8(bytes).map_err(|_| ImportError::Format)?;
    let text = text.strip_prefix('\u{FEFF}').unwrap_or(text);
    let text = text.replace('\r', "");
    let mut lines = text.split('\n').filter(|line| !line.is_empty()).peekable();
    if lines.peek().is_none() {
        return Err(ImportError::Empty);
    }
    let mut imported = Imported::new();
    let mut loaded = false;
    for line in lines {
        if let Some(name) = line.strip_prefix('>') {
            if name.len() >= MODULE_BUFFER_BYTES {
                return Err(ImportError::NameOverflow);
            }
            loaded = !name.is_empty();
            if loaded {
                imported.push((name.to_owned(), Vec::new()));
            }
            continue;
        }
        let Some((_, patches)) = imported.last_mut().filter(|_| loaded) else {
            return Err(ImportError::Skipped);
        };
        let (address, original, replacement) =
            scan_patch(&line.replace(' ', "")).ok_or(ImportError::Format)?;
        let address = match width {
            AddressWidth::Bits32 => address & u64::from(u32::MAX),
            AddressWidth::Bits64 => address,
        };
        let low_byte = |value: u64| value.to_le_bytes()[0];
        patches.push((address, low_byte(original), low_byte(replacement)));
    }
    Ok(imported)
}

/// What the file states, in the shape of an import.
fn stated(file: &PatchFile) -> Imported {
    file.modules()
        .iter()
        .map(|module| {
            let patches = module
                .patches()
                .iter()
                .map(|patch| (patch.address().get(), patch.original(), patch.replacement()))
                .collect();
            (module.name().to_string(), patches)
        })
        .collect()
}

fn check_import(file: &PatchFile, width: AddressWidth) -> Result<(), TestCaseError> {
    let mut output = Vec::new();
    file.write_to(&mut output, width)
        .expect("every address fits");
    let with_windows_line_ends = String::from_utf8(output.clone())
        .expect("the writer produces UTF-8")
        .replace('\n', "\r\n");

    prop_assert_eq!(import(&output, width), Ok(stated(file)));
    prop_assert_eq!(
        import(with_windows_line_ends.as_bytes(), width),
        Ok(stated(file))
    );
    Ok(())
}

#[test]
fn the_model_shows_what_x64dbg_drops_or_refuses() {
    let width = AddressWidth::Bits64;

    assert_eq!(import(b"10:00->01\n>a\n", width), Err(ImportError::Skipped));
    assert_eq!(import(b">a\n10:00\n", width), Err(ImportError::Format));
    assert_eq!(import(b"\n\n", width), Err(ImportError::Empty));
    assert_eq!(
        import(b">a\n100001000:100->3Z\n", AddressWidth::Bits32),
        Ok(vec![("a".to_owned(), vec![(0x1000, 0x00, 0x03)])])
    );
}

proptest! {
    #[test]
    fn the_64_bit_x64dbg_imports_every_written_patch(
        file in common::patch_file(common::wide_address())
    ) {
        check_import(&file, AddressWidth::Bits64)?;
    }

    #[test]
    fn the_32_bit_x64dbg_imports_every_written_patch(
        file in common::patch_file(common::narrow_address())
    ) {
        check_import(&file, AddressWidth::Bits32)?;
    }
}
