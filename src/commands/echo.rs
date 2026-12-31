//! The example `/echo` command.

use serenity::all::{
    CommandData, CommandOptionType, CreateCommand, CreateCommandOption, CreateInteractionResponse,
    CreateInteractionResponseMessage,
};

/// Creates the command's definition, with the message to echo as its option.
pub fn definition() -> CreateCommand {
    CreateCommand::new("echo")
        .description("Echoes the given message back to the user")
        .add_option(
            CreateCommandOption::new(CommandOptionType::String, "message", "Message to echo back")
                .required(true),
        )
}

/// Creates a response with the message given to the command.
pub fn respond(data: &CommandData) -> CreateInteractionResponse {
    let message = data
        .options
        .iter()
        .find(|option| option.name == "message")
        .and_then(|option| option.value.as_str())
        .expect("message is required");

    CreateInteractionResponse::Message(CreateInteractionResponseMessage::new().content(message))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn define_command_with_required_message() {
        let definition = serde_json::to_value(definition()).unwrap();
        assert_eq!(definition["name"], "echo");
        assert_eq!(definition["options"][0]["name"], "message");
        assert_eq!(definition["options"][0]["required"], true);
    }

    #[test]
    fn echo_message() {
        let data = serde_json::from_value(json!({
            "id": "1",
            "name": "echo",
            "type": 1,
            "options": [{"name": "message", "type": 3, "value": "hello"}],
        }))
        .unwrap();
        let response = serde_json::to_value(respond(&data)).unwrap();
        assert_eq!(response["type"], 4);
        assert_eq!(response["data"]["content"], "hello");
    }
}
