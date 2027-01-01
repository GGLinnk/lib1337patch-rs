//! `revert`: the original bytes come back from the same patch file.

#![cfg(test)]

mod common;

use common::{Folder, assert_claims_no_write, built, image, line, standard_error, standard_output};

/// A folder with `app.exe` and `a.1337`, which changes one byte twice and another once.
fn folder() -> Folder {
    let folder = Folder::new();
    folder.write("app.exe", image().build());
    folder.write(
        "a.1337",
        format!(">app.exe\n{}1000:EB->CC\n{}", line(0, 0xEB), line(1, 0x90)),
    );
    folder
}

#[test]
fn gives_back_the_original_file_byte_for_byte() {
    let folder = folder();
    folder.run(&["apply", "a.1337", "app.exe"]).success();

    let assert = folder.run(&["revert", "a.1337", "app.exe"]).success();

    assert_eq!(folder.read("app.exe"), image().build());
    let output = standard_output(&assert);
    assert!(
        output.contains("3 restorable, 0 already original, 0 skipped, 0 refused"),
        "{output}"
    );
}

#[test]
fn reverting_an_original_file_changes_nothing() {
    let folder = folder();

    let assert = folder.run(&["revert", "a.1337", "app.exe"]).success();

    assert_eq!(folder.read("app.exe"), image().build());
    assert_eq!(folder.entries(), ["a.1337", "app.exe"]);
    assert!(standard_output(&assert).contains("0 restorable, 3 already original"));
}

#[test]
fn refuses_a_byte_that_is_neither_patched_nor_original() {
    let folder = folder();
    let other = built(1).wrapping_add(1);
    folder.write("a.1337", format!(">app.exe\n1001:00->{other:02X}\n"));

    let assert = folder.run(&["revert", "a.1337", "app.exe"]).code(3);

    assert_eq!(folder.entries(), ["a.1337", "app.exe"]);
    assert!(standard_error(&assert).contains("nothing was written"));
    assert_claims_no_write(&standard_output(&assert));
}

#[test]
fn warns_that_the_signature_of_a_signed_binary_may_not_come_back() {
    let folder = folder();
    folder.write(
        "app.exe",
        image().certificate(0x800, 8).length(0x808).build(),
    );
    folder.run(&["apply", "a.1337", "app.exe"]).success();

    let assert = folder.run(&["revert", "a.1337", "app.exe"]).success();

    assert!(standard_error(&assert).contains("valid only if the restored bytes"));
}
