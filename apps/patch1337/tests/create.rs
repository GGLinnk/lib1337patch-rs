//! `create`: a patch file from an original and its modified copy.

#![cfg(test)]

mod common;

use common::{CODE_OFFSET, Folder, built, image, standard_error, standard_output};
use pe_fixtures::{ImageKind, PeImage, Section};

/// The image with two code bytes changed.
fn modified() -> Vec<u8> {
    image()
        .bytes_at(CODE_OFFSET, &[!built(0)])
        .bytes_at(CODE_OFFSET + 0x10, &[!built(0x10)])
        .build()
}

/// The patch file that states those two changes, for a module named `name`.
fn expected(name: &str) -> String {
    format!(
        ">{name}\n0000000000001000:{:02X}->{:02X}\n0000000000001010:{:02X}->{:02X}\n",
        built(0),
        !built(0),
        built(0x10),
        !built(0x10)
    )
}

fn folder() -> Folder {
    let folder = Folder::new();
    folder.write("app.exe", image().build());
    folder.write("new.exe", modified());
    folder
}

#[test]
fn states_each_change_under_the_name_of_the_original() {
    let folder = folder();

    let assert = folder.run(&["create", "app.exe", "new.exe"]).success();

    assert_eq!(standard_output(&assert), expected("app.exe"));
    assert_eq!(folder.entries(), ["app.exe", "new.exe"]);
}

#[test]
fn the_created_file_applied_to_the_original_gives_the_modified_file() {
    let folder = folder();

    folder
        .run(&["create", "app.exe", "new.exe", "--output", "a.1337"])
        .success();
    folder.run(&["apply", "a.1337", "app.exe"]).success();

    assert_eq!(folder.read("app.exe"), modified());
}

#[test]
fn writes_the_module_name_given() {
    let assert = folder()
        .run(&["create", "app.exe", "new.exe", "--module", "target.dll"])
        .success();

    assert_eq!(standard_output(&assert), expected("target.dll"));
}

#[test]
fn writes_8_digits_for_a_32_bit_binary() {
    let folder = Folder::new();
    let original = PeImage::new(ImageKind::Pe32).section(
        Section::at(0x1000)
            .virtual_size(0x100)
            .raw_pointer(0x400)
            .raw_size(0x200),
    );
    folder.write("a.dll", original.build());
    folder.write(
        "b.dll",
        original.bytes_at(CODE_OFFSET, &[!built(0)]).build(),
    );

    let assert = folder.run(&["create", "a.dll", "b.dll"]).success();

    assert!(standard_output(&assert).starts_with(">a.dll\n00001000:"));
}

#[test]
fn a_difference_without_an_address_exits_with_3_and_writes_nothing() {
    let folder = folder();
    folder.write("app.exe", image().length(0x810).build());
    folder.write(
        "new.exe",
        image()
            .length(0x810)
            .bytes_at(0x805, &[0])
            .bytes_at(CODE_OFFSET, &[!built(0)])
            .build(),
    );

    let assert = folder
        .run(&["create", "app.exe", "new.exe", "--output", "a.1337"])
        .code(3);

    let error = standard_error(&assert);
    assert!(
        error.contains("no address loads the byte at offset 0x805"),
        "{error}"
    );
    assert!(error.contains("1 difference has no address, nothing was written"));
    assert_eq!(folder.entries(), ["app.exe", "new.exe"]);

    let skipped = folder
        .run(&["create", "app.exe", "new.exe", "--on-unmapped", "skip"])
        .success();

    assert!(standard_output(&skipped).contains("0000000000001000:"));
    assert!(standard_error(&skipped).contains("offset 0x805"));
}

#[test]
fn identical_files_give_a_module_without_patch_and_a_warning() {
    let folder = folder();

    let assert = folder.run(&["create", "app.exe", "app.exe"]).success();

    assert_eq!(standard_output(&assert), ">app.exe\n");
    assert!(standard_error(&assert).contains("differ at no address"));
}

#[test]
fn files_of_different_lengths_exit_with_1() {
    let folder = folder();
    folder.write("new.exe", image().length(0x900).build());

    let assert = folder.run(&["create", "app.exe", "new.exe"]).code(1);

    let error = standard_error(&assert);
    assert!(
        error.contains("cannot compare app.exe with new.exe: the original holds 2048 bytes"),
        "{error}"
    );
}

#[cfg(unix)]
#[test]
fn a_replaced_patch_file_keeps_its_permissions() {
    use std::os::unix::fs::PermissionsExt;

    let folder = folder();
    folder.write("a.1337", "previous");
    let private = std::fs::Permissions::from_mode(0o600);
    std::fs::set_permissions(folder.path("a.1337"), private).expect("permissions");

    folder
        .run(&["create", "app.exe", "new.exe", "--output", "a.1337"])
        .success();

    let metadata = std::fs::metadata(folder.path("a.1337")).expect("metadata");
    assert_eq!(metadata.permissions().mode() & 0o777, 0o600);
}

#[test]
fn keeps_the_replaced_patch_file_in_a_backup() {
    let folder = folder();
    folder.write("a.1337", "previous");

    folder
        .run(&["create", "app.exe", "new.exe", "--output", "a.1337"])
        .success();

    assert_eq!(folder.read("a.1337"), expected("app.exe").as_bytes());
    assert_eq!(folder.read("a.1337.bak"), b"previous");
}
