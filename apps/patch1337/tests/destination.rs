//! What writing a destination keeps, refuses and leaves.

#![cfg(test)]

mod common;

use std::fs;
use std::io::PipeWriter;
#[cfg(windows)]
use std::path::Path;
use std::process::{Child, Command, Output, Stdio};
use std::time::{Duration, Instant};

use common::{CODE_OFFSET, Folder, folder, image, patched, standard_error, standard_output};
use pe_fixtures::{ImageKind, PeImage, Section};

/// Time after which a run is taken to hang.
const HANG: Duration = Duration::from_secs(10);

/// Time between two looks at a run.
const POLL: Duration = Duration::from_millis(10);

/// Sharing of reading only: what is opened with it cannot be written by another program.
#[cfg(windows)]
const SHARE_READING: u32 = 0x1;

/// Sharing of reading and writing, not of deletion.
#[cfg(windows)]
const SHARE_READING_AND_WRITING: u32 = 0x1 | 0x2;

/// The attribute of Windows that hides a file.
#[cfg(windows)]
const HIDDEN: u32 = 0x2;

/// Bytes the tool writes at a time over a file.
const BLOCK: usize = 0x1_0000;

#[test]
fn writes_the_binary_in_place_so_that_its_other_names_change_with_it() {
    let folder = folder();
    fs::hard_link(folder.path("app.exe"), folder.path("other.exe")).expect("a hard link");

    folder
        .run(&["apply", "a.1337", "app.exe", "--if-exists", "overwrite"])
        .success();

    assert_eq!(folder.read("app.exe"), patched());
    assert_eq!(folder.read("other.exe"), patched());
    assert_eq!(folder.entries(), ["a.1337", "app.exe", "other.exe"]);
}

#[test]
fn the_backup_is_another_file_holding_the_content_before_the_run() {
    let folder = folder();

    let assert = folder.run(&["apply", "a.1337", "app.exe"]).success();
    folder.write("app.exe", "written later");

    assert_eq!(folder.read("app.exe.bak"), image().build());
    let output = standard_output(&assert);
    assert!(
        output.contains("rewrote app.exe, its previous content is in app.exe.bak"),
        "{output}"
    );
}

#[test]
fn never_modifies_an_existing_backup() {
    let folder = folder();
    folder.write("app.exe.bak", "kept");
    folder.write("app.exe.bak.1", "kept too");

    folder.run(&["apply", "a.1337", "app.exe"]).success();

    assert_eq!(folder.read("app.exe.bak"), b"kept");
    assert_eq!(folder.read("app.exe.bak.1"), b"kept too");
    assert_eq!(folder.read("app.exe.bak.2"), image().build());
}

/// Fails to write `app.exe` under every policy, then succeeds once nothing is left to change.
fn assert_left_as_it_is(folder: &Folder) {
    for policy in ["backup", "overwrite"] {
        let assert = folder
            .run(&["apply", "a.1337", "app.exe", "--if-exists", policy])
            .code(1);

        let error = standard_error(&assert);
        assert!(
            error.contains("cannot open app.exe for writing"),
            "{policy}: {error}"
        );
        assert_eq!(folder.read("app.exe"), image().build(), "{policy}");
        assert_eq!(folder.entries(), ["a.1337", "app.exe"], "{policy}");
    }
    // The file holds the original bytes, so reverting the patches changes nothing.
    folder.run(&["revert", "a.1337", "app.exe"]).success();
}

#[test]
fn a_read_only_binary_stays_as_it_is_with_nothing_beside_it() {
    let folder = folder();
    let binary = folder.path("app.exe");
    let writable = fs::metadata(&binary).expect("metadata").permissions();
    let mut read_only = writable.clone();
    read_only.set_readonly(true);
    fs::set_permissions(&binary, read_only).expect("read-only");

    assert_left_as_it_is(&folder);

    fs::set_permissions(&binary, writable).expect("writable again");
}

