use super::Rva;
use super::constants::{ADDRESS_DIGITS_32, ADDRESS_DIGITS_64};

/// Width of the addresses of a written file, that of the x64dbg build meant to import it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AddressWidth {
    /// The 32-bit x64dbg, with 8 digits.
    Bits32,
    /// The 64-bit x64dbg, with 16 digits.
    Bits64,
}

impl AddressWidth {
    /// Hexadecimal digits of a written address.
    #[must_use]
    pub const fn digits(self) -> usize {
        match self {
            Self::Bits32 => ADDRESS_DIGITS_32,
            Self::Bits64 => ADDRESS_DIGITS_64,
        }
    }

    /// Number of bits of an address of this width.
    #[must_use]
    pub const fn bits(self) -> u32 {
        match self {
            Self::Bits32 => u32::BITS,
            Self::Bits64 => u64::BITS,
        }
    }

    /// Whether `address` can be written in this width without loss.
    #[must_use]
    pub fn holds(self, address: Rva) -> bool {
        match self {
            Self::Bits32 => u32::try_from(address.get()).is_ok(),
            Self::Bits64 => true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_32_bit_width_stops_at_4_gibibytes() {
        assert!(AddressWidth::Bits32.holds(Rva::new(0xFFFF_FFFF)));
        assert!(!AddressWidth::Bits32.holds(Rva::new(0x1_0000_0000)));
        assert!(AddressWidth::Bits64.holds(Rva::new(u64::MAX)));
    }

    #[test]
    fn writes_the_digits_of_each_x64dbg_build() {
        assert_eq!(AddressWidth::Bits32.digits(), 8);
        assert_eq!(AddressWidth::Bits64.digits(), 16);
        assert_eq!(AddressWidth::Bits32.bits(), 32);
        assert_eq!(AddressWidth::Bits64.bits(), 64);
    }
}
