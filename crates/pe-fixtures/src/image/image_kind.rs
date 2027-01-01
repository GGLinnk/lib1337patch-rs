use super::constants::{
    DIRECTORY_COUNT_OFFSET_PE32, DIRECTORY_COUNT_OFFSET_PE32_PLUS, MACHINE_X86, MACHINE_X86_64,
    MAGIC_PE32, MAGIC_PE32_PLUS,
};

/// Width of the image.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageKind {
    /// A 32-bit x86 image.
    Pe32,
    /// A 64-bit x86-64 image.
    Pe32Plus,
}

impl ImageKind {
    pub(crate) const fn machine(self) -> u16 {
        match self {
            Self::Pe32 => MACHINE_X86,
            Self::Pe32Plus => MACHINE_X86_64,
        }
    }

    pub(crate) const fn magic(self) -> u16 {
        match self {
            Self::Pe32 => MAGIC_PE32,
            Self::Pe32Plus => MAGIC_PE32_PLUS,
        }
    }

    /// Offset of the directory count in the optional header, right before the directories.
    pub(crate) const fn directory_count_offset(self) -> usize {
        match self {
            Self::Pe32 => DIRECTORY_COUNT_OFFSET_PE32,
            Self::Pe32Plus => DIRECTORY_COUNT_OFFSET_PE32_PLUS,
        }
    }
}
