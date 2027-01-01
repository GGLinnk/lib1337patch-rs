//! The Windows executable states that it runs with the rights of its caller.

#![cfg(all(test, windows))]

use std::fs;

#[test]
fn the_executable_asks_for_no_elevation() {
    let executable = fs::read(env!("CARGO_BIN_EXE_patch1337")).expect("the built tool");
    let level = br#"requestedExecutionLevel level="asInvoker""#;

    let stated = executable.windows(level.len()).any(|bytes| bytes == level);

    assert!(stated, "the manifest is missing or asks for another level");
}
