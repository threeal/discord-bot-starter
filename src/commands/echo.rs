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
