//! `apply`: what is written and what is refused.

#![cfg(test)]

mod common;

use std::fs;

use common::{
    CODE_OFFSET, assert_claims_no_write, built, folder, image, line, patched, standard_error,
    standard_output,
};

/// Time after which a run is taken to hang.
#[cfg(unix)]
const HANG_SECONDS: u64 = 10;

/// A patch file whose first byte is expected to be another one than the file holds.
fn mismatching() -> (u8, String) {
    let expected = built(0).wrapping_add(1);
    (
        expected,
        format!(">app.exe\n1000:{expected:02X}->EB\n{}", line(1, 0x90)),
    )
}

#[test]
fn patches_the_binary_in_place_after_backing_it_up() {
    let folder = folder();

    let assert = folder.run(&["apply", "a.1337", "app.exe"]).success();

    assert_eq!(folder.read("app.exe"), patched());
    assert_eq!(folder.read("app.exe.bak"), image().build());
    assert_eq!(folder.entries(), ["a.1337", "app.exe", "app.exe.bak"]);
    let output = standard_output(&assert);
    assert!(
        output.contains("2 applicable, 0 already present, 0 skipped, 0 refused"),
        "{output}"
    );
    assert!(output.contains("rewrote app.exe"), "{output}");
}

#[test]
fn a_flag_wins_over_its_variable_for_each_option_of_a_write() {
    let folder = folder();
    folder.write("a.1337", format!("{}1200:00->01\n", mismatching().1));
    folder.write("new.exe", "previous");

    folder
        .tool()
        .args(["apply", "a.1337", "app.exe"])
        .args(["--on-mismatch", "skip", "--on-unmapped", "skip"])
        .args(["--if-exists", "backup", "--output", "new.exe"])
        .env("PATCH1337_ON_MISMATCH", "refuse")
        .env("PATCH1337_ON_UNMAPPED", "refuse")
        .env("PATCH1337_IF_EXISTS", "refuse")
        .env("PATCH1337_OUTPUT", "other.exe")
        .assert()
        .success();

    assert_eq!(
        folder.read("new.exe"),
        image().bytes_at(CODE_OFFSET + 1, &[0x90]).build()
    );
    assert_eq!(folder.read("new.exe.bak"), b"previous");
    assert_eq!(
        folder.entries(),
        ["a.1337", "app.exe", "new.exe", "new.exe.bak"]
    );
}

#[test]
fn applying_twice_changes_nothing_and_makes_no_second_backup() {
    let folder = folder();
    folder.run(&["apply", "a.1337", "app.exe"]).success();

    let assert = folder.run(&["apply", "a.1337", "app.exe"]).success();

    assert_eq!(folder.read("app.exe"), patched());
    assert_eq!(folder.entries(), ["a.1337", "app.exe", "app.exe.bak"]);
    let output = standard_output(&assert);
    assert!(
        output.contains("0 applicable, 2 already present"),
        "{output}"
    );
    assert!(output.contains("left as it is"), "{output}");
}

#[test]
fn a_mismatch_exits_with_3_and_touches_nothing() {
    let folder = folder();
    let (expected, patches) = mismatching();
    folder.write("a.1337", patches);

    let assert = folder.run(&["apply", "a.1337", "app.exe"]).code(3);

    assert_eq!(folder.read("app.exe"), image().build());
    assert_eq!(folder.entries(), ["a.1337", "app.exe"]);
    let refusal = format!("refused: found {:02X}, expected {expected:02X}", built(0));
    assert!(standard_output(&assert).contains(&refusal));
    assert_claims_no_write(&standard_output(&assert));
    assert!(standard_error(&assert).contains("error: 1 patch refused, nothing was written"));
}

#[test]
fn skipping_mismatches_writes_the_other_patches_only() {
    let folder = folder();
    folder.write("a.1337", mismatching().1);

    let assert = folder
        .run(&["apply", "a.1337", "app.exe", "--on-mismatch", "skip"])
        .success();

    assert_eq!(
        folder.read("app.exe"),
        image().bytes_at(CODE_OFFSET + 1, &[0x90]).build()
    );
    assert!(standard_output(&assert).contains("skipped: found"));
}

#[test]
fn overwriting_mismatches_writes_over_them() {
    let folder = folder();
    folder.write("a.1337", mismatching().1);

    let assert = folder
        .run(&["apply", "a.1337", "app.exe", "--on-mismatch", "overwrite"])
        .success();

    assert_eq!(folder.read("app.exe"), patched());
    let report = format!("applicable, over {:02X}", built(0));
    assert!(standard_output(&assert).contains(&report));
}

