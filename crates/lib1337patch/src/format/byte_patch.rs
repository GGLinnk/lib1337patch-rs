use super::Rva;

/// Replacement of one byte of a module.
///
/// Built in three named steps, so the two bytes cannot be swapped:
///
/// ```
/// use lib1337patch::{BytePatch, Rva};
///
/// let patch = BytePatch::at(Rva::new(0x1000)).original(0x74).replacement(0xEB);
/// assert_eq!(patch.replacement(), 0xEB);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BytePatch {
    address: Rva,
    original: u8,
    replacement: u8,
}

impl BytePatch {
    /// Starts the patch of the byte at `address`.
    #[must_use]
    pub const fn at(address: Rva) -> BytePatchAtAddress {
        BytePatchAtAddress { address }
    }

    /// Address of the patched byte.
    #[must_use]
    pub const fn address(&self) -> Rva {
        self.address
    }

    /// Byte expected before the patch.
    #[must_use]
    pub const fn original(&self) -> u8 {
        self.original
    }

    /// Byte written by the patch.
    #[must_use]
    pub const fn replacement(&self) -> u8 {
        self.replacement
    }
}

/// A patch that has its address and awaits its original byte.
#[derive(Debug, Clone, Copy)]
pub struct BytePatchAtAddress {
    address: Rva,
}

impl BytePatchAtAddress {
    /// Sets the byte expected before the patch.
    #[must_use]
    pub const fn original(self, original: u8) -> BytePatchWithOriginal {
        BytePatchWithOriginal {
            address: self.address,
            original,
        }
    }
}

/// A patch that awaits its replacement byte.
#[derive(Debug, Clone, Copy)]
pub struct BytePatchWithOriginal {
    address: Rva,
    original: u8,
}

impl BytePatchWithOriginal {
    /// Sets the byte written by the patch and completes it.
    #[must_use]
    pub const fn replacement(self, replacement: u8) -> BytePatch {
        BytePatch {
            address: self.address,
            original: self.original,
            replacement,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_step_fills_its_own_field() {
        let patch = BytePatch::at(Rva::new(7)).original(1).replacement(2);

        assert_eq!(patch.address(), Rva::new(7));
        assert_eq!(patch.original(), 1);
        assert_eq!(patch.replacement(), 2);
    }
}
