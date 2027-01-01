//! `show`: listing of a patch file.

#![cfg(test)]

mod common;

use common::{Folder, standard_error, standard_output};

#[test]
fn lists_the_patches_of_each_module() {
    let folder = Folder::new();
    folder.write("a.1337", ">app.exe\n1000:74->EB\n1004:5->0\n>lib.dll\n");

    let assert = folder.run(&["show", "a.1337"]).success();

    assert_eq!(
        standard_output(&assert),
        "app.exe: 2 patches\n  00001000  74 -> EB\n  00001004  05 -> 00\nlib.dll: 0 patches\n"
    );
}

#[test]
fn a_malformed_file_exits_with_1_and_gives_the_line_and_the_cause() {
    let folder = Folder::new();
    folder.write("a.1337", ">app.exe\n1000:74->EBx\n");

    let assert = folder.run(&["show", "a.1337"]).code(1);

    let error = standard_error(&assert);
    assert!(
        error.contains(
            "error: cannot read the patch file a.1337: line 2: text follows the replacement byte"
        ),
        "{error}"
    );
    assert_eq!(standard_output(&assert), "");
}

#[test]
fn an_absent_file_exits_with_1() {
    let folder = Folder::new();

    let assert = folder.run(&["show", "absent.1337"]).code(1);

    assert!(standard_error(&assert).contains("cannot open the patch file absent.1337"));
}

#[test]
fn reads_a_line_longer_than_the_library_accepts_from_a_stream() {
    let folder = Folder::new();
    folder.write("a.1337", format!(">a\n{}1000:74->EB\n", "0".repeat(5000)));

    folder.run(&["show", "a.1337"]).success();
}

#[test]
fn a_missing_argument_exits_with_2() {
    Folder::new().run(&["show"]).code(2);
}
