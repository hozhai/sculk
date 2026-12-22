use poise::CreateReply;
use serenity::builder::CreateEmbedAuthor;

use crate::{
    models::discord::{Context, Error},
    utils::discord::{DefaultEmbedEnum, get_default_embed, is_user_admin},
};

#[poise::command(slash_command)]
pub async fn raw(
    ctx: Context<'_>,
    #[description = "Message to send through bridge"] message: String,
) -> Result<(), Error> {
    if !is_user_admin(ctx.author_member().await.unwrap().into_owned()) {}

    let minecraft = ctx.data().bridge.minecraft_client.lock().await;

    match minecraft.as_ref() {
        Some(bot) => {
            if message.len() > 256 {
                let embed = get_default_embed(DefaultEmbedEnum::Regular)
                    .author(
                        CreateEmbedAuthor::new(&ctx.author().name)
                            .icon_url(ctx.author().avatar_url().unwrap_or("".to_string())),
                    )
                    .description(format!(
                        "
                        Your message exceeds the Minecraft chat character limit (256 chars!)

                        Your message's character count: `{}`
                        ",
                        message.len()
                    ));

                ctx.send(CreateReply::new().embed(embed)).await?;

                return Ok(());
            }

            bot.chat(&message);
            let embed = get_default_embed(DefaultEmbedEnum::Regular)
                .author(
                    CreateEmbedAuthor::new(&ctx.author().name)
                        .icon_url(ctx.author().avatar_url().unwrap_or("".to_string())),
                )
                .description(format!(
                    "
                    Attempted to send the following in bridge:

                    `{}`
                    ",
                    message
                ));

            ctx.send(CreateReply::new().embed(embed)).await?;
        }
        None => {
            let embed = get_default_embed(DefaultEmbedEnum::Failure)
                .author(
                    CreateEmbedAuthor::new(&ctx.author().name)
                        .icon_url(ctx.author().avatar_url().unwrap_or("".to_string())),
                )
                .description(
                    "The bot has not been initialized yet. Please wait and try again later.",
                );

            ctx.send(CreateReply::new().embed(embed)).await?;
        }
    }

    Ok(())
}
