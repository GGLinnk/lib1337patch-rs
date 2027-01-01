use std::fs;
use std::io;
use std::path::{Component, Path, Prefix};

use super::DestinationError;
use super::constants::PIPE_ROOT;

/// What stands at a destination, which decides whether it can be written.
pub(super) enum DestinationKind {
    Absent,
    /// A file, which can be written in place.
    Regular,
    Folder,
    /// A device, a pipe or a socket.
    Special,
}

impl DestinationKind {
    /// Examines `path`, following links and opening no device and no pipe.
    pub(super) fn of(path: &Path) -> Result<Self, DestinationError> {
        // Asking Windows about a pipe connects to it, so its name is read before the path is opened.
        if names_a_device(path) || fs::read_link(path).is_ok_and(|target| names_a_device(&target)) {
            return Ok(Self::Special);
        }
        match fs::metadata(path) {
            Ok(metadata) if metadata.is_file() => Ok(Self::Regular),
            Ok(metadata) if metadata.is_dir() => Ok(Self::Folder),
            Ok(_) => Ok(Self::Special),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Self::Absent),
            Err(source) => Err(DestinationError::Inspect {
                path: path.to_owned(),
                source,
            }),
        }
    }
}

/// Whether Windows resolves `path` to a device or a pipe, which only Windows prefixes can tell.
fn names_a_device(path: &Path) -> bool {
    std::path::absolute(path).is_ok_and(|full| match full.components().next() {
        Some(Component::Prefix(prefix)) => match prefix.kind() {
            // A drive letter in the device namespace leads to ordinary files.
            Prefix::DeviceNS(device) => !device.as_encoded_bytes().ends_with(b":"),
            Prefix::Verbatim(root) | Prefix::UNC(_, root) | Prefix::VerbatimUNC(_, root) => {
                root.eq_ignore_ascii_case(PIPE_ROOT)
            }
            Prefix::Disk(_) | Prefix::VerbatimDisk(_) => false,
        },
        _ => false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn takes_only_windows_device_and_pipe_names_for_them() {
        for special in [
            "NUL",
            r"\\.\NUL",
            r"\\.\pipe\name",
            r"\\?\pipe\name",
            r"\\server\pipe\name",
        ] {
            assert_eq!(
                names_a_device(Path::new(special)),
                cfg!(windows),
                "{special}"
            );
        }
        for file in ["app.exe", r"\\.\C:\app.exe", r"\\server\share\app.exe"] {
            assert!(!names_a_device(Path::new(file)), "{file}");
        }
    }
}
