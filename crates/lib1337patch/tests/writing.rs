//! The written form, and its return to the same file.

#![cfg(test)]

mod common;

use lib1337patch::{
    AddressWidth, BytePatch, ModuleName, ModulePatches, PatchFile, Rva, WriteError,
};
use proptest::prelude::*;

fn file_with_patch_at(address: u64) -> PatchFile {
    let mut module = ModulePatches::new(ModuleName::new("app.exe").expect("valid name"));
    module.push(
        BytePatch::at(Rva::new(address))
            .original(0x74)
            .replacement(0xEB),
    );
    PatchFile::new(module)
}

fn written(file: &PatchFile, width: AddressWidth) -> Vec<u8> {
    let mut output = Vec::new();
    file.write_to(&mut output, width)
        .expect("every address fits");
    output
}

#[test]
fn writes_the_lines_x64dbg_exports() {
    let mut file = file_with_patch_at(0x1abc);
    let mut other = ModulePatches::new(ModuleName::new("other.dll").expect("valid name"));
    other.push(BytePatch::at(Rva::new(5)).original(0x0A).replacement(0));
    file.push(other);

    assert_eq!(
        written(&file, AddressWidth::Bits32),
        b">app.exe\n00001ABC:74->EB\n>other.dll\n00000005:0A->00\n"
    );
    assert_eq!(
        written(&file, AddressWidth::Bits64),
        b">app.exe\n0000000000001ABC:74->EB\n>other.dll\n0000000000000005:0A->00\n"
    );
    assert_eq!(
        file.to_string().into_bytes(),
        written(&file, AddressWidth::Bits64)
    );
}

#[test]
fn refuses_an_address_a_32_bit_x64dbg_would_wrap() {
    let file = file_with_patch_at(0x1_0000_1000);
    let mut output = Vec::new();

    let refused = file.write_to(&mut output, AddressWidth::Bits32);

    assert!(
        matches!(
            refused,
            Err(WriteError::AddressTooWide { address, .. }) if address == Rva::new(0x1_0000_1000)
        ),
        "{refused:?}"
    );
    assert_eq!(output, [] as [u8; 0]);
}

#[test]
fn reports_a_failing_output() {
    let mut full: [u8; 4] = [0; 4];

    let refused = file_with_patch_at(1).write_to(full.as_mut_slice(), AddressWidth::Bits64);

    assert!(matches!(refused, Err(WriteError::Output(_))), "{refused:?}");
}

proptest! {
    #[test]
    fn a_file_written_in_64_bits_reads_back_equal(
        file in common::patch_file(common::wide_address())
    ) {
        let output = written(&file, AddressWidth::Bits64);

        prop_assert_eq!(PatchFile::from_reader(output.as_slice()).ok(), Some(file.clone()));
        prop_assert_eq!(file.to_string().parse::<PatchFile>(), Ok(file));
    }

    #[test]
    fn a_file_written_in_32_bits_reads_back_equal(
        file in common::patch_file(common::narrow_address())
    ) {
        let output = written(&file, AddressWidth::Bits32);

        prop_assert_eq!(PatchFile::from_reader(output.as_slice()).ok(), Some(file));
    }
}
