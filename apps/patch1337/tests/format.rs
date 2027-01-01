//! `format`: the rewritten form, and what happens to the file it replaces.

#![cfg(test)]

mod common;

use std::fs;

use common::{Folder, standard_error, standard_output};

/// A hand-edited file and the two forms x64dbg exports of it.
const EDITED: &str = "  >app.exe  \r\n0x1a : 7 4 -> eb\r\n\r\n";
const NARROW: &str = ">app.exe\n0000001A:74->EB\n";
const WIDE: &str = ">app.exe\n000000000000001A:74->EB\n";

/// Time after which a run is taken to hang.
const HANG: std::time::Duration = std::time::Duration::from_secs(10);

#[cfg(test)]
fn folder() -> Folder {
    let folder = Folder::new();
    folder.write("a.1337", EDITED);
    folder
}

#[test]
fn writes_the_64_bit_form_to_standard_output_by_default() {
    let folder = folder();

    let assert = folder.run(&["format", "a.1337"]).success();

    assert_eq!(standard_output(&assert), WIDE);
    assert_eq!(folder.entries(), ["a.1337"]);
}

#[test]
fn writes_the_32_bit_form_on_request() {
    let assert = folder()
        .run(&["format", "a.1337", "--address-width", "32"])
        .success();

    assert_eq!(standard_output(&assert), NARROW);
}

#[test]
fn an_address_over_the_width_exits_with_1_and_writes_nothing() {
    let folder = Folder::new();
    folder.write("a.1337", ">a\n100000000:0->1\n");

    let assert = folder
        .run(&[
            "format",
            "a.1337",
            "--address-width",
            "32",
            "--output",
            "b.1337",
        ])
        .code(1);

    let error = standard_error(&assert);
    assert!(
        error.contains("the address 0x100000000 does not fit 32 bits"),
        "{error}"
    );
    assert_eq!(folder.entries(), ["a.1337"]);
}

#[test]
fn the_width_flag_wins_over_its_variable() {
    let assert = folder()
        .tool()
        .args(["format", "a.1337", "--address-width", "32"])
        .env("PATCH1337_ADDRESS_WIDTH", "64")
        .assert()
        .success();

    assert_eq!(standard_output(&assert), NARROW);
}

#[test]
fn creates_a_new_file() {
    let folder = folder();

    let assert = folder
        .run(&["format", "a.1337", "--output", "b.1337"])
        .success();

    assert_eq!(folder.read("b.1337"), WIDE.as_bytes());
    assert!(standard_output(&assert).contains("wrote b.1337"));
}

#[test]
fn backs_up_a_replaced_file_under_a_name_never_taken() {
    let folder = folder();
    folder.write("a.1337.bak", "first backup");

    folder
        .run(&["format", "a.1337", "--output", "a.1337"])
        .success();

    assert_eq!(folder.read("a.1337"), WIDE.as_bytes());
    assert_eq!(folder.read("a.1337.bak"), b"first backup");
    assert_eq!(folder.read("a.1337.bak.1"), EDITED.as_bytes());
    assert_eq!(folder.entries(), ["a.1337", "a.1337.bak", "a.1337.bak.1"]);
}

#[test]
fn a_destination_that_already_holds_the_content_is_left_alone() {
    let folder = folder();
    folder.write("b.1337", WIDE);

    for policy in ["backup", "overwrite", "refuse"] {
        folder
            .run(&[
                "format",
                "a.1337",
                "--output",
                "b.1337",
                "--if-exists",
                policy,
            ])
            .success();
    }

    assert_eq!(folder.entries(), ["a.1337", "b.1337"]);
}

#[test]
fn overwrites_without_a_backup_on_request() {
    let folder = folder();
    folder.write("b.1337", "previous");

    folder
        .run(&[
            "format",
            "a.1337",
            "--output",
            "b.1337",
            "--if-exists",
            "overwrite",
        ])
        .success();

    assert_eq!(folder.read("b.1337"), WIDE.as_bytes());
    assert_eq!(folder.entries(), ["a.1337", "b.1337"]);
}

#[test]
fn refuses_to_replace_on_request() {
    let folder = folder();
    folder.write("b.1337", "previous");

    let assert = folder
        .run(&[
            "format",
            "a.1337",
            "--output",
            "b.1337",
            "--if-exists",
            "refuse",
        ])
        .code(1);

    assert!(standard_error(&assert).contains("b.1337 exists and is left as it is"));
    assert_eq!(folder.read("b.1337"), b"previous");
    assert_eq!(folder.entries(), ["a.1337", "b.1337"]);
}

#[test]
fn refuses_a_folder_as_destination_under_every_policy() {
    let folder = folder();
    fs::create_dir(folder.path("taken")).expect("a folder");

    for policy in ["backup", "overwrite", "refuse"] {
        let assert = folder
            .run(&[
                "format",
                "a.1337",
                "--output",
                "taken",
                "--if-exists",
                policy,
            ])
            .code(1);

        let error = standard_error(&assert);
        assert!(error.contains("taken is a folder"), "{policy}: {error}");
    }

    assert!(folder.path("taken").is_dir());
    assert_eq!(folder.entries(), ["a.1337", "taken"]);
}

