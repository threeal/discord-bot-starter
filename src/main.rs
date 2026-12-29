//! Runs the bot, logging in with the token given by the `DISCORD_TOKEN`
//! environment variable.

mod commands;
mod handler;

use std::{env, error::Error};

use serenity::all::{Client, GatewayIntents};

use crate::handler::Handler;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    tracing_subscriber::fmt::init();

    let token = env::var("DISCORD_TOKEN").map_err(|_| "DISCORD_TOKEN must be set")?;
    let mut client = Client::builder(token, GatewayIntents::GUILDS)
        .event_handler(Handler)
        .await?;
    client.start().await?;

    Ok(())
}
