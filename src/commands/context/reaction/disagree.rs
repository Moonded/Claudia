use crate::{Context, Error, data, log};
use poise::serenity_prelude as serenity;
use rand::seq::IndexedRandom;

#[poise::command(
    context_menu_command = "Dissagreeing",
    ephemeral,
    guild_cooldown = 10,
    member_cooldown = 150,
    guild_only
)]
pub async fn disagree(
    ctx: Context<'_>,
    #[description = "To dissagree to a message"] message: serenity::Message,
) -> Result<(), Error> {
    if message.author.bot || message.guild(ctx.cache()).is_none() {
        return Ok(());
    }

    // Defer so Discord doesn't time out while we react and reply
    ctx.defer_ephemeral().await?;

    let messages = data::dissagre::MESSAGES;

    let line = *messages
        .choose(&mut rand::rng())
        .expect("MESSAGES is not empty");

    message.reply_ping(ctx, line).await?;
    let channel_name = message.channel_id.name(ctx).await?;

    let guild_name = ctx
        .guild()
        .map(|guild| guild.name.clone())
        .unwrap_or_else(|| "Unknown".to_string());

    log!(
        "Disagree: user {} on message {} in {}, guild: {:?}",
        ctx.author().name,
        message.channel_id,
        channel_name,
        guild_name
    );

    ctx.say("Done.").await?;
    Ok(())
}
