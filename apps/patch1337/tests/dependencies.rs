//! What the tool is built from.

#![cfg(test)]

const TOOL: &str = include_str!("../Cargo.toml");
const WORKSPACE: &str = include_str!("../../../Cargo.toml");

#[test]
fn the_writer_needs_no_crate_beside_the_standard_library() {
    for manifest in [TOOL, WORKSPACE] {
        for name in ["winsafe", "same-file"] {
            assert!(!manifest.contains(name), "{name}");
        }
    }
    let (built, tested) = TOOL
        .split_once("[dev-dependencies]")
        .expect("development dependencies");
    assert!(!built.contains("tempfile"));
    assert!(tested.contains("tempfile"));
}
