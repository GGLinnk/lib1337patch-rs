//! `check`: verdict of each patch on a binary, without writing.

#![cfg(test)]

mod common;

use common::{Folder, built, image, line, standard_error, standard_output};

#[test]
fn says_of_each_patch_whether_it_is_applicable_or_present() {
    let folder = Folder::new();
    let original = image().build();
    folder.write("app.exe", &original);
    folder.write(
        "a.1337",
        format!(">app.exe\n{}{}", line(0, 0xEB), line(1, built(1))),
    );

    let assert = folder.run(&["check", "a.1337", "app.exe"]).success();

    let output = standard_output(&assert);
    assert!(output.contains("-> EB  applicable"), "{output}");
    assert!(
        output.ends_with("1 applicable, 1 present, 0 refused\n"),
        "{output}"
    );
    assert_eq!(folder.read("app.exe"), original);
    assert_eq!(folder.entries(), ["a.1337", "app.exe"]);
}

#[test]
fn exits_with_3_on_a_refused_patch_and_names_each_cause() {
    let folder = Folder::new();
    folder.write("app.exe", image().build());
    let mismatch = built(0).wrapping_add(1);
    folder.write(
        "a.1337",
        format!(">app.exe\n1000:{mismatch:02X}->00\n1200:00->01\n2400:00->01\n"),
    );

    let assert = folder.run(&["check", "a.1337", "app.exe"]).code(3);

    let output = standard_output(&assert);
    for cause in [
        format!("refused: found {:02X}, expected {mismatch:02X}", built(0)),
        "refused: no byte of the file to patch: the address 0x1200 is outside the image".to_owned(),
        "the address 0x2400 is zero-filled in memory".to_owned(),
        "0 applicable, 0 present, 3 refused".to_owned(),
    ] {
        assert!(output.contains(&cause), "{cause}\nin\n{output}");
    }
}

#[test]
fn warns_when_the_only_module_is_not_named_after_the_binary() {
    let folder = Folder::new();
    folder.write("renamed.exe", image().build());
    folder.write("a.1337", format!(">app.exe\n{}", line(0, 0xEB)));

    let assert = folder.run(&["check", "a.1337", "renamed.exe"]).success();

    let error = standard_error(&assert);
    assert!(
        error.contains("warning: renamed.exe is not named after the module app.exe"),
        "{error}"
    );
}

#[test]
fn exits_with_1_when_no_module_can_be_chosen_and_lists_them() {
    let folder = Folder::new();
    folder.write("renamed.exe", image().build());
    folder.write("a.1337", ">app.exe\n>lib.dll\n");

    let assert = folder.run(&["check", "a.1337", "renamed.exe"]).code(1);

    assert!(standard_error(&assert).contains("choose with --module among: app.exe, lib.dll"));
}

#[test]
fn a_binary_that_is_not_a_pe_file_exits_with_1() {
    let folder = Folder::new();
    folder.write("app.exe", "not a binary");
    folder.write("a.1337", ">app.exe\n");

    let assert = folder.run(&["check", "a.1337", "app.exe"]).code(1);

    assert!(standard_error(&assert).contains("cannot map the addresses of app.exe: not a PE file"));
}

#[test]
fn a_flag_wins_over_its_variable_and_a_positional_may_come_from_one() {
    let folder = Folder::new();
    folder.write("app.exe", image().build());
    folder.write(
        "a.1337",
        format!(">lib.dll\n1200:00->01\n>app.exe\n{}", line(0, 0xEB)),
    );

    let by_variables = folder
        .tool()
        .args(["check"])
        .env("PATCH1337_PATCH_FILE", "a.1337")
        .env("PATCH1337_BINARY", "app.exe")
        .env("PATCH1337_MODULE", "lib.dll")
        .assert()
        .code(3);
    let by_flag = folder
        .tool()
        .args(["check", "a.1337", "app.exe", "--module", "app.exe"])
        .env("PATCH1337_MODULE", "lib.dll")
        .env("PATCH1337_BINARY", "absent.exe")
        .assert()
        .success();

    let announced = standard_error(&by_variables);
    assert!(
        announced.contains(
            "arguments from the command line and \
             PATCH1337_PATCH_FILE, PATCH1337_BINARY, PATCH1337_MODULE"
        ),
        "{announced}"
    );
    assert!(standard_output(&by_flag).contains("1 applicable"));
}
