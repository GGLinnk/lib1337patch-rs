//! `--help`: every argument shows the variable that can give it.

#![cfg(test)]

mod common;

use common::{Folder, standard_output};

#[cfg(test)]
fn assert_help_shows(command: &str, variables: &[&str]) {
    let assert = Folder::new().run(&[command, "--help"]).success();
    let help = standard_output(&assert);
    for variable in variables {
        let shown = format!("[env: PATCH1337_{variable}=");
        assert!(help.contains(&shown), "{command}: {shown}\n{help}");
    }
    assert_eq!(
        help.matches("[env: PATCH1337_").count(),
        variables.len(),
        "{command}\n{help}"
    );
}

#[test]
fn show_names_its_variable() {
    assert_help_shows("show", &["PATCH_FILE"]);
}

#[test]
fn check_names_its_variables() {
    assert_help_shows("check", &["PATCH_FILE", "BINARY", "MODULE"]);
}

#[test]
fn apply_and_revert_name_their_variables() {
    for command in ["apply", "revert"] {
        assert_help_shows(
            command,
            &[
                "PATCH_FILE",
                "BINARY",
                "MODULE",
                "OUTPUT",
                "IF_EXISTS",
                "ON_MISMATCH",
                "ON_UNMAPPED",
            ],
        );
    }
}

#[test]
fn create_names_its_variables() {
    assert_help_shows(
        "create",
        &[
            "ORIGINAL",
            "MODIFIED",
            "MODULE",
            "OUTPUT",
            "IF_EXISTS",
            "ON_UNMAPPED",
        ],
    );
}

#[test]
fn format_names_its_variables() {
    assert_help_shows(
        "format",
        &["PATCH_FILE", "ADDRESS_WIDTH", "OUTPUT", "IF_EXISTS"],
    );
}

/// A file that stands is written in place, so no help may say that it is replaced.
#[test]
fn no_help_says_that_a_file_is_replaced() {
    let folder = Folder::new();

    for command in ["show", "check", "apply", "revert", "create", "format"] {
        let help = standard_output(&folder.run(&[command, "--help"]).success());

        assert!(!help.contains("eplace it"), "{command}\n{help}");
        assert!(!help.contains("then replace"), "{command}\n{help}");
    }
}

#[test]
fn the_tool_lists_its_exit_codes_and_its_version() {
    let folder = Folder::new();

    let help = standard_output(&folder.run(&["--help"]).success());
    let version = standard_output(&folder.run(&["--version"]).success());

    assert!(
        help.contains("3  a patch or a difference is refused"),
        "{help}"
    );
    assert_eq!(
        version,
        format!("patch1337 {}\n", env!("CARGO_PKG_VERSION"))
    );
}
