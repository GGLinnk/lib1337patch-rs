//! Patching and comparison of PE files: outcomes, reverting, repeating and refusing.

#![cfg(test)]

use std::collections::BTreeSet;

use lib1337patch::{
    BytePatch, CompareError, FileOffset, ImageError, ImageLayout, MismatchPolicy, PatchDirection,
    PatchEffect, PatchOutcome, PatchRefusal, Rva, UnmappedAddress, compare_images, patch_image,
};
use pe_fixtures::{ImageKind, PeImage, Section, pattern, relocation_block};
use proptest::collection::vec;
use proptest::prelude::*;

/// Addresses 0x1000 to 0x11FF hold the file offsets 0x400 to 0x5FF.
const CODE: u64 = 0x1000;
const CODE_OFFSET: usize = 0x400;
const CODE_SIZE: u64 = 0x200;

fn image() -> PeImage {
    PeImage::new(ImageKind::Pe32Plus)
        .section(
            Section::at(0x1000)
                .virtual_size(0x100)
                .raw_pointer(0x400)
                .raw_size(0x200),
        )
        .section(
            Section::at(0x2000)
                .virtual_size(0x1800)
                .raw_pointer(0x600)
                .raw_size(0x200),
        )
}

/// The byte the built file holds at the code address `address`.
fn built(address: u64) -> u8 {
    pattern(CODE_OFFSET + usize::try_from(address - CODE).expect("a code address"))
}

fn patch(address: u64, original: u8, replacement: u8) -> BytePatch {
    BytePatch::at(Rva::new(address))
        .original(original)
        .replacement(replacement)
}

fn run(
    bytes: &mut [u8],
    patches: &[BytePatch],
    direction: PatchDirection,
    on_mismatch: MismatchPolicy,
) -> Vec<PatchEffect> {
    let outcomes = patch_image(bytes, patches, direction, on_mismatch).expect("a PE file");
    let reported: Vec<BytePatch> = outcomes.iter().map(PatchOutcome::patch).collect();
    assert_eq!(reported, patches, "one outcome per patch, in order");
    outcomes.iter().map(PatchOutcome::effect).collect()
}

fn apply(bytes: &mut [u8], patches: &[BytePatch]) -> Vec<PatchEffect> {
    run(
        bytes,
        patches,
        PatchDirection::Apply,
        MismatchPolicy::Refuse,
    )
}

fn revert(bytes: &mut [u8], patches: &[BytePatch]) -> Vec<PatchEffect> {
    run(
        bytes,
        patches,
        PatchDirection::Revert,
        MismatchPolicy::Refuse,
    )
}

#[test]
fn applies_then_reverts_to_the_original_bytes() {
    let original = image().build();
    let patches = [
        patch(CODE, built(CODE), 0xEB),
        patch(CODE + 1, built(CODE + 1), 0x90),
    ];
    let mut bytes = original.clone();

    assert_eq!(apply(&mut bytes, &patches), [PatchEffect::Written; 2]);
    assert_eq!(
        bytes.get(CODE_OFFSET..CODE_OFFSET + 2),
        Some(&[0xEB, 0x90][..])
    );
    assert_eq!(revert(&mut bytes, &patches), [PatchEffect::Written; 2]);
    assert_eq!(bytes, original);
}

#[test]
fn a_second_run_reports_each_patch_present_and_changes_nothing() {
    let patches = [patch(CODE, built(CODE), 0xEB)];
    let mut bytes = image().build();
    apply(&mut bytes, &patches);
    let after_first_run = bytes.clone();

    assert_eq!(apply(&mut bytes, &patches), [PatchEffect::AlreadyPresent]);
    assert_eq!(bytes, after_first_run);
}

