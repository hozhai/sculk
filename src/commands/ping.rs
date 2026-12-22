use azalea::ping::ping_server;
use poise::CreateReply;
use serenity::builder::CreateEmbedAuthor;
use tokio::time::Instant;

use crate::{
    models::discord::{Context, Error},
    utils::discord::{DefaultEmbedEnum, get_default_embed},
};

#[poise::command(slash_command)]
pub async fn ping(ctx: Context<'_>) -> Result<(), Error> {
    let discord_ping = ctx.ping().await.as_millis();

    let mc_ping_start = Instant::now();
    let _ = ping_server("mc.hypixel.net:25565").await;
    let mc_ping_elapsed = mc_ping_start.elapsed().as_millis();

    let embed = get_default_embed(DefaultEmbedEnum::Regular)
        .author(
            CreateEmbedAuthor::new(&ctx.author().name)
                .icon_url(ctx.author().avatar_url().unwrap_or("".to_string())),
        )
        .description(format!(
            "
            Pong!

            Discord: `{}ms`
            Minecraft: `{}ms`
            ",
            discord_ping, mc_ping_elapsed
        ));

    ctx.send(CreateReply::new().embed(embed)).await?;

    Ok(())
}