#[cfg(windows)]
#[test]
fn a_binary_held_for_writing_stays_as_it_is_with_nothing_beside_it() {
    use std::os::windows::fs::OpenOptionsExt;

    for sharing in [SHARE_READING_AND_WRITING, SHARE_READING] {
        let folder = folder();
        let held = fs::OpenOptions::new()
            .write(true)
            .share_mode(sharing)
            .open(folder.path("app.exe"))
            .expect("a held file");

        assert_left_as_it_is(&folder);
        drop(held);
    }
}

#[cfg(windows)]
#[test]
fn a_binary_held_for_reading_is_written_when_its_holder_shares_writing() {
    use std::os::windows::fs::OpenOptionsExt;

    let folder = folder();
    let held = fs::OpenOptions::new()
        .read(true)
        .share_mode(SHARE_READING_AND_WRITING)
        .open(folder.path("app.exe"))
        .expect("a held file");

    folder.run(&["apply", "a.1337", "app.exe"]).success();
    drop(held);

    assert_eq!(folder.read("app.exe"), patched());
}

/// Runs `icacls` on `path`, which is how these tests set what Windows lets a user do.
#[cfg(windows)]
fn change_access(path: &Path, arguments: &[&str]) {
    let changed = Command::new("icacls")
        .arg(path)
        .args(arguments)
        .output()
        .expect("icacls runs");
    assert!(changed.status.success(), "{changed:?}");
}

/// Entries of the access control list of `path`, as `icacls` prints them.
#[cfg(windows)]
fn access_entries(path: &Path) -> Vec<String> {
    let listed = Command::new("icacls")
        .arg(path)
        .output()
        .expect("icacls runs");
    String::from_utf8_lossy(&listed.stdout)
        .lines()
        .filter(|line| line.contains(":("))
        .map(|line| line.replace(&*path.to_string_lossy(), "").trim().to_owned())
        .collect()
}

#[cfg(windows)]
fn user_name() -> String {
    std::env::var("USERNAME").expect("the user name")
}

/// Leaves `path` with `rights` for its user alone.
#[cfg(windows)]
fn restrict(path: &Path, rights: &str) {
    let grant = format!("{}:({rights})", user_name());
    change_access(path, &["/inheritance:r", "/grant:r", &grant]);
}

#[cfg(windows)]
fn hide(path: &Path) {
    let hidden = Command::new("attrib")
        .arg("+h")
        .arg(path)
        .status()
        .expect("attrib runs");
    assert!(hidden.success());
}

#[cfg(windows)]
fn attributes(path: &Path) -> u32 {
    use std::os::windows::fs::MetadataExt;

    fs::metadata(path).expect("metadata").file_attributes()
}

/// Without the right to write the content, whatever else it may do with the file.
#[cfg(windows)]
#[test]
fn a_binary_its_user_may_not_write_stays_as_it_is_with_nothing_beside_it() {
    for rights in ["R", "R,WA"] {
        let folder = folder();
        restrict(&folder.path("app.exe"), rights);

        assert_left_as_it_is(&folder);

        change_access(
            &folder.path("app.exe"),
            &["/grant", &format!("{}:F", user_name())],
        );
    }
}

/// The right to write the content is enough: nothing asks to delete or to mark the file.
#[cfg(windows)]
#[test]
fn a_binary_its_user_may_write_and_not_delete_is_written() {
    let folder = folder();
    let owner = user_name();
    restrict(&folder.path("app.exe"), "R,W");
    change_access(folder.root(), &["/deny", &format!("{owner}:(DC)")]);
    let rights = access_entries(&folder.path("app.exe"));

    let assert = folder.run(&["apply", "a.1337", "app.exe"]);
    let kept = access_entries(&folder.path("app.exe"));
    change_access(folder.root(), &["/remove:d", &owner]);
    change_access(&folder.path("app.exe"), &["/grant", &format!("{owner}:F")]);

    assert.success();
    assert_eq!(kept, rights);
    assert_eq!(folder.read("app.exe"), patched());
    assert_eq!(folder.read("app.exe.bak"), image().build());
}

