use crate::{Context, Error, data, log};
use poise::serenity_prelude as serenity;
use rand::seq::IndexedRandom;

#[poise::command(
    context_menu_command = "Projects",
    ephemeral,
    guild_cooldown = 10,
    member_cooldown = 150
)]
pub async fn project(
    ctx: Context<'_>,
    #[description = "If the message is about projects."] message: serenity::Message,
) -> Result<(), Error> {
    if message.author.bot {
        return Ok(());
    }

    // Defer so Discord doesn't time out while we react and reply
    ctx.defer_ephemeral().await?;

    let messages = data::project::MESSAGES;

    let line = *messages
        .choose(&mut rand::rng())
        .expect("MESSAGES is not empty");

    message.reply_ping(ctx, line).await?;
    let channel_name = message.channel_id.name(ctx).await?;

    log!(
        "Projects: user {} on message {} in {}, guild {:?}",
        ctx.author().name,
        message.channel_id,
        channel_name,
        ctx.guild_id()
            .map_or_else(|| "DM".to_string(), |id| id.to_string()),
    );

    ctx.say("Done.").await?;
    Ok(())
}
