//! Choice of the sections of a patch file that apply to a binary.

use std::path::Path;

use lib1337patch::{BytePatch, ModuleName, ModuleNameMatch, ModulePatches, PatchFile};

use super::SelectionError;

/// The patches chosen for a binary.
#[derive(Debug)]
pub(super) struct Selection {
    /// Patches of every chosen section, in the order of the file.
    pub(super) patches: Vec<BytePatch>,
    /// The only module of the file, taken although it is not named after the binary.
    pub(super) fallback: Option<ModuleName>,
}

impl Selection {
    fn of(sections: &[&ModulePatches]) -> Self {
        Self {
            patches: sections
                .iter()
                .flat_map(|section| section.patches())
                .copied()
                .collect(),
            fallback: None,
        }
    }
}

/// Chooses by the requested module, else by the name of `binary`, else the only module.
///
/// A section is chosen as x64dbg would load it: by the file name, with or without extension.
pub(super) fn select(
    file: &PatchFile,
    requested: Option<&ModuleName>,
    binary: &Path,
) -> Result<Selection, SelectionError> {
    let named = |file_name: &str| -> Vec<&ModulePatches> {
        file.modules()
            .iter()
            .filter(|section| section.name().match_file_name(file_name) != ModuleNameMatch::NoMatch)
            .collect()
    };
    if let Some(module) = requested {
        let sections = named(module.as_str());
        return if sections.is_empty() {
            Err(SelectionError::UnknownModule {
                module: module.clone(),
                available: module_names(file),
            })
        } else {
            Ok(Selection::of(&sections))
        };
    }
    let file_name = binary
        .file_name()
        .map_or_default(|name| name.to_string_lossy());
    let sections = named(&file_name);
    if !sections.is_empty() {
        return Ok(Selection::of(&sections));
    }
    let available = module_names(file);
    match available.as_slice() {
        [only] => {
            let sections: Vec<&ModulePatches> = file.modules().iter().collect();
            Ok(Selection {
                fallback: Some(only.clone()),
                ..Selection::of(&sections)
            })
        }
        _ => Err(SelectionError::NoModuleForBinary {
            file_name: file_name.into_owned(),
            available,
        }),
    }
}

/// Names of the modules of a file, once each, ignoring the case of ASCII letters.
fn module_names(file: &PatchFile) -> Vec<ModuleName> {
    let mut names: Vec<ModuleName> = Vec::new();
    for section in file.modules() {
        let name = section.name();
        let known = names
            .iter()
            .any(|known| known.as_str().eq_ignore_ascii_case(name.as_str()));
        if !known {
            names.push(name.clone());
        }
    }
    names
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(text: &str) -> PatchFile {
        text.parse().expect("a patch file")
    }

    fn addresses(selection: &Selection) -> Vec<u64> {
        selection
            .patches
            .iter()
            .map(|patch| patch.address().get())
            .collect()
    }

    fn module(name: &str) -> ModuleName {
        ModuleName::new(name).expect("a module name")
    }

    const SEVERAL: &str = ">app\n1:0->1\n>lib.dll\n2:0->1\n>APP.exe\n3:0->1\n";

    #[test]
    fn takes_every_section_x64dbg_would_load_into_the_binary() {
        let selection = select(&file(SEVERAL), None, Path::new("dir/app.exe")).expect("a choice");

        assert_eq!(addresses(&selection), [1, 3]);
        assert_eq!(selection.fallback, None);
    }

    #[test]
    fn the_requested_module_wins_over_the_binary_name() {
        let selection = select(
            &file(SEVERAL),
            Some(&module("lib.dll")),
            Path::new("app.exe"),
        )
        .expect("a choice");

        assert_eq!(addresses(&selection), [2]);
    }

    #[test]
    fn falls_back_to_the_only_module_and_says_so() {
        let selection = select(
            &file(">a.dll\n1:0->1\n>A.DLL\n2:0->1\n"),
            None,
            Path::new("renamed.bin"),
        )
        .expect("a choice");

        assert_eq!(addresses(&selection), [1, 2]);
        assert_eq!(selection.fallback, Some(module("a.dll")));
    }

    #[test]
    fn several_modules_without_a_match_are_an_error_that_lists_them() {
        let refused = select(&file(SEVERAL), None, Path::new("other.exe"));

        assert!(
            matches!(
                &refused,
                Err(SelectionError::NoModuleForBinary { available, .. }) if available.len() == 3
            ),
            "{refused:?}"
        );
    }

    #[test]
    fn a_requested_module_that_is_absent_is_an_error_even_with_one_module() {
        let refused = select(
            &file(">a.dll\n"),
            Some(&module("b.dll")),
            Path::new("a.dll"),
        );

        assert!(
            matches!(refused, Err(SelectionError::UnknownModule { .. })),
            "{refused:?}"
        );
    }
}
