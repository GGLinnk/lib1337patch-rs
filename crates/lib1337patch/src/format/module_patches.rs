use super::{BytePatch, ModuleName};

/// The patches of one module section, in the order of the file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModulePatches {
    name: ModuleName,
    patches: Vec<BytePatch>,
}

impl ModulePatches {
    /// An empty section for the module `name`.
    #[must_use]
    pub const fn new(name: ModuleName) -> Self {
        Self {
            name,
            patches: Vec::new(),
        }
    }

    /// Module the patches apply to.
    #[must_use]
    pub const fn name(&self) -> &ModuleName {
        &self.name
    }

    /// Patches in the order of the file.
    #[must_use]
    pub fn patches(&self) -> &[BytePatch] {
        &self.patches
    }

    /// Adds a patch after the others.
    pub fn push(&mut self, patch: BytePatch) {
        self.patches.push(patch);
    }
}

impl Extend<BytePatch> for ModulePatches {
    fn extend<Patches: IntoIterator<Item = BytePatch>>(&mut self, patches: Patches) {
        self.patches.extend(patches);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rva;

    #[test]
    fn keeps_the_patches_in_their_order_and_repeats() {
        let first = BytePatch::at(Rva::new(2)).original(0).replacement(1);
        let second = BytePatch::at(Rva::new(1)).original(1).replacement(2);
        let mut module = ModulePatches::new(ModuleName::new("a.exe").expect("valid name"));

        module.push(first);
        module.extend([second, first]);

        assert_eq!(module.patches(), [first, second, first]);
        assert_eq!(module.name().as_str(), "a.exe");
    }
}
