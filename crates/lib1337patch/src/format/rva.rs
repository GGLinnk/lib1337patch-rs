use std::fmt;

/// Address of a byte relative to the base of its module.
///
/// This is the address a `.1337` file states, never an offset in the file on disk.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Rva(u64);

impl Rva {
    /// Wraps an address relative to a module base.
    #[must_use]
    pub const fn new(address: u64) -> Self {
        Self(address)
    }

    /// The address as an integer.
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }
}

impl fmt::Display for Rva {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "0x{:X}", self.0)
    }
}

impl fmt::UpperHex for Rva {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::UpperHex::fmt(&self.0, formatter)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_every_64_bit_address() {
        assert_eq!(Rva::new(u64::MAX).get(), u64::MAX);
    }

    #[test]
    fn displays_as_prefixed_hexadecimal_and_pads_on_request() {
        assert_eq!(Rva::new(0xAF02).to_string(), "0xAF02");
        assert_eq!(format!("{:08X}", Rva::new(0xAF02)), "0000AF02");
    }
}