#[cfg(windows)]
#[test]
fn keeps_the_rights_the_streams_and_the_attributes_of_the_binary() {
    let folder = folder();
    let binary = folder.path("app.exe");
    let stream = format!("{}:note", binary.display());
    fs::write(&stream, "kept").expect("a stream");
    hide(&binary);
    restrict(&binary, "F");
    let rights = access_entries(&binary);
    assert_eq!(rights.len(), 1, "{rights:?}");

    folder.run(&["apply", "a.1337", "app.exe"]).success();

    assert_eq!(folder.read("app.exe"), patched());
    assert_eq!(access_entries(&binary), rights);
    assert_eq!(fs::read_to_string(&stream).ok().as_deref(), Some("kept"));
    assert_eq!(attributes(&binary) & HIDDEN, HIDDEN);
}

#[cfg(unix)]
#[test]
fn keeps_the_file_and_the_mode_of_the_binary() {
    use std::os::unix::fs::{MetadataExt, PermissionsExt};

    let folder = folder();
    let binary = folder.path("app.exe");
    fs::set_permissions(&binary, fs::Permissions::from_mode(0o750)).expect("permissions");
    let file = fs::metadata(&binary).expect("metadata").ino();

    folder.run(&["apply", "a.1337", "app.exe"]).success();

    let after = fs::metadata(&binary).expect("metadata");
    assert_eq!(after.ino(), file);
    assert_eq!(after.mode() & 0o777, 0o750);
}

/// NTFS takes names that no text can spell.
#[cfg(windows)]
#[test]
fn writes_a_binary_whose_name_is_not_unicode() {
    use std::ffi::OsString;
    use std::os::windows::ffi::OsStringExt;

    let mut units = vec![0xD800];
    units.extend("a.exe".encode_utf16());
    let name = OsString::from_wide(&units);
    let folder = folder();
    fs::write(folder.path(&name), image().build()).expect("a binary");

    folder
        .tool()
        .args(["apply", "a.1337"])
        .arg(&name)
        .assert()
        .success();

    assert_eq!(fs::read(folder.path(&name)).expect("patched"), patched());
}

/// Name of the test a copy of this executable runs to stay alive.
#[cfg(windows)]
const SLEEPER: &str = "stays_alive_for_the_test_that_patches_it";

#[cfg(windows)]
#[test]
#[ignore = "run by the test that patches a running binary"]
fn stays_alive_for_the_test_that_patches_it() {
    std::thread::sleep(HANG);
}

#[cfg(windows)]
#[test]
fn a_running_binary_stays_as_it_is_with_nothing_beside_it() {
    /// A byte of the DOS stub, in the headers of any executable.
    const STUB: usize = 0x40;

    let folder = folder();
    let binary = folder.path("app.exe");
    fs::copy(std::env::current_exe().expect("this executable"), &binary).expect("a copy");
    let original = folder.read("app.exe");
    let byte = original[STUB];
    folder.write(
        "a.1337",
        format!(">app.exe\n{STUB:X}:{byte:02X}->{:02X}\n", !byte),
    );
    let mut running = Command::new(&binary)
        .args(["--ignored", "--exact", SLEEPER])
        .stdout(Stdio::null())
        .spawn()
        .expect("a running binary");

    let refused = folder.run(&["apply", "a.1337", "app.exe"]);
    let unchanged = folder.run(&["revert", "a.1337", "app.exe"]);
    running.kill().expect("stopped");
    running.wait().expect("ended");

    let error = standard_error(&refused.code(1));
    assert!(error.contains("cannot open app.exe for writing"), "{error}");
    unchanged.success();
    assert!(folder.read("app.exe") == original);
    assert_eq!(folder.entries(), ["a.1337", "app.exe"]);
}

/// Whether `run` has ended, stopping it past `deadline` so that a test fails and never blocks.
fn has_ended(run: &mut Child, deadline: Instant) -> bool {
    if run.try_wait().expect("a run").is_some() {
        return true;
    }
    if Instant::now() >= deadline {
        run.kill().expect("stopped");
        panic!("the run did not end within {HANG:?}");
    }
    false
}

