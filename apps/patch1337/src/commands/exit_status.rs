use std::process::ExitCode;

use super::constants::REFUSED_CODE;

/// How a command that ran to its end ends the process.
///
/// A failure is an error, not a status, and clap ends a wrong usage itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExitStatus {
    /// Done, or nothing to do.
    Done,
    /// At least one patch or difference is refused, and nothing was written.
    Refused,
}

impl From<ExitStatus> for ExitCode {
    fn from(status: ExitStatus) -> Self {
        match status {
            ExitStatus::Done => Self::SUCCESS,
            ExitStatus::Refused => Self::from(REFUSED_CODE),
        }
    }
}