#[test]
fn repeated_addresses_apply_in_order_repeat_and_revert() {
    let original = image().build();
    let patches = [
        patch(CODE, built(CODE), 0xAA),
        patch(CODE, 0xAA, 0xBB),
        patch(CODE, 0xBB, 0xCC),
    ];
    let mut bytes = original.clone();

    assert_eq!(apply(&mut bytes, &patches), [PatchEffect::Written; 3]);
    assert_eq!(bytes.get(CODE_OFFSET), Some(&0xCC));
    assert_eq!(
        apply(&mut bytes, &patches),
        [PatchEffect::AlreadyPresent; 3]
    );
    assert_eq!(bytes.get(CODE_OFFSET), Some(&0xCC));
    assert_eq!(revert(&mut bytes, &patches), [PatchEffect::Written; 3]);
    assert_eq!(bytes, original);
    assert_eq!(
        revert(&mut bytes, &patches),
        [PatchEffect::AlreadyPresent; 3]
    );
    assert_eq!(bytes, original);
}

#[test]
fn two_unrelated_patches_of_one_byte_conflict() {
    let found = built(CODE);
    let patches = [patch(CODE, found, 0xAA), patch(CODE, found, 0xBB)];
    let mut bytes = image().build();

    assert_eq!(
        apply(&mut bytes, &patches),
        [
            PatchEffect::Written,
            PatchEffect::Refused(PatchRefusal::ByteMismatch {
                expected: found,
                found: 0xAA
            })
        ]
    );
}

#[test]
fn a_mismatch_is_refused_and_the_other_patches_still_run() {
    let found = built(CODE);
    let expected = found.wrapping_add(1);
    let patches = [
        patch(CODE, expected, 0xEB),
        patch(CODE + 1, built(CODE + 1), 0x90),
    ];
    let mut bytes = image().build();

    assert_eq!(
        apply(&mut bytes, &patches),
        [
            PatchEffect::Refused(PatchRefusal::ByteMismatch { expected, found }),
            PatchEffect::Written
        ]
    );
    assert_eq!(bytes.get(CODE_OFFSET), Some(&found));
}

#[test]
fn overwriting_writes_over_a_mismatch_and_reports_the_byte_found() {
    let found = built(CODE);
    let patches = [patch(CODE, found.wrapping_add(1), 0xEB)];
    let mut bytes = image().build();

    let effects = run(
        &mut bytes,
        &patches,
        PatchDirection::Apply,
        MismatchPolicy::Overwrite,
    );

    assert_eq!(effects, [PatchEffect::Overwritten { found }]);
    assert_eq!(bytes.get(CODE_OFFSET), Some(&0xEB));
}

#[test]
fn a_mismatch_on_a_relocated_byte_is_its_own_cause() {
    let table = relocation_block(0x1000, &[(10, 0x10)]);
    let mut bytes = image()
        .bytes_at(0x600, &table)
        .relocation_directory(0x2000, u32::try_from(table.len()).expect("a short table"))
        .build();
    let found = built(CODE + 0x10);
    let expected = found.wrapping_add(1);

    assert_eq!(
        apply(&mut bytes, &[patch(CODE + 0x10, expected, 0)]),
        [PatchEffect::Refused(PatchRefusal::RelocatedByteMismatch {
            expected,
            found
        })]
    );
}

#[test]
fn an_unmapped_address_is_refused_with_its_cause_and_the_others_still_run() {
    let truncated = image().length(0x580);
    let patches = [
        patch(0x1200, 0, 1),
        patch(0x2100, 0, 1),
        patch(0x1190, 0, 1),
        patch(CODE, built(CODE), 0x90),
    ];
    let mut bytes = truncated.build();

    let effects = apply(&mut bytes, &patches);

    let unmapped = |cause| PatchEffect::Refused(PatchRefusal::Unmapped(cause));
    assert_eq!(
        effects,
        [
            unmapped(UnmappedAddress::OutsideImage {
                address: Rva::new(0x1200)
            }),
            unmapped(UnmappedAddress::PastEndOfFile {
                address: Rva::new(0x2100),
                offset: FileOffset::new(0x700),
                length: 0x580,
            }),
            unmapped(UnmappedAddress::PastEndOfFile {
                address: Rva::new(0x1190),
                offset: FileOffset::new(0x590),
                length: 0x580,
            }),
            PatchEffect::Written,
        ]
    );
}

#[test]
fn a_zero_filled_address_is_refused_as_such() {
    let mut bytes = image().build();

    assert_eq!(
        apply(&mut bytes, &[patch(0x2400, 0, 1)]),
        [PatchEffect::Refused(PatchRefusal::Unmapped(
            UnmappedAddress::ZeroFilled {
                address: Rva::new(0x2400)
            }
        ))]
    );
}

