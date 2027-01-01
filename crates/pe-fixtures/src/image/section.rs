/// One section header of a built file.
///
/// Every field starts at zero except the address.
#[derive(Debug, Clone, Copy)]
pub struct Section {
    pub(crate) virtual_address: u32,
    pub(crate) virtual_size: u32,
    pub(crate) raw_pointer: u32,
    pub(crate) raw_size: u32,
}

impl Section {
    /// A section mapped at `virtual_address`.
    #[must_use]
    pub const fn at(virtual_address: u32) -> Self {
        Self {
            virtual_address,
            virtual_size: 0,
            raw_pointer: 0,
            raw_size: 0,
        }
    }

    /// Sets the size in memory.
    #[must_use]
    pub const fn virtual_size(mut self, size: u32) -> Self {
        self.virtual_size = size;
        self
    }

    /// Sets where the data starts in the file.
    #[must_use]
    pub const fn raw_pointer(mut self, pointer: u32) -> Self {
        self.raw_pointer = pointer;
        self
    }

    /// Sets the size of the data in the file.
    #[must_use]
    pub const fn raw_size(mut self, size: u32) -> Self {
        self.raw_size = size;
        self
    }
}
