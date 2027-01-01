use super::{ImageComparison, UnaddressedDifference};
use crate::BytePatch;
use crate::pe::{CompareError, FileOffset, ImageLayout};

/// Finds the patches that turn the PE file `original` into `modified`.
///
/// Addresses come from the layout of `original`, which the patches are meant for.
///
/// # Errors
///
/// Returns [`CompareError::DifferentLengths`] because a patch cannot insert or remove bytes.
/// Returns [`CompareError::Original`] when `original` is not a PE file this library can map.
pub fn compare_images(original: &[u8], modified: &[u8]) -> Result<ImageComparison, CompareError> {
    if original.len() != modified.len() {
        return Err(CompareError::DifferentLengths {
            original: original.len() as u64,
            modified: modified.len() as u64,
        });
    }
    let layout = ImageLayout::parse(original).map_err(CompareError::Original)?;
    let mut comparison = ImageComparison {
        patches: Vec::new(),
        unaddressed: Vec::new(),
    };
    for (offset, (&before, &after)) in (0_u64..).zip(original.iter().zip(modified)) {
        if before == after {
            continue;
        }
        let offset = FileOffset::new(offset);
        match layout.address_of(offset) {
            Some(address) => comparison
                .patches
                .push(BytePatch::at(address).original(before).replacement(after)),
            None => comparison.unaddressed.push(UnaddressedDifference {
                offset,
                original: before,
                modified: after,
            }),
        }
    }
    comparison.patches.sort_by_key(BytePatch::address);
    Ok(comparison)
}
