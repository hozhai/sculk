use crate::models::discord::{Context, Error};

#[poise::command(slash_command)]
pub async fn ping(ctx: Context<'_>) -> Result<(), Error> {
    let response = format!("Pong! {}ms", ctx.ping().await.as_millis());
    ctx.say(response).await?;
    Ok(())
}