#[cfg(windows)]
#[test]
fn refuses_a_device_or_a_pipe_as_destination_under_every_policy() {
    let folder = folder();

    for destination in ["NUL", r"\\.\pipe\patch1337-without-server"] {
        for policy in ["backup", "overwrite", "refuse"] {
            let assert = folder
                .tool()
                .args(["format", "a.1337", "--output", destination])
                .args(["--if-exists", policy])
                .timeout(HANG)
                .assert()
                .code(1);

            let error = standard_error(&assert);
            let expected = format!("{destination} is not a regular file");
            assert!(error.contains(&expected), "{policy}: {error}");
        }
    }
    assert_eq!(folder.entries(), ["a.1337"]);
}

/// Asking Windows anything about a served pipe connects a client to it.
#[cfg(windows)]
#[test]
fn refuses_a_served_pipe_without_connecting_to_it() {
    use tokio::net::windows::named_pipe::ServerOptions;

    let folder = folder();
    let name = format!(r"\\.\pipe\patch1337-test-{}", std::process::id());
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("a runtime");

    runtime.block_on(async {
        let server = ServerOptions::new().create(&name).expect("a served pipe");

        let assert = folder
            .tool()
            .args(["format", "a.1337", "--output", &name])
            .timeout(HANG)
            .assert()
            .code(1);

        assert!(standard_error(&assert).contains("is not a regular file"));
        // A client that came, even gone since, ends the wait at once.
        let waited = tokio::time::timeout(std::time::Duration::ZERO, server.connect()).await;
        assert!(waited.is_err(), "a client reached the pipe: {waited:?}");
    });
}

/// A link to a device is the device.
#[cfg(unix)]
#[test]
fn refuses_a_device_and_a_link_to_one_under_every_policy() {
    let folder = folder();
    std::os::unix::fs::symlink("/dev/null", folder.path("null")).expect("a link");

    for destination in ["/dev/null", "null"] {
        for policy in ["backup", "overwrite", "refuse"] {
            let assert = folder
                .tool()
                .args(["format", "a.1337", "--output", destination])
                .args(["--if-exists", policy])
                .timeout(HANG)
                .assert()
                .code(1);

            let error = standard_error(&assert);
            assert!(error.contains("is not a regular file"), "{policy}: {error}");
        }
    }
    assert_eq!(folder.entries(), ["a.1337", "null"]);
}

/// A pipe nobody reads would block a run that opens it.
#[cfg(unix)]
#[test]
fn refuses_a_named_pipe_as_destination_without_opening_it() {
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
        .args(["format", "a.1337", "--output", "pipe"])
        .timeout(HANG)
        .assert()
        .code(1);

    assert!(standard_error(&assert).contains("pipe is not a regular file"));
    assert!(fs::metadata(&pipe).expect("metadata").file_type().is_fifo());
    assert_eq!(folder.entries(), ["a.1337", "pipe"]);
}

#[cfg(unix)]
#[test]
fn never_renames_a_file_over_a_socket() {
    use std::os::unix::fs::FileTypeExt;
    use std::os::unix::net::UnixListener;

    let folder = folder();
    let _listener = UnixListener::bind(folder.path("socket")).expect("a socket");

    folder
        .run(&[
            "format",
            "a.1337",
            "--output",
            "socket",
            "--if-exists",
            "overwrite",
        ])
        .code(1);

    let kind = fs::metadata(folder.path("socket"))
        .expect("metadata")
        .file_type();
    assert!(kind.is_socket());
    assert_eq!(folder.entries(), ["a.1337", "socket"]);
}

#[test]
fn a_read_only_destination_is_kept_and_neither_backup_nor_temporary_remains() {
    let folder = folder();
    folder.write("b.1337", "previous");
    let destination = folder.path("b.1337");
    let writable = fs::metadata(&destination).expect("metadata").permissions();
    let mut read_only = writable.clone();
    read_only.set_readonly(true);
    fs::set_permissions(&destination, read_only).expect("read-only");

    let assert = folder
        .run(&["format", "a.1337", "--output", "b.1337"])
        .code(1);

    let error = standard_error(&assert);
    assert!(error.contains("cannot open b.1337 for writing"), "{error}");
    assert_eq!(folder.read("b.1337"), b"previous");
    assert_eq!(folder.entries(), ["a.1337", "b.1337"]);
    fs::set_permissions(destination, writable).expect("writable again");
}

/// Creating a link on Windows needs an elevated account or the developer mode.
#[test]
fn replaces_the_target_of_a_symbolic_link_and_keeps_the_link() {
    let folder = folder();
    folder.write("target.1337", "previous");
    #[cfg(unix)]
    std::os::unix::fs::symlink("target.1337", folder.path("link.1337")).expect("a link");
    #[cfg(windows)]
    std::os::windows::fs::symlink_file("target.1337", folder.path("link.1337")).expect("a link");

    folder
        .run(&["format", "a.1337", "--output", "link.1337"])
        .success();

    assert!(folder.path("link.1337").is_symlink());
    assert_eq!(folder.read("target.1337"), WIDE.as_bytes());
    // The backup stands beside the path given.
    assert_eq!(folder.read("link.1337.bak"), b"previous");
}
