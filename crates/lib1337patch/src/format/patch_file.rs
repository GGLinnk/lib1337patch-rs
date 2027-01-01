use super::ModulePatches;

/// The content of a `.1337` file: its module sections, in order.
///
/// Holds at least one section, because a file with no module line states nothing.
/// A module may have several sections.
///
/// Read one with [`str::parse`] or [`PatchFile::from_reader`].
/// Write one with [`std::fmt::Display`] or [`PatchFile::write_to`].
///
/// ```
/// use lib1337patch::PatchFile;
///
/// let file: PatchFile = ">app.exe\r\n00001000:74->EB\r\n".parse()?;
/// assert_eq!(file.modules()[0].name().as_str(), "app.exe");
/// assert_eq!(file.to_string(), ">app.exe\n0000000000001000:74->EB\n");
/// # Ok::<(), lib1337patch::ParseError>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PatchFile {
    modules: Vec<ModulePatches>,
}

impl PatchFile {
    /// A file that starts with the section `first`.
    #[must_use]
    pub fn new(first: ModulePatches) -> Self {
        Self {
            modules: vec![first],
        }
    }

    /// Adds a section after the others.
    pub fn push(&mut self, module: ModulePatches) {
        self.modules.push(module);
    }

    /// Sections in the order of the file.
    #[must_use]
    pub fn modules(&self) -> &[ModulePatches] {
        &self.modules
    }

    /// The file holding `modules`, or nothing when there is no section.
    pub(crate) fn from_modules(modules: Vec<ModulePatches>) -> Option<Self> {
        (!modules.is_empty()).then_some(Self { modules })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ModuleName;

    fn section(name: &str) -> ModulePatches {
        ModulePatches::new(ModuleName::new(name).expect("valid name"))
    }

    #[test]
    fn keeps_repeated_sections_in_their_order() {
        let mut file = PatchFile::new(section("a"));
        file.push(section("b"));
        file.push(section("a"));

        let names: Vec<&str> = file
            .modules()
            .iter()
            .map(|module| module.name().as_str())
            .collect();
        assert_eq!(names, ["a", "b", "a"]);
    }

    #[test]
    fn no_section_is_no_file() {
        assert_eq!(PatchFile::from_modules(Vec::new()), None);
    }
}
