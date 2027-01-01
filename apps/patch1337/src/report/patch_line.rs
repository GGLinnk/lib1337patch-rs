use std::io::{self, Write};

use lib1337patch::BytePatch;

/// Writes one patch followed by what is said of it.
pub(super) fn patch_line(
    output: &mut impl Write,
    patch: BytePatch,
    verdict: &str,
) -> io::Result<()> {
    writeln!(
        output,
        "{:08X}  {:02X} -> {:02X}  {verdict}",
        patch.address(),
        patch.original(),
        patch.replacement()
    )
}
