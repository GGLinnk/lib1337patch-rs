//! A temporary folder holding a binary and its patch files, and the tool run in it.

#![allow(
    dead_code,
    reason = "each test file uses its own part of these helpers"
)]

use std::fs;
use std::path::{Path, PathBuf};

use assert_cmd::Command;
use assert_cmd::assert::Assert;
use pe_fixtures::{ImageKind, PeImage, Section, pattern};
use tempfile::TempDir;

/// Address of the first code byte of [`image`], at the file offset [`CODE_OFFSET`].
pub const CODE: u64 = 0x1000;
pub const CODE_OFFSET: usize = 0x400;

/// A 64-bit image with a code section, then a data section with a zero-filled tail.
pub fn image() -> PeImage {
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

/// The byte [`image`] holds `distance` bytes into its code.
pub fn built(distance: usize) -> u8 {
    pattern(CODE_OFFSET + distance)
}

/// The patch line of the code byte at `distance`, from its built value to `replacement`.
pub fn line(distance: usize, replacement: u8) -> String {
    let address = CODE + u64::try_from(distance).expect("a small distance");
    format!(
        "{address:016X}:{:02X}->{replacement:02X}\n",
        built(distance)
    )
}

/// A folder with `app.exe` and `a.1337`, which changes its first two code bytes.
pub fn folder() -> Folder {
    let folder = Folder::new();
    folder.write("app.exe", image().build());
    folder.write(
        "a.1337",
        format!(">app.exe\n{}{}", line(0, 0xEB), line(1, 0x90)),
    );
    folder
}

/// The image with its first two code bytes replaced.
pub fn patched() -> Vec<u8> {
    image().bytes_at(CODE_OFFSET, &[0xEB, 0x90]).build()
}

/// A folder that lives for one test.
pub struct Folder(TempDir);

impl Folder {
    pub fn new() -> Self {
        Self(tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("a temporary folder"))
    }

    pub fn root(&self) -> &Path {
        self.0.path()
    }

    pub fn path(&self, name: impl AsRef<Path>) -> PathBuf {
        self.0.path().join(name)
    }

    pub fn write(&self, name: &str, content: impl AsRef<[u8]>) {
        fs::write(self.path(name), content).expect("a written file");
    }

    pub fn read(&self, name: &str) -> Vec<u8> {
        fs::read(self.path(name)).expect("a readable file")
    }

    /// Names of the entries of the folder, sorted.
    pub fn entries(&self) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(self.0.path())
            .expect("a readable folder")
            .map(|entry| {
                entry
                    .expect("an entry")
                    .file_name()
                    .to_string_lossy()
                    .into_owned()
            })
            .collect();
        names.sort();
        names
    }

    /// The tool, run from the folder with no variable of its own inherited.
    pub fn tool(&self) -> Command {
        Command::from_std(self.process())
    }

    /// The same as [`Self::tool`], as a process that can be started and waited for apart.
    pub fn process(&self) -> std::process::Command {
        let mut command = std::process::Command::new(env!("CARGO_BIN_EXE_patch1337"));
        command.current_dir(self.0.path());
        for (name, _) in std::env::vars_os() {
            if name.to_string_lossy().starts_with("PATCH1337_") {
                command.env_remove(name);
            }
        }
        command
    }

    /// Runs the tool with `arguments`.
    pub fn run(&self, arguments: &[&str]) -> Assert {
        self.tool().args(arguments).assert()
    }
}

/// Fails when `text` states that a file was changed.
pub fn assert_claims_no_write(text: &str) {
    for claim in [
        "written",
        "wrote",
        "restored",
        "replaced",
        "no longer valid",
    ] {
        assert!(!text.contains(claim), "{claim:?} in\n{text}");
    }
}

pub fn standard_output(assert: &Assert) -> String {
    String::from_utf8_lossy(&assert.get_output().stdout).into_owned()
}

pub fn standard_error(assert: &Assert) -> String {
    String::from_utf8_lossy(&assert.get_output().stderr).into_owned()
}
