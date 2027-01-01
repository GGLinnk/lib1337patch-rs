use clap::parser::ValueSource;
use clap::{ArgMatches, CommandFactory, FromArgMatches};

use super::Command;
use super::command_line::CommandLine;

/// One run of the tool: what it is asked, and where the arguments came from.
pub struct Invocation {
    pub command: Command,
    /// Name of the command.
    pub name: String,
    /// Environment variables that supplied an argument.
    pub variables: Vec<String>,
}

/// Reads the command line and the environment, and exits with the usage code on a wrong one.
pub fn parse() -> Invocation {
    let matches = CommandLine::command().get_matches();
    let command_line = CommandLine::from_arg_matches(&matches).unwrap_or_else(|error| error.exit());
    let (name, variables) = match matches.subcommand() {
        Some((name, command_matches)) => (name.to_owned(), supplied(name, command_matches)),
        None => (String::new(), Vec::new()),
    };
    Invocation {
        command: command_line.command,
        name,
        variables,
    }
}

/// Variables that gave the command `name` one of its arguments.
fn supplied(name: &str, matches: &ArgMatches) -> Vec<String> {
    CommandLine::command()
        .find_subcommand(name)
        .into_iter()
        .flat_map(clap::Command::get_arguments)
        .filter(|argument| {
            matches.value_source(argument.get_id().as_str()) == Some(ValueSource::EnvVariable)
        })
        .filter_map(|argument| argument.get_env())
        .map(|variable| variable.to_string_lossy().into_owned())
        .collect()
}
