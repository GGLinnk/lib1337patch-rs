use super::constants::{
    RELOCATION_BLOCK_ALIGNMENT, RELOCATION_BLOCK_HEADER_SIZE, RELOCATION_OFFSET_BITS,
};

/// Encodes one base relocation block for the page at `page`.
///
/// Each entry is a relocation type and an offset in the page.
/// The block is padded to its alignment with entries of type zero.
#[must_use]
pub fn relocation_block(page: u32, entries: &[(u8, u16)]) -> Vec<u8> {
    let mut slots: Vec<u16> = entries
        .iter()
        .map(|&(kind, offset)| (u16::from(kind) << RELOCATION_OFFSET_BITS) | offset)
        .collect();
    while !(slots.len() * size_of::<u16>()).is_multiple_of(RELOCATION_BLOCK_ALIGNMENT) {
        slots.push(0);
    }
    let size = RELOCATION_BLOCK_HEADER_SIZE + slots.len() * size_of::<u16>();
    let mut block = Vec::with_capacity(size);
    block.extend_from_slice(&page.to_le_bytes());
    block.extend_from_slice(&u32::try_from(size).unwrap_or(u32::MAX).to_le_bytes());
    for slot in slots {
        block.extend_from_slice(&slot.to_le_bytes());
    }
    block
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packs_type_and_offset_and_pads_to_four_bytes() {
        let block = relocation_block(0x1000, &[(3, 0x10)]);

        assert_eq!(block, [0x00, 0x10, 0, 0, 12, 0, 0, 0, 0x10, 0x30, 0, 0]);
    }
}