#[test]
fn refuses_to_patch_what_is_not_a_pe_file() {
    let mut bytes = b"plain text".to_vec();

    let refused = patch_image(
        &mut bytes,
        &[patch(0, b'p', b'P')],
        PatchDirection::Apply,
        MismatchPolicy::Overwrite,
    );

    assert!(matches!(refused, Err(ImageError::NotPe(_))));
    assert_eq!(bytes, b"plain text");
}

#[test]
fn compares_differences_with_and_without_an_address() {
    let original = image().certificate(0x800, 4).length(0x804).build();
    let mut modified = original.clone();
    for offset in [0x40, 0x400, 0x801] {
        let byte = modified.get_mut(offset).expect("inside the file");
        *byte = byte.wrapping_add(1);
    }

    let comparison = compare_images(&original, &modified).expect("two images");

    let patches: Vec<u64> = comparison
        .patches()
        .iter()
        .map(|patch| patch.address().get())
        .collect();
    let unaddressed: Vec<u64> = comparison
        .unaddressed()
        .iter()
        .map(|difference| difference.offset().get())
        .collect();
    assert_eq!(patches, [0x40, CODE]);
    assert_eq!(unaddressed, [0x801]);
    assert_eq!(comparison.unaddressed()[0].original(), pattern(0x801));
    assert_eq!(comparison.unaddressed()[0].modified(), pattern(0x801) + 1);
}

#[test]
fn refuses_to_compare_files_of_different_lengths_or_a_non_image() {
    let original = image().build();

    assert!(matches!(
        compare_images(&original, &original[1..]),
        Err(CompareError::DifferentLengths { .. })
    ));
    assert!(matches!(
        compare_images(b"text", b"test"),
        Err(CompareError::Original(ImageError::NotPe(_)))
    ));
}

/// Patches of the code section, each expecting what the previous ones leave.
fn consistent_patches() -> impl Strategy<Value = Vec<BytePatch>> {
    vec((0..CODE_SIZE, any::<u8>()), 0..64).prop_map(|writes| {
        let mut bytes = image().build();
        writes
            .into_iter()
            .map(|(distance, replacement)| {
                let offset = CODE_OFFSET + usize::try_from(distance).expect("a small distance");
                let byte = bytes.get_mut(offset).expect("inside the section");
                let original = std::mem::replace(byte, replacement);
                patch(CODE + distance, original, replacement)
            })
            .collect()
    })
}

proptest! {
    #[test]
    fn applying_repeating_and_reverting_any_consistent_patches(patches in consistent_patches()) {
        let original = image().build();
        let mut bytes = original.clone();

        apply(&mut bytes, &patches);
        let after_first_run = bytes.clone();
        let repeated = apply(&mut bytes, &patches);
        let refused = repeated.iter().any(|effect| matches!(effect, PatchEffect::Refused(_)));
        prop_assert!(!refused, "{:?}", repeated);
        prop_assert_eq!(&bytes, &after_first_run);
        revert(&mut bytes, &patches);
        prop_assert_eq!(&bytes, &original);
    }

    #[test]
    fn comparing_gives_back_the_applied_patches(
        changes in vec((0..CODE_SIZE, 1_u8..), 0..64)
    ) {
        let original = image().build();
        let mut seen = BTreeSet::new();
        let mut patches: Vec<BytePatch> = changes
            .into_iter()
            .filter(|(distance, _)| seen.insert(*distance))
            .map(|(distance, delta)| {
                let found = built(CODE + distance);
                patch(CODE + distance, found, found.wrapping_add(delta))
            })
            .collect();
        let mut modified = original.clone();
        apply(&mut modified, &patches);

        let comparison = compare_images(&original, &modified).expect("two images");

        patches.sort_by_key(BytePatch::address);
        prop_assert_eq!(comparison.patches(), patches.as_slice());
        prop_assert!(comparison.unaddressed().is_empty());
        let layout = ImageLayout::parse(&original).expect("a PE file");
        for found in comparison.patches() {
            prop_assert!(layout.offset_of(found.address()).is_ok());
        }
    }
}
