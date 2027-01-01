//! The address mapping, on the header, sections, padding, gaps and malformed files.

#![cfg(test)]

use lib1337patch::{
    AddressWidth, FileOffset, ImageError, ImageLayout, RelocationTableError, Rva, UnmappedAddress,
};
use pe_fixtures::{ImageKind, PeImage, Section, relocation_block};
use proptest::prelude::*;

/// A code section with raw padding, then a data section with a zero-filled tail.
fn image(kind: ImageKind) -> PeImage {
    PeImage::new(kind)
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

fn layout(image: &PeImage) -> ImageLayout {
    ImageLayout::parse(&image.build()).expect("a PE file")
}

fn offset(layout: &ImageLayout, address: u64) -> Result<u64, UnmappedAddress> {
    layout.offset_of(Rva::new(address)).map(FileOffset::get)
}

fn outside(address: u64) -> UnmappedAddress {
    UnmappedAddress::OutsideImage {
        address: Rva::new(address),
    }
}

fn zero_filled(address: u64) -> UnmappedAddress {
    UnmappedAddress::ZeroFilled {
        address: Rva::new(address),
    }
}

#[test]
fn states_the_address_width_of_32_and_64_bit_images() {
    assert_eq!(
        layout(&image(ImageKind::Pe32)).address_width(),
        AddressWidth::Bits32
    );
    assert_eq!(
        layout(&image(ImageKind::Pe32Plus)).address_width(),
        AddressWidth::Bits64
    );
}

#[test]
fn maps_the_header_at_its_own_address_up_to_its_size() {
    let layout = layout(&image(ImageKind::Pe32));

    assert_eq!(offset(&layout, 0), Ok(0));
    assert_eq!(offset(&layout, 0x3FF), Ok(0x3FF));
    assert_eq!(offset(&layout, 0x400), Err(outside(0x400)));
    assert_eq!(offset(&layout, 0xFFF), Err(outside(0xFFF)));
}

#[test]
fn maps_a_section_and_its_raw_padding() {
    let layout = layout(&image(ImageKind::Pe32));

    assert_eq!(offset(&layout, 0x1000), Ok(0x400));
    assert_eq!(offset(&layout, 0x10FF), Ok(0x4FF));
    assert_eq!(offset(&layout, 0x1100), Ok(0x500), "padding is in the file");
    assert_eq!(offset(&layout, 0x11FF), Ok(0x5FF));
}

#[test]
fn gives_no_offset_between_and_after_sections() {
    let layout = layout(&image(ImageKind::Pe32));

    assert_eq!(offset(&layout, 0x1200), Err(outside(0x1200)));
    assert_eq!(offset(&layout, 0x1FFF), Err(outside(0x1FFF)));
    assert_eq!(offset(&layout, 0x3800), Err(outside(0x3800)));
}

#[test]
fn gives_no_offset_to_a_zero_filled_tail() {
    let layout = layout(&image(ImageKind::Pe32));

    assert_eq!(offset(&layout, 0x2000), Ok(0x600));
    assert_eq!(offset(&layout, 0x2200), Err(zero_filled(0x2200)));
    assert_eq!(offset(&layout, 0x37FF), Err(zero_filled(0x37FF)));
}

#[test]
fn an_address_above_32_bits_is_outside_a_64_bit_image() {
    let layout = layout(&image(ImageKind::Pe32Plus));

    assert_eq!(offset(&layout, 0x1_0000_1000), Err(outside(0x1_0000_1000)));
    assert_eq!(offset(&layout, u64::MAX), Err(outside(u64::MAX)));
}

#[test]
fn a_section_stops_where_the_next_one_starts() {
    let image = PeImage::new(ImageKind::Pe32)
        .section(
            Section::at(0x1000)
                .virtual_size(0x3000)
                .raw_pointer(0x400)
                .raw_size(0x200),
        )
        .section(
            Section::at(0x2000)
                .virtual_size(0x100)
                .raw_pointer(0x600)
                .raw_size(0x200),
        );
    let layout = layout(&image);

    assert_eq!(offset(&layout, 0x1FFF), Err(zero_filled(0x1FFF)));
    assert_eq!(offset(&layout, 0x2000), Ok(0x600));
}

#[test]
fn rounds_a_misaligned_raw_pointer_down_to_512() {
    let image = PeImage::new(ImageKind::Pe32).section(
        Section::at(0x1000)
            .virtual_size(0x200)
            .raw_pointer(0x5FF)
            .raw_size(0x200),
    );

    assert_eq!(offset(&layout(&image), 0x1000), Ok(0x400));
}

/// One section whose data is said to start at `raw_pointer`.
fn image_with_raw_pointer(raw_pointer: u32) -> PeImage {
    PeImage::new(ImageKind::Pe32).section(
        Section::at(0x1000)
            .virtual_size(0x200)
            .raw_pointer(raw_pointer)
            .raw_size(0x200),
    )
}

/// The loader reads nothing for a null pointer, and fills the section with zeros.
#[test]
fn a_section_with_a_null_raw_pointer_has_no_byte_in_the_file() {
    let layout = layout(&image_with_raw_pointer(0));

    assert_eq!(offset(&layout, 0x1000), Err(zero_filled(0x1000)));
    assert_eq!(offset(&layout, 0x101C), Err(zero_filled(0x101C)));
    assert_eq!(
        layout.address_of(FileOffset::new(0x1C)),
        Some(Rva::new(0x1C))
    );
}

#[test]
fn a_raw_pointer_below_512_reads_from_the_start_of_the_file() {
    let layout = layout(&image_with_raw_pointer(0x10));

    assert_eq!(offset(&layout, 0x101C), Ok(0x1C));
}

/// The loader maps no page past the image size, rounded up to the section alignment.
#[test]
fn the_last_section_stops_at_the_end_of_the_image() {
    let image = PeImage::new(ImageKind::Pe32)
        .section(
            Section::at(0x1000)
                .virtual_size(0x84)
                .raw_pointer(0x400)
                .raw_size(0x3000),
        )
        .image_size(0x1084);
    let layout = layout(&image);

    assert_eq!(offset(&layout, 0x1FFF), Ok(0x13FF));
    assert_eq!(offset(&layout, 0x2000), Err(outside(0x2000)));
    assert_eq!(layout.address_of(FileOffset::new(0x1400)), None);
}

#[test]
fn maps_a_low_alignment_image_flat() {
    let image = PeImage::new(ImageKind::Pe32)
        .section_alignment(0x200)
        .file_alignment(0x200)
        .section(
            Section::at(0x400)
                .virtual_size(0x200)
                .raw_pointer(0x600)
                .raw_size(0x200),
        );
    assert_eq!(image.build().len(), 0x800);
    let layout = layout(&image);

    assert_eq!(offset(&layout, 0x400), Ok(0x400));
    assert_eq!(offset(&layout, 0x5FF), Ok(0x5FF));
    assert_eq!(
        offset(&layout, 0x600),
        Err(outside(0x600)),
        "past the image size"
    );
}

#[test]
fn names_a_truncated_file_as_its_own_cause() {
    let layout = layout(&image(ImageKind::Pe32).length(0x500));

    assert_eq!(offset(&layout, 0x10FF), Ok(0x4FF));
    assert_eq!(
        offset(&layout, 0x1150),
        Err(UnmappedAddress::PastEndOfFile {
            address: Rva::new(0x1150),
            offset: FileOffset::new(0x550),
            length: 0x500,
        })
    );
}

#[test]
fn gives_the_address_of_each_loaded_offset() {
    let layout = layout(&image(ImageKind::Pe32).length(0x900));
    let address = |offset| layout.address_of(FileOffset::new(offset)).map(Rva::get);

    assert_eq!(address(0x40), Some(0x40));
    assert_eq!(address(0x400), Some(0x1000));
    assert_eq!(address(0x550), Some(0x1150));
    assert_eq!(address(0x600), Some(0x2000));
    assert_eq!(address(0x800), None, "appended data is not loaded");
    assert_eq!(address(0x900), None, "no byte past the end");
}

#[test]
fn detects_a_signature() {
    let unsigned = image(ImageKind::Pe32Plus);
    let signed = image(ImageKind::Pe32Plus)
        .certificate(0x800, 0x100)
        .length(0x900);

    assert!(!layout(&unsigned).is_signed());
    assert!(layout(&signed).is_signed());
}

#[test]
fn knows_the_addresses_a_relocation_covers() {
    let table = relocation_block(0x1000, &[(10, 0x20)]);
    let image = image(ImageKind::Pe32Plus)
        .bytes_at(0x600, &table)
        .relocation_directory(0x2000, u32::try_from(table.len()).expect("a short table"));
    let layout = layout(&image);

    assert!(layout.is_relocated(Rva::new(0x1020)));
    assert!(layout.is_relocated(Rva::new(0x1027)));
    assert!(!layout.is_relocated(Rva::new(0x1028)));
    assert!(layout.relocation_fault().is_none());
}

#[test]
fn keeps_mapping_when_the_relocation_table_cannot_be_read() {
    let unmapped = layout(&image(ImageKind::Pe32).relocation_directory(0x9000, 0x10));
    let truncated = layout(&image(ImageKind::Pe32).relocation_directory(0x2000, 0x1000));
    let malformed = layout(
        &image(ImageKind::Pe32)
            .bytes_at(0x600, &[0, 0x10, 0, 0, 2, 0, 0, 0])
            .relocation_directory(0x2000, 8),
    );

    assert!(matches!(
        unmapped.relocation_fault(),
        Some(RelocationTableError::Unmapped(
            UnmappedAddress::OutsideImage { .. }
        ))
    ));
    assert!(matches!(
        truncated.relocation_fault(),
        Some(RelocationTableError::Truncated)
    ));
    assert!(matches!(
        malformed.relocation_fault(),
        Some(RelocationTableError::Malformed(_))
    ));
    assert_eq!(offset(&unmapped, 0x1000), Ok(0x400));
}

#[test]
fn refuses_bytes_that_are_not_a_pe_file() {
    let no_signature = image(ImageKind::Pe32).bytes_at(0x80, b"NE").build();

    for bytes in [&[][..], b"MZ", b"\x7FELF and more bytes", &no_signature] {
        assert!(
            matches!(ImageLayout::parse(bytes), Err(ImageError::NotPe(_))),
            "{:?}",
            bytes.get(..4)
        );
    }
}

#[test]
fn refuses_an_unsupported_kind_and_malformed_headers() {
    let rom = image(ImageKind::Pe32).bytes_at(0x98, &[0x07, 0x01]).build();
    let too_many_sections = image(ImageKind::Pe32).bytes_at(0x86, &[0xFF, 0xFF]).build();

    assert!(matches!(
        ImageLayout::parse(&rom),
        Err(ImageError::UnsupportedKind { magic: 0x0107 })
    ));
    assert!(matches!(
        ImageLayout::parse(&too_many_sections),
        Err(ImageError::MalformedHeaders(_))
    ));
}

proptest! {
    #[test]
    fn an_address_and_its_offset_agree_both_ways(address in 0_u64..0x4000) {
        let layout = layout(&image(ImageKind::Pe32Plus));

        if let Ok(offset) = layout.offset_of(Rva::new(address)) {
            prop_assert_eq!(layout.address_of(offset), Some(Rva::new(address)));
        }
    }

    #[test]
    fn any_bytes_after_a_pe_signature_give_a_layout_or_an_error(
        noise in proptest::collection::vec(any::<u8>(), 0..512),
        at in 0_usize..0x200,
    ) {
        let bytes = image(ImageKind::Pe32Plus).bytes_at(at, &noise).build();

        if let Ok(layout) = ImageLayout::parse(&bytes) {
            let _ = layout.offset_of(Rva::new(0x1000));
            let _ = layout.address_of(FileOffset::new(0x400));
        }
    }
}
