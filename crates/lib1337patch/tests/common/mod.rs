//! Generators of valid patch files.

use lib1337patch::{BytePatch, ModuleName, ModulePatches, PatchFile, Rva};
use proptest::collection::vec;
use proptest::prelude::*;

/// Module names of any printable text the format can hold.
fn module_name() -> impl Strategy<Value = ModuleName> {
    "\\PC{1,63}".prop_filter_map("not a module name", |name| ModuleName::new(name).ok())
}

fn module(address: BoxedStrategy<u64>) -> impl Strategy<Value = ModulePatches> {
    let patch = (address, any::<u8>(), any::<u8>()).prop_map(|(address, original, replacement)| {
        BytePatch::at(Rva::new(address))
            .original(original)
            .replacement(replacement)
    });
    (module_name(), vec(patch, 0..8)).prop_map(|(name, patches)| {
        let mut module = ModulePatches::new(name);
        module.extend(patches);
        module
    })
}

/// Files of one to four sections whose addresses come from `address`.
pub fn patch_file(address: BoxedStrategy<u64>) -> impl Strategy<Value = PatchFile> {
    (module(address.clone()), vec(module(address), 0..3)).prop_map(|(first, others)| {
        let mut file = PatchFile::new(first);
        for module in others {
            file.push(module);
        }
        file
    })
}

/// Addresses a 32-bit x64dbg can hold.
pub fn narrow_address() -> BoxedStrategy<u64> {
    any::<u32>().prop_map(u64::from).boxed()
}

/// Any address of the format.
pub fn wide_address() -> BoxedStrategy<u64> {
    any::<u64>().boxed()
}
