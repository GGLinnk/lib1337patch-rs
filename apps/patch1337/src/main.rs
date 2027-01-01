//! `patch1337`: reads, checks, applies and makes the `.1337` patch files of x64dbg.

#![forbid(unsafe_code)]

mod arguments;
mod commands;
mod destination;
mod report;

use std::process::ExitCode;

fn main() -> ExitCode {
    let invocation = arguments::parse();
    report::startup(&invocation);
    match commands::run(invocation.command) {
        Ok(status) => status.into(),
        Err(error) => {
            report::failure(&anyhow::Error::new(error));
            ExitCode::FAILURE
        }
    }
}
