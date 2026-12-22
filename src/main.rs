use std::env;

use azalea::{ClientBuilder, app::AppExit, protocol::account::Account};
use sculk::{
    bridge::{self, discord::Handler},
    commands, config,
    models::discord::Data,
};
use serenity::{model::id::GuildId, prelude::*};

#[tokio::main]
async fn main() -> AppExit {
    // load token from env
    dotenvy::dotenv().unwrap_or_else(|err| panic!("{err}"));

    // initialize config oncelock
    config::init("config.toml").unwrap_or_else(|err| panic!("{err}"));

    let token = env::var("BOT_TOKEN").expect("No BOT_TOKEN in .env found");
    let intents = GatewayIntents::non_privileged();

    let bridge_state = sculk::bridge::state::State::default();
    let framework_state = bridge_state.clone();

    let framework = poise::Framework::builder()
        .options(poise::FrameworkOptions {
            commands: vec![commands::ping::ping(), commands::raw::raw()],
            ..Default::default()
        })
        .setup(|ctx, _ready, framework| {
            Box::pin(async move {
                poise::builtins::register_in_guild(
                    ctx,
                    &framework.options().commands,
                    GuildId::new(
                        config::get()
                            .discord
                            .guild_id
                            .parse::<u64>()
                            .unwrap_or_else(|err| panic!("{err}")),
                    ),
                )
                .await?;

                Ok(Data {
                    bridge: framework_state,
                })
            })
        })
        .build();

    let mut client = Client::builder(&token, intents)
        .framework(framework)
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
        .set_state(bridge_state)
        .start(account, "mc.hypixel.net:25565")
        .await
}
