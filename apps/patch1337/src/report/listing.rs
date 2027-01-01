use std::io::{self, Write};

use lib1337patch::PatchFile;

/// Lists the patches of each section.
pub fn listing(output: &mut impl Write, file: &PatchFile) -> io::Result<()> {
    for module in file.modules() {
        let count = module.patches().len();
        let noun = if count == 1 { "patch" } else { "patches" };
        writeln!(output, "{}: {count} {noun}", module.name())?;
        for patch in module.patches() {
            writeln!(
                output,
                "  {:08X}  {:02X} -> {:02X}",
                patch.address(),
                patch.original(),
                patch.replacement()
            )?;
        }
    }
    output.flush()
}
