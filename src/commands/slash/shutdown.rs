use crate::{Context, Error};

/// Gracefully shut down the bot
#[poise::command(
    slash_command,
    guild_only,
    default_member_permissions = "MANAGE_GUILD",
    owners_only
)]
pub async fn shutdown(ctx: Context<'_>) -> Result<(), Error> {
    // Reply first: once the shards stop, the bot is on its way out.
    // A failed reply shouldn't block the shutdown.
    if let Err(e) = ctx.say("Shutting down...").await {
        eprintln!("Couldn't send shutdown reply: {e}");
    }

    ctx.framework().shard_manager().shutdown_all().await;
    Ok(())
}
