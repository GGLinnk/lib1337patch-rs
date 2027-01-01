//! Addresses the loader rewrites when it moves a module.

use std::ops::Range;

use object::pe;
use object::read::pe::RelocationBlockIterator;

use super::constants::{
    DOUBLE_WORD_RELOCATION_BYTES, HALF_RELOCATION_BYTES, WORD_RELOCATION_BYTES,
};
use super::error::RelocationTableError;

/// Address ranges of a base relocation table, and why the rest of it could not be read.
#[derive(Debug, Default)]
pub(crate) struct Relocations {
    ranges: Vec<Range<u64>>,
    fault: Option<RelocationTableError>,
}

impl Relocations {
    /// Reads the blocks of `table`, keeping those before a malformed one.
    pub(crate) fn read(table: &[u8], machine: pe::Machine) -> Self {
        let mut relocations = Self::default();
        let mut blocks = RelocationBlockIterator::new(table);
        loop {
            match blocks.next() {
                Ok(Some(block)) => relocations.ranges.extend(block.map(|relocation| {
                    let start = u64::from(relocation.virtual_address);
                    start..start + width(relocation.typ, machine)
                })),
                Ok(None) => break,
                Err(source) => {
                    relocations.fault = Some(RelocationTableError::Malformed(Box::new(source)));
                    break;
                }
            }
        }
        relocations.ranges.sort_by_key(|range| range.start);
        relocations
    }

    /// A table that could not be read at all.
    pub(crate) const fn unreadable(fault: RelocationTableError) -> Self {
        Self {
            ranges: Vec::new(),
            fault: Some(fault),
        }
    }

    /// Whether a relocation rewrites the byte at `address`.
    pub(crate) fn covers(&self, address: u64) -> bool {
        let after = self.ranges.partition_point(|range| range.start <= address);
        self.ranges
            .iter()
            .take(after)
            .rev()
            .take_while(|range| address - range.start < DOUBLE_WORD_RELOCATION_BYTES)
            .any(|range| range.contains(&address))
    }

    pub(crate) const fn fault(&self) -> Option<&RelocationTableError> {
        self.fault.as_ref()
    }
}

/// Bytes a relocation of this type rewrites.
fn width(kind: pe::BaseRelocationType, machine: pe::Machine) -> u64 {
    let arm = matches!(
        machine,
        pe::IMAGE_FILE_MACHINE_ARM | pe::IMAGE_FILE_MACHINE_THUMB | pe::IMAGE_FILE_MACHINE_ARMNT
    );
    match kind {
        pe::IMAGE_REL_BASED_HIGH | pe::IMAGE_REL_BASED_LOW | pe::IMAGE_REL_BASED_HIGHADJ => {
            HALF_RELOCATION_BYTES
        }
        pe::IMAGE_REL_BASED_DIR64 => DOUBLE_WORD_RELOCATION_BYTES,
        pe::IMAGE_REL_BASED_ARM_MOV32 | pe::IMAGE_REL_BASED_THUMB_MOV32 if arm => {
            DOUBLE_WORD_RELOCATION_BYTES
        }
        _ => WORD_RELOCATION_BYTES,
    }
}

#[cfg(test)]
mod tests {
    use pe_fixtures::relocation_block;

    use super::*;

    #[test]
    fn covers_the_bytes_of_each_relocation_type() {
        let table = relocation_block(0x1000, &[(3, 0x10), (10, 0x20), (1, 0x40)]);

        let relocations = Relocations::read(&table, pe::IMAGE_FILE_MACHINE_AMD64);

        for (address, covered) in [
            (0x100F, false),
            (0x1010, true),
            (0x1013, true),
            (0x1014, false),
            (0x1027, true),
            (0x1028, false),
            (0x1041, true),
            (0x1042, false),
        ] {
            assert_eq!(relocations.covers(address), covered, "{address:#X}");
        }
        assert!(relocations.fault().is_none());
    }

    #[test]
    fn a_type_5_relocation_spans_two_instructions_on_arm_only() {
        let table = relocation_block(0, &[(5, 0)]);

        let arm = Relocations::read(&table, pe::IMAGE_FILE_MACHINE_ARMNT);
        let other = Relocations::read(&table, pe::IMAGE_FILE_MACHINE_RISCV64);

        assert!(arm.covers(7));
        assert!(!other.covers(4));
    }

    #[test]
    fn keeps_the_blocks_read_before_a_malformed_one() {
        let mut table = relocation_block(0x1000, &[(3, 0x10)]);
        table.extend_from_slice(&[0, 0x20, 0, 0, 3, 0, 0, 0]);

        let relocations = Relocations::read(&table, pe::IMAGE_FILE_MACHINE_AMD64);

        assert!(relocations.covers(0x1010));
        assert!(matches!(
            relocations.fault(),
            Some(RelocationTableError::Malformed(_))
        ));
    }
}