/// Runs `verb` on a patch file served by a pipe, and calls `meanwhile` while the run waits for it.
///
/// A run reads its patch file first among its sources, so its destination is open by then.
#[cfg(windows)]
fn while_reading_its_patch_file(
    folder: &Folder,
    verb: &str,
    rest: &[&str],
    patches: &str,
    meanwhile: impl FnOnce(),
) -> Output {
    use tokio::net::windows::named_pipe::ServerOptions;

    let name = format!(r"\\.\pipe\patch1337-test-{verb}-{}", std::process::id());
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("a runtime");

    runtime.block_on(async {
        let server = ServerOptions::new().create(&name).expect("a served pipe");
        let mut run = folder
            .process()
            .arg(verb)
            .arg(&name)
            .args(rest)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("a started run");
        tokio::time::timeout(HANG, server.connect())
            .await
            .expect("a run that reads the pipe")
            .expect("a connection");
        meanwhile();
        tokio::time::timeout(HANG, send(&server, patches.as_bytes()))
            .await
            .expect("a run that reads the patch file");
        drop(server);
        // The runtime closes the pipe only while it runs, so the wait must not block it.
        let deadline = Instant::now() + HANG;
        while !has_ended(&mut run, deadline) {
            tokio::time::sleep(POLL).await;
        }
        run.wait_with_output().expect("an ended run")
    })
}

/// Writes all of `content` in the pipe `server`, and waits until it is taken.
#[cfg(windows)]
async fn send(server: &tokio::net::windows::named_pipe::NamedPipeServer, content: &[u8]) {
    let mut sent = 0;
    while sent < content.len() {
        server.writable().await.expect("a pipe to write");
        match server.try_write(&content[sent..]) {
            Ok(count) => sent += count,
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {}
            Err(error) => panic!("{error}"),
        }
    }
    server.writable().await.expect("the content sent");
}

#[cfg(unix)]
fn while_reading_its_patch_file(
    folder: &Folder,
    verb: &str,
    rest: &[&str],
    patches: &str,
    meanwhile: impl FnOnce(),
) -> Output {
    use std::io::Write as _;

    let pipe = folder.path("patches");
    let made = Command::new("mkfifo")
        .arg(&pipe)
        .status()
        .expect("mkfifo runs");
    assert!(made.success());
    let mut run = folder
        .process()
        .arg(verb)
        .arg(&pipe)
        .args(rest)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("a started run");
    // Opening a pipe for writing waits for its reader, which a failed run never becomes.
    let (sender, opened) = std::sync::mpsc::channel();
    std::thread::spawn(move || sender.send(fs::File::options().write(true).open(pipe)));
    let mut writer = opened
        .recv_timeout(HANG)
        .expect("a run that reads the pipe")
        .expect("a pipe");
    meanwhile();
    writer
        .write_all(patches.as_bytes())
        .expect("the patch file sent");
    drop(writer);
    let deadline = Instant::now() + HANG;
    while !has_ended(&mut run, deadline) {
        std::thread::sleep(POLL);
    }
    run.wait_with_output().expect("an ended run")
}

#[cfg(windows)]
#[test]
fn no_other_program_can_write_rename_or_delete_the_destination_during_a_run() {
    let folder = folder();
    let binary = folder.path("app.exe");
    let patches = String::from_utf8(folder.read("a.1337")).expect("text");

    let output = while_reading_its_patch_file(&folder, "apply", &["app.exe"], &patches, || {
        assert!(fs::File::options().write(true).open(&binary).is_err());
        assert!(fs::rename(&binary, folder.path("moved.exe")).is_err());
        assert!(fs::remove_file(&binary).is_err());
    });

    assert!(output.status.success(), "{output:?}");
    assert_eq!(folder.read("app.exe"), patched());
}

#[cfg(unix)]
#[test]
fn locks_the_destination_before_reading_any_source() {
    let folder = folder();
    let patches = String::from_utf8(folder.read("a.1337")).expect("text");

    let output = while_reading_its_patch_file(&folder, "apply", &["app.exe"], &patches, || {
        let binary = fs::File::open(folder.path("app.exe")).expect("the binary");
        assert!(matches!(
            binary.try_lock(),
            Err(fs::TryLockError::WouldBlock)
        ));
    });

    assert!(output.status.success(), "{output:?}");
    assert_eq!(folder.read("app.exe"), patched());
}

