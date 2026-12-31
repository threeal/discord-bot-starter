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

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn command_data(name: &str) -> CommandData {
        let options = json!([{"name": "message", "type": 3, "value": "hello"}]);
        serde_json::from_value(json!({"id": "1", "name": name, "type": 1, "options": options}))
            .unwrap()
    }

    #[test]
    fn respond_to_every_defined_command() {
        for definition in definitions() {
            let definition = serde_json::to_value(definition).unwrap();
            let name = definition["name"].as_str().unwrap();
            assert!(respond(&command_data(name)).is_some(), "{name}");
        }
    }

    #[test]
    fn ignore_unknown_command() {
        assert!(respond(&command_data("unknown")).is_none());
    }
}
