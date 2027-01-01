use lib1337patch::ModuleName;

/// Why no section of a patch file was chosen for a binary.
#[derive(Debug, thiserror::Error)]
pub enum SelectionError {
    #[error(
        "no section of the patch file is for the module {module}; its modules are: {}",
        listed(available)
    )]
    UnknownModule {
        module: ModuleName,
        available: Vec<ModuleName>,
    },
    #[error(
        "no section of the patch file is named after {file_name}; choose with --module among: {}",
        listed(available)
    )]
    NoModuleForBinary {
        file_name: String,
        available: Vec<ModuleName>,
    },
}

fn listed(modules: &[ModuleName]) -> String {
    modules
        .iter()
        .map(ModuleName::as_str)
        .collect::<Vec<_>>()
        .join(", ")
}
