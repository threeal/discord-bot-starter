//! The bridge between Discord's events and the bot's commands.

use serenity::all::{Command, Context, EventHandler, Interaction, Ready};
use tracing::{error, info, warn};

use crate::commands;

/// Handles the events the bot receives from Discord.
pub struct Handler;

#[serenity::async_trait]
impl EventHandler for Handler {
    /// Registers the bot's commands, replacing the ones registered before.
    async fn ready(&self, ctx: Context, ready: Ready) {
        info!("Logged in as: {}", ready.user.tag());

        if let Err(err) = Command::set_global_commands(&ctx.http, commands::definitions()).await {
            error!("Failed to register commands: {err}");
        }
    }

    /// Responds to the command a user ran.
    async fn interaction_create(&self, ctx: Context, interaction: Interaction) {
        let Interaction::Command(command) = interaction else {
            return;
        };

        let Some(response) = commands::respond(&command.data) else {
            warn!("Received an unknown command: {}", command.data.name);
            return;
        };

        if let Err(err) = command.create_response(&ctx.http, response).await {
            error!("Failed to respond to {}: {err}", command.data.name);
        }
    }
}
