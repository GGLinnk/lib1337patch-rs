//! Writing of the `.1337` text, in the form x64dbg exports.
//!
//! Upper-case digits, one `>module` line per section, line feeds and a final line feed.

use std::fmt;
use std::io::Write;

use super::constants::{ADDRESS_SEPARATOR, BYTE_ARROW, BYTE_DIGITS, MODULE_MARKER};
use super::error::WriteError;
use super::{AddressWidth, ModulePatches, PatchFile};

impl PatchFile {
    /// Writes the file with addresses of the given width, then flushes `output`.
    ///
    /// # Errors
    ///
    /// Returns [`WriteError::AddressTooWide`], with nothing written, for an address over the width.
    /// Returns [`WriteError::Output`] when `output` fails.
    pub fn write_to(&self, mut output: impl Write, width: AddressWidth) -> Result<(), WriteError> {
        let too_wide = self
            .modules()
            .iter()
            .flat_map(ModulePatches::patches)
            .find(|patch| !width.holds(patch.address()));
        if let Some(patch) = too_wide {
            return Err(WriteError::AddressTooWide {
                address: patch.address(),
                width,
            });
        }
        write!(output, "{}", Rendering { file: self, width })?;
        output.flush()?;
        Ok(())
    }
}

/// Writes the addresses in 64 bits, which every address fits.
impl fmt::Display for PatchFile {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        Rendering {
            file: self,
            width: AddressWidth::Bits64,
        }
        .fmt(formatter)
    }
}

/// A file paired with the width its addresses are rendered in.
struct Rendering<'file> {
    file: &'file PatchFile,
    width: AddressWidth,
}

impl fmt::Display for Rendering<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        for module in self.file.modules() {
            writeln!(formatter, "{MODULE_MARKER}{}", module.name())?;
            for patch in module.patches() {
                writeln!(
                    formatter,
                    "{:0address$X}{ADDRESS_SEPARATOR}{:0byte$X}{BYTE_ARROW}{:0byte$X}",
                    patch.address(),
                    patch.original(),
                    patch.replacement(),
                    address = self.width.digits(),
                    byte = BYTE_DIGITS,
                )?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{BytePatch, ModuleName, Rva};

    fn one_patch_at(address: u64) -> PatchFile {
        let mut module = ModulePatches::new(ModuleName::new("a.exe").expect("valid name"));
        module.push(
            BytePatch::at(Rva::new(address))
                .original(0x0A)
                .replacement(0xF),
        );
        PatchFile::new(module)
    }

    #[test]
    fn pads_numbers_and_ends_each_line_with_a_line_feed() {
        let mut written = Vec::new();

        one_patch_at(0xAF)
            .write_to(&mut written, AddressWidth::Bits32)
            .expect("the address fits");

        assert_eq!(written, b">a.exe\n000000AF:0A->0F\n");
    }

    #[test]
    fn writes_nothing_when_an_address_does_not_fit() {
        let mut written = Vec::new();

        let refused = one_patch_at(0x1_0000_0000).write_to(&mut written, AddressWidth::Bits32);

        assert!(matches!(
            refused,
            Err(WriteError::AddressTooWide {
                width: AddressWidth::Bits32,
                ..
            })
        ));
        assert_eq!(written, [] as [u8; 0]);
    }
}
