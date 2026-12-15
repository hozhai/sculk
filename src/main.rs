use std::env;

use azalea::{ClientBuilder, app::AppExit, protocol::account::Account};
use sculk::{
    bridge::{self, discord::Handler},
    config,
};
use serenity::prelude::*;

#[tokio::main]
async fn main() -> AppExit {
    // load token from env
    dotenvy::dotenv().unwrap();

    // initialize config oncelock
    config::init("config.toml").unwrap();

    let token = env::var("BOT_TOKEN").expect("No BOT_TOKEN in .env found");
    let intents = GatewayIntents::GUILD_MESSAGES | GatewayIntents::MESSAGE_CONTENT;

    let mut client = Client::builder(&token, intents)
        .event_handler(Handler)
        .await
        .expect("Error initializing Serenity client");

    let _discord_task = tokio::spawn(async move {
        if let Err(why) = client.start().await {
            println!("Client error: {why:?}");
        }
    });

    let account = Account::microsoft(&config::get().account.email)
        .await
        .unwrap();

    ClientBuilder::new()
        .set_handler(bridge::handler::handle)
        .start(account, "mc.hypixel.net:25565")
        .await
}
