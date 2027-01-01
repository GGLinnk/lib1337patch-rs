use clap::Parser;

use super::Command;
use super::constants::EXIT_CODES;

/// Check, apply and make the .1337 patch files of x64dbg.
#[derive(Debug, Parser)]
#[command(version, after_help = EXIT_CODES)]
pub(super) struct CommandLine {
    #[command(subcommand)]
    pub(super) command: Command,
}

#[cfg(test)]
mod tests {
    use clap::CommandFactory;

    use super::*;

    /// Prefix of every environment variable of the tool.
    const PREFIX: &str = "PATCH1337_";

    #[test]
    fn the_definition_is_consistent() {
        CommandLine::command().debug_assert();
    }

    #[test]
    fn every_argument_declares_its_variable_named_after_it() {
        let command_line = CommandLine::command();
        let commands: Vec<_> = command_line.get_subcommands().collect();
        assert!(!commands.is_empty());

        for command in commands {
            for argument in command.get_arguments() {
                let expected = format!("{PREFIX}{}", argument.get_id().as_str().to_uppercase());

                assert_eq!(
                    argument.get_env().and_then(|name| name.to_str()),
                    Some(expected.as_str()),
                    "{} {}",
                    command.get_name(),
                    argument.get_id()
                );
            }
        }
    }
}
