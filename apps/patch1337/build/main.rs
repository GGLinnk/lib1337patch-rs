//! Embeds the Windows application manifest of the tool.
//!
//! Windows may take a 32-bit executable named "patch" for an installer and ask for elevation.
//! A requested execution level in the manifest rules that out.

mod constants;

use std::env;
use std::error::Error;

use constants::{ARCHITECTURES, GRAPHICAL_CONTROLS};
use embed_manifest::manifest::ExecutionLevel;
use embed_manifest::{embed_manifest, new_manifest};

fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo::rerun-if-changed=build");
    if env::var_os("CARGO_CFG_WINDOWS").is_none() {
        return Ok(());
    }
    let architecture = env::var("CARGO_CFG_TARGET_ARCH")?;
    if ARCHITECTURES.contains(&architecture.as_str()) {
        let manifest = new_manifest(env!("CARGO_PKG_NAME"))
            .remove_dependency(GRAPHICAL_CONTROLS)
            .requested_execution_level(ExecutionLevel::AsInvoker);
        embed_manifest(manifest)?;
    } else {
        println!("cargo::warning=no application manifest can be embedded for {architecture}");
    }
    Ok(())
}
