//! Text of the tool: results on standard output, the rest on standard error.

mod causes;
mod check;
mod diagnostics;
mod listing;
mod patch_line;
mod patching;
mod written;

pub use check::check;
pub use diagnostics::{
    failure, layout_warnings, no_patch, nothing_written, selection_warnings, signature_warning,
    startup, unaddressed, unlocked,
};
pub use listing::listing;
pub use patching::patching;
pub use written::written;
