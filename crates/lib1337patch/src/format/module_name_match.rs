/// How a module name of a patch file relates to the name of a file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModuleNameMatch {
    /// The module name is the file name.
    Exact,
    /// The module name is the file name without its extension.
    WithoutExtension,
    /// The module name designates another file.
    NoMatch,
}
