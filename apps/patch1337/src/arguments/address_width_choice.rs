use clap::ValueEnum;
use lib1337patch::AddressWidth;

/// Width of the addresses asked on the command line, in bits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum AddressWidthChoice {
    /// For the 32-bit x64dbg.
    #[value(name = "32")]
    Bits32,
    /// For the 64-bit x64dbg.
    #[value(name = "64")]
    Bits64,
}

impl From<AddressWidthChoice> for AddressWidth {
    fn from(choice: AddressWidthChoice) -> Self {
        match choice {
            AddressWidthChoice::Bits32 => Self::Bits32,
            AddressWidthChoice::Bits64 => Self::Bits64,
        }
    }
}