/// A file formatted onto itself or another is held before its source is read.
#[test]
fn holds_the_destination_of_a_format_from_before_its_source_is_read() {
    let folder = folder();
    folder.write("b.1337", "previous");

    let output = while_reading_its_patch_file(
        &folder,
        "format",
        &["--output", "b.1337"],
        ">app.exe\n1A:74->EB\n",
        || {
            let second = folder.run(&[
                "format",
                "a.1337",
                "--output",
                "b.1337",
                "--if-exists",
                "overwrite",
            ]);
            second.code(1);
            assert_eq!(folder.read("b.1337"), b"previous");
        },
    );

    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        folder.read("b.1337"),
        b">app.exe\n000000000000001A:74->EB\n"
    );
}

/// A limit on the size of files stands for a full disk.
#[cfg(unix)]
#[test]
fn a_write_the_system_refuses_leaves_the_previous_content_and_its_backup() {
    let folder = folder();
    // Sixteen bytes a line, twenty-four once the addresses are widened.
    let narrow = format!(">app.exe\n{}", "00000010:00->01\n".repeat(1000));
    folder.write("b.1337", &narrow);

    // 40 blocks of 512 bytes hold the narrow form and not the wide one.
    let output = Command::new("sh")
        .args(["-c", r#"trap "" XFSZ; ulimit -f 40; exec "$0" "$@""#])
        .arg(env!("CARGO_BIN_EXE_patch1337"))
        .args(["format", "b.1337", "--output", "b.1337"])
        .current_dir(folder.root())
        .output()
        .expect("a run");

    let error = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(1), "{error}");
    assert!(
        error.contains(
            "cannot write b.1337, its previous content is put back; \
             its previous content is in b.1337.bak"
        ),
        "{error}"
    );
    assert_eq!(folder.read("b.1337"), narrow.as_bytes());
    assert_eq!(folder.read("b.1337.bak"), narrow.as_bytes());
}

/// An image whose file spans four blocks.
fn four_blocks() -> PeImage {
    PeImage::new(ImageKind::Pe32Plus)
        .section(
            Section::at(0x1000)
                .virtual_size(0x1_0000)
                .raw_pointer(0x400)
                .raw_size(0x1_0000),
        )
        .section(
            Section::at(0x2_0000)
                .virtual_size(0x2_0000)
                .raw_pointer(0x1_0400)
                .raw_size(0x2_0000),
        )
}

/// The address at which the image of [`four_blocks`] loads the file offset `offset`.
fn address_of(offset: usize) -> usize {
    match offset {
        0..0x400 => offset,
        0x400..0x1_0400 => 0x1000 + offset - 0x400,
        _ => 0x2_0000 + offset - 0x1_0400,
    }
}

/// The patch line of the byte at `offset` of `file`, from what it holds to `replacement`.
fn patch_at(file: &[u8], offset: usize, replacement: u8) -> String {
    let address = address_of(offset);
    format!("{address:016X}:{:02X}->{replacement:02X}\n", file[offset])
}

/// Writes the patches, applies them, and returns the original and the patched content.
fn original_and_patched(folder: &Folder, original: Vec<u8>, patches: &str) -> (Vec<u8>, Vec<u8>) {
    folder.write("app.exe", &original);
    folder.write("a.1337", format!(">app.exe\n{patches}"));
    folder
        .run(&["apply", "a.1337", "app.exe", "--if-exists", "overwrite"])
        .success();
    (original, folder.read("app.exe"))
}

/// The content a killed run may leave: the blocks numbered by `new` written, the others not.
fn mixed(original: &[u8], patched: &[u8], new: impl Fn(usize) -> bool) -> Vec<u8> {
    original
        .chunks(BLOCK)
        .zip(patched.chunks(BLOCK))
        .enumerate()
        .flat_map(|(block, (before, after))| if new(block) { after } else { before })
        .copied()
        .collect()
}

/// Checks that `apply` completes a mixed file and that `revert` restores it.
fn assert_completes_and_restores(folder: &Folder, mixed: &[u8], original: &[u8], patched: &[u8]) {
    for (command, expected) in [("apply", patched), ("revert", original)] {
        folder.write("app.exe", mixed);
        folder
            .run(&[command, "a.1337", "app.exe", "--if-exists", "overwrite"])
            .success();
        assert!(folder.read("app.exe") == expected, "{command}");
    }
}

#[test]
fn any_mix_of_written_blocks_is_completed_and_restored() {
    let folder = Folder::new();
    let original = four_blocks().build();
    // One byte in each block.
    let lines: String = [0x500, 0x1_0500, 0x2_0500, 0x3_0100]
        .into_iter()
        .map(|offset| patch_at(&original, offset, !original[offset]))
        .collect();
    let (original, patched) = original_and_patched(&folder, original, &lines);
    let blocks = original.len().div_ceil(BLOCK);
    assert_eq!(blocks, 4);

    for written in 0..1_u32 << blocks {
        let content = mixed(&original, &patched, |block| written & (1 << block) != 0);
        assert_completes_and_restores(&folder, &content, &original, &patched);
    }
}

/// A patch set that moves sections is completed while the old table still maps its addresses.
#[test]
fn a_mix_with_the_section_table_still_old_is_completed_and_restored() {
    /// Offset of the pointer to the raw data in a section header.
    const RAW_POINTER: usize = 20;

    let folder = Folder::new();
    let original = four_blocks().build();
    let word =
        |offset: usize| usize::from(u16::from_le_bytes([original[offset], original[offset + 1]]));
    let headers = word(0x3C);
    let table = headers + 24 + word(headers + 20);
    // The second byte of each pointer, 0x400 and 0x10400, moves its section by 0x200.
    let moved: String = [0, 1]
        .into_iter()
        .map(|section| {
            let offset = table + section * 40 + RAW_POINTER + 1;
            patch_at(&original, offset, original[offset] + 2)
        })
        .collect();
    let data = patch_at(&original, 0x500, !original[0x500])
        + &patch_at(&original, 0x2_0500, !original[0x2_0500]);
    let (original, patched) = original_and_patched(&folder, original, &(moved + &data));

    let content = mixed(&original, &patched, |block| block != 0);

    assert_completes_and_restores(&folder, &content, &original, &patched);
}

/// A stream nobody reads: every write to it fails.
fn closed() -> PipeWriter {
    let (reader, writer) = std::io::pipe().expect("a pipe");
    drop(reader);
    writer
}

#[test]
fn a_standard_error_that_cannot_be_written_changes_nothing_of_a_run() {
    let folder = folder();

    let status = folder
        .process()
        .args(["apply", "a.1337", "app.exe"])
        .stdout(Stdio::null())
        .stderr(closed())
        .status()
        .expect("a run");

    assert_eq!(status.code(), Some(0));
    assert_eq!(folder.read("app.exe"), patched());
}

#[test]
fn a_report_that_cannot_be_written_after_a_write_says_that_it_is_done() {
    let folder = folder();

    let output = folder
        .process()
        .args(["format", "a.1337", "--output", "b.1337"])
        .stdout(closed())
        .stderr(Stdio::piped())
        .output()
        .expect("a run");

    let error = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(1), "{error}");
    assert!(error.contains("b.1337 is written"), "{error}");
    assert!(folder.path("b.1337").exists());
}

