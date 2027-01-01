use std::fmt;
use std::str::FromStr;

use super::ModuleNameMatch;
use super::constants::MAX_MODULE_NAME_BYTES;
use super::error::ModuleNameError;

/// Name of the module a group of patches applies to.
///
/// Holds 1 to 255 bytes of UTF-8 with no control character and no trailing space.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ModuleName(String);

impl ModuleName {
    /// Checks and wraps a module name.
    ///
    /// # Errors
    ///
    /// Returns the [`ModuleNameError`] of the first constraint the name breaks.
    pub fn new(name: impl Into<String>) -> Result<Self, ModuleNameError> {
        let name = name.into();
        if name.is_empty() {
            return Err(ModuleNameError::Empty);
        }
        if name.len() > MAX_MODULE_NAME_BYTES {
            return Err(ModuleNameError::TooLong { length: name.len() });
        }
        if let Some(character) = name.chars().find(|character| character.is_control()) {
            return Err(ModuleNameError::ControlCharacter { character });
        }
        if name.ends_with(' ') {
            return Err(ModuleNameError::TrailingBlank);
        }
        Ok(Self(name))
    }

    /// The name as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Compares the name with a file name the way x64dbg looks up a module.
    ///
    /// The comparison ignores the case of ASCII letters.
    /// The extension of a file starts at its last dot.
    #[must_use]
    pub fn match_file_name(&self, file_name: &str) -> ModuleNameMatch {
        if self.0.eq_ignore_ascii_case(file_name) {
            return ModuleNameMatch::Exact;
        }
        match file_name.rsplit_once('.') {
            Some((stem, _)) if self.0.eq_ignore_ascii_case(stem) => {
                ModuleNameMatch::WithoutExtension
            }
            _ => ModuleNameMatch::NoMatch,
        }
    }
}

impl FromStr for ModuleName {
    type Err = ModuleNameError;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        Self::new(name)
    }
}

impl fmt::Display for ModuleName {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn name(text: &str) -> ModuleName {
        ModuleName::new(text).expect("valid module name")
    }

    #[test]
    fn accepts_the_longest_name_the_x64dbg_buffer_holds() {
        assert!(ModuleName::new("a".repeat(MAX_MODULE_NAME_BYTES)).is_ok());
    }

    #[test]
    fn refuses_each_name_with_its_own_error() {
        assert_eq!(ModuleName::new(""), Err(ModuleNameError::Empty));
        assert_eq!(
            ModuleName::new("a".repeat(MAX_MODULE_NAME_BYTES + 1)),
            Err(ModuleNameError::TooLong {
                length: MAX_MODULE_NAME_BYTES + 1
            })
        );
        assert_eq!(
            ModuleName::new("a\0b"),
            Err(ModuleNameError::ControlCharacter { character: '\0' })
        );
        assert_eq!(
            ModuleName::new("a.exe "),
            Err(ModuleNameError::TrailingBlank)
        );
    }

    #[test]
    fn limits_the_length_in_bytes_not_in_characters() {
        let two_bytes_each = "\u{e9}".repeat(MAX_MODULE_NAME_BYTES.div_ceil(2));

        assert!(matches!(
            ModuleName::new(two_bytes_each),
            Err(ModuleNameError::TooLong { .. })
        ));
    }

    #[test]
    fn matches_the_file_name_with_then_without_its_extension() {
        assert_eq!(
            name("Test.EXE").match_file_name("test.exe"),
            ModuleNameMatch::Exact
        );
        assert_eq!(
            name("test").match_file_name("TEST.exe"),
            ModuleNameMatch::WithoutExtension
        );
        assert_eq!(
            name("app.v2").match_file_name("app.v2.dll"),
            ModuleNameMatch::WithoutExtension
        );
        assert_eq!(
            name("test.dll").match_file_name("test.exe"),
            ModuleNameMatch::NoMatch
        );
        assert_eq!(
            name("test.exe").match_file_name("test"),
            ModuleNameMatch::NoMatch
        );
    }
}