#[test]
fn an_unmapped_address_exits_with_3_and_names_its_cause() {
    let folder = folder();
    folder.write("app.exe", image().length(0x580).build());

    for (address, cause) in [
        ("1200", "the address 0x1200 is outside the image"),
        ("2400", "the address 0x2400 is zero-filled in memory"),
        (
            "2000",
            "the address 0x2000 maps to offset 0x600, past a file of 1408 bytes",
        ),
    ] {
        folder.write(
            "a.1337",
            format!(">app.exe\n{address}:00->01\n{}", line(0, 0xEB)),
        );

        let assert = folder.run(&["apply", "a.1337", "app.exe"]).code(3);

        let output = standard_output(&assert);
        assert!(output.contains(cause), "{cause}\n{output}");
        assert_eq!(folder.read("app.exe"), image().length(0x580).build());
        assert_eq!(folder.entries(), ["a.1337", "app.exe"]);
    }
}

#[test]
fn skipping_unmapped_addresses_writes_the_other_patches() {
    let folder = folder();
    folder.write(
        "a.1337",
        format!(">app.exe\n1200:00->01\n{}", line(0, 0xEB)),
    );

    folder
        .run(&["apply", "a.1337", "app.exe", "--on-unmapped", "skip"])
        .success();

    assert_eq!(
        folder.read("app.exe"),
        image().bytes_at(CODE_OFFSET, &[0xEB]).build()
    );
}

#[test]
fn writes_another_file_and_leaves_the_binary() {
    let folder = folder();

    folder
        .run(&["apply", "a.1337", "app.exe", "--output", "new.exe"])
        .success();

    assert_eq!(folder.read("app.exe"), image().build());
    assert_eq!(folder.read("new.exe"), patched());
    assert_eq!(folder.entries(), ["a.1337", "app.exe", "new.exe"]);
}

/// A name of 252 bytes leaves no room for `.bak` within the 255 a file system allows.
#[test]
fn names_the_backup_it_could_not_write() {
    let name = format!("{}.exe", "a".repeat(248));
    let folder = folder();
    folder.write(&name, image().build());

    let assert = folder.run(&["apply", "a.1337", &name]).code(1);

    let error = standard_error(&assert);
    assert!(
        error.contains(&format!("cannot write the backup {name}.bak")),
        "{error}"
    );
    assert_eq!(folder.read(&name), image().build());
    assert_eq!(folder.entries(), ["a.1337", name.as_str(), "app.exe"]);
}

#[test]
fn refuses_to_replace_the_binary_on_request() {
    let folder = folder();

    folder
        .run(&["apply", "a.1337", "app.exe", "--if-exists", "refuse"])
        .code(1);

    assert_eq!(folder.read("app.exe"), image().build());
    assert_eq!(folder.entries(), ["a.1337", "app.exe"]);
}

#[test]
fn warns_that_a_signed_binary_loses_its_signature() {
    let folder = folder();
    folder.write(
        "app.exe",
        image().certificate(0x800, 8).length(0x808).build(),
    );

    let assert = folder.run(&["apply", "a.1337", "app.exe"]).success();

    let error = standard_error(&assert);
    assert!(
        error.contains("warning: app.exe is signed, and its signature is no longer valid"),
        "{error}"
    );
}

#[test]
fn a_run_that_fails_to_write_claims_nothing() {
    let folder = folder();
    folder.write(
        "app.exe",
        image().certificate(0x800, 8).length(0x808).build(),
    );
    fs::create_dir(folder.path("taken")).expect("a folder");

    let assert = folder
        .run(&[
            "apply",
            "a.1337",
            "app.exe",
            "--output",
            "taken",
            "--if-exists",
            "overwrite",
        ])
        .code(1);

    assert_claims_no_write(&standard_output(&assert));
    assert_claims_no_write(&standard_error(&assert));
}

#[test]
fn refuses_a_folder_as_destination() {
    let folder = folder();
    fs::create_dir(folder.path("taken")).expect("a folder");

    let assert = folder
        .run(&["apply", "a.1337", "app.exe", "--output", "taken"])
        .code(1);

    assert!(standard_error(&assert).contains("taken is a folder"));
    assert_eq!(folder.entries(), ["a.1337", "app.exe", "taken"]);
}

/// A pipe nobody reads would block a run that opens it.
#[cfg(unix)]
#[test]
fn refuses_a_named_pipe_as_output_without_opening_it() {
    use std::os::unix::fs::FileTypeExt;

    let folder = folder();
    let pipe = folder.path("pipe");
    let made = std::process::Command::new("mkfifo")
        .arg(&pipe)
        .status()
        .expect("mkfifo runs");
    assert!(made.success());

    let assert = folder
        .tool()
        .args(["apply", "a.1337", "app.exe", "--output", "pipe"])
        .timeout(std::time::Duration::from_secs(HANG_SECONDS))
        .assert()
        .code(1);

    assert!(standard_error(&assert).contains("pipe is not a regular file"));
    assert!(fs::metadata(&pipe).expect("metadata").file_type().is_fifo());
    assert_eq!(folder.entries(), ["a.1337", "app.exe", "pipe"]);
}