#[test]
fn closed_standard_streams_never_end_a_run_in_a_panic() {
    let folder = folder();

    for arguments in [
        ["apply", "a.1337", "app.exe"],
        ["revert", "a.1337", "app.exe"],
        ["apply", "a.1337", "missing.exe"],
    ] {
        let status = folder
            .process()
            .args(arguments)
            .stdout(closed())
            .stderr(closed())
            .status()
            .expect("a run");

        assert!(
            matches!(status.code(), Some(0 | 1)),
            "{arguments:?}: {status}"
        );
    }
}

#[cfg(unix)]
#[test]
fn a_backup_and_a_new_file_are_readable_by_no_more_than_their_source() {
    use std::os::unix::fs::PermissionsExt;

    let folder = folder();
    for name in ["app.exe", "a.1337"] {
        fs::set_permissions(folder.path(name), fs::Permissions::from_mode(0o600))
            .expect("permissions");
    }
    // A patch file made from two binaries takes what both of them grant.
    folder.write("modified.exe", patched());
    folder
        .run(&[
            "create",
            "app.exe",
            "modified.exe",
            "--module",
            "app.exe",
            "--output",
            "created.1337",
        ])
        .success();

    folder
        .run(&["apply", "a.1337", "app.exe", "--output", "new.exe"])
        .success();
    folder
        .run(&["format", "a.1337", "--output", "new.1337"])
        .success();
    folder.run(&["apply", "a.1337", "app.exe"]).success();

    for name in ["created.1337", "new.exe", "new.1337", "app.exe.bak"] {
        let mode = fs::metadata(folder.path(name))
            .expect("metadata")
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, 0o600, "{name}");
    }
}

