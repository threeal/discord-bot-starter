//! The bot's slash commands.

mod echo;

use serenity::all::{CommandData, CreateCommand, CreateInteractionResponse};

/// Creates the definitions of all commands, to be registered to Discord.
pub fn definitions() -> Vec<CreateCommand> {
    vec![echo::definition()]
}

/// Creates the response to a command, or [`None`] if there's no such command.
pub fn respond(data: &CommandData) -> Option<CreateInteractionResponse> {
    match data.name.as_str() {
        "echo" => Some(echo::respond(data)),
        _ => None,
    }
}