/// The mode is given at the creation, so the mask narrows it and nothing widens it afterwards.
#[cfg(unix)]
#[test]
fn a_new_file_gives_its_group_and_the_others_only_what_both_had_under_the_mask() {
    use std::os::unix::fs::PermissionsExt;

    let folder = folder();
    for (source, mask, expected) in [
        (0o640, "022", 0o600),
        (0o664, "022", 0o644),
        (0o644, "077", 0o600),
    ] {
        fs::set_permissions(folder.path("a.1337"), fs::Permissions::from_mode(source))
            .expect("permissions");
        let output = format!("{source:o}-{mask}.1337");

        let status = Command::new("sh")
            .args(["-c", r#"umask "$1"; shift; exec "$0" "$@""#])
            .arg(env!("CARGO_BIN_EXE_patch1337"))
            .args([mask, "format", "a.1337", "--output", &output])
            .current_dir(folder.root())
            .status()
            .expect("a run");

        assert!(status.success(), "{output}");
        let mode = fs::metadata(folder.path(&output))
            .expect("metadata")
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, expected, "{output}");
    }
}

/// Windows has no mode: a copy takes the rights of its folder and no attribute of the binary.
#[cfg(windows)]
#[test]
fn a_copy_of_a_read_only_binary_is_writable() {
    let folder = folder();
    let binary = folder.path("app.exe");
    let writable = fs::metadata(&binary).expect("metadata").permissions();
    let mut read_only = writable.clone();
    read_only.set_readonly(true);
    fs::set_permissions(&binary, read_only).expect("read-only");

    folder
        .run(&["apply", "a.1337", "app.exe", "--output", "new.exe"])
        .success();

    fs::set_permissions(&binary, writable).expect("writable again");
    let copy = fs::metadata(folder.path("new.exe")).expect("metadata");
    assert!(!copy.permissions().readonly());
}

#[cfg(windows)]
#[test]
fn an_output_that_exists_keeps_its_own_attributes() {
    let folder = folder();
    folder.write("new.exe", "previous");
    hide(&folder.path("new.exe"));

    folder
        .run(&["apply", "a.1337", "app.exe", "--output", "new.exe"])
        .success();

    assert_eq!(attributes(&folder.path("new.exe")) & HIDDEN, HIDDEN);
    assert_eq!(folder.read("new.exe"), patched());
}

#[test]
fn a_byte_in_a_later_block_is_patched() {
    let folder = Folder::new();
    let original = four_blocks().build();
    let patches = patch_at(&original, 0x3_0100, 0x5A);

    let (_, after) = original_and_patched(&folder, original, &patches);

    assert_eq!(after[0x3_0100], 0x5A);
    assert_eq!(after.len(), 0x3_0400);
    assert_eq!(after[CODE_OFFSET], pe_fixtures::pattern(CODE_OFFSET));
}
